use crate::numbers::gcd::Gcd;
use crate::numbers::num_traits::algebra::{One, Zero};
use crate::numbers::num_traits::primitive::Primitive;
use std::cmp::Ordering;
use std::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

/// Fixed-width two's complement signed integer with `64 * N` bits, stored as
/// little-endian `u64` limbs. Arithmetic wraps on overflow, division truncates
/// toward zero (like the primitive integer types).
///
/// Products are computed limb by limb with `u128` intermediates and constant
/// loop bounds, so `i256` multiplies in about twice the time of an `i128`
/// product; division has fast paths for operands that fit in 128 bits and
/// never allocates.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FixedInt<const N: usize>([u64; N]);

#[allow(non_camel_case_types)]
pub type i256 = FixedInt<4>;
#[allow(non_camel_case_types)]
pub type i512 = FixedInt<8>;
#[allow(non_camel_case_types)]
pub type i1024 = FixedInt<16>;

impl<const N: usize> FixedInt<N> {
    #[inline]
    fn is_negative(&self) -> bool {
        (self.0[N - 1] as i64) < 0
    }

    #[inline]
    fn abs(self) -> Self {
        if self.is_negative() {
            -self
        } else {
            self
        }
    }

    /// Limbs up to and including the highest non-zero one.
    #[inline]
    fn len(z: &[u64; N]) -> usize {
        z.iter().rposition(|&x| x != 0).map_or(0, |p| p + 1)
    }

    #[inline]
    fn low_u128(z: &[u64; N]) -> u128 {
        z[0] as u128 | if N > 1 { (z[1] as u128) << 64 } else { 0 }
    }

    #[inline]
    fn from_u128(v: u128) -> Self {
        let mut z = [0; N];
        z[0] = v as u64;
        if N > 1 {
            z[1] = (v >> 64) as u64;
        }
        Self(z)
    }

    fn trailing_zeros(&self) -> u32 {
        let mut res = 0;
        for &x in &self.0 {
            if x != 0 {
                return res + x.trailing_zeros();
            }
            res += 64;
        }
        res
    }

    /// Logical shift right by `k < 64 * N` bits.
    fn shr(mut self, k: u32) -> Self {
        let (limbs, bits) = ((k / 64) as usize, k % 64);
        for i in 0..N {
            self.0[i] = if i + limbs < N { self.0[i + limbs] } else { 0 };
        }
        if bits != 0 {
            for i in 0..N {
                let high = if i + 1 < N {
                    self.0[i + 1] << (64 - bits)
                } else {
                    0
                };
                self.0[i] = self.0[i] >> bits | high;
            }
        }
        self
    }

    /// Shift left by `k < 64 * N` bits.
    fn shl(mut self, k: u32) -> Self {
        let (limbs, bits) = ((k / 64) as usize, k % 64);
        for i in (0..N).rev() {
            self.0[i] = if i >= limbs { self.0[i - limbs] } else { 0 };
        }
        if bits != 0 {
            for i in (0..N).rev() {
                let low = if i > 0 {
                    self.0[i - 1] >> (64 - bits)
                } else {
                    0
                };
                self.0[i] = self.0[i] << bits | low;
            }
        }
        self
    }

    #[inline]
    fn cmp_mag(a: &[u64; N], b: &[u64; N]) -> Ordering {
        for i in (0..N).rev() {
            if a[i] != b[i] {
                return a[i].cmp(&b[i]);
            }
        }
        Ordering::Equal
    }

    /// Quotient and remainder of the magnitudes, treating limbs as unsigned.
    #[allow(clippy::needless_range_loop)] // the loops index two arrays at an offset
    fn div_rem_mag(u: &[u64; N], v: &[u64; N]) -> ([u64; N], [u64; N]) {
        let (m, n) = (Self::len(u), Self::len(v));
        assert!(n > 0, "division by zero");
        if m < n {
            return ([0; N], *u);
        }
        if m <= 2 {
            let (a, b) = (Self::low_u128(u), Self::low_u128(v));
            return (Self::from_u128(a / b).0, Self::from_u128(a % b).0);
        }
        let (mut q, mut r) = ([0u64; N], [0u64; N]);
        if n == 1 {
            let (d, mut rem) = (v[0] as u128, 0u128);
            for i in (0..m).rev() {
                let cur = rem << 64 | u[i] as u128;
                q[i] = (cur / d) as u64;
                rem = cur % d;
            }
            r[0] = rem as u64;
            return (q, r);
        }
        // Knuth, TAOCP vol. 2, algorithm D (as in Hacker's Delight `divmnu`).
        // The normalized dividend has m + 1 limbs; `top` is limb number m,
        // which may lie past the end of the array.
        let s = v[n - 1].leading_zeros();
        let mut vn = [0u64; N];
        for i in (1..n).rev() {
            vn[i] = if s == 0 {
                v[i]
            } else {
                v[i] << s | v[i - 1] >> (64 - s)
            };
        }
        vn[0] = v[0] << s;
        let mut un = Dividend {
            low: [0u64; N],
            top: if s == 0 { 0 } else { u[m - 1] >> (64 - s) },
            m,
        };
        for i in (1..m).rev() {
            un.low[i] = if s == 0 {
                u[i]
            } else {
                u[i] << s | u[i - 1] >> (64 - s)
            };
        }
        un.low[0] = u[0] << s;
        for j in (0..=m - n).rev() {
            let num = (un.get(j + n) as u128) << 64 | un.get(j + n - 1) as u128;
            let mut qhat = num / vn[n - 1] as u128;
            let mut rhat = num % vn[n - 1] as u128;
            while qhat >> 64 != 0
                || qhat * vn[n - 2] as u128 > (rhat << 64 | un.get(j + n - 2) as u128)
            {
                qhat -= 1;
                rhat += vn[n - 1] as u128;
                if rhat >> 64 != 0 {
                    break;
                }
            }
            let (mut borrow, mut carry) = (0u64, 0u128);
            for i in 0..n {
                let p = qhat * vn[i] as u128 + carry;
                carry = p >> 64;
                let (t1, b1) = un.get(i + j).overflowing_sub(p as u64);
                let (t2, b2) = t1.overflowing_sub(borrow);
                un.set(i + j, t2);
                borrow = (b1 | b2) as u64;
            }
            let (t1, b1) = un.get(j + n).overflowing_sub(carry as u64);
            let (t2, b2) = t1.overflowing_sub(borrow);
            un.set(j + n, t2);
            q[j] = qhat as u64;
            if b1 | b2 {
                // qhat was one too large: add the divisor back
                q[j] = q[j].wrapping_sub(1);
                let mut c = 0u128;
                for i in 0..n {
                    c += un.get(i + j) as u128 + vn[i] as u128;
                    un.set(i + j, c as u64);
                    c >>= 64;
                }
                let t = un.get(j + n).wrapping_add(c as u64);
                un.set(j + n, t);
            }
        }
        for i in 0..n {
            r[i] = if s == 0 {
                un.low[i]
            } else {
                un.low[i] >> s | un.get(i + 1) << (64 - s)
            };
        }
        (q, r)
    }

    fn div_rem(self, rhs: Self) -> (Self, Self) {
        let (q, r) = Self::div_rem_mag(&self.abs().0, &rhs.abs().0);
        let (q, r) = (Self(q), Self(r));
        (
            if self.is_negative() != rhs.is_negative() {
                -q
            } else {
                q
            },
            if self.is_negative() { -r } else { r },
        )
    }
}

/// The normalized dividend of algorithm D: `m + 1` limbs, where `m` may be `N`,
/// so limb `m` lives outside the array.
struct Dividend<const N: usize> {
    low: [u64; N],
    top: u64,
    m: usize,
}

impl<const N: usize> Dividend<N> {
    #[inline]
    fn get(&self, i: usize) -> u64 {
        if i == self.m {
            self.top
        } else {
            self.low[i]
        }
    }

    #[inline]
    fn set(&mut self, i: usize, val: u64) {
        if i == self.m {
            self.top = val
        } else {
            self.low[i] = val
        }
    }
}

/// Converts through `i128`, so the value must fit in it. Only `u128` can
/// exceed that: a `u128` of `2^127` and above wraps to a negative number, e.g.
/// `i256::from(u128::MAX)` is `-1`. Build such values from two halves instead.
impl<const N: usize, T: Primitive<i128>> From<T> for FixedInt<N> {
    #[inline]
    fn from(v: T) -> Self {
        let mut v = v.to();
        let mut z = [0; N];
        for x in z.iter_mut() {
            *x = v as u64;
            v >>= 64;
        }
        Self(z)
    }
}

impl<const N: usize> Zero for FixedInt<N> {
    fn zero() -> Self {
        Self([0; N])
    }
}

impl<const N: usize> One for FixedInt<N> {
    fn one() -> Self {
        Self::from(1)
    }
}

impl<const N: usize> AddAssign for FixedInt<N> {
    #[inline]
    #[allow(clippy::suspicious_op_assign_impl)] // the `|` joins the two carry-outs
    fn add_assign(&mut self, rhs: Self) {
        let mut carry = false;
        for (a, b) in self.0.iter_mut().zip(rhs.0) {
            let (s, c1) = a.overflowing_add(b);
            let (s, c2) = s.overflowing_add(carry as u64);
            *a = s;
            carry = c1 | c2;
        }
    }
}

impl<const N: usize> Add for FixedInt<N> {
    type Output = Self;

    #[inline]
    fn add(mut self, rhs: Self) -> Self {
        self += rhs;
        self
    }
}

impl<const N: usize> SubAssign for FixedInt<N> {
    #[inline]
    #[allow(clippy::suspicious_op_assign_impl)] // the `|` joins the two borrow-outs
    fn sub_assign(&mut self, rhs: Self) {
        let mut borrow = false;
        for (a, b) in self.0.iter_mut().zip(rhs.0) {
            let (s, b1) = a.overflowing_sub(b);
            let (s, b2) = s.overflowing_sub(borrow as u64);
            *a = s;
            borrow = b1 | b2;
        }
    }
}

impl<const N: usize> Sub for FixedInt<N> {
    type Output = Self;

    #[inline]
    fn sub(mut self, rhs: Self) -> Self {
        self -= rhs;
        self
    }
}

impl<const N: usize> Neg for FixedInt<N> {
    type Output = Self;

    #[inline]
    fn neg(mut self) -> Self {
        let mut carry = 1u64;
        for a in self.0.iter_mut() {
            let (s, c) = (!*a).overflowing_add(carry);
            *a = s;
            carry = c as u64;
        }
        self
    }
}

impl<const N: usize> Mul for FixedInt<N> {
    type Output = Self;

    /// Schoolbook on the two's complement limbs, which gives the wrapped
    /// product directly. Skipping zero limbs or multiplying magnitudes costs
    /// more than it saves at these widths.
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let mut res = [0u64; N];
        for i in 0..N {
            let a = self.0[i] as u128;
            let mut carry = 0u128;
            for j in 0..N - i {
                carry += a * rhs.0[j] as u128 + res[i + j] as u128;
                res[i + j] = carry as u64;
                carry >>= 64;
            }
        }
        Self(res)
    }
}

impl<const N: usize> MulAssign for FixedInt<N> {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<const N: usize> Div for FixedInt<N> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        self.div_rem(rhs).0
    }
}

impl<const N: usize> DivAssign for FixedInt<N> {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl<const N: usize> Rem for FixedInt<N> {
    type Output = Self;

    fn rem(self, rhs: Self) -> Self {
        self.div_rem(rhs).1
    }
}

impl<const N: usize> RemAssign for FixedInt<N> {
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

impl<const N: usize> Ord for FixedInt<N> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b) = (self.0[N - 1] as i64, other.0[N - 1] as i64);
        if a != b {
            return a.cmp(&b);
        }
        Self::cmp_mag(&self.0, &other.0)
    }
}

impl<const N: usize> PartialOrd for FixedInt<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Gcd of the magnitudes. Binary (shift and subtract) while the operands are
/// of similar size, a division step when one is much shorter, so that gcd(x, 1)
/// costs one step and not one per bit of `x`; the native `u128` gcd once both
/// fit. Non-negative (as every result is, except the gcd of two minimal values,
/// which does not fit).
impl<const N: usize> Gcd for FixedInt<N> {
    fn gcd(self, other: Self) -> Self {
        let (mut a, mut b) = (self.abs(), other.abs());
        let zero = Self::zero();
        if a == zero {
            return b;
        }
        if b == zero {
            return a;
        }
        let shift = a.trailing_zeros().min(b.trailing_zeros());
        a = a.shr(a.trailing_zeros());
        b = b.shr(b.trailing_zeros());
        // both odd from here on
        loop {
            let (la, lb) = (Self::len(&a.0), Self::len(&b.0));
            if la <= 2 && lb <= 2 {
                let g = Self::low_u128(&a.0).gcd(Self::low_u128(&b.0));
                return Self::from_u128(g).shl(shift);
            }
            if la > lb || (la == lb && Self::cmp_mag(&a.0, &b.0) == Ordering::Greater) {
                std::mem::swap(&mut a, &mut b);
            }
            if la.min(lb) + 1 < la.max(lb) {
                b = Self(Self::div_rem_mag(&b.0, &a.0).1);
            } else {
                b -= a;
            }
            if b == zero {
                return a.shl(shift);
            }
            b = b.shr(b.trailing_zeros());
        }
    }
}

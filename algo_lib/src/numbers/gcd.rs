use crate::numbers::num_traits::algebra::{
    IntegerMultiplicationMonoid, IntegerSemiRingWithSub, Zero,
};
use std::mem::swap;
use std::ops::Rem;

/// Greatest common divisor, with the algorithm chosen per type: binary (shifts
/// and subtractions) for the primitives and `FixedInt`, Euclid for the big
/// integers. Every integer ring has it, see `IntegerMultiplicationMonoid`.
///
/// The result is non-negative for the primitives and `FixedInt` (except when
/// it is the minimal value itself, which has no positive counterpart); the
/// big integers keep the sign Euclid's algorithm leaves.
pub trait Gcd: Sized {
    fn gcd(self, other: Self) -> Self;
}

/// Euclid's algorithm, for types without a faster `Gcd`.
pub fn euclid_gcd<T: Clone + Zero + PartialEq + Rem<Output = T>>(mut a: T, mut b: T) -> T {
    while b != T::zero() {
        let r = a % b.clone();
        a = b;
        b = r;
    }
    a
}

macro_rules! unsigned_gcd {
    ($($t: ty)+) => {$(
        impl Gcd for $t {
            fn gcd(mut self, mut other: Self) -> Self {
                if self == 0 {
                    return other;
                }
                if other == 0 {
                    return self;
                }
                let shift = (self | other).trailing_zeros();
                self >>= self.trailing_zeros();
                loop {
                    other >>= other.trailing_zeros();
                    if self > other {
                        swap(&mut self, &mut other);
                    }
                    other -= self;
                    if other == 0 {
                        return self << shift;
                    }
                }
            }
        }
    )+};
}

unsigned_gcd!(u8 u16 u32 u64 u128 usize);

macro_rules! signed_gcd {
    ($($t: ty)+) => {$(
        impl Gcd for $t {
            fn gcd(self, other: Self) -> Self {
                self.unsigned_abs().gcd(other.unsigned_abs()) as $t
            }
        }
    )+};
}

signed_gcd!(i8 i16 i32 i64 i128 isize);

pub fn extended_gcd<T: IntegerSemiRingWithSub + Copy>(a: T, b: T) -> (T, T, T) {
    if a == T::zero() {
        (b, T::zero(), T::one())
    } else {
        let (d, y, mut x) = extended_gcd(b % a, a);
        x -= b / a * y;
        (d, x, y)
    }
}

pub fn gcd<T: Gcd>(a: T, b: T) -> T {
    a.gcd(b)
}

pub fn lcm<T: Copy + Zero + IntegerMultiplicationMonoid>(a: T, b: T) -> T {
    (a / gcd(a, b)) * b
}

pub fn remainder<T: IntegerSemiRingWithSub + Copy>(a1: T, n1: T, a2: T, n2: T) -> Option<T> {
    let (d, m1, _) = extended_gcd(n1, n2);
    if (a2 - a1) % d != T::zero() {
        return None;
    }
    let m = lcm(n1, n2);
    let n2d = n2 / d;
    let t = (a2 - a1) / d % n2d * (m1 % n2d) % n2d;
    Some((a1 + t * n1) % m)
}

#[cfg(test)]
mod test {
    use super::*;

    fn verify_remainder(a1: i64, n1: i64, a2: i64, n2: i64) {
        match remainder(a1, n1, a2, n2) {
            Some(x) => {
                let m = lcm(n1, n2);
                // Normalize x to [0, m)
                let x = ((x % m) + m) % m;
                assert_eq!(
                    x % n1,
                    ((a1 % n1) + n1) % n1,
                    "remainder({},{},{},{})={} but {} mod {} = {} != {}",
                    a1,
                    n1,
                    a2,
                    n2,
                    x,
                    x,
                    n1,
                    x % n1,
                    ((a1 % n1) + n1) % n1,
                );
                assert_eq!(
                    x % n2,
                    ((a2 % n2) + n2) % n2,
                    "remainder({},{},{},{})={} but {} mod {} = {} != {}",
                    a1,
                    n1,
                    a2,
                    n2,
                    x,
                    x,
                    n2,
                    x % n2,
                    ((a2 % n2) + n2) % n2,
                );
            }
            None => {
                let d = gcd(n1, n2);
                assert_ne!(
                    (a2 - a1) % d,
                    0,
                    "remainder({},{},{},{}) returned None but should be solvable (gcd={})",
                    a1,
                    n1,
                    a2,
                    n2,
                    d,
                );
            }
        }
    }

    #[test]
    fn remainder_coprime() {
        // gcd(3, 5) = 1
        verify_remainder(2, 3, 3, 5);
        verify_remainder(0, 3, 0, 5);
        verify_remainder(1, 7, 3, 11);
    }

    #[test]
    fn remainder_non_coprime() {
        // gcd(4, 6) = 2 -- the case that was broken before the fix
        verify_remainder(1, 4, 3, 6);
        verify_remainder(0, 4, 2, 6);
        verify_remainder(3, 4, 1, 6);
    }

    #[test]
    fn remainder_one_divides_other() {
        // gcd(3, 6) = 3
        verify_remainder(1, 3, 1, 6);
        verify_remainder(2, 3, 5, 6);
    }

    #[test]
    fn remainder_no_solution() {
        // x ≡ 0 (mod 4), x ≡ 1 (mod 6): (1-0) % gcd(4,6) = 1 % 2 = 1 ≠ 0
        assert!(remainder(0i64, 4, 1, 6).is_none());
        // x ≡ 1 (mod 4), x ≡ 0 (mod 6): (0-1) % 2 = -1 % 2 = -1 ≠ 0
        assert!(remainder(1i64, 4, 0, 6).is_none());
    }

    #[test]
    fn remainder_same_modulus() {
        verify_remainder(3, 5, 3, 5);
    }

    #[test]
    fn remainder_larger_values() {
        verify_remainder(7, 12, 3, 8);
        verify_remainder(13, 18, 7, 12);
    }
}

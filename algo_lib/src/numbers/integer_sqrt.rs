use crate::numbers::num_traits::primitive::Primitive;

/// Integer roots of nonnegative values. The exponent must be positive.
pub trait IntegerSqrt: Sized {
    fn sqrt(self) -> Option<Self> {
        self.root(2)
    }
    fn lower_sqrt(self) -> Self {
        self.lower_root(2)
    }
    fn upper_sqrt(self) -> Self {
        self.upper_root(2)
    }

    fn root(self, k: usize) -> Option<Self>;
    fn lower_root(self, k: usize) -> Self;
    fn upper_root(self, k: usize) -> Self;
}

impl<T: Primitive<u128>> IntegerSqrt for T {
    fn root(self, k: usize) -> Option<Self> {
        let (s, exact) = find_root(self.to(), k);
        exact.then(|| Self::from(s))
    }

    fn lower_root(self, k: usize) -> Self {
        let (s, _) = find_root(self.to(), k);
        Self::from(s)
    }

    fn upper_root(self, k: usize) -> Self {
        let (s, exact) = find_root(self.to(), k);
        Self::from(if exact { s } else { s + 1 })
    }
}

/// Returns the floor of the root and whether it is exact.
#[inline]
fn find_root(x: u128, k: usize) -> (u128, bool) {
    if let Ok(x) = u64::try_from(x) {
        let (s, exact) = root_u64(x, k);
        (s.into(), exact)
    } else {
        wide_root(x, k)
    }
}

#[inline]
fn root_u64(x: u64, k: usize) -> (u64, bool) {
    let mut s = (x as f64).powf(1. / (k as f64)).round() as u64;
    let mut p = power(s, k);
    while p.map_or(true, |p| p > x) {
        s -= 1;
        p = power(s, k);
    }
    while let Some(next) = s.checked_add(1) {
        let next_power = power(next, k);
        if next_power.map_or(true, |p| p > x) {
            break;
        }
        s = next;
        p = next_power;
    }
    (s, p == Some(x))
}

fn wide_root(x: u128, k: usize) -> (u128, bool) {
    if k == 1 {
        return (x, true);
    }
    let bits = (u128::BITS - x.leading_zeros()) as usize;
    if k >= bits {
        return (1, false);
    }

    // 2^bits > x, so 2^ceil(bits/k) is a strict upper bound.
    let mut low = 1;
    let mut high = 1u128 << bits.div_ceil(k);
    let k = k as u32;
    while high - low > 1 {
        let mid = (low + high) / 2;
        match mid.checked_pow(k) {
            Some(p) if p < x => low = mid,
            Some(p) if p == x => return (mid, true),
            _ => high = mid,
        }
    }
    (low, false)
}

/// `n^exp`, or `None` when it does not fit: an overflow has to stay
/// distinguishable from a value of exactly `u64::MAX`.
fn power(n: u64, exp: usize) -> Option<u64> {
    if exp == 0 {
        Some(1)
    } else {
        let half = power(n, exp / 2)?;
        let res = half.checked_mul(half)?;
        if exp % 2 == 1 {
            res.checked_mul(n)
        } else {
            Some(res)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IntegerSqrt;

    /// Runs `f` on another thread so that an endless loop fails the test
    /// instead of hanging the suite.
    fn finishes<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        rx.recv_timeout(std::time::Duration::from_secs(5)).ok()
    }

    #[test]
    fn roots_of_u64_max() {
        assert_eq!(finishes(|| u64::MAX.lower_sqrt()), Some(4294967295));
        assert_eq!(finishes(|| u64::MAX.upper_sqrt()), Some(4294967296));
        assert_eq!(finishes(|| u64::MAX.sqrt()), Some(None));
        assert_eq!(finishes(|| u64::MAX.lower_root(3)), Some(2642245));
        assert_eq!(finishes(|| u64::MAX.lower_root(64)), Some(1));
        assert_eq!(finishes(|| u64::MAX.lower_root(1)), Some(u64::MAX));
    }

    #[test]
    fn around_perfect_squares() {
        for r in [0u64, 1, 2, 3, 1000, 94906265, 3037000499, 4294967295] {
            let sq = r * r;
            assert_eq!(sq.sqrt(), Some(r));
            assert_eq!(sq.lower_sqrt(), r);
            assert_eq!(sq.upper_sqrt(), r);
            if r >= 2 {
                assert_eq!((sq - 1).lower_sqrt(), r - 1);
                assert_eq!((sq - 1).upper_sqrt(), r);
                assert_eq!((sq + 1).sqrt(), None);
                assert_eq!((sq + 1).lower_sqrt(), r);
            }
        }
        assert_eq!((i64::MAX).lower_sqrt(), 3037000499);
        assert_eq!(27i32.root(3), Some(3));
        assert_eq!(28i32.upper_root(3), 4);
    }

    #[test]
    fn roots_of_u128_max() {
        assert_eq!(u128::MAX.sqrt(), None);
        assert_eq!(u128::MAX.lower_sqrt(), (1u128 << 64) - 1);
        assert_eq!(u128::MAX.upper_sqrt(), 1u128 << 64);
    }

    #[test]
    fn around_wide_perfect_powers() {
        for (r, k) in [(1u128 << 32, 2), (u64::MAX as u128, 2), (1 << 42, 3)] {
            let p = r.pow(k);
            let k = k as usize;
            assert_eq!(p.root(k), Some(r));
            assert_eq!(p.lower_root(k), r);
            assert_eq!(p.upper_root(k), r);
            assert_eq!((p - 1).root(k), None);
            assert_eq!((p - 1).lower_root(k), r - 1);
            assert_eq!((p - 1).upper_root(k), r);
            assert_eq!((p + 1).root(k), None);
            assert_eq!((p + 1).lower_root(k), r);
            assert_eq!((p + 1).upper_root(k), r + 1);
        }
    }

    #[test]
    fn roots_of_positive_i128() {
        let r = 1i128 << 63;
        let p = r * r;
        assert_eq!(p.sqrt(), Some(r));
        assert_eq!((p - 1).lower_sqrt(), r - 1);
        assert_eq!((p + 1).upper_sqrt(), r + 1);
        assert_eq!(i128::MAX.root(1), Some(i128::MAX));
    }

    #[test]
    fn first_roots_of_wide_values() {
        let x = u128::MAX - 4096;
        assert_eq!(
            finishes(move || (x.root(1), x.lower_root(1), x.upper_root(1))),
            Some((Some(x), x, x))
        );
    }

    #[test]
    fn roots_with_large_exponents() {
        let x = 1u128 << 127;
        assert_eq!(x.root(127), Some(2));
        for k in [128, usize::MAX]
            .into_iter()
            .chain(usize::try_from((1u64 << 32) + 1))
        {
            assert_eq!(x.root(k), None);
            assert_eq!(x.lower_root(k), 1);
            assert_eq!(x.upper_root(k), 2);
            for x in [0u128, 1] {
                assert_eq!(x.root(k), Some(x));
                assert_eq!(x.lower_root(k), x);
                assert_eq!(x.upper_root(k), x);
            }
        }
    }
}

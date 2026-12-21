use crate::numbers::num_traits::algebra::{Ring, SemiRing};
use std::ops::Div;

pub fn sum_arithmetic_series<T: Ring + Div<Output = T> + Copy>(first: T, step: T, len: T) -> T {
    (first + first + step * (len - T::one())) * len / (T::one() + T::one())
}

/// Returns the sum of `len` terms starting at `first`, with common ratio `ratio`.
///
/// Runs in O(log len) time and O(1) space. Intermediate values must be representable in `T`.
pub fn sum_geometric_series<T: SemiRing + Copy>(mut first: T, mut ratio: T, mut len: usize) -> T {
    let mut sum = T::zero();
    while len > 3 {
        // Pair adjacent terms. For odd lengths, keep the first term separate
        // and reuse the squared ratio to combine the second and third terms.
        let next_ratio = ratio * ratio;
        let odd = len & 1 == 1;
        let unpaired = if odd { first } else { T::zero() };
        first *= ratio + if odd { next_ratio } else { T::one() };
        sum += unpaired;
        ratio = next_ratio;
        len >>= 1;
    }
    match len {
        0 => sum,
        1 => first,
        2 => sum + first * (T::one() + ratio),
        _ => sum + first + first * (T::one() + ratio) * ratio,
    }
}

#[cfg(test)]
mod tests {
    use super::sum_geometric_series;
    use crate::numbers::mod_int::{ModInt, ModInt7 as M};
    use crate::numbers::real::Real;

    #[test]
    fn geometric_series_with_ratio_one() {
        assert_eq!(sum_geometric_series(M::new(3), M::new(1), 5), M::new(15));
        assert_eq!(sum_geometric_series(M::new(3), M::new(1), 0), M::new(0));
        assert_eq!(
            sum_geometric_series(M::new(3), M::new(1), 3_000_000_000_000),
            M::new(3) * M::from(3_000_000_000_000usize)
        );
    }

    #[test]
    fn geometric_series_with_other_ratios() {
        assert_eq!(sum_geometric_series(M::new(3), M::new(2), 5), M::new(93));
        assert_eq!(sum_geometric_series(M::new(3), M::new(0), 5), M::new(3));
    }

    #[test]
    fn geometric_series_with_ratio_close_to_one() {
        let len = 1usize << 30;
        let delta = 2f64.powi(-31);
        let expected = ((len as f64) * delta.ln_1p()).exp_m1() / delta;
        let actual = sum_geometric_series(Real(1.0), Real(1.0 + delta), len).0;
        assert!(
            (actual - expected).abs() <= expected * 1e-7,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn geometric_series_with_one_large_term() {
        let first = 5_000_000_000_000_000_000i64;
        assert_eq!(sum_geometric_series(first, 1, 1), first);
    }

    #[test]
    fn geometric_series_matches_direct_sum() {
        for first in -2i64..=2 {
            for ratio in -3..=3 {
                let mut expected = 0;
                let mut term = first;
                for len in 0..=10 {
                    assert_eq!(sum_geometric_series(first, ratio, len), expected);
                    expected += term;
                    term *= ratio;
                }
            }
        }
    }

    #[test]
    fn geometric_series_avoids_unused_operations() {
        assert_eq!(sum_geometric_series(i64::MAX, i64::MAX, 0), 0);
        assert_eq!(sum_geometric_series(i64::MAX, i64::MAX, 1), i64::MAX);
        assert_eq!(sum_geometric_series(1, i64::MAX - 1, 2), i64::MAX);
        assert_eq!(
            sum_geometric_series(1, -3_037_000_500i64, 3),
            9_223_372_033_963_249_501
        );
        assert_eq!(
            sum_geometric_series(3_000_000_000_000_000_000i64, 1, 3),
            9_000_000_000_000_000_000
        );
        assert_eq!(sum_geometric_series(i64::MIN, 0, usize::MAX), i64::MIN);
        assert_eq!(sum_geometric_series(i64::MIN, -1, 2), 0);
        assert_eq!(sum_geometric_series(i64::MIN, -1, usize::MAX), i64::MIN);
    }

    #[test]
    fn geometric_series_works_without_division() {
        assert_eq!(sum_geometric_series(3u32, 2, 5), 93);
        crate::value!(Composite: u32 = 8);
        type C = ModInt<Composite>;
        assert_eq!(sum_geometric_series(C::new(1), C::new(3), 5), C::new(1));
    }
}

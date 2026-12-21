use crate::geometry::point::Point;
use crate::geometry::Base;
use crate::numbers::num_traits::algebra::{Field, IntegerRing, Zero};
use crate::numbers::real::{IntoReal, Real};
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

/// A line `a * x + b * y + c = 0`, where `a` and `b` are not both zero.
///
/// Integer lines are ordered and hashed by their reduced coefficients.
/// The order is lexicographic on the pairs of negative magnitudes and signs
/// relative to the first nonzero coefficient.
///
/// For [`Real`] coefficients, line equality and [`Self::is_parallel`] apply
/// the absolute [`Real::epsilon`] to comparisons of coefficient products.
/// Intersecting lines can be treated as parallel when their determinant is
/// smaller in magnitude than this epsilon.
#[derive(Copy, Clone)]
pub struct Line<T: Base> {
    pub a: T,
    pub b: T,
    pub c: T,
}

impl<T: Base> Line<T> {
    pub fn new(a: T, b: T, c: T) -> Self {
        Self { a, b, c }
    }
}

impl Line<Real> {
    pub fn new_canonical(a: Real, b: Real, c: Real) -> Self {
        let h = Real::hypot(a, b);
        let a = a / h;
        let b = b / h;
        let c = c / h;
        if a < Real::zero() || (a == Real::zero() && b < Real::zero()) {
            Self::new(-a, -b, -c)
        } else {
            Self { a, b, c }
        }
    }
}

impl<T: Base> Line<T> {
    pub fn value(&self, p: Point<T>) -> T {
        self.a * p.x + self.b * p.y + self.c
    }

    pub fn parallel(&self, p: Point<T>) -> Line<T> {
        Line::new(self.a, self.b, T::zero() - self.a * p.x - self.b * p.y)
    }

    pub fn perpendicular(&self, p: Point<T>) -> Line<T> {
        Line::new(-self.b, self.a, self.b * p.x - self.a * p.y)
    }

    pub fn is_parallel(&self, other: Line<T>) -> bool {
        self.a * other.b == self.b * other.a
    }

    pub fn is_perpendicular(&self, other: Line<T>) -> bool {
        self.a * other.a + self.b * other.b == T::zero()
    }
}

impl<T: Base> Eq for Line<T> {}

impl<T: Base> PartialEq for Line<T> {
    fn eq(&self, other: &Self) -> bool {
        self.a * other.b == self.b * other.a
            && self.b * other.c == self.c * other.b
            && self.a * other.c == self.c * other.a
    }
}

impl<T: Base + IntegerRing + Ord> Line<T> {
    fn canonical_key(&self) -> [(T, bool); 3] {
        let g = self.a.gcd(self.b).gcd(self.c);
        // Division by -1 is unnecessary and can overflow for signed minima.
        let [a, b, c] = if g == T::one() || g == -T::one() {
            [self.a, self.b, self.c]
        } else {
            [self.a / g, self.b / g, self.c / g]
        };
        let first_negative = a < T::zero() || (a == T::zero() && b < T::zero());
        [a, b, c].map(|v| {
            // Negative magnitudes can represent even the minimum signed value.
            let magnitude = if v > T::zero() { -v } else { v };
            let opposite_sign = v != T::zero() && (v < T::zero()) != first_negative;
            (magnitude, opposite_sign)
        })
    }
}

impl<T: Base + IntegerRing + Ord> Ord for Line<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.canonical_key().cmp(&other.canonical_key())
    }
}

impl<T: Base + IntegerRing + Ord> PartialOrd for Line<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Base + IntegerRing + Ord + Hash> Hash for Line<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.canonical_key().hash(state);
    }
}

impl<T: Field + Base> Line<T> {
    pub fn intersect(&self, other: Line<T>) -> Point<T> {
        let det = self.a * other.b - other.a * self.b;
        let x = (self.b * other.c - other.b * self.c) / det;
        let y = (other.a * self.c - self.a * other.c) / det;
        Point::new(x, y)
    }

    pub fn square_dist_point(&self, p: Point<T>) -> T {
        let val = self.value(p);
        val * val / (self.a * self.a + self.b * self.b)
    }
}

impl<T: Field + Base + IntoReal> Line<T> {
    pub fn dist_point(&self, p: Point<T>) -> Real {
        self.square_dist_point(p).into_real().sqrt()
    }
}

impl<T: Base + PartialEq> Line<T> {
    pub fn contains(&self, p: Point<T>) -> bool {
        self.value(p) == T::zero()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::{BTreeSet, HashSet};

    fn scaled_line_groups() -> [[Line<i64>; 4]; 8] {
        [
            (1, 0, 2),
            (1, 0, 3),
            (0, 2, -3),
            (2, -3, 5),
            (2, -3, -5),
            (2, -4, 5),
            (2, 3, 5),
            (3, -3, 5),
        ]
        .map(|(a, b, c)| [1, 2, -3, -1].map(|scale| Line::new(a * scale, b * scale, c * scale)))
    }

    #[test]
    fn hash_set_deduplicates_scaled_lines() {
        let groups = scaled_line_groups();
        let mut set = HashSet::new();
        for [original, positive, negative, _] in groups {
            assert!(original == positive && original == negative);
            set.extend([original, positive, negative]);
        }
        assert_eq!(set.len(), groups.len());
        for [_, _, _, lookup] in groups {
            assert!(set.contains(&lookup));
            assert!(!set.insert(lookup));
        }
    }

    #[test]
    fn btree_set_deduplicates_scaled_lines() {
        let groups = scaled_line_groups();
        let mut set = BTreeSet::new();
        for [original, positive, negative, _] in groups {
            assert!(original == positive && original == negative);
            set.extend([original, positive, negative]);
        }
        assert_eq!(set.len(), groups.len());
        for [_, _, _, lookup] in groups {
            assert!(set.contains(&lookup));
            assert!(!set.insert(lookup));
        }
    }

    #[test]
    fn hash_agrees_with_geometric_equality() {
        #[derive(Default)]
        struct RecordingHasher(Vec<u8>);

        impl Hasher for RecordingHasher {
            fn finish(&self) -> u64 {
                0
            }

            fn write(&mut self, bytes: &[u8]) {
                self.0.extend_from_slice(bytes);
            }
        }

        let hash_input = |line: Line<i64>| {
            let mut hasher = RecordingHasher::default();
            line.hash(&mut hasher);
            hasher.0
        };
        let inputs = scaled_line_groups().map(|group| {
            let [original, positive, negative, lookup] = group.map(hash_input);
            assert_eq!(original, positive);
            assert_eq!(original, negative);
            assert_eq!(original, lookup);
            original
        });
        // The fixtures include lines differing in just one reduced coefficient.
        // Comparing hasher inputs avoids relying on the absence of hash collisions.
        for (i, input) in inputs.iter().enumerate() {
            for other in &inputs[i + 1..] {
                assert_ne!(input, other);
            }
        }
    }

    #[test]
    fn ordering_laws_for_integer_lines() {
        let mut lines: Vec<Line<i32>> = Vec::new();
        for a in -2..=2 {
            for b in -2..=2 {
                if a != 0 || b != 0 {
                    for c in -2..=2 {
                        lines.push(Line::new(a, b, c));
                    }
                }
            }
        }
        for a in &lines {
            for b in &lines {
                let ordering = a.cmp(b);
                assert_eq!(ordering == Ordering::Equal, a == b);
                assert_eq!(a.partial_cmp(b), Some(ordering));
                assert_eq!(ordering, b.cmp(a).reverse());
                if a <= b {
                    for c in &lines {
                        if b <= c {
                            assert!(a <= c);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn keys_handle_minimum_signed_coefficient() {
        let axis = Line::new(i64::MIN, 0, 0);
        let unit = Line::new(1, 0, 0);
        assert!(axis == unit);
        assert_eq!(axis.cmp(&unit), Ordering::Equal);
        assert!(HashSet::from([axis]).contains(&unit));

        for line in [Line::new(i64::MIN, 0, 1), Line::new(1, 0, i64::MIN)] {
            assert_eq!(line.cmp(&line), Ordering::Equal);
            assert!(HashSet::from([line]).contains(&line));
        }
    }

    #[test]
    fn vertical_lines_different() {
        // x = -2: 1*x + 0*y + 2 = 0
        let l1: Line<i64> = Line::new(1, 0, 2);
        // x = -3/2 scaled: 2*x + 0*y + 3 = 0
        let l2: Line<i64> = Line::new(2, 0, 3);
        assert!(l1 != l2, "distinct vertical lines should not be equal");
    }

    #[test]
    fn vertical_lines_same() {
        // x = -2: 1*x + 0*y + 2 = 0
        let l1: Line<i64> = Line::new(1, 0, 2);
        // same line scaled: 2*x + 0*y + 4 = 0
        let l2: Line<i64> = Line::new(2, 0, 4);
        assert!(
            l1 == l2,
            "same vertical line at different scale should be equal"
        );
    }

    #[test]
    fn horizontal_lines_different() {
        // y = -1: 0*x + 1*y + 1 = 0
        let l1: Line<i64> = Line::new(0, 1, 1);
        // y = -2: 0*x + 1*y + 2 = 0
        let l2: Line<i64> = Line::new(0, 1, 2);
        assert!(l1 != l2, "distinct horizontal lines should not be equal");
    }

    #[test]
    fn horizontal_lines_same() {
        let l1: Line<i64> = Line::new(0, 1, 3);
        let l2: Line<i64> = Line::new(0, 2, 6);
        assert!(
            l1 == l2,
            "same horizontal line at different scale should be equal"
        );
    }

    #[test]
    fn general_lines_equal() {
        // x + y + 1 = 0
        let l1: Line<i64> = Line::new(1, 1, 1);
        // 2x + 2y + 2 = 0 (same line, doubled)
        let l2: Line<i64> = Line::new(2, 2, 2);
        assert!(l1 == l2);
    }

    #[test]
    fn general_lines_different() {
        // x + y + 1 = 0
        let l1: Line<i64> = Line::new(1, 1, 1);
        // x + y + 2 = 0 (parallel but different)
        let l2: Line<i64> = Line::new(1, 1, 2);
        assert!(l1 != l2);
    }

    #[test]
    fn parallel_not_equal() {
        // 2x + 3y + 5 = 0
        let l1: Line<i64> = Line::new(2, 3, 5);
        // 2x + 3y + 7 = 0
        let l2: Line<i64> = Line::new(2, 3, 7);
        assert!(
            l1 != l2,
            "parallel lines with different offsets should not be equal"
        );
    }
}

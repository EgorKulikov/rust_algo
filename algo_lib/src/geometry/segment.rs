use crate::geometry::line::Line;
use crate::geometry::point::Point;
use crate::geometry::Base;
use crate::numbers::num_traits::algebra::Field;
use crate::numbers::real::{IntoReal, Real};

/// A line segment between `p1` and `p2`.
///
/// With [`Real`] coordinates and the default epsilon of `1e-9`,
/// [`Self::intersect_segment`] can report the crossing diagonals of a square
/// with side length `1e-5` as overlapping due to [line comparisons](Line).
/// [`Self::square_dist_point`] applies the same absolute epsilon to squared
/// lengths and dot products, so it can treat a segment of squared length
/// `2e-10` as a point.
///
/// Scale all input coordinates up by the same factor when needed. Divide
/// returned coordinates and distances by that factor, and squared distances
/// by its square.
#[derive(Copy, Clone, Hash, Ord, PartialOrd, Eq, PartialEq)]
pub struct Segment<T> {
    pub p1: Point<T>,
    pub p2: Point<T>,
}

impl<T: Copy> Segment<T> {
    pub fn new(p1: Point<T>, p2: Point<T>) -> Self {
        Self { p1, p2 }
    }
}

impl<T: Base> Segment<T> {
    pub fn line(&self) -> Line<T> {
        self.p1.line(self.p2)
    }

    pub fn square_len(&self) -> T {
        self.p1.square_dist_point(self.p2)
    }
}

impl<T: Base + Ord> Segment<T> {
    fn contains_if_on_line(&self, p: Point<T>) -> bool {
        self.p1.min(self.p2) <= p && p <= self.p1.max(self.p2)
    }

    pub fn contains(&self, p: Point<T>) -> bool {
        if self.p1 == self.p2 {
            return self.p1 == p;
        }
        let line = self.line();
        line.contains(p) && self.contains_if_on_line(p)
    }
}

#[derive(PartialEq)]
pub enum SegmentIntersectionResult<T> {
    None,
    Point(Point<T>),
    Segment(Segment<T>),
}

impl<T: Field + Base + PartialEq + Ord> Segment<T> {
    pub fn intersect_segment(&self, s: Self) -> SegmentIntersectionResult<T> {
        if self.p1 == self.p2 {
            return if s.contains(self.p1) {
                SegmentIntersectionResult::Point(self.p1)
            } else {
                SegmentIntersectionResult::None
            };
        }
        if s.p1 == s.p2 {
            return if self.contains(s.p1) {
                SegmentIntersectionResult::Point(s.p1)
            } else {
                SegmentIntersectionResult::None
            };
        }
        let l1 = self.line();
        let l2 = s.line();
        if l1.is_parallel(l2) {
            return if l1 == l2 {
                let p11 = self.p1.min(self.p2);
                let p12 = self.p1.max(self.p2);
                let p21 = s.p1.min(s.p2);
                let p22 = s.p1.max(s.p2);
                let p1 = p11.max(p21);
                let p2 = p12.min(p22);
                match p1.cmp(&p2) {
                    std::cmp::Ordering::Less => {
                        SegmentIntersectionResult::Segment(Segment::new(p1, p2))
                    }
                    std::cmp::Ordering::Equal => SegmentIntersectionResult::Point(p1),
                    std::cmp::Ordering::Greater => SegmentIntersectionResult::None,
                }
            } else {
                SegmentIntersectionResult::None
            };
        }
        let p = l1.intersect(l2);
        if self.contains_if_on_line(p) && s.contains_if_on_line(p) {
            SegmentIntersectionResult::Point(p)
        } else {
            SegmentIntersectionResult::None
        }
    }

    /// Squared distance from `p` to the segment. The foot of the perpendicular
    /// is never constructed: products decide on which side of the ends it
    /// falls, and only the final `cross² / |d|²` divides, so over rationals
    /// there is one normalization instead of one per intermediate value.
    pub fn square_dist_point(&self, p: Point<T>) -> T {
        let d = self.p2 - self.p1;
        let dd = d * d;
        if dd == T::zero() {
            return self.p1.square_dist_point(p);
        }
        let v = p - self.p1;
        // the foot of the perpendicular lies at `t / dd` of the way from p1 to p2
        let t = v * d;
        if t <= T::zero() {
            return v * v;
        }
        if t >= dd {
            return self.p2.square_dist_point(p);
        }
        let cross = d.x * v.y - d.y * v.x;
        cross * cross / dd
    }

    pub fn square_dist_segment(&self, s: Segment<T>) -> T {
        if self.p1 == self.p2 {
            return s.square_dist_point(self.p1);
        }
        if s.p1 == s.p2 {
            return self.square_dist_point(s.p1);
        }
        let l1 = self.line();
        let l2 = s.line();
        if !l1.is_parallel(l2) {
            let p = l1.intersect(l2);
            if self.contains(p) && s.contains(p) {
                return T::zero();
            }
        }
        self.square_dist_point(s.p1)
            .min(self.square_dist_point(s.p2))
            .min(s.square_dist_point(self.p1))
            .min(s.square_dist_point(self.p2))
    }
}

impl<T: Base + IntoReal> Segment<T> {
    pub fn len(&self) -> Real {
        self.p1.square_dist_point(self.p2).into_real().sqrt()
    }
}

impl<T: Field + Base + PartialEq + Ord + IntoReal> Segment<T> {
    pub fn dist_point(&self, p: Point<T>) -> Real {
        self.square_dist_point(p).into_real().sqrt()
    }

    pub fn dist_segment(&self, s: Segment<T>) -> Real {
        self.square_dist_segment(s).into_real().sqrt()
    }
}

#[cfg(test)]
mod test {
    use super::Segment;
    use crate::geometry::point::Point;
    use crate::misc::random::{Random, RandomTrait};
    use crate::numbers::rational::Rational;

    type R = Rational<i64>;

    fn pt(x: i64, y: i64) -> Point<R> {
        Point::new(Rational::new_int(x), Rational::new_int(y))
    }

    /// The distance through the foot of the perpendicular, as it used to be computed.
    fn by_foot(s: &Segment<R>, p: Point<R>) -> R {
        if s.p1 == s.p2 {
            return s.p1.square_dist_point(p);
        }
        let line = s.line();
        let foot = line.intersect(line.perpendicular(p));
        if s.p1.min(s.p2) <= foot && foot <= s.p1.max(s.p2) {
            foot.square_dist_point(p)
        } else {
            s.p1.square_dist_point(p).min(s.p2.square_dist_point(p))
        }
    }

    #[test]
    fn agrees_with_the_foot_of_the_perpendicular() {
        let mut rng = Random::new_with_seed(3);
        for _ in 0..20_000 {
            let c = || -> i64 { 0 };
            let _ = c;
            let mut coord = || rng.gen_range(-12..=12i64);
            let s = Segment::new(pt(coord(), coord()), pt(coord(), coord()));
            let p = pt(coord(), coord());
            assert_eq!(
                s.square_dist_point(p),
                by_foot(&s, p),
                "{:?} {:?}",
                (s.p1.x, s.p1.y, s.p2.x, s.p2.y),
                (p.x, p.y)
            );
        }
    }

    #[test]
    fn ends_inside_and_degenerate() {
        let s = Segment::new(pt(0, 0), pt(4, 0));
        assert_eq!(s.square_dist_point(pt(2, 3)), Rational::new_int(9));
        assert_eq!(s.square_dist_point(pt(-3, 4)), Rational::new_int(25));
        assert_eq!(s.square_dist_point(pt(7, -4)), Rational::new_int(25));
        assert_eq!(s.square_dist_point(pt(4, 0)), Rational::new_int(0));
        assert_eq!(s.square_dist_point(pt(1, 0)), Rational::new_int(0));
        let d = Segment::new(pt(1, 1), pt(1, 1));
        assert_eq!(d.square_dist_point(pt(4, 5)), Rational::new_int(25));
        let diag = Segment::new(pt(0, 0), pt(2, 1));
        assert_eq!(diag.square_dist_point(pt(0, 1)), Rational::new(4, 5));
    }
}

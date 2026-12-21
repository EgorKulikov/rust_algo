use crate::collections::iter_ext::cur_next::cur_next;
use crate::geometry::point::Point;
use crate::geometry::segment::Segment;
use crate::geometry::Base;
use crate::numbers::num_traits::algebra::Field;

pub struct Polygon<T> {
    pub points: Vec<Point<T>>,
}

impl<T> Polygon<T> {
    pub fn new(points: Vec<Point<T>>) -> Self {
        Self { points }
    }
}

impl<T: Field + Base> Polygon<T> {
    pub fn area(&self) -> T {
        self.double_area() / (T::one() + T::one())
    }
}

impl<T: Base> Polygon<T> {
    pub fn double_area(&self) -> T {
        let mut ans = T::zero();
        for (i, j) in cur_next(self.points.len()) {
            ans += self.points[i].x * self.points[j].y;
            ans -= self.points[i].y * self.points[j].x;
        }
        ans
    }
}

impl<T: Base + Ord> Polygon<T> {
    /// Returns whether `point` lies inside or on the boundary of a simple polygon.
    /// Vertices may be ordered clockwise or counterclockwise.
    /// With `Real` coordinates, results near the boundary are approximate.
    /// Takes O(n) time and O(1) extra space.
    pub fn contains(&self, point: Point<T>) -> bool {
        let mut winding = 0isize;
        for (i, j) in cur_next(self.points.len()) {
            let seg = Segment::new(self.points[i], self.points[j]);
            if seg.contains(point) {
                return true;
            }
            // Count signed crossings of a ray extending to the right.
            // Half-open y intervals handle rays through vertices.
            let delta = if seg.p1.y <= point.y && point.y < seg.p2.y {
                1
            } else if seg.p2.y <= point.y && point.y < seg.p1.y {
                -1
            } else {
                continue;
            };
            // Bound the crossing by the endpoint x range. Approximate
            // comparisons can allow y just beyond an endpoint or make the
            // line value zero even when the point is outside the segment.
            if seg.p1.x < point.x && seg.p2.x < point.x {
                continue;
            }
            if point.x < seg.p1.x && point.x < seg.p2.x {
                winding += delta;
                continue;
            }
            let side = seg.line().value(point);
            let crosses = if side == T::zero() {
                // The segment check already handled points within its bounds.
                // Use the same ordering for points beyond those bounds.
                point < seg.p1 && point < seg.p2
            } else {
                (delta > 0 && side > T::zero()) || (delta < 0 && side < T::zero())
            };
            if crosses {
                winding += delta;
            }
        }
        winding != 0
    }
}

pub trait ConvexHull<T> {
    fn convex_hull(self) -> Polygon<T>;
}

impl<T: Base + PartialOrd> ConvexHull<T> for &mut [Point<T>] {
    fn convex_hull(self) -> Polygon<T> {
        self.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p1 = self[0];
        let pn = *self.last().unwrap();
        let mut up = vec![p1];
        let mut down = vec![p1];
        for &p in self.iter().skip(1) {
            if p == pn || p1.line(pn).value(p) > T::zero() {
                while up.len() >= 2 && up[up.len() - 2].line(p).value(up[up.len() - 1]) <= T::zero()
                {
                    up.pop();
                }
                up.push(p);
            }
            if p == pn || p1.line(pn).value(p) < T::zero() {
                while down.len() >= 2
                    && down[down.len() - 2].line(p).value(down[down.len() - 1]) >= T::zero()
                {
                    down.pop();
                }
                down.push(p);
            }
        }
        let mut ans = up;
        ans.extend(down.into_iter().skip(1).rev().skip(1));
        if ans.len() == 2 && ans[0] == ans[1] {
            ans.pop();
        }
        Polygon::new(ans)
    }
}

#[cfg(test)]
mod tests {
    use super::Polygon;
    use crate::geometry::point::Point;
    use crate::numbers::real::Real;

    #[test]
    fn contains_for_concave_polygons() {
        // Check an L shape against a union of two rectangles, and transform
        // the same shape and queries to exercise slanted edges.
        let transforms: [fn(i64, i64) -> Point<i64>; 2] =
            [Point::new, |x, y| Point::new(x + y, x + 2 * y)];
        for transform in transforms {
            let mut vertices: Vec<_> = [(0, 0), (6, 0), (6, 2), (2, 2), (2, 6), (0, 6)]
                .into_iter()
                .map(|(x, y)| transform(x, y))
                .collect();
            for _ in 0..2 {
                let polygon = Polygon::new(vertices.clone());
                let mut repeated = vertices.clone();
                repeated.insert(3, vertices[3]);
                let repeated = Polygon::new(repeated);
                for x in -1..=7 {
                    for y in -1..=7 {
                        let expected =
                            (0..=6).contains(&x) && (0..=6).contains(&y) && (x <= 2 || y <= 2);
                        let point = transform(x, y);
                        assert_eq!(polygon.contains(point), expected, "({}, {})", x, y);
                        assert_eq!(repeated.contains(point), expected, "({}, {})", x, y);
                    }
                }
                vertices.reverse();
            }
        }
    }

    #[test]
    fn contains_with_real_near_vertex_height() {
        let p = |x, y| Point::new(Real(x), Real(y));
        let dy = 2.0f64.powi(-29);
        let mut vertices = vec![p(0.0, 0.0), p(-100.0, dy), p(0.0, 100.0)];
        for _ in 0..2 {
            let polygon = Polygon::new(vertices.clone());
            for (x, y, expected) in [
                (10.0, -dy / 4.0, false),
                (10.0, 0.0, false),
                (10.0, dy / 4.0, false),
                (-10.0, -dy / 4.0, false),
                (-10.0, dy / 4.0, true),
                (-25.0, dy / 4.0, true),
            ] {
                assert_eq!(polygon.contains(p(x, y)), expected, "({}, {})", x, y);
            }
            vertices.reverse();
        }
    }

    #[test]
    fn contains_with_real_short_crossing_edge() {
        let p = |x, y| Point::new(Real(x), Real(y));
        let dy = 2.0f64.powi(-28);
        let mut vertices = vec![p(0.0, -dy), p(0.0, dy), p(1.0, 0.0)];
        for _ in 0..2 {
            let polygon = Polygon::new(vertices.clone());
            for (x, expected) in [(-1.0 / 16.0, false), (0.0, true), (1.0 / 16.0, true)] {
                assert_eq!(polygon.contains(p(x, 0.0)), expected, "({}, 0)", x);
            }
            vertices.reverse();
        }
    }

    #[test]
    fn contains_with_real_zero_side_and_endpoint_x() {
        let p = |x, y| Point::new(Real(x), Real(y));
        let dy = 2.0f64.powi(-15);
        let mut vertices = vec![p(0.0, dy), p(dy, -dy), p(1.0, 0.0)];
        for _ in 0..2 {
            let polygon = Polygon::new(vertices.clone());
            for (x, y, expected) in [
                (0.0, 0.0, false),
                (0.0, -dy / 2.0, false),
                (dy, 0.0, true),
                (dy / 2.0, 0.0, true),
                (0.0, dy, true),
                (-dy, 0.0, false),
                (1.0 + dy, 0.0, false),
            ] {
                assert_eq!(polygon.contains(p(x, y)), expected, "({}, {})", x, y);
            }
            vertices.reverse();
        }
    }

    #[test]
    fn contains_for_empty_and_collinear_polygons() {
        let empty = Polygon::new(Vec::new());
        let segment = Polygon::new(vec![Point::new(0i64, 0), Point::new(2, 2)]);
        let chain = Polygon::new(vec![
            Point::new(0i64, 0),
            Point::new(1, 1),
            Point::new(2, 2),
        ]);
        for x in -1..=3 {
            for y in -1..=3 {
                let point = Point::new(x, y);
                let expected = x == y && (0..=2).contains(&x);
                assert!(!empty.contains(point));
                assert_eq!(segment.contains(point), expected);
                assert_eq!(chain.contains(point), expected);
            }
        }
    }

    #[test]
    fn contains_with_a_repeated_vertex() {
        let square = |points: Vec<(i64, i64)>| {
            Polygon::new(points.into_iter().map(|(x, y)| Point::new(x, y)).collect())
        };
        let plain = square(vec![(0, 0), (2, 0), (2, 2), (0, 2)]);
        let repeated = square(vec![(0, 0), (2, 0), (2, 0), (2, 2), (0, 2)]);
        for x in -1..=3 {
            for y in -1..=3 {
                let p = Point::new(x, y);
                assert_eq!(repeated.contains(p), plain.contains(p), "({}, {})", x, y);
            }
        }
        assert!(repeated.contains(Point::new(1, 1)));
    }

    #[test]
    fn contains_for_a_polygon_that_is_a_single_point() {
        for copies in 1..=3 {
            let point = Polygon::new(vec![Point::new(0i64, 0); copies]);
            assert!(point.contains(Point::new(0, 0)));
            assert!(!point.contains(Point::new(-1, -1)));
            assert!(!point.contains(Point::new(1, 0)));
        }
    }
}

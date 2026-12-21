use crate::collections::iter_ext::cur_next::{cur_next, prev_cur_next};
use crate::geometry::line::Line;
use crate::geometry::point::Point;
use crate::geometry::segment::Segment;
use crate::geometry::Base;
use crate::numbers::num_traits::algebra::Field;
use std::cmp::Ordering;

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
    /// Returns twice the signed area, positive for counterclockwise vertex order.
    /// Approximate coordinates are translated relative to the first vertex to
    /// reduce cancellation. For exact types, products and running sums must fit in `T`.
    pub fn double_area(&self) -> T {
        if self.points.len() < 3 {
            return T::zero();
        }
        let mut ans = T::zero();
        if T::IS_APPROXIMATE {
            let origin = self.points[0];
            let mut prev = self.points[1] - origin;
            for &point in &self.points[2..] {
                let next = point - origin;
                ans += prev.x * next.y - prev.y * next.x;
                prev = next;
            }
        } else {
            // Preserve the intermediate arithmetic for exact types.
            for (i, j) in cur_next(self.points.len()) {
                ans += self.points[i].x * self.points[j].y;
                ans -= self.points[i].y * self.points[j].x;
            }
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

    fn distinct_vertices(&self) -> Vec<Point<T>> {
        let mut vertices = self.points.clone();
        vertices.dedup();
        if vertices.len() > 1 && vertices.first() == vertices.last() {
            vertices.pop();
        }
        vertices
    }

    fn turns(vertices: &[Point<T>]) -> impl Iterator<Item = Ordering> + '_ {
        prev_cur_next(vertices.len()).map(move |(i, j, k)| {
            vertices[i]
                .line(vertices[j])
                .value(vertices[k])
                .cmp(&T::zero())
        })
    }

    fn supporting_line(vertices: &[Point<T>]) -> Line<T> {
        if vertices.len() == 2 {
            return vertices[0].line(vertices[1]);
        }
        // Prefer a long original edge when approximate comparisons make
        // short edges' line values unreliable. Negative magnitudes avoid
        // negating a minimum signed coefficient.
        let negative_magnitude = |value: T| if value > T::zero() { -value } else { value };
        cur_next(vertices.len())
            .map(|(i, j)| vertices[i].line(vertices[j]))
            .min_by_key(|line| negative_magnitude(line.a).min(negative_magnitude(line.b)))
            .unwrap()
    }

    fn orientation(vertices: &[Point<T>]) -> Ordering {
        if vertices.len() < 3 {
            return Ordering::Equal;
        }
        Self::turns(vertices)
            .find(|&turn| turn != Ordering::Equal)
            .unwrap_or_else(|| {
                // With approximate comparisons, even every corner of a
                // subdivided convex polygon may have a zero local turn.
                let line = Self::supporting_line(vertices);
                vertices
                    .iter()
                    .map(|&point| line.value(point).cmp(&T::zero()))
                    .find(|&side| side != Ordering::Equal)
                    .unwrap_or(Ordering::Equal)
            })
    }

    /// Returns whether the polygon is convex in either vertex orientation.
    /// Collinear boundary vertices, consecutive repeated vertices and
    /// degenerate convex polygons are allowed.
    /// Comparisons must give a consistent point ordering and all line
    /// construction and evaluation intermediates must fit in `T`.
    /// With `Real` coordinates, the convexity test is approximate.
    /// Takes O(n) time and O(n) extra space for n vertices.
    pub fn is_convex(&self) -> bool {
        let vertices = self.distinct_vertices();
        let orientation = Self::orientation(&vertices);
        if orientation == Ordering::Equal {
            return true;
        }
        if !Self::turns(&vertices).all(|turn| turn == Ordering::Equal || turn == orientation) {
            return false;
        }
        // The cyclic boundary must have exactly two changes in lexicographic
        // direction, at the ends of its two monotone chains.
        prev_cur_next(vertices.len())
            .filter(|&(i, j, k)| (vertices[i] < vertices[j]) != (vertices[j] < vertices[k]))
            .count()
            == 2
    }

    /// Returns containment results for `points` in the same order as the input.
    /// Requires a convex polygon, as checked by [Self::is_convex] in debug builds.
    /// Points on the boundary are included, as in [Self::contains].
    /// Requires a consistent lexicographic point ordering, which epsilon
    /// comparisons of `Real` may violate. With `Real` coordinates, results
    /// near the boundary are approximate.
    /// All line construction and evaluation intermediates must fit in `T`,
    /// including evaluation at neighboring vertices for convexity checks.
    /// Takes O(n + m log m) time and O(n + m) extra space for n vertices
    /// and m query points.
    ///
    /// ```
    /// use algo_lib::geometry::{point::Point, polygon::Polygon};
    ///
    /// let p = Point::new;
    /// let polygon = Polygon::new(vec![
    ///     p(0i64, 0), p(6, 0), p(6, 4), p(0, 4),
    /// ]);
    /// let points = [p(3, 5), p(1, 3), p(6, 3), p(-1, 0), p(0, 0), p(1, 3)];
    /// assert_eq!(
    ///     polygon.contains_many(&points),
    ///     vec![false, true, true, false, true, true],
    /// );
    /// assert!(polygon.contains_many(&[]).is_empty());
    /// ```
    pub fn contains_many(&self, points: &[Point<T>]) -> Vec<bool> {
        debug_assert!(
            self.is_convex(),
            "Polygon::contains_many requires a convex polygon"
        );
        let mut vertices = self.distinct_vertices();
        let n = vertices.len();
        match n {
            0 => return vec![false; points.len()],
            1 => return points.iter().map(|&point| point == vertices[0]).collect(),
            _ => {}
        }

        let orientation = Self::orientation(&vertices);
        let min_index = (0..n).min_by_key(|&i| vertices[i]).unwrap();
        let max_index = (0..n).max_by_key(|&i| vertices[i]).unwrap();
        let min = vertices[min_index];
        let max = vertices[max_index];
        if orientation == Ordering::Equal {
            let line = Self::supporting_line(&vertices);
            return points
                .iter()
                .map(|&point| min <= point && point <= max && line.contains(point))
                .collect();
        }

        // Both boundary chains are monotone in lexicographic order from
        // min to max. Keep edges in their original polygon direction,
        // even on the chain traversed backwards.
        vertices.rotate_left(min_index);
        let max_index = (max_index + n - min_index) % n;
        vertices.push(min);
        let mut queries: Vec<_> = (0..points.len()).collect();
        queries.sort_unstable_by_key(|&i| points[i]);
        let mut ans = vec![false; points.len()];
        let mut forward = 0;
        let mut backward = n;
        let inside = |side: T| {
            let side = side.cmp(&T::zero());
            side == Ordering::Equal || side == orientation
        };
        for i in queries {
            let point = points[i];
            if point < min || point > max {
                continue;
            }
            while forward + 1 < max_index && vertices[forward + 1] < point {
                forward += 1;
            }
            while backward - 1 > max_index && vertices[backward - 1] < point {
                backward -= 1;
            }
            let first = vertices[forward].line(vertices[forward + 1]);
            let second = vertices[backward - 1].line(vertices[backward]);
            ans[i] = inside(first.value(point)) && inside(second.value(point));
        }
        ans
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
    use super::{ConvexHull, Polygon};
    use crate::geometry::point::Point;
    use crate::misc::random::{Random, RandomTrait};
    use crate::numbers::real::Real;
    use crate::numbers::wide_real::WideReal;

    #[test]
    fn signed_area_of_translated_real_square() {
        let p = |x, y| Point::new(Real(x), Real(y));
        for low in [0.0, 1e9, -1e9] {
            let high = low + 1.0;
            let mut polygon =
                Polygon::new(vec![p(low, low), p(high, low), p(high, high), p(low, high)]);
            for sign in [1.0, -1.0] {
                assert_eq!(polygon.area().0, sign);
                assert_eq!(polygon.double_area().0, 2.0 * sign);
                polygon.points.reverse();
            }
        }
    }

    #[test]
    fn signed_area_of_translated_wide_real_square() {
        let p = Point::new;
        let low = WideReal::from(1i64 << 60);
        let high = low + 1;
        let mut polygon =
            Polygon::new(vec![p(low, low), p(high, low), p(high, high), p(low, high)]);
        for sign in [1.0, -1.0] {
            assert_eq!(polygon.area().to_f64(), sign);
            assert_eq!(polygon.double_area().to_f64(), 2.0 * sign);
            polygon.points.reverse();
        }
    }

    #[test]
    fn double_area_of_narrow_integer_triangles() {
        let p = Point::new;
        // The translated differences overflow in the first case, and the
        // translated products overflow in the second.
        let wide = Polygon::new(vec![p(-100i8, 0), p(100, 1), p(99, 1)]);
        assert_eq!(wide.double_area(), 1);
        let steep = Polygon::new(vec![p(-10i8, -10), p(10, 9), p(9, 9)]);
        assert_eq!(steep.double_area(), 19);
    }

    #[test]
    fn area_of_polygon_with_fewer_than_three_vertices() {
        let p = |x, y| Point::new(Real(x), Real(y));
        let points = [p(1e200, 1e200), p(-1e200, 1e200)];
        let integer_points = [Point::new(100i8, 100), Point::new(100, -100)];
        for n in 0..=points.len() {
            let polygon = Polygon::new(points[..n].to_vec());
            assert_eq!(polygon.area().0, 0.0);
            assert_eq!(polygon.double_area().0, 0.0);
            let integer_polygon = Polygon::new(integer_points[..n].to_vec());
            assert_eq!(integer_polygon.double_area(), 0);
        }
    }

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

    #[test]
    fn contains_many_for_convex_polygons() {
        let p = Point::new;
        let mut vertices = vec![
            p(0i64, 0),
            p(2, 0),
            p(4, 0),
            p(4, 0),
            p(4, 2),
            p(4, 4),
            p(2, 4),
            p(0, 4),
            p(0, 2),
        ];
        let points = [
            p(5, 1),
            p(1, 3),
            p(4, 3),
            p(0, 0),
            p(2, 5),
            p(1, 3),
            p(0, 3),
            p(4, 5),
            p(4, -1),
            p(4, 4),
        ];
        let expected = vec![
            false, true, true, true, false, true, true, false, false, true,
        ];
        for _ in 0..2 {
            for _ in 0..vertices.len() {
                let mut closed = vertices.clone();
                closed.push(vertices[0]);
                let polygon = Polygon::new(closed);
                assert!(polygon.is_convex());
                assert_eq!(polygon.contains_many(&points), expected);
                assert!(polygon.contains_many(&[]).is_empty());
                vertices.rotate_left(1);
            }
            vertices.reverse();
        }
    }

    #[test]
    fn contains_many_for_degenerate_polygons() {
        let p = Point::new;
        let points = [p(3i64, 3), p(1, 1), p(0, 0), p(2, 1), p(-1, -1), p(1, 1)];
        for (vertices, expected) in [
            (vec![], vec![false; 6]),
            (
                vec![p(1, 1); 3],
                vec![false, true, false, false, false, true],
            ),
            (
                vec![p(2, 2), p(0, 0)],
                vec![false, true, true, false, false, true],
            ),
            (
                vec![p(1, 1), p(0, 0), p(2, 2), p(1, 1)],
                vec![false, true, true, false, false, true],
            ),
        ] {
            let polygon = Polygon::new(vertices);
            assert!(polygon.is_convex());
            assert_eq!(polygon.contains_many(&points), expected);
        }
    }

    #[test]
    fn is_convex_rejects_concave_and_self_intersecting_boundaries() {
        let p = Point::new;
        for mut vertices in [
            vec![p(0i64, 0), p(6, 0), p(6, 2), p(2, 2), p(2, 6), p(0, 6)],
            vec![p(0, 3), p(2, -3), p(-3, 1), p(3, 1), p(-2, -3)],
        ] {
            assert!(!Polygon::new(vertices.clone()).is_convex());
            vertices.reverse();
            assert!(!Polygon::new(vertices).is_convex());
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "Polygon::contains_many requires a convex polygon")]
    fn contains_many_rejects_concave_polygon() {
        let p = Point::new;
        let polygon = Polygon::new(vec![
            p(0i64, 0),
            p(6, 0),
            p(6, 2),
            p(2, 2),
            p(2, 6),
            p(0, 6),
        ]);
        polygon.contains_many(&[p(1, 1)]);
    }

    #[test]
    fn contains_many_agrees_with_scalar_on_convex_hulls() {
        let mut rng = Random::new_with_seed(238);
        let queries: Vec<_> = (0..256)
            .map(|_| Point::new(rng.gen_range(-25..=25i64), rng.gen_range(-25..=25)))
            .collect();
        for _ in 0..30 {
            let mut points: Vec<_> = (0..20)
                .map(|_| Point::new(rng.gen_range(-20..=20i64), rng.gen_range(-20..=20)))
                .collect();
            let mut polygon = points.as_mut_slice().convex_hull();
            for _ in 0..2 {
                assert!(polygon.is_convex());
                let expected: Vec<_> = queries
                    .iter()
                    .map(|&point| polygon.contains(point))
                    .collect();
                assert_eq!(polygon.contains_many(&queries), expected);
                polygon.points.reverse();
            }
        }
    }

    #[test]
    fn contains_many_uses_original_edge_arithmetic() {
        let p = Point::new;
        let d = 2_000_000_000i64;
        let polygon = Polygon::new(vec![
            p(0, 0),
            p(d, 0),
            p(2 * d, 0),
            p(2 * d, d),
            p(2 * d, 2 * d),
            p(d, 2 * d),
            p(0, 2 * d),
            p(0, d),
        ]);
        assert_eq!(polygon.contains_many(&[p(d, d)]), vec![true]);

        let p = Point::new;
        let octagon = Polygon::new(vec![
            p(-10i8, -5),
            p(-5, -10),
            p(5, -10),
            p(10, -5),
            p(10, 5),
            p(5, 10),
            p(-5, 10),
            p(-10, 5),
        ]);
        assert_eq!(octagon.contains_many(&[p(0, 0)]), vec![true]);

        let triangle = Polygon::new(vec![p(64, 0), p(-64, 0), p(0, 1)]);
        assert_eq!(triangle.contains_many(&[p(0, 0)]), vec![true]);

        let segment = Polygon::new(vec![p(64, 0), p(-64, 0)]);
        assert_eq!(
            segment.contains_many(&[p(0, 0), p(0, 1)]),
            vec![true, false]
        );
    }

    #[test]
    fn contains_many_with_real_coordinates() {
        let p = |x, y| Point::new(Real(x), Real(y));
        let dy = 2.0f64.powi(-29);
        let short = 2.0f64.powi(-28);
        let side = 2.0f64.powi(-15);
        let d = 1e-5;
        for (mut vertices, queries) in [
            (
                vec![p(0.0, 0.0), p(-100.0, dy), p(0.0, 100.0)],
                vec![
                    (p(10.0, -dy / 4.0), false),
                    (p(10.0, 0.0), false),
                    (p(10.0, dy / 4.0), false),
                    (p(-10.0, -dy / 4.0), false),
                    (p(-10.0, dy / 4.0), true),
                    (p(-25.0, dy / 4.0), true),
                ],
            ),
            (
                vec![p(0.0, -short), p(0.0, short), p(1.0, 0.0)],
                vec![
                    (p(-1.0 / 16.0, 0.0), false),
                    (p(0.0, 0.0), true),
                    (p(1.0 / 16.0, 0.0), true),
                ],
            ),
            (
                vec![p(0.0, side), p(side, -side), p(1.0, 0.0)],
                vec![
                    (p(0.0, 0.0), false),
                    (p(0.0, -side / 2.0), false),
                    (p(side, 0.0), true),
                    (p(side / 2.0, 0.0), true),
                    (p(0.0, side), true),
                    (p(-side, 0.0), false),
                    (p(1.0 + side, 0.0), false),
                ],
            ),
            (
                vec![
                    p(0.0, 0.0),
                    p(d, 0.0),
                    p(1.0 - d, 0.0),
                    p(1.0, 0.0),
                    p(1.0, d),
                    p(1.0, 1.0 - d),
                    p(1.0, 1.0),
                    p(1.0 - d, 1.0),
                    p(d, 1.0),
                    p(0.0, 1.0),
                    p(0.0, 1.0 - d),
                    p(0.0, d),
                ],
                vec![
                    (p(0.5, 0.5), true),
                    (p(2.0, 0.5), false),
                    (p(1.0, 0.5), true),
                ],
            ),
        ] {
            let (points, expected): (Vec<_>, Vec<_>) = queries.into_iter().unzip();
            for _ in 0..2 {
                let polygon = Polygon::new(vertices.clone());
                assert!(polygon.is_convex());
                assert_eq!(polygon.contains_many(&points), expected);
                vertices.reverse();
            }
        }
    }

    #[test]
    fn contains_many_with_real_short_supporting_edges() {
        let p = |x, y| Point::new(Real(x), Real(y));
        let short = 1.1e-9;
        let d = 1e-5;
        let s = 0.1;
        for (mut vertices, queries) in [
            (
                vec![p(0.0, 0.0), p(short, 0.0), p(1.0, 0.0)],
                vec![
                    (p(0.5, 0.5), false),
                    (p(0.5, 0.0), true),
                    (p(0.0, 0.0), true),
                ],
            ),
            (
                vec![
                    p(0.0, 0.0),
                    p(short, 0.0),
                    p(s - d, 0.0),
                    p(s, 0.0),
                    p(s, d),
                    p(s, s - d),
                    p(s, s),
                    p(s - d, s),
                    p(d, s),
                    p(0.0, s),
                    p(0.0, s - d),
                    p(0.0, d),
                ],
                vec![
                    (p(s / 2.0, 3.0 * s), false),
                    (p(s / 2.0, s / 2.0), true),
                    (p(s / 2.0, 0.0), true),
                    (p(-s, s / 2.0), false),
                ],
            ),
        ] {
            let (points, expected): (Vec<_>, Vec<_>) = queries.into_iter().unzip();
            for _ in 0..2 {
                for _ in 0..vertices.len() {
                    let polygon = Polygon::new(vertices.clone());
                    assert!(polygon.is_convex());
                    assert_eq!(polygon.contains_many(&points), expected);
                    vertices.rotate_left(1);
                }
                vertices.reverse();
            }
        }
    }
}

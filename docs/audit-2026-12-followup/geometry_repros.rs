use algo_lib::geometry::circle::Circle;
use algo_lib::geometry::point::Point;
use algo_lib::geometry::polygon::Polygon;
use algo_lib::geometry::ray::Ray;
use algo_lib::geometry::segment::{Segment, SegmentIntersectionResult};
use algo_lib::numbers::rational::Rational;
use algo_lib::numbers::real::Real;

fn point(x: f64, y: f64) -> Point<Real> {
    Point::new(Real(x), Real(y))
}

fn coords(p: Point<Real>) -> (f64, f64) {
    (p.x.0, p.y.0)
}

fn circle_intersections(offset: f64) -> Vec<(f64, f64)> {
    let left = Circle::new(point(offset, 0.0), Real(5.0));
    let right = Circle::new(point(offset + 6.0, 0.0), Real(5.0));
    let mut points: Vec<_> = left
        .intersect_circle(right)
        .into_iter()
        .map(|p| (p.x.0 - offset, p.y.0))
        .collect();
    points.sort_by(|a, b| a.1.total_cmp(&b.1));
    points
}

#[test]
fn circle_intersection_is_translation_invariant() {
    let expected = vec![(3.0, -4.0), (3.0, 4.0)];
    assert_eq!(circle_intersections(0.0), expected);
    assert_eq!(circle_intersections(1e9), expected);
}

fn square_area(offset: f64) -> f64 {
    Polygon::new(vec![
        point(offset, offset),
        point(offset + 1.0, offset),
        point(offset + 1.0, offset + 1.0),
        point(offset, offset + 1.0),
    ])
    .area()
    .0
}

#[test]
fn polygon_area_is_translation_invariant() {
    assert_eq!(square_area(0.0), 1.0);
    assert_eq!(square_area(1e9), 1.0);
}

fn diagonals(scale: f64) -> (Segment<Real>, Segment<Real>) {
    (
        Segment::new(point(0.0, 0.0), point(scale, scale)),
        Segment::new(point(0.0, scale), point(scale, 0.0)),
    )
}

#[test]
fn short_segment_distance_to_its_midpoint_is_zero() {
    for scale in [1.0, 1e-5] {
        let (first, _) = diagonals(scale);
        let midpoint = point(scale / 2.0, scale / 2.0);
        let distance = first.dist_point(midpoint).0;
        assert!(
            distance <= 1e-12,
            "expected zero distance, got {distance:e} at scale {scale}"
        );
    }
}

#[test]
fn distance_between_crossing_short_segments_is_zero() {
    for scale in [1.0, 1e-5] {
        let (first, second) = diagonals(scale);
        let distance = first.dist_segment(second).0;
        assert!(
            distance <= 1e-12,
            "expected zero distance, got {distance:e} at scale {scale}"
        );
    }
}

#[test]
fn crossing_short_segments_intersect_at_a_single_point() {
    for scale in [1.0, 1e-5] {
        let (first, second) = diagonals(scale);
        let expected = (scale / 2.0, scale / 2.0);
        match first.intersect_segment(second) {
            SegmentIntersectionResult::Point(p) => {
                assert!((p.x.0 - expected.0).abs() <= 1e-12);
                assert!((p.y.0 - expected.1).abs() <= 1e-12);
            }
            SegmentIntersectionResult::Segment(s) => panic!(
                "expected point {expected:?}, got segment {:?} to {:?}",
                coords(s.p1),
                coords(s.p2)
            ),
            SegmentIntersectionResult::None => {
                panic!("expected point {expected:?}, got no intersection")
            }
        }
    }
}

#[test]
#[ignore = "parallel ray intersection depends on the intended Option policy"]
fn opposite_collinear_rays_share_their_origin() {
    let p = |x| Point::new(Rational::new_int(x), Rational::new_int(0i64));
    let right = Ray::new(p(0), p(1));
    let left = Ray::new(p(0), p(-1));
    assert!(right.contains(p(0)) && left.contains(p(0)));
    assert!(!left.contains(p(1)) && !right.contains(p(-1)));
    let actual = right.intersect_ray(left).map(|p| (p.x, p.y));
    assert_eq!(actual, Some((p(0).x, p(0).y)));
}

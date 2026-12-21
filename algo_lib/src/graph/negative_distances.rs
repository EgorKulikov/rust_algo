use crate::graph::edges::weighted_edge_trait::WeightedEdgeTrait;
use crate::graph::Graph;
use crate::numbers::num_traits::algebra::SemiRing;
use std::ops::Add;

pub trait NegativeDistances<W: SemiRing + Ord + Copy> {
    fn negative_distances_from(&self, source: usize) -> Vec<Distance<W>>;
}

impl<W: SemiRing + Ord + Copy, E: WeightedEdgeTrait<W>> NegativeDistances<W> for Graph<E> {
    fn negative_distances_from(&self, source: usize) -> Vec<Distance<W>> {
        let mut res = vec![Distance::None; self.vertex_count()];
        res[source] = Distance::Finite {
            distance: W::zero(),
            from: source,
            edge: usize::MAX,
        };
        for _ in 0..self.vertex_count() {
            let mut updated = false;
            for i in 0..self.vertex_count() {
                for (j, e) in self.adj(i).iter_with_id() {
                    let next = e.to();
                    let edge = Distance::Finite {
                        distance: e.weight(),
                        from: i,
                        edge: j,
                    };
                    let candidate = res[i] + edge;
                    if candidate.is_shorter_than(&res[next]) {
                        res[next] = candidate;
                        updated = true;
                    }
                }
            }
            if !updated {
                return res;
            }
        }
        let mut infinities = Vec::with_capacity(self.vertex_count());
        for i in 0..self.vertex_count() {
            for (j, e) in self.adj(i).iter_with_id() {
                let next = e.to();
                let edge = Distance::Finite {
                    distance: e.weight(),
                    from: i,
                    edge: j,
                };
                let candidate = res[i] + edge;
                if candidate.is_shorter_than(&res[next]) {
                    infinities.push(next);
                    res[next] = Distance::Infinite;
                }
            }
        }
        while let Some(inf) = infinities.pop() {
            for e in self.adj(inf).iter() {
                let next = e.to();
                if res[next] == Distance::Infinite {
                    continue;
                }
                infinities.push(next);
                res[next] = Distance::Infinite;
            }
        }
        res
    }
}

#[derive(PartialOrd, PartialEq, Ord, Eq, Copy, Clone)]
pub enum Distance<W> {
    Infinite,
    Finite {
        distance: W,
        from: usize,
        edge: usize,
    },
    None,
}

impl<W: Ord> Distance<W> {
    // Relaxation compares only distances so ties retain the first predecessor.
    fn is_shorter_than(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Infinite, Self::Finite { .. } | Self::None)
            | (Self::Finite { .. }, Self::None) => true,
            (
                Self::Finite { distance, .. },
                Self::Finite {
                    distance: other, ..
                },
            ) => distance < other,
            _ => false,
        }
    }
}

impl<W: Ord + SemiRing> Add for Distance<W> {
    type Output = Distance<W>;

    fn add(self, other: Distance<W>) -> Distance<W> {
        match (self, other) {
            (Distance::None, _) | (_, Distance::None) => Distance::None,
            (Distance::Infinite, _) | (_, Distance::Infinite) => Distance::Infinite,
            (
                Distance::Finite { distance: a, .. },
                Distance::Finite {
                    distance: b,
                    from,
                    edge,
                },
            ) => Distance::Finite {
                distance: a + b,
                from,
                edge,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Distance, NegativeDistances};
    use crate::graph::edges::weighted_edge::WeightedEdge;
    use crate::graph::Graph;

    #[test]
    fn zero_weight_cycle_keeps_predecessors_rooted_at_source() {
        for mut graph in [Graph::new_csr(3), Graph::new_linked(3), Graph::new_2d(3)] {
            for (from, to, weight) in [(2, 0, 0i64), (0, 1, 1), (1, 0, -1)] {
                graph.add_edge(WeightedEdge::new(from, to, weight));
            }
            let result = graph.negative_distances_from(2);
            for (vertex, (expected_distance, expected_from)) in
                [(0, 2), (1, 0), (0, 2)].into_iter().enumerate()
            {
                let Distance::Finite {
                    distance,
                    from,
                    edge,
                } = result[vertex]
                else {
                    panic!("expected a finite distance for vertex {vertex}");
                };
                assert_eq!(distance, expected_distance, "distance to vertex {vertex}");
                assert_eq!(from, expected_from, "predecessor of vertex {vertex}");
                let expected_edge = if vertex == 2 {
                    usize::MAX
                } else {
                    graph.head_edge(expected_from) as usize
                };
                assert_eq!(edge, expected_edge, "edge to vertex {vertex}");
            }
        }
    }

    #[test]
    fn negative_cycle_detection_keeps_tied_finite_distances() {
        for mut graph in [Graph::new_csr(7), Graph::new_linked(7), Graph::new_2d(7)] {
            for (from, to, weight) in [
                (2, 0, 0i64),
                (0, 1, 1),
                (1, 0, -1),
                (2, 4, 0),
                (4, 5, -1),
                (5, 4, 0),
                (5, 3, 7),
                (6, 6, -1),
            ] {
                graph.add_edge(WeightedEdge::new(from, to, weight));
            }
            let result = graph.negative_distances_from(2);
            assert!(matches!(result[0], Distance::Finite { distance: 0, .. }));
            assert!(matches!(result[1], Distance::Finite { distance: 1, .. }));
            assert!(matches!(result[2], Distance::Finite { distance: 0, .. }));
            for vertex in [3, 4, 5] {
                assert!(
                    matches!(result[vertex], Distance::Infinite),
                    "vertex {vertex}"
                );
            }
            assert!(matches!(result[6], Distance::None));
        }
    }
}

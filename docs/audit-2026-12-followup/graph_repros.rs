use algo_lib::graph::distances::Distances;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::graph::edges::weighted_edge::WeightedEdge;
use algo_lib::graph::edges::weighted_flow_edge::WeightedFlowEdge;
use algo_lib::graph::hl_decomposition::HLDecompositionTrait;
use algo_lib::graph::min_cost_flow::MinCostFlow;
use algo_lib::graph::negative_distances::{Distance, NegativeDistances};
use algo_lib::graph::Graph;
use std::ops::Bound::{self, Excluded, Included};

#[test]
fn zero_one_distance_at_type_maximum() {
    let mut graph = Graph::new_csr(256);
    for v in 0..255 {
        graph.add_edge(WeightedEdge::new(v, v + 1, 1u8));
    }
    let expected: Vec<_> = (0..=u8::MAX).map(Some).collect();
    let weights = |results: Vec<Option<(u8, usize, usize)>>| {
        results
            .into_iter()
            .map(|r| r.map(|(w, ..)| w))
            .collect::<Vec<_>>()
    };
    assert_eq!(weights(graph.distances_from(0)), expected);
    assert_eq!(weights(graph.zero_one_distances_from(0)), expected);
}

#[test]
fn negative_distance_witness() {
    let source = 2;
    let mut graph = Graph::new_csr(3);
    for (from, to, w) in [(2, 0, 0i64), (0, 1, 1), (1, 0, -1)] {
        graph.add_edge(WeightedEdge::new(from, to, w));
    }
    let reference = [0, 1, 0];
    let actual = graph.negative_distances_from(source);
    let mut parents = Vec::new();
    for (v, result) in actual.into_iter().enumerate() {
        let Distance::Finite {
            distance,
            from,
            edge,
        } = result
        else {
            panic!("expected a finite distance for vertex {v}");
        };
        assert_eq!(distance, reference[v]);
        if v != source {
            assert_eq!(graph.edge_at(from, edge as u32).to(), v);
        }
        parents.push(from);
    }
    let mut chain = vec![0];
    for _ in 0..parents.len() {
        let v = *chain.last().unwrap();
        if v == source {
            break;
        }
        chain.push(parents[v]);
    }
    assert_eq!(chain.last(), Some(&source), "predecessor chain {chain:?}");
}

fn assert_empty_hld_interval(end: Bound<usize>) {
    let graph = Graph::with_biedges(3, &[(0, 1), (0, 2)]);
    let hld = graph.hl_decomposition();
    assert_eq!(hld.iter((Excluded(1), end)).count(), 0);
}

#[test]
fn empty_hld_interval_includes_end() {
    assert_empty_hld_interval(Included(1));
}

#[test]
fn empty_hld_interval_excludes_end() {
    assert_empty_hld_interval(Excluded(1));
}

#[test]
fn min_cost_max_flow_large_representable_cost() {
    let cost = -2_000_000_000i32;
    let mut wide = Graph::new_csr(2);
    wide.add_edge(WeightedFlowEdge::new(0, 1, i64::from(cost), 1i64));
    let reference = wide.min_cost_max_flow(0, 1);
    assert_eq!((reference.flow, reference.cost), (1, i64::from(cost)));

    let mut narrow = Graph::new_csr(2);
    narrow.add_edge(WeightedFlowEdge::new(0, 1, cost, 1i32));
    let actual = narrow.min_cost_max_flow(0, 1);
    assert_eq!((actual.flow, actual.cost), (1, cost));
}

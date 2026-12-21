//! Criterion benches for `algo_lib::graph::*`.
//!
//! Run all:        cargo bench --bench graph
//! Save baseline:  cargo bench --bench graph -- --save-baseline pre
//! Compare:        cargo bench --bench graph -- --baseline pre

//
// Coverage of algo_lib/src/graph (see also
// docs/superpowers/specs/2026-05-16-graph-bench-design.md).
//
//   all_distances              -> bench_all_distances
//   block_cut_tree             -> bench_block_cut_tree
//   bridges                    -> bench_bridges
//   central_decomposition      -> bench_central_decomposition
//   cut_points                 -> bench_cut_points
//   dfs_order                  -> bench_dfs_order
//   distances                  -> bench_dijkstra + bench_edge_distances (0-1 BFS)
//   edge_distances             -> bench_edge_distances
//   euler_path                 -> bench_euler_path
//   fast_max_flow              -> bench_fast_max_flow
//   flow_graph                 -> SKIPPED (primitive, covered via flow algos)
//   flow_with_demand           -> bench_flow_with_demand
//   hl_decomposition           -> bench_hl_build + bench_hl_query
//   lca                        -> bench_lca_build + bench_lca_query
//   max_flow                   -> bench_max_flow
//   min_cost_flow              -> bench_min_cost_flow + bench_min_cost_max_flow
//   min_cost_flow_slow         -> bench_min_cost_flow_slow + bench_min_cost_max_flow_slow
//   minimal_spanning_tree      -> bench_mst
//   negative_distances         -> bench_negative_distances
//   strongly_connected_*       -> bench_scc
//   topological_sort           -> bench_topological_sort
//   two_sat                    -> bench_two_sat
//   edges/*                    -> SKIPPED (primitive containers, exercised via all algos)

use algo_lib::graph::all_distances::AllDistances;
use algo_lib::graph::block_cut_tree::BlockCutTreeBuild;
use algo_lib::graph::bridges::BridgeSearch;
use algo_lib::graph::central_decomposition::Decompose;
use algo_lib::graph::cut_points::CutPointSearch;
use algo_lib::graph::dfs_order::DFSOrderTrait;
use algo_lib::graph::distances::Distances;
use algo_lib::graph::edge_distances::EdgeAlgos;
use algo_lib::graph::edges::bi_edge::BiEdge;
use algo_lib::graph::edges::bi_weighted_edge::BiWeightedEdge;
use algo_lib::graph::edges::edge::Edge;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::graph::edges::flow_edge::FlowEdge;
use algo_lib::graph::edges::flow_edge_trait::FlowEdgeTrait;
use algo_lib::graph::edges::weighted_edge::WeightedEdge;
use algo_lib::graph::edges::weighted_flow_edge::WeightedFlowEdge;
use algo_lib::graph::euler_path::EulerPath;
use algo_lib::graph::fast_max_flow::FastMaxFlow;
use algo_lib::graph::flow_with_demand::FlowWithDemand;
use algo_lib::graph::hl_decomposition::HLDecompositionTrait;
use algo_lib::graph::lca::LCATrait;
use algo_lib::graph::max_flow::MaxFlow;
use algo_lib::graph::min_cost_flow::MinCostFlow;
use algo_lib::graph::min_cost_flow_slow::MinCostFlowSlow;
use algo_lib::graph::minimal_spanning_tree::MinimalSpanningTree;
use algo_lib::graph::negative_distances::NegativeDistances;
use algo_lib::graph::strongly_connected_components::StronglyConnectedComponentsTrait;
use algo_lib::graph::topological_sort::TopologicalSort;
use algo_lib::graph::two_sat::TwoSat;
use algo_lib::graph::Graph;
use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;
use std::cell::OnceCell;

// ---------------------------------------------------------------------------
// Generators (seeded for bit-for-bit reproducibility).
// ---------------------------------------------------------------------------

/// Sparse Erdős–Rényi undirected weighted graph: `m = 2 * n` random edges,
/// weights in `1..=10^9`. May contain multi-edges (matches CP reality).
fn er_sparse_weighted(n: usize, seed: u64) -> Graph<BiWeightedEdge<u64, ()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = 2 * n;
    let mut g: Graph<BiWeightedEdge<u64, ()>> = Graph::new_linked(n);
    for _ in 0..m {
        let u = rng.gen_range(0..n);
        let mut v = rng.gen_range(0..n);
        while v == u {
            v = rng.gen_range(0..n);
        }
        let w = rng.gen_range(1u64..=1_000_000_000);
        g.add_edge(BiWeightedEdge::new(u, v, w));
    }
    g
}

/// Undirected ER, unweighted (`BiEdge`). `m = 2n` edges, no self-loops.
fn er_sparse_bi(n: usize, seed: u64) -> Graph<BiEdge<()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = 2 * n;
    let mut g: Graph<BiEdge<()>> = Graph::new_linked(n);
    for _ in 0..m {
        let u = rng.gen_range(0..n);
        let mut v = rng.gen_range(0..n);
        while v == u {
            v = rng.gen_range(0..n);
        }
        g.add_edge(BiEdge::new(u, v));
    }
    g
}

/// Directed ER, unweighted. `m = 2n` edges.
fn er_sparse_directed(n: usize, seed: u64) -> Graph<Edge<()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = 2 * n;
    let mut g: Graph<Edge<()>> = Graph::new_linked(n);
    for _ in 0..m {
        let u = rng.gen_range(0..n);
        let mut v = rng.gen_range(0..n);
        while v == u {
            v = rng.gen_range(0..n);
        }
        g.add_edge(Edge::new(u, v));
    }
    g
}

/// DAG: `m = 2n` directed edges from smaller to larger index.
fn dag_sparse(n: usize, seed: u64) -> Graph<Edge<()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = 2 * n;
    let mut g: Graph<Edge<()>> = Graph::new_linked(n);
    for _ in 0..m {
        let a = rng.gen_range(0..n);
        let b = rng.gen_range(0..n);
        if a == b {
            continue;
        }
        let (u, v) = if a < b { (a, b) } else { (b, a) };
        g.add_edge(Edge::new(u, v));
    }
    g
}

/// 0-1 weighted undirected ER for ordinary BFS and 0-1 BFS.
fn er_sparse_01(n: usize, seed: u64) -> Graph<BiWeightedEdge<u32, ()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = 2 * n;
    let mut g: Graph<BiWeightedEdge<u32, ()>> = Graph::new_linked(n);
    for _ in 0..m {
        let u = rng.gen_range(0..n);
        let mut v = rng.gen_range(0..n);
        while v == u {
            v = rng.gen_range(0..n);
        }
        let w = if rng.gen_bool(0.5) { 0u32 } else { 1u32 };
        g.add_edge(BiWeightedEdge::new(u, v, w));
    }
    g
}

/// Directed weighted ER for Bellman-Ford.
fn er_sparse_weighted_directed(n: usize, seed: u64) -> Graph<WeightedEdge<i64, ()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = 2 * n;
    let mut g: Graph<WeightedEdge<i64, ()>> = Graph::new_linked(n);
    for _ in 0..m {
        let u = rng.gen_range(0..n);
        let mut v = rng.gen_range(0..n);
        while v == u {
            v = rng.gen_range(0..n);
        }
        let w = rng.gen_range(-100i64..=1000i64);
        g.add_edge(WeightedEdge::new(u, v, w));
    }
    g
}

/// Dense ER weighted (directed) for Floyd-Warshall. `m ≈ n²/4`.
fn er_dense_weighted_directed(n: usize, seed: u64) -> Graph<WeightedEdge<u64, ()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let m = (n * n) / 4;
    let mut g: Graph<WeightedEdge<u64, ()>> = Graph::new_linked(n);
    for _ in 0..m {
        let u = rng.gen_range(0..n);
        let mut v = rng.gen_range(0..n);
        while v == u {
            v = rng.gen_range(0..n);
        }
        let w = rng.gen_range(1u64..=1_000_000);
        g.add_edge(WeightedEdge::new(u, v, w));
    }
    g
}

/// Uniform-random labelled tree via Prüfer sequence.
fn random_tree(n: usize, seed: u64) -> Graph<BiEdge<()>> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let mut g: Graph<BiEdge<()>> = Graph::new_linked(n);
    if n <= 1 {
        return g;
    }
    if n == 2 {
        g.add_edge(BiEdge::new(0, 1));
        return g;
    }
    let prufer: Vec<usize> = (0..n - 2).map(|_| rng.gen_range(0..n)).collect();
    let mut degree = vec![1usize; n];
    for &x in &prufer {
        degree[x] += 1;
    }
    let mut ptr = 0usize;
    while degree[ptr] != 1 {
        ptr += 1;
    }
    let mut leaf = ptr;
    for &v in &prufer {
        g.add_edge(BiEdge::new(leaf, v));
        degree[v] -= 1;
        if degree[v] == 1 && v < ptr {
            leaf = v;
        } else {
            ptr += 1;
            while degree[ptr] != 1 {
                ptr += 1;
            }
            leaf = ptr;
        }
    }
    g.add_edge(BiEdge::new(leaf, n - 1));
    g
}

/// Long path 0—1—2—…—n-1 as BiEdge graph.
#[allow(dead_code)]
fn path(n: usize) -> Graph<BiEdge<()>> {
    let mut g: Graph<BiEdge<()>> = Graph::new_linked(n);
    for i in 0..n.saturating_sub(1) {
        g.add_edge(BiEdge::new(i, i + 1));
    }
    g
}

/// Dense complete bipartite flow graph with random capacities in `1..=100`.
fn dense_bipartite_flow(
    left: usize,
    right: usize,
    seed: u64,
) -> (Graph<FlowEdge<u64, ()>>, usize, usize) {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let n = left + right + 2;
    let source = left + right;
    let sink = left + right + 1;
    let mut g: Graph<FlowEdge<u64, ()>> = Graph::new_linked(n);
    for i in 0..left {
        g.add_edge(FlowEdge::new(source, i, 1));
    }
    for j in 0..right {
        g.add_edge(FlowEdge::new(left + j, sink, 1));
    }
    for i in 0..left {
        for j in 0..right {
            let c = rng.gen_range(1u64..=100);
            g.add_edge(FlowEdge::new(i, left + j, c));
        }
    }
    (g, source, sink)
}

/// Dense bipartite graph with middle-edge capacities in `2..=100` and lower
/// bounds in `0..=1`. The middle lower bounds are a witness flow when the
/// outer capacities are their row and column sums. Otherwise, the outer
/// capacities are one, as in the original benchmark.
fn dense_bipartite_flow_with_demand(
    left: usize,
    right: usize,
    seed: u64,
    feasible: bool,
) -> (Graph<FlowEdge<u64, u64>>, usize, usize) {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let n = left + right + 2;
    let source = left + right;
    let sink = left + right + 1;
    let mut row_flow = vec![0; left];
    let mut column_flow = vec![0; right];
    let mut middle_edges = Vec::with_capacity(left * right);
    for (i, row_total) in row_flow.iter_mut().enumerate() {
        for (j, column_total) in column_flow.iter_mut().enumerate() {
            let cap = rng.gen_range(2u64..=100);
            let demand = rng.gen_range(0u64..=1);
            *row_total += demand;
            *column_total += demand;
            middle_edges.push(FlowEdge::with_payload(i, left + j, cap, demand));
        }
    }
    let mut g: Graph<FlowEdge<u64, u64>> = Graph::new_linked(n);
    for (i, flow) in row_flow.into_iter().enumerate() {
        let cap = if feasible { flow } else { 1 };
        g.add_edge(FlowEdge::with_payload(source, i, cap, 0));
    }
    for (j, flow) in column_flow.into_iter().enumerate() {
        let cap = if feasible { flow } else { 1 };
        g.add_edge(FlowEdge::with_payload(left + j, sink, cap, 0));
    }
    for edge in middle_edges {
        g.add_edge(edge);
    }
    (g, source, sink)
}

/// Like `dense_bipartite_flow` but with random per-edge costs.
fn dense_bipartite_mcmf(
    left: usize,
    right: usize,
    seed: u64,
) -> (Graph<WeightedFlowEdge<i64, i64, ()>>, usize, usize) {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let n = left + right + 2;
    let source = left + right;
    let sink = left + right + 1;
    let mut g: Graph<WeightedFlowEdge<i64, i64, ()>> = Graph::new_linked(n);
    for i in 0..left {
        g.add_edge(WeightedFlowEdge::new(source, i, 0, 1));
    }
    for j in 0..right {
        g.add_edge(WeightedFlowEdge::new(left + j, sink, 0, 1));
    }
    for i in 0..left {
        for j in 0..right {
            let cost = rng.gen_range(0i64..=100);
            let cap = rng.gen_range(1i64..=100);
            g.add_edge(WeightedFlowEdge::new(i, left + j, cost, cap));
        }
    }
    (g, source, sink)
}

/// Two random Hamiltonian cycles superimposed (degree 4 everywhere → Eulerian).
fn two_hamiltonians(n: usize, seed: u64) -> Graph<BiEdge<()>> {
    use rand::seq::SliceRandom;
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let mut g: Graph<BiEdge<()>> = Graph::new_linked(n);
    for _ in 0..2 {
        let mut perm: Vec<usize> = (0..n).collect();
        perm.shuffle(&mut rng);
        for i in 0..n {
            g.add_edge(BiEdge::new(perm[i], perm[(i + 1) % n]));
        }
    }
    g
}

// ---------------------------------------------------------------------------
// Benches.
// ---------------------------------------------------------------------------

fn bench_dijkstra(c: &mut Criterion) {
    let g = er_sparse_weighted(100_000, 1);
    c.bench_function("dijkstra/er_sparse/n=1e5", |b| {
        b.iter(|| {
            let d = g.distances_from(black_box(0));
            black_box(d);
        });
    });
}

fn bench_edge_distances(c: &mut Criterion) {
    let g = er_sparse_01(100_000, 2);
    {
        let hops = g.edge_distances(0);
        let weighted = g.zero_one_distances_from(0);
        let dijkstra = g.distances_from(0);
        assert_eq!(weighted.len(), hops.len());
        assert_eq!(weighted.len(), dijkstra.len());
        assert!(hops.iter().filter(|&&d| d != u32::MAX).count() > g.vertex_count() / 2);
        for (actual, expected) in weighted.iter().zip(&dijkstra) {
            assert_eq!(actual.map(|(w, ..)| w), expected.map(|(w, ..)| w));
        }
        assert!(weighted
            .iter()
            .zip(hops)
            .any(|(d, h)| h != u32::MAX && d.is_some_and(|(w, ..)| w < h)));
    }
    c.bench_function("edge_distances/BFS/n=1e5", |b| {
        b.iter(|| {
            let d = g.edge_distances(black_box(0));
            black_box(d);
        });
    });
    c.bench_function("zero_one_distances_from/01_BFS/n=1e5", |b| {
        b.iter(|| {
            let d = g.zero_one_distances_from(black_box(0));
            black_box(d);
        });
    });
}

fn bench_negative_distances(c: &mut Criterion) {
    let g = er_sparse_weighted_directed(2_000, 3);
    c.bench_function("bellman_ford/er_sparse/n=2000", |b| {
        b.iter(|| {
            let d = g.negative_distances_from(black_box(0));
            black_box(d);
        });
    });
}

fn bench_all_distances(c: &mut Criterion) {
    let g = er_dense_weighted_directed(500, 4);
    c.bench_function("floyd_warshall/er_dense/n=500", |b| {
        b.iter(|| {
            let d = g.all_distances();
            black_box(d);
        });
    });
}

fn bench_scc(c: &mut Criterion) {
    let g = er_sparse_directed(100_000, 5);
    c.bench_function("scc/er_sparse_directed/n=1e5", |b| {
        b.iter(|| {
            let r = g.strongly_connected_components();
            black_box(r);
        });
    });
}

fn bench_bridges(c: &mut Criterion) {
    let g = er_sparse_bi(100_000, 6);
    c.bench_function("bridges/er_sparse_bi/n=1e5", |b| {
        b.iter(|| {
            let r = g.bridges();
            black_box(r);
        });
    });
}

fn bench_cut_points(c: &mut Criterion) {
    let g = er_sparse_bi(100_000, 7);
    c.bench_function("cut_points/er_sparse_bi/n=1e5", |b| {
        b.iter(|| {
            let r = g.cut_points();
            black_box(r);
        });
    });
}

fn bench_block_cut_tree(c: &mut Criterion) {
    let g = er_sparse_bi(100_000, 8);
    c.bench_function("block_cut_tree/er_sparse_bi/n=1e5", |b| {
        b.iter(|| {
            let r = g.block_cut_tree();
            black_box(r);
        });
    });
}

fn bench_two_sat(c: &mut Criterion) {
    // 10⁵ variables, ~2·10⁵ random clauses. The clause list is built ONCE
    // (deterministic from the seed), then each iter rebuilds a fresh TwoSat
    // by replaying the same clauses. This keeps the input identical across
    // batches so timing is stable.
    let n = 100_000;
    let m = 200_000;
    let mut rng = ChaCha20Rng::seed_from_u64(9);
    let clauses: Vec<(usize, bool, usize, bool)> = (0..m)
        .map(|_| {
            (
                rng.gen_range(0..n),
                rng.gen_bool(0.5),
                rng.gen_range(0..n),
                rng.gen_bool(0.5),
            )
        })
        .collect();
    c.bench_function("two_sat/n=1e5/m=2e5", |b| {
        b.iter_batched(
            || {
                let mut ts = TwoSat::new(n);
                for &(a, av, bx, bv) in &clauses {
                    ts.add_or(a, av, bx, bv);
                }
                ts
            },
            |ts| {
                let r = ts.solve();
                black_box(r);
            },
            criterion::BatchSize::SmallInput,
        );
    });
}

fn bench_dfs_order(c: &mut Criterion) {
    // dfs_order requires a tree (asserts self.is_tree() in debug mode).
    let g = random_tree(100_000, 10);
    c.bench_function("dfs_order/tree/n=1e5", |b| {
        b.iter(|| {
            let r = g.dfs_order();
            black_box(r);
        });
    });
}

fn bench_topological_sort(c: &mut Criterion) {
    let g = dag_sparse(100_000, 11);
    c.bench_function("topological_sort/dag_sparse/n=1e5", |b| {
        b.iter(|| {
            let r = g.topological_sort();
            black_box(r);
        });
    });
}

fn bench_euler_path(c: &mut Criterion) {
    let mut g = two_hamiltonians(100_000, 12);
    c.bench_function("euler_path/two_hams/n=1e5", |b| {
        b.iter(|| {
            let r = g.euler_path();
            black_box(r);
        });
    });
}

fn bench_mst(c: &mut Criterion) {
    let g = er_sparse_weighted(100_000, 13);
    c.bench_function("mst/er_sparse_weighted/n=1e5", |b| {
        b.iter(|| {
            let r = g.minimal_spanning_tree();
            black_box(r);
        });
    });
}

fn bench_central_decomposition(c: &mut Criterion) {
    let g = random_tree(100_000, 20);
    c.bench_function("central_decomposition/tree/n=1e5", |b| {
        b.iter(|| {
            let mut count = 0usize;
            g.decompose(|center, _mask| {
                count = count.wrapping_add(center);
            });
            black_box(count);
        });
    });
}

fn bench_lca_build(c: &mut Criterion) {
    let g = random_tree(100_000, 21);
    c.bench_function("lca/build/tree/n=1e5", |b| {
        b.iter(|| {
            let l = g.lca();
            black_box(l);
        });
    });
}

fn bench_hl_build(c: &mut Criterion) {
    let g = random_tree(100_000, 22);
    c.bench_function("hl_decomposition/build/tree/n=1e5", |b| {
        b.iter(|| {
            let h = g.hl_decomposition();
            black_box(h);
        });
    });
}

fn bench_lca_query(c: &mut Criterion) {
    let g = random_tree(100_000, 21);
    let lca = g.lca();
    let n = 100_000;
    let q = 100_000;
    let mut rng = ChaCha20Rng::seed_from_u64(30);
    let queries: Vec<(usize, usize)> = (0..q)
        .map(|_| (rng.gen_range(0..n), rng.gen_range(0..n)))
        .collect();
    c.bench_function("lca/query/n=1e5/q=1e5", |b| {
        b.iter(|| {
            let mut acc = 0usize;
            for &(u, v) in &queries {
                acc = acc.wrapping_add(lca.lca(u, v));
            }
            black_box(acc);
        });
    });
}

fn bench_hl_query(c: &mut Criterion) {
    let g = random_tree(100_000, 22);
    let hld = g.hl_decomposition();
    let root = hld.root;
    let n = 100_000;
    let q = 100_000;
    let mut rng = ChaCha20Rng::seed_from_u64(31);
    let starts: Vec<usize> = (0..q).map(|_| rng.gen_range(0..n)).collect();
    c.bench_function("hl_decomposition/path_iter/n=1e5/q=1e5", |b| {
        b.iter(|| {
            let mut acc = 0usize;
            for &u in &starts {
                for part in hld.iter(u..=root) {
                    acc = acc
                        .wrapping_add(part.id)
                        .wrapping_add(part.pos_from)
                        .wrapping_add(part.pos_to);
                }
            }
            black_box(acc);
        });
    });
}

fn bench_max_flow(c: &mut Criterion) {
    let (g0, source, sink) = dense_bipartite_flow(500, 500, 40);
    c.bench_function("max_flow/dinic/bipartite_500x500", |b| {
        b.iter_batched(
            || g0.clone(),
            |mut g| {
                let f = g.max_flow(source, sink);
                black_box(f);
            },
            BatchSize::SmallInput,
        );
    });
}

fn bench_fast_max_flow(c: &mut Criterion) {
    let (g0, source, sink) = dense_bipartite_flow(500, 500, 40);
    c.bench_function("fast_max_flow/lct_dinic/bipartite_500x500", |b| {
        b.iter_batched(
            || g0.clone(),
            |mut g| {
                let f = g.fast_max_flow(source, sink);
                black_box(f);
            },
            BatchSize::SmallInput,
        );
    });
}

fn bench_flow_with_demand(c: &mut Criterion) {
    let (infeasible, source, sink) = dense_bipartite_flow_with_demand(100, 100, 41, false);
    let (feasible, _, _) = dense_bipartite_flow_with_demand(100, 100, 41, true);
    assert!(!infeasible.clone().flow_with_demand(source, sink));
    {
        let mut g = feasible.clone();
        let mut edges = Vec::with_capacity(g.edge_count());
        // Every original edge in this fixture has positive initial capacity.
        // Reverse edges have zero capacity before solving.
        for from in 0..g.vertex_count() {
            for edge in g.adj(from).iter() {
                if edge.capacity() > 0 {
                    edges.push((from, edge.to(), *edge.payload(), edge.capacity()));
                }
            }
        }
        assert_eq!(edges.len(), g.edge_count());
        let witness_flow = edges.iter().map(|&(_, _, demand, _)| demand).sum::<u64>();
        assert_eq!(witness_flow, 5_132);
        assert!(g.flow_with_demand(source, sink));
        let mut incoming = vec![0; g.vertex_count()];
        let mut outgoing = vec![0; g.vertex_count()];
        for (from, to, demand, capacity) in edges {
            // The layered fixture has at most one edge for each ordered pair.
            let edge = g.adj(from).iter().find(|edge| edge.to() == to).unwrap();
            let flow = edge.flow(&g);
            assert!(demand <= flow && flow <= capacity);
            incoming[to] += flow;
            outgoing[from] += flow;
        }
        for v in 0..g.vertex_count() {
            if v != source && v != sink {
                assert_eq!(incoming[v], outgoing[v]);
            }
        }
        assert_eq!(incoming[source], 0);
        assert_eq!(outgoing[sink], 0);
        assert_eq!(outgoing[source], incoming[sink]);
        assert_eq!(outgoing[source], witness_flow);
    }
    for (name, graph) in [
        ("flow_with_demand/infeasible/bipartite_100x100", &infeasible),
        ("flow_with_demand/feasible/bipartite_100x100", &feasible),
    ] {
        c.bench_function(name, |b| {
            b.iter_batched_ref(
                || graph.clone(),
                |g| black_box(black_box(g).flow_with_demand(black_box(source), black_box(sink))),
                BatchSize::PerIteration,
            );
        });
    }
}

fn bench_min_cost_flow(c: &mut Criterion) {
    // 200×200 measured ~3.6 s (> 1 s concern threshold); reduced to 100×100.
    let (g0, source, sink) = dense_bipartite_mcmf(100, 100, 50);
    c.bench_function("min_cost_flow/bipartite_100x100", |b| {
        b.iter_batched(
            || g0.clone(),
            |mut g| {
                let r = g.min_cost_flow(source, sink);
                black_box(r);
            },
            BatchSize::SmallInput,
        );
    });
}

fn bench_min_cost_max_flow(c: &mut Criterion) {
    // 200×200 measured ~3.6 s (> 1 s concern threshold); reduced to 100×100.
    let (g0, source, sink) = dense_bipartite_mcmf(100, 100, 51);
    c.bench_function("min_cost_max_flow/bipartite_100x100", |b| {
        b.iter_batched(
            || g0.clone(),
            |mut g| {
                let r = g.min_cost_max_flow(source, sink);
                black_box(r);
            },
            BatchSize::SmallInput,
        );
    });
}

fn bench_min_cost_flow_slow(c: &mut Criterion) {
    let (g0, source, sink) = dense_bipartite_mcmf(200, 200, 52);
    c.bench_function("min_cost_flow_slow/bipartite_200x200", |b| {
        b.iter_batched(
            || g0.clone(),
            |mut g| {
                let r = g.min_cost_flow_slow(source, sink);
                black_box(r);
            },
            BatchSize::SmallInput,
        );
    });
}

fn bench_min_cost_max_flow_slow(c: &mut Criterion) {
    let (g0, source, sink) = dense_bipartite_mcmf(200, 200, 53);
    c.bench_function("min_cost_max_flow_slow/bipartite_200x200", |b| {
        b.iter_batched(
            || g0.clone(),
            |mut g| {
                let r = g.min_cost_max_flow_slow(source, sink);
                black_box(r);
            },
            BatchSize::SmallInput,
        );
    });
}

// =========================================================================
// Storage variants. Graph::new defaults to CSR, which defers materialization
// until an adjacency read. The algorithm sweeps measure already-built graphs;
// the lifecycle benchmarks below measure insertion and materialization too.
// =========================================================================

#[derive(Clone, Copy)]
enum StorageVariant {
    Linked,
    TwoD,
    Csr,
}

impl StorageVariant {
    const ALL: [Self; 3] = [Self::Linked, Self::TwoD, Self::Csr];

    fn name(self) -> &'static str {
        match self {
            Self::Linked => "linked",
            Self::TwoD => "twod",
            Self::Csr => "csr",
        }
    }

    fn new_graph<E: EdgeTrait>(self, n: usize) -> Graph<E> {
        match self {
            Self::Linked => Graph::new_linked(n),
            Self::TwoD => Graph::new_2d(n),
            Self::Csr => Graph::new_csr(n),
        }
    }

    fn build_graph<E: EdgeTrait>(self, n: usize, edges: &[(usize, E)]) -> Graph<E> {
        let mut graph = self.new_graph(n);
        insert_edges(&mut graph, edges);
        graph
    }
}

fn insert_edges<E: EdgeTrait>(graph: &mut Graph<E>, edges: &[(usize, E)]) {
    for edge in edges {
        graph.add_edge(edge.clone());
    }
}

fn distinct_vertices(rng: &mut ChaCha20Rng, n: usize) -> (usize, usize) {
    let u = rng.gen_range(0..n);
    let mut v = rng.gen_range(0..n);
    while v == u {
        v = rng.gen_range(0..n);
    }
    (u, v)
}

fn storage_weighted_edges(n: usize, m: usize, seed: u64) -> Vec<(usize, BiWeightedEdge<u64, ()>)> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    (0..m)
        .map(|_| {
            let (u, v) = distinct_vertices(&mut rng, n);
            let w = rng.gen_range(1u64..=1_000_000_000);
            BiWeightedEdge::new(u, v, w)
        })
        .collect()
}

fn storage_directed_edges(n: usize, m: usize, seed: u64) -> Vec<(usize, Edge<()>)> {
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    (0..m)
        .map(|_| {
            let (u, v) = distinct_vertices(&mut rng, n);
            Edge::new(u, v)
        })
        .collect()
}

fn distance_weights(graph: &Graph<BiWeightedEdge<u64, ()>>) -> Vec<Option<u64>> {
    graph
        .distances_from(0)
        .into_iter()
        .map(|d| d.map(|(weight, ..)| weight))
        .collect()
}

fn canonical_scc_partition(graph: &Graph<Edge<()>>) -> Vec<usize> {
    let mut colors = graph.strongly_connected_components().color;
    // Canonicalize each component by its smallest vertex, since component IDs
    // can depend on adjacency order.
    let mut representative = vec![usize::MAX; colors.len()];
    for (v, color) in colors.iter_mut().enumerate() {
        let first = &mut representative[*color];
        if *first == usize::MAX {
            *first = v;
        }
        *color = *first;
    }
    colors
}

fn bench_storage_sweep_dijkstra(c: &mut Criterion) {
    let n = 100_000usize;
    // In the preserved seed, vertex 0 is isolated at m/n=1 and 2, so those
    // cases mostly measure distance-vector initialization.
    for ratio in [1, 2, 4, 8, 16, 32, 64] {
        // Initialize only for selected Criterion filters, once per fixture.
        let edges = OnceCell::new();
        let expected = OnceCell::new();
        for storage in StorageVariant::ALL {
            let graph = OnceCell::new();
            c.bench_function(
                &format!(
                    "storage_sweep/dijkstra/{}/m_per_n={}",
                    storage.name(),
                    ratio
                ),
                |b| {
                    let graph = graph.get_or_init(|| {
                        let edges =
                            edges.get_or_init(|| storage_weighted_edges(n, n * ratio, 0xC0DE));
                        let expected = expected.get_or_init(|| {
                            distance_weights(&StorageVariant::Linked.build_graph(n, edges))
                        });
                        let graph = storage.build_graph(n, edges);
                        // Check distances (edge cursors may differ) and finish
                        // any pending CSR build before the timed algorithm.
                        assert_eq!(&distance_weights(&graph), expected);
                        graph
                    });
                    b.iter(|| black_box(graph.distances_from(0)));
                },
            );
        }
    }
}

fn bench_storage_sweep_scc(c: &mut Criterion) {
    let n = 100_000usize;
    for ratio in [1, 2, 4, 8, 16, 32, 64] {
        let edges = OnceCell::new();
        let expected = OnceCell::new();
        for storage in StorageVariant::ALL {
            let graph = OnceCell::new();
            c.bench_function(
                &format!("storage_sweep/scc/{}/m_per_n={}", storage.name(), ratio),
                |b| {
                    let graph = graph.get_or_init(|| {
                        let edges =
                            edges.get_or_init(|| storage_directed_edges(n, n * ratio, 0xBEEF));
                        let expected = expected.get_or_init(|| {
                            canonical_scc_partition(&StorageVariant::Linked.build_graph(n, edges))
                        });
                        let graph = storage.build_graph(n, edges);
                        // Checking the partition also materializes CSR.
                        assert_eq!(&canonical_scc_partition(&graph), expected);
                        graph
                    });
                    b.iter(|| black_box(graph.strongly_connected_components()));
                },
            );
        }
    }
}

fn bench_storage_sweep_dinic(c: &mut Criterion) {
    let left = 500usize;
    for right in [10, 30, 100, 300, 500] {
        let source = left + right;
        let sink = source + 1;
        let n = sink + 1;
        let edges = OnceCell::new();
        for storage in StorageVariant::ALL {
            let graph = OnceCell::new();
            c.bench_function(
                &format!("storage_sweep/dinic/{}/right={}", storage.name(), right),
                |b| {
                    let graph = graph.get_or_init(|| {
                        let edges =
                            edges.get_or_init(|| dense_bipartite_flow_edges(left, right, 0xABBA));
                        let graph = storage.build_graph(n, edges);
                        // Make CSR materialization explicit before cloning.
                        assert_eq!(graph.degree(source), left);
                        assert_eq!(graph.clone().max_flow(source, sink), left.min(right) as u64);
                        graph
                    });
                    // max_flow compacts internally, so the timed call includes
                    // the Linked/TwoD conversion and runs on CSR in all cases.
                    b.iter_batched_ref(
                        || graph.clone(),
                        |g| black_box(g.max_flow(source, sink)),
                        BatchSize::PerIteration,
                    );
                },
            );
        }
    }
}

fn dense_bipartite_flow_edges(
    left: usize,
    right: usize,
    seed: u64,
) -> Vec<(usize, FlowEdge<u64, ()>)> {
    let source = left + right;
    let sink = source + 1;
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let mut edges = Vec::with_capacity(left + right + left * right);
    for i in 0..left {
        edges.push(FlowEdge::new(source, i, 1));
    }
    for j in 0..right {
        edges.push(FlowEdge::new(left + j, sink, 1));
    }
    for i in 0..left {
        for j in 0..right {
            let c = rng.gen_range(1u64..=100);
            edges.push(FlowEdge::new(i, left + j, c));
        }
    }
    edges
}

// A count and an order-independent checksum over all directed edge entries.
// The checksum fits u64 for the lifecycle fixtures below.
fn edge_checksum<'a>(edges: impl Iterator<Item = (usize, &'a Edge<()>)>) -> (usize, u64) {
    edges.fold((0, 0), |(count, sum), (from, edge)| {
        (count + 1, sum + (from as u64 + 1) * (edge.to() as u64 + 1))
    })
}

fn insert_and_traverse(
    graph: &mut Graph<Edge<()>>,
    batches: [&[(usize, Edge<()>)]; 3],
) -> [(usize, u64); 3] {
    batches.map(|edges| {
        insert_edges(graph, edges);
        edge_checksum(graph.edges())
    })
}

fn bench_storage_lifecycle(c: &mut Criterion) {
    let n = 10_000usize;
    for ratio in [3, 12] {
        let edges = storage_directed_edges(n, n * ratio, 0xC5A);
        let batch_size = edges.len() / 3;
        let batches = [
            &edges[..batch_size],
            &edges[batch_size..2 * batch_size],
            &edges[2 * batch_size..],
        ];
        let expected: [(usize, u64); 3] = std::array::from_fn(|i| {
            edge_checksum(
                edges[..(i + 1) * batch_size]
                    .iter()
                    .map(|(from, edge)| (*from, edge)),
            )
        });

        for storage in StorageVariant::ALL {
            let graph = storage.build_graph(n, &edges);
            assert_eq!(graph.vertex_count(), n);
            assert_eq!(graph.edge_count(), edges.len());
            assert_eq!(edge_checksum(graph.edges()), expected[2]);
            let mut validation_graph = storage.new_graph(n);
            // Three nonempty insertion batches, each followed by a full read:
            // CSR builds once, rebuilds once, then converts to TwoD.
            assert_eq!(
                insert_and_traverse(&mut validation_graph, batches),
                expected
            );
            drop(validation_graph);

            c.bench_function(
                &format!(
                    "storage_lifecycle/construct_insert/{}/m_per_n={}",
                    storage.name(),
                    ratio
                ),
                |b| {
                    // Time allocation and insertion; the graph is dropped
                    // outside timing, and no adjacency read materializes CSR.
                    b.iter_batched(
                        || (),
                        |_| black_box(storage.build_graph(n, &edges)),
                        BatchSize::PerIteration,
                    );
                },
            );
            c.bench_function(
                &format!(
                    "storage_lifecycle/first_traversal/{}/m_per_n={}",
                    storage.name(),
                    ratio
                ),
                |b| {
                    // Rebuild an unread fixture in untimed setup each time.
                    // Graph::clone would itself finish a pending CSR build.
                    b.iter_batched_ref(
                        || storage.build_graph(n, &edges),
                        |graph| black_box(edge_checksum(graph.edges())),
                        BatchSize::PerIteration,
                    );
                },
            );
            c.bench_function(
                &format!(
                    "storage_lifecycle/steady_traversal/{}/m_per_n={}",
                    storage.name(),
                    ratio
                ),
                |b| b.iter(|| black_box(edge_checksum(graph.edges()))),
            );
            c.bench_function(
                &format!(
                    "storage_lifecycle/interleaved_insert_traverse/{}/m_per_n={}",
                    storage.name(),
                    ratio
                ),
                |b| {
                    // Empty graph creation and final destruction are untimed.
                    b.iter_batched_ref(
                        || storage.new_graph(n),
                        |graph| black_box(insert_and_traverse(graph, batches)),
                        BatchSize::PerIteration,
                    );
                },
            );
        }
    }
}

criterion_group!(
    graph_benches,
    bench_dijkstra,
    bench_edge_distances,
    bench_negative_distances,
    bench_all_distances,
    bench_scc,
    bench_bridges,
    bench_cut_points,
    bench_block_cut_tree,
    bench_two_sat,
    bench_dfs_order,
    bench_topological_sort,
    bench_euler_path,
    bench_mst,
    bench_central_decomposition,
    bench_lca_build,
    bench_hl_build,
    bench_lca_query,
    bench_hl_query,
    bench_max_flow,
    bench_fast_max_flow,
    bench_flow_with_demand,
    bench_min_cost_flow,
    bench_min_cost_max_flow,
    bench_min_cost_flow_slow,
    bench_min_cost_max_flow_slow,
    bench_storage_sweep_dijkstra,
    bench_storage_sweep_scc,
    bench_storage_sweep_dinic,
    bench_storage_lifecycle,
);
criterion_main!(graph_benches);

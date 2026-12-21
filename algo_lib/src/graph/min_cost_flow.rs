use crate::collections::indexed_heap::IndexedHeap;
use crate::collections::min_max::MinimMaxim;
use crate::graph::edges::edge_trait::EdgeTrait;
use crate::graph::edges::flow_edge_trait::FlowEdgeTrait;
use crate::graph::edges::weighted_edge_trait::WeightedEdgeTrait;
use crate::graph::edges::weighted_flow_edge::WeightedFlowEdge;
use crate::graph::flow_graph::FlowGraph;
use crate::graph::{CostAndFlow, Graph};
use crate::numbers::num_traits::bit_ops::BitOps;

/// Capacity-scaling min cost flow; negative costs and negative cycles are fine.
///
/// Capacities must stay below `2^(BITS - 2)` of the capacity type (`2^62` for
/// `i64`, `2^30` for `i32`): the scaling doubles an internal edge once per bit
/// of the largest capacity and it must not overflow. In particular `MAX` is
/// not usable as an "infinite" capacity: the result is silently a zero flow.
/// Use a bound such as the sum of the real capacities instead.
///
/// # Cost range
///
/// Both flow methods perform all cost arithmetic in `C`. Allow room for negated
/// edge weights and for `S`, the sum of absolute weights of edges with positive
/// capacity. [`Self::min_cost_max_flow`] also uses an artificial return edge of
/// cost `-(S + 1)` and a reverse edge of cost `S + 1`.
///
/// `C` must hold the potentials and their updates, reduced costs `p[u] + w - p[v]`
/// (including the intermediate `p[u] + w`), distances and relaxation sums, and
/// the products and partial sums used to accumulate the total cost. The
/// shortest-path search uses `C::MAX >> 1` as infinity and only records
/// distances below that value.
///
/// Intermediate overflow can panic or give an incorrect answer even when the
/// final cost fits. For a single edge with capacity `1` and cost `-2_000_000_000`,
/// use `i64` for `min_cost_max_flow`. Its reduced-cost arithmetic overflows with
/// `i32`.
pub trait MinCostFlow<C> {
    fn min_cost_flow(&mut self, source: usize, sink: usize) -> CostAndFlow<C>;
    fn min_cost_max_flow(&mut self, source: usize, sink: usize) -> CostAndFlow<C>;
}

macro_rules! min_cost_flow {
    ($($t: ty: $imp: ident)+) => {
        $(
            fn $imp<P: Clone + Default>(
                or_graph: &mut Graph<WeightedFlowEdge<$t, $t, P>>,
                source: usize,
                sink: usize,
                take_positive_cycles: bool,
            ) -> CostAndFlow<$t>
            {
                type C = $t;
                let inf = C::MAX >> 1;

                let n = or_graph.vertex_count();
                let mut p = vec![0; n + 1];
                p[n] = inf;

                let mut graph = Graph::new_linked(n + 1);
                // (from, or_graph_edge_id, graph_edge_id)
                let mut corresponding: Vec<(usize, usize, usize)> = Vec::new();
                let mut max_capacity = 0;
                let mut sum_weight = 0;
                for i in 0..n {
                    for (j, e) in or_graph.adj(i).iter_with_id() {
                        if e.capacity() > 0 {
                            max_capacity.maxim(e.capacity());
                            sum_weight += e.weight().max(-e.weight());
                            corresponding.push((
                                i,
                                j,
                                graph.add_edge(WeightedFlowEdge::new(i, e.to(), e.weight(), 0)),
                            ));
                        }
                    }
                }
                if max_capacity == 0 {
                    // Nothing can flow, and `highest_bit` rejects 0.
                    return CostAndFlow { cost: 0, flow: 0 };
                }
                let bits = max_capacity.highest_bit() + 1;
                let back = graph.add_edge(WeightedFlowEdge::new(
                    sink,
                    source,
                    if take_positive_cycles {
                        -sum_weight - 1
                    } else {
                        0
                    },
                    0,
                ));
                for i in 0..n {
                    graph.add_edge(WeightedFlowEdge::new(n, i, 0, 1));
                }

                let mut dis = vec![0; n + 1];
                // pre[v] = (from, global_edge_id_in_graph)
                let mut pre = vec![(0usize, 0usize); n + 1];
                let mut heap = IndexedHeap::new(n + 1);

                let c = |from: usize, e: &WeightedFlowEdge<C, C, ()>, p: &Vec<C>| -> C {
                    p[from] + e.weight() - p[e.to()]
                };

                let dijkstra = |graph: &mut Graph<WeightedFlowEdge<C, C, ()>>,
                                dis: &mut Vec<C>,
                                pre: &mut Vec<(usize, usize)>,
                                heap: &mut IndexedHeap<C>,
                                p: &Vec<C>,
                                s: usize| {
                    dis.fill(inf);
                    dis[s] = 0;
                    assert!(heap.is_empty());
                    heap.add_or_adjust(s, 0);

                    while let Some((u, w)) = heap.pop() {
                        assert!(w == dis[u]);
                        for (i, e) in graph.adj(u).iter_with_id() {
                            let v = e.to();

                            debug_assert!(e.capacity() <= 0 || c(u, e, p) >= 0);

                            if e.capacity() > 0 && dis[v] > w + c(u, e, p) {
                                dis[v] = w + c(u, e, p);
                                pre[v] = (u, i);
                                heap.add_or_adjust(v, dis[v]);
                            }
                        }
                    }
                };

                let mut add_one =
                    |graph: &mut Graph<WeightedFlowEdge<C, C, ()>>, from: usize, id: usize| {
                        if graph.edge_at(from, id as u32).capacity() > 0 {
                            *graph.edge_at_mut(from, id as u32).capacity_mut() += 1;
                            return;
                        }
                        let mut u = from;
                        let v = graph.edge_at(from, id as u32).to();
                        let cur_len = c(u, graph.edge_at(from, id as u32), &p);
                        dijkstra(graph, &mut dis, &mut pre, &mut heap, &p, v);
                        let e = graph.edge_at(from, id as u32);
                        if dis[u] < inf && dis[u] + c(u, e, &p) < 0 {
                            let rev_id = e.reverse_id();
                            *graph.edge_at_mut(v, rev_id as u32).capacity_mut() += 1;
                            while u != v {
                                let push_data = graph.edge_at(pre[u].0, pre[u].1 as u32).push_flow(1);
                                graph.push_flow(push_data);
                                u = pre[u].0;
                            }
                        } else {
                            *graph.edge_at_mut(from, id as u32).capacity_mut() += 1;
                        }
                        let mut max_dis = 0;
                        for i in dis.iter().take(n) {
                            if *i != inf {
                                max_dis.maxim(*i);
                            }
                        }
                        for i in 0..n {
                            p[i] += if dis[i] < inf {
                                dis[i]
                            } else {
                                max_dis + cur_len.abs()
                            };
                        }
                        dijkstra(graph, &mut dis, &mut pre, &mut heap, &p, n);
                        for i in 0..n {
                            let npi = dis[i] - p[n];
                            p[i] += npi;
                        }
                    };

                add_one(&mut graph, sink, back);
                for i in (0..bits).rev() {
                    for j in 0..=n {
                        for e in graph.adj_mut(j).iter_mut() {
                            *e.capacity_mut() <<= 1;
                        }
                    }
                    for (from, self_edge_id, graph_edge_id) in corresponding.iter() {
                        if or_graph.edge_at(*from, *self_edge_id as u32).capacity().is_set(i) {
                            add_one(&mut graph, *from, *graph_edge_id);
                            if graph.edge_at(sink, back as u32).capacity() == 1 {
                                *graph.edge_at_mut(sink, back as u32).capacity_mut() += 1;
                            }
                        }
                    }
                }

                let mut min_cost = 0;
                let max_flow = graph.edge_at(sink, back as u32).flow(&graph);
                for (from, self_edge_id, graph_edge_id) in corresponding {
                    let x_flow;
                    let x_weight;
                    {
                        let x = graph.edge_at(from, graph_edge_id as u32);
                        x_flow = x.flow(&graph);
                        x_weight = x.weight();
                    }
                    min_cost += x_flow * x_weight;
                    let push_data = or_graph.edge_at(from, self_edge_id as u32).push_flow(x_flow);
                    or_graph.push_flow(push_data);
                }
                CostAndFlow {
                    cost: min_cost,
                    flow: max_flow,
                }
            }

            impl<P: Clone + Default> MinCostFlow<$t> for Graph<WeightedFlowEdge<$t, $t, P>>
            {
                fn min_cost_flow(&mut self, source: usize, sink: usize) -> CostAndFlow<$t> {
                    self.compact();
                    $imp(self, source, sink, false)
                }

                fn min_cost_max_flow(&mut self, source: usize, sink: usize) -> CostAndFlow<$t> {
                    self.compact();
                    $imp(self, source, sink, true)
                }
            }
        )+
    }
}

min_cost_flow!(i32: impl_32 i64: impl_64 i128: impl_128);

#[cfg(test)]
mod tests {
    use super::MinCostFlow;
    use crate::graph::edges::weighted_flow_edge::WeightedFlowEdge;
    use crate::graph::Graph;

    #[test]
    fn no_edge_with_positive_capacity() {
        let mut g: Graph<WeightedFlowEdge<i64, i64, ()>> = Graph::new_linked(2);
        let r = g.min_cost_max_flow(0, 1);
        assert_eq!((r.flow, r.cost), (0, 0));
        g.add_edge(WeightedFlowEdge::new(0, 1, -5, 0));
        let r = g.min_cost_flow(0, 1);
        assert_eq!((r.flow, r.cost), (0, 0));
    }

    #[test]
    fn small_network() {
        let mut g: Graph<WeightedFlowEdge<i64, i64, ()>> = Graph::new_linked(3);
        g.add_edge(WeightedFlowEdge::new(0, 1, 1, 5));
        g.add_edge(WeightedFlowEdge::new(1, 2, 1, 2));
        g.add_edge(WeightedFlowEdge::new(0, 2, 7, 1));
        let r = g.min_cost_max_flow(0, 2);
        assert_eq!((r.flow, r.cost), (3, 11));
    }
}

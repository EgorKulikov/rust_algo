use crate::collections::bit_set::BitSet;
use crate::collections::fx_hash_map::FxHashMap;
use crate::graph::edges::edge_trait::BidirectionalEdgeTrait;
use crate::graph::Graph;
use crate::misc::extensions::option::OptionExt;

pub trait EulerPath {
    /// The vertices of a walk that uses every edge exactly once, if there is one.
    /// Compacts the graph (see `Graph::compact`).
    fn euler_path(&mut self) -> Option<Vec<usize>>;
}

impl<E: BidirectionalEdgeTrait> EulerPath for Graph<E> {
    fn euler_path(&mut self) -> Option<Vec<usize>> {
        if self.vertex_count() == 0 {
            return Some(Vec::new());
        }
        // cursors are then global indices in `0..2 * edge_count()`
        self.compact();
        let n = self.vertex_count();
        let mut start = 0;
        let mut odd_count = 0;
        for i in 0..n {
            if self.adj(i).len() % 2 == 1 {
                odd_count += 1;
                start = i;
            }
        }
        if odd_count > 2 {
            return None;
        }
        if odd_count == 0 {
            // A cycle has to start at a vertex that has edges; vertex 0 may
            // have none.
            start = (0..n).find(|&v| !self.adj(v).is_empty()).unwrap_or(0);
        }
        // The two entries of an edge: an entry `v -> u` is paired with any entry
        // `u -> v`, parallel edges being interchangeable; the entries of a loop
        // are paired among themselves.
        let total = 2 * self.edge_count();
        let mut partner = vec![u32::MAX; total];
        let mut waiting: FxHashMap<(u32, u32), Vec<u32>> = FxHashMap::default();
        for v in 0..n {
            let mut open_loop = u32::MAX;
            for (cursor, e) in self.adj(v).iter_with_id() {
                let u = e.to();
                let cursor = cursor as u32;
                if u == v {
                    if open_loop == u32::MAX {
                        open_loop = cursor;
                    } else {
                        partner[cursor as usize] = open_loop;
                        partner[open_loop as usize] = cursor;
                        open_loop = u32::MAX;
                    }
                } else if u > v {
                    waiting
                        .entry((v as u32, u as u32))
                        .or_default()
                        .push(cursor);
                } else {
                    let other = waiting
                        .get_mut(&(u as u32, v as u32))
                        .and_then(|list| list.pop())
                        .expect("every entry u -> v has one v -> u");
                    partner[cursor as usize] = other;
                    partner[other as usize] = cursor;
                }
            }
        }
        let mut removed = BitSet::new(total);
        // `id[v]` is the current cursor at vertex `v` (u32::MAX = exhausted).
        let mut id: Vec<u32> = (0..n).map(|v| self.head_edge(v)).collect();
        let mut st = vec![start];
        let mut ans = Vec::with_capacity(self.edge_count() + 1);
        while let Some(&v) = st.last() {
            while id[v] != u32::MAX && removed[id[v] as usize] {
                id[v] = self.step_edge(v, id[v]);
            }
            if id[v] == u32::MAX {
                st.pop();
                ans.push(v);
            } else {
                let cursor = id[v];
                removed.set(cursor as usize);
                removed.set(partner[cursor as usize] as usize);
                st.push(self.edge_at(v, cursor).to());
            }
        }
        let len = ans.len();
        ans.take_if(len == self.edge_count() + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::EulerPath;
    use crate::graph::edges::bi_edge::BiEdge;
    use crate::graph::Graph;

    fn path(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
        let mut g: Graph<BiEdge<()>> = Graph::new(n, edges.len());
        for &(a, b) in edges {
            g.add_edge(BiEdge::new(a, b));
        }
        g.euler_path()
    }

    fn assert_uses_every_edge_once(edges: &[(usize, usize)], path: &[usize]) {
        let mut left: Vec<(usize, usize)> =
            edges.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
        for w in path.windows(2) {
            let e = (w[0].min(w[1]), w[0].max(w[1]));
            let pos = left
                .iter()
                .position(|&x| x == e)
                .expect("edge not in graph");
            left.swap_remove(pos);
        }
        assert!(left.is_empty());
    }

    #[test]
    fn cycle_that_avoids_vertex_zero() {
        let edges = [(1, 2), (2, 3), (3, 1)];
        let p = path(4, &edges).expect("cycle 1-2-3-1 exists");
        assert_uses_every_edge_once(&edges, &p);
        let edges = [(1, 1)];
        let p = path(2, &edges).expect("a loop at vertex 1 is an euler cycle");
        assert_uses_every_edge_once(&edges, &p);
    }

    #[test]
    fn path_cycle_and_impossible_cases() {
        let edges = [(0, 1), (1, 2), (2, 0), (2, 3)];
        let p = path(4, &edges).unwrap();
        assert_uses_every_edge_once(&edges, &p);
        assert_eq!(path(4, &[(0, 1), (2, 3)]), None);
        assert_eq!(path(4, &[(0, 1), (0, 2), (0, 3)]), None);
        assert_eq!(path(3, &[]), Some(vec![0]));
    }

    #[test]
    fn parallel_edges_and_loops() {
        let edges = [(0, 1), (0, 1), (1, 2), (2, 2), (2, 0), (0, 1)];
        let p = path(3, &edges).expect("two odd vertices");
        assert_uses_every_edge_once(&edges, &p);
        let edges = [(0, 1), (1, 0), (1, 1), (1, 1), (0, 0)];
        let p = path(2, &edges).expect("all even");
        assert_uses_every_edge_once(&edges, &p);
    }

    #[test]
    fn graph_without_vertices() {
        assert_eq!(path(0, &[]), Some(vec![]));
    }
}

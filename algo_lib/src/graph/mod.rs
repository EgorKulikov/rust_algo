use crate::collections::dsu::DSU;
use crate::graph::edges::bi_edge::BiEdge;
use crate::graph::edges::bi_weighted_edge::BiWeightedEdge;
use crate::graph::edges::edge::Edge;
use crate::graph::edges::edge_trait::{BidirectionalEdgeTrait, EdgeTrait};
use crate::graph::edges::weighted_edge::WeightedEdge;
use std::cell::UnsafeCell;
use std::marker::PhantomData;

pub mod all_distances;
pub mod bipartite_matching;
pub mod block_cut_tree;
pub mod bridges;
pub mod central_decomposition;
pub mod complement_components;
pub mod cut_points;
pub mod dfs_order;
pub mod distances;
pub mod dominator_tree;
pub mod edge_distances;
pub mod edges;
pub mod euler_path;
pub mod fast_max_flow;
pub mod flow_graph;
pub mod flow_with_demand;
pub mod general_matching;
pub mod hl_decomposition;
pub mod lca;
pub mod max_flow;
pub mod min_cost_flow;
pub mod min_cost_flow_slow;
pub mod minimal_spanning_rooted_tree;
pub mod minimal_spanning_tree;
pub mod mo_on_tree;
pub mod negative_distances;
pub mod path_segment_tree;
pub mod strongly_connected_components;
pub mod topological_sort;
pub mod two_sat;

/// Storage layout for `Graph<E>`.
///
/// `Linked` is the classical sparse-graph representation: a singly-linked list
/// per vertex, threaded through the global `next` array (indexed by edge id).
/// `first[v]` is the head; iteration is LIFO (most-recently-added first).
/// `u32::MAX` denotes "no edge". Logical (user-visible) edge count is derived
/// from `edges.len()` -- divided by 2 for undirected edge types (which store
/// two entries per logical edge).
///
/// `TwoD` is the dense `Vec<Vec<E>>` representation: each vertex owns its
/// adjacency directly as a contiguous slice. The cursor used by
/// `edge_at(v, cursor)` is a position within `edges[v]`. `edge_count` tracks
/// the logical edge count (not divided -- each `add_edge` increments by one
/// regardless of `REVERSABLE`).
///
/// `Csr` keeps every edge entry of a vertex contiguous in one array (compressed
/// sparse rows), which is the fastest layout to build and to traverse. Edges are
/// appended to `pending` and sorted into place on the next read, so building is
/// one pass and the first traversal pays one more. Cursors are global indices
/// into `edges`; a vertex's entries come in insertion order. Adding edges after
/// a read triggers a rebuild on the next read; if that happens a second time the
/// graph switches to `TwoD` for good, so interleaving inserts and traversals is
/// never worse than one rebuild plus one conversion.
#[derive(Clone)]
enum Storage<E: EdgeTrait> {
    Linked {
        first: Vec<u32>,
        next: Vec<u32>,
        edges: Vec<E>,
        degree: Vec<u32>,
    },
    TwoD {
        edges: Vec<Vec<E>>,
        edge_count: usize,
    },
    Csr(Csr<E>),
}

#[derive(Clone)]
struct Csr<E: EdgeTrait> {
    /// `n + 1` row boundaries of the built part.
    offsets: Vec<u32>,
    /// Built entries, grouped by vertex; cursor = index here.
    edges: Vec<E>,
    /// `(from, edge)` added since the last build; the reverse ids of these entries
    /// are provisional: `edges.len() + index in pending`.
    pending: Vec<(u32, E)>,
    /// Logical edges (one per `add_edge`).
    edge_count: usize,
    /// How many times `build` ran with something pending after the first build.
    rebuilds: u32,
}

impl<E: EdgeTrait> Csr<E> {
    fn new(vertex_count: usize) -> Self {
        Self {
            offsets: vec![0; vertex_count + 1],
            edges: Vec::new(),
            pending: Vec::new(),
            edge_count: 0,
            rebuilds: 0,
        }
    }

    fn vertex_count(&self) -> usize {
        self.offsets.len() - 1
    }

    /// Sorts the pending entries into the rows. `O(n + m)`; every entry is moved once.
    fn build(&mut self) {
        let n = self.vertex_count();
        let old_len = self.edges.len();
        let total = old_len + self.pending.len();
        let mut offsets = vec![0u32; n + 1];
        for v in 0..n {
            offsets[v + 1] = self.offsets[v + 1] - self.offsets[v];
        }
        for &(from, _) in &self.pending {
            offsets[from as usize + 1] += 1;
        }
        for v in 0..n {
            offsets[v + 1] += offsets[v];
        }
        // new position of every provisional id (built entries first, then pending)
        let mut slot: Vec<u32> = offsets[..n].to_vec();
        let mut new_index = vec![0u32; total];
        for (v, next_slot) in slot.iter_mut().enumerate() {
            for i in self.offsets[v]..self.offsets[v + 1] {
                new_index[i as usize] = *next_slot;
                *next_slot += 1;
            }
        }
        for (j, &(from, _)) in self.pending.iter().enumerate() {
            new_index[old_len + j] = slot[from as usize];
            slot[from as usize] += 1;
        }
        let mut edges: Vec<E> = Vec::with_capacity(total);
        let base = edges.as_mut_ptr();
        let old = std::mem::take(&mut self.edges);
        let pending = std::mem::take(&mut self.pending);
        // SAFETY: `new_index` is a permutation of `0..total`, so every slot of the
        // reserved buffer is written exactly once before the length is set; the
        // sources are moved out of their vectors, never dropped twice.
        unsafe {
            for (i, e) in old.into_iter().enumerate() {
                std::ptr::write(base.add(new_index[i] as usize), e);
            }
            for (j, (_, e)) in pending.into_iter().enumerate() {
                std::ptr::write(base.add(new_index[old_len + j] as usize), e);
            }
            edges.set_len(total);
        }
        if E::TRACKS_REVERSE {
            for e in edges.iter_mut() {
                let rev = e.reverse_id();
                e.set_reverse_id(new_index[rev] as usize);
            }
        }
        if old_len > 0 {
            self.rebuilds += 1;
        }
        self.offsets = offsets;
        self.edges = edges;
    }

    fn into_two_d(mut self) -> Storage<E> {
        self.build();
        let n = self.vertex_count();
        let mut rows: Vec<Vec<E>> = Vec::with_capacity(n);
        let mut edges = self.edges.into_iter();
        for v in 0..n {
            let len = (self.offsets[v + 1] - self.offsets[v]) as usize;
            let mut row = Vec::with_capacity(len);
            for _ in 0..len {
                row.push(edges.next().unwrap());
            }
            rows.push(row);
        }
        if E::TRACKS_REVERSE {
            // global indices become positions within the row of the target vertex
            for row in rows.iter_mut() {
                for e in row.iter_mut() {
                    let rev = e.reverse_id() as u32;
                    let to = e.to();
                    e.set_reverse_id((rev - self.offsets[to]) as usize);
                }
            }
        }
        Storage::TwoD {
            edges: rows,
            edge_count: self.edge_count,
        }
    }
}

pub struct Graph<E: EdgeTrait> {
    /// Behind a cell so that reads can finish a pending `Csr` build; a build
    /// happens only when edges were added, which needs `&mut self`, so no
    /// reference handed out earlier can be alive at that moment.
    storage: UnsafeCell<Storage<E>>,
}

impl<E: EdgeTrait> Clone for Graph<E> {
    fn clone(&self) -> Self {
        Self {
            storage: UnsafeCell::new(self.storage().clone()),
        }
    }
}

impl<E: EdgeTrait> Graph<E> {
    /// Construct a sparse linked-list-backed graph with `vertex_count` vertices:
    /// cheap appends at any time, edges of a vertex iterate newest first.
    pub fn new_linked(vertex_count: usize) -> Self {
        Self {
            storage: UnsafeCell::new(Storage::Linked {
                first: vec![u32::MAX; vertex_count],
                next: Vec::new(),
                edges: Vec::new(),
                degree: vec![0u32; vertex_count],
            }),
        }
    }

    /// Construct a dense `Vec<Vec<E>>`-backed graph with `vertex_count` vertices.
    pub fn new_2d(vertex_count: usize) -> Self {
        Self {
            storage: UnsafeCell::new(Storage::TwoD {
                edges: (0..vertex_count).map(|_| Vec::new()).collect(),
                edge_count: 0,
            }),
        }
    }

    /// Construct a graph with compressed-sparse-row storage: the fastest to
    /// build and traverse when the edges are added first and read afterwards.
    pub fn new_csr(vertex_count: usize) -> Self {
        Self {
            storage: UnsafeCell::new(Storage::Csr(Csr::new(vertex_count))),
        }
    }

    /// The default storage, `new_csr`; `expected_edge_count` is accepted for
    /// compatibility and ignored.
    pub fn new(vertex_count: usize, expected_edge_count: usize) -> Self {
        let _ = expected_edge_count;
        Self::new_csr(vertex_count)
    }

    /// The storage, with any pending `Csr` build finished.
    #[inline]
    fn storage(&self) -> &Storage<E> {
        // SAFETY: see the field; a build mutates only when `pending` is not empty,
        // which only `&mut self` methods can cause, so no shared borrow is live.
        unsafe {
            let storage = &mut *self.storage.get();
            if let Storage::Csr(csr) = storage {
                if !csr.pending.is_empty() {
                    if csr.rebuilds > 0 {
                        let taken = std::mem::replace(csr, Csr::new(0));
                        *storage = taken.into_two_d();
                    } else {
                        csr.build();
                    }
                }
            }
            &*self.storage.get()
        }
    }

    /// The storage for mutation, with any pending `Csr` build finished.
    #[inline]
    fn storage_built_mut(&mut self) -> &mut Storage<E> {
        self.storage();
        self.storage.get_mut()
    }

    /// The storage for appending, without building.
    #[inline]
    fn storage_mut(&mut self) -> &mut Storage<E> {
        self.storage.get_mut()
    }

    /// Helper used by `add_edge`'s Linked arm. Pushes a single edge entry,
    /// returning the global edge id of the new entry.
    fn push_one_linked(&mut self, from: usize, edge: E) -> usize {
        match self.storage_mut() {
            Storage::Linked {
                first,
                next,
                edges,
                degree,
            } => {
                let id = edges.len();
                edges.push(edge);
                // LIFO prepend: new edge becomes head, points at the previous head.
                next.push(first[from]);
                first[from] = id as u32;
                degree[from] += 1;
                id
            }
            _ => unreachable!("push_one_linked called on other storage"),
        }
    }

    /// Adds an edge (and, for reversible edge types, its reverse). Returns a
    /// cursor to the edge, which `Csr` storage invalidates at the next read.
    pub fn add_edge(&mut self, (from, edge): (usize, E)) -> usize {
        let to = edge.to();
        assert!(to < self.vertex_count());
        match self.storage_mut() {
            Storage::Csr(csr) => {
                let mut edge = edge;
                let direct_id = csr.edges.len() + csr.pending.len();
                if E::REVERSABLE {
                    let mut rev_edge = edge.reverse_edge(from);
                    edge.set_reverse_id(direct_id + 1);
                    rev_edge.set_reverse_id(direct_id);
                    csr.pending.push((from as u32, edge));
                    csr.pending.push((to as u32, rev_edge));
                } else {
                    csr.pending.push((from as u32, edge));
                }
                csr.edge_count += 1;
                direct_id
            }
            Storage::Linked { .. } => {
                let direct_id = self.push_one_linked(from, edge);
                if E::REVERSABLE {
                    let mut rev_edge = match self.storage_mut() {
                        Storage::Linked { edges, .. } => {
                            let rev_id = edges.len();
                            let rev_edge = edges[direct_id].reverse_edge(from);
                            // Cross-link forward <-> reverse via global edge ids.
                            edges[direct_id].set_reverse_id(rev_id);
                            rev_edge
                        }
                        _ => unreachable!(),
                    };
                    rev_edge.set_reverse_id(direct_id);
                    self.push_one_linked(to, rev_edge);
                }
                direct_id
            }
            Storage::TwoD { .. } => match self.storage_mut() {
                Storage::TwoD { edges, edge_count } => {
                    let direct_pos = edges[from].len();
                    edges[from].push(edge);
                    if E::REVERSABLE {
                        // `rev_pos` is computed AFTER the direct push so a
                        // self-loop (`from == to`) accounts for the direct
                        // entry already in `edges[to]`.
                        let rev_pos = edges[to].len();
                        let mut rev_edge = edges[from][direct_pos].reverse_edge(from);
                        edges[from][direct_pos].set_reverse_id(rev_pos);
                        rev_edge.set_reverse_id(direct_pos);
                        edges[to].push(rev_edge);
                    }
                    *edge_count += 1;
                    direct_pos
                }
                _ => unreachable!(),
            },
        }
    }

    /// Makes the storage compressed sparse rows (`new_csr`), in place.
    ///
    /// Adjacency iteration order, edge ids and reverse links are preserved,
    /// so algorithms give identical results; repeated traversals (flows,
    /// repeated searches) run faster because edges of a vertex become
    /// adjacent in memory. Cursors obtained earlier from `add_edge`,
    /// `iter_with_id` or `head_edge` are invalidated. Edges added afterwards
    /// are appended after the existing ones. Finishes a pending build for
    /// `Csr` storage and is otherwise a no-op there.
    pub fn compact(&mut self) {
        let n = self.vertex_count();
        let placeholder = Storage::Csr(Csr::new(0));
        match std::mem::replace(self.storage_mut(), placeholder) {
            Storage::Csr(mut csr) => {
                if !csr.pending.is_empty() {
                    csr.build();
                }
                *self.storage_mut() = Storage::Csr(csr);
            }
            Storage::Linked {
                first,
                next,
                edges,
                degree,
            } => {
                let edge_count = if E::REVERSABLE {
                    edges.len() / 2
                } else {
                    edges.len()
                };
                let mut offsets = vec![0u32; n + 1];
                for v in 0..n {
                    offsets[v + 1] = offsets[v] + degree[v];
                }
                // new position of every old edge id: the walk order of its list
                let mut new_index = vec![0u32; edges.len()];
                for v in 0..n {
                    let mut cur = first[v];
                    let mut at = offsets[v];
                    while cur != u32::MAX {
                        new_index[cur as usize] = at;
                        at += 1;
                        cur = next[cur as usize];
                    }
                }
                let total = edges.len();
                let mut sorted: Vec<E> = Vec::with_capacity(total);
                let base = sorted.as_mut_ptr();
                // SAFETY: `new_index` is a permutation of `0..total`: every slot is
                // written exactly once before the length is set.
                unsafe {
                    for (i, e) in edges.into_iter().enumerate() {
                        std::ptr::write(base.add(new_index[i] as usize), e);
                    }
                    sorted.set_len(total);
                }
                if E::TRACKS_REVERSE {
                    for e in sorted.iter_mut() {
                        let rev = e.reverse_id();
                        e.set_reverse_id(new_index[rev] as usize);
                    }
                }
                *self.storage_mut() = Storage::Csr(Csr {
                    offsets,
                    edges: sorted,
                    pending: Vec::new(),
                    edge_count,
                    rebuilds: 0,
                });
            }
            Storage::TwoD { edges, edge_count } => {
                let mut offsets = vec![0u32; n + 1];
                for v in 0..n {
                    offsets[v + 1] = offsets[v] + edges[v].len() as u32;
                }
                let mut sorted: Vec<E> = Vec::with_capacity(offsets[n] as usize);
                for row in edges {
                    sorted.extend(row);
                }
                if E::TRACKS_REVERSE {
                    // positions within the target's row become global indices
                    for e in sorted.iter_mut() {
                        let rev = e.reverse_id() as u32 + offsets[e.to()];
                        e.set_reverse_id(rev as usize);
                    }
                }
                *self.storage_mut() = Storage::Csr(Csr {
                    offsets,
                    edges: sorted,
                    pending: Vec::new(),
                    edge_count,
                    rebuilds: 0,
                });
            }
        }
    }

    pub fn add_vertices(&mut self, cnt: usize) {
        match self.storage_mut() {
            Storage::Linked { first, degree, .. } => {
                let n = first.len();
                first.resize(n + cnt, u32::MAX);
                degree.resize(degree.len() + cnt, 0);
            }
            Storage::TwoD { edges, .. } => {
                for _ in 0..cnt {
                    edges.push(Vec::new());
                }
            }
            Storage::Csr(csr) => {
                let end = *csr.offsets.last().unwrap();
                csr.offsets.resize(csr.offsets.len() + cnt, end);
            }
        }
    }

    pub fn clear(&mut self) {
        self.clear_and_truncate(self.vertex_count());
    }

    fn clear_and_truncate(&mut self, vertex_count: usize) {
        match self.storage_mut() {
            Storage::Linked {
                first,
                next,
                edges,
                degree,
            } => {
                edges.clear();
                next.clear();
                first.truncate(vertex_count);
                degree.truncate(vertex_count);
                first.fill(u32::MAX);
                degree.fill(0);
            }
            Storage::TwoD { edges, edge_count } => {
                edges.truncate(vertex_count);
                for v in edges.iter_mut() {
                    v.clear();
                }
                *edge_count = 0;
            }
            Storage::Csr(csr) => {
                let n = csr.vertex_count().min(vertex_count);
                *csr = Csr::new(n);
            }
        }
    }

    pub fn vertex_count(&self) -> usize {
        // no build needed: the vertex count does not depend on pending edges
        match unsafe { &*self.storage.get() } {
            Storage::Linked { first, .. } => first.len(),
            Storage::TwoD { edges, .. } => edges.len(),
            Storage::Csr(csr) => csr.vertex_count(),
        }
    }

    pub fn edge_count(&self) -> usize {
        match unsafe { &*self.storage.get() } {
            Storage::Linked { edges, .. } => {
                if E::REVERSABLE {
                    edges.len() / 2
                } else {
                    edges.len()
                }
            }
            Storage::TwoD { edge_count, .. } => *edge_count,
            Storage::Csr(csr) => csr.edge_count,
        }
    }

    pub fn degree(&self, v: usize) -> usize {
        match self.storage() {
            Storage::Linked { degree, .. } => degree[v] as usize,
            Storage::TwoD { edges, .. } => edges[v].len(),
            Storage::Csr(csr) => (csr.offsets[v + 1] - csr.offsets[v]) as usize,
        }
    }

    pub fn degrees(&self) -> Vec<usize> {
        match self.storage() {
            Storage::Linked { degree, .. } => degree.iter().map(|&d| d as usize).collect(),
            Storage::TwoD { edges, .. } => edges.iter().map(|v| v.len()).collect(),
            Storage::Csr(csr) => (0..csr.vertex_count())
                .map(|v| (csr.offsets[v + 1] - csr.offsets[v]) as usize)
                .collect(),
        }
    }

    /// Iterator over `(from, &edge)` pairs covering every stored edge entry
    /// (i.e. both directions of an undirected edge are yielded).
    pub fn edges(&self) -> impl Iterator<Item = (usize, &E)> + '_ {
        (0..self.vertex_count()).flat_map(|v| self.adj(v).iter().map(move |e| (v, e)))
    }

    /// Adjacency view for vertex `v`.
    #[inline]
    pub fn adj(&self, v: usize) -> AdjView<'_, E> {
        let storage = self.storage();
        match storage {
            Storage::Linked { first, degree, .. } => AdjView {
                inner: AdjViewInner::Linked {
                    storage,
                    head: first[v],
                    len: degree[v],
                },
            },
            Storage::TwoD { edges, .. } => AdjView {
                inner: AdjViewInner::Slice {
                    items: &edges[v],
                    base: 0,
                },
            },
            Storage::Csr(csr) => {
                let (from, to) = (csr.offsets[v] as usize, csr.offsets[v + 1] as usize);
                AdjView {
                    inner: AdjViewInner::Slice {
                        items: &csr.edges[from..to],
                        base: from as u32,
                    },
                }
            }
        }
    }

    /// Mutable adjacency view for vertex `v`.
    pub fn adj_mut(&mut self, v: usize) -> AdjViewMut<'_, E> {
        // For Linked we need both a Copy `head` AND `self as *mut _`. Borrow
        // shapes prevent doing this inside a single `match &mut self.storage`
        // (the &mut borrow of `self.storage` blocks re-borrowing self as a
        // raw pointer), so peek the discriminant first and branch.
        if matches!(self.storage(), Storage::Linked { .. }) {
            let head = self.head_edge(v);
            AdjViewMut {
                inner: AdjViewMutInner::Linked {
                    graph: self as *mut _,
                    head,
                },
            }
        } else {
            match self.storage_built_mut() {
                Storage::TwoD { edges, .. } => AdjViewMut {
                    inner: AdjViewMutInner::Slice(&mut edges[v]),
                },
                Storage::Csr(csr) => {
                    let (from, to) = (csr.offsets[v] as usize, csr.offsets[v + 1] as usize);
                    AdjViewMut {
                        inner: AdjViewMutInner::Slice(&mut csr.edges[from..to]),
                    }
                }
                Storage::Linked { .. } => unreachable!(),
            }
        }
    }

    /// Head edge id for vertex `v`'s adjacency list, or `u32::MAX` if empty.
    pub fn head_edge(&self, v: usize) -> u32 {
        match self.storage() {
            Storage::Linked { first, .. } => first[v],
            Storage::TwoD { edges, .. } => {
                if edges[v].is_empty() {
                    u32::MAX
                } else {
                    0
                }
            }
            Storage::Csr(csr) => {
                if csr.offsets[v] == csr.offsets[v + 1] {
                    u32::MAX
                } else {
                    csr.offsets[v]
                }
            }
        }
    }

    /// Edge access by (vertex, cursor). For Linked and Csr storage the cursor
    /// is a global edge index and the vertex is ignored. For TwoD storage the
    /// cursor is a position within `edges[v]`.
    #[inline]
    pub fn edge_at(&self, _v: usize, cursor: u32) -> &E {
        match self.storage() {
            Storage::Linked { edges, .. } => &edges[cursor as usize],
            Storage::TwoD { edges, .. } => &edges[_v][cursor as usize],
            Storage::Csr(csr) => &csr.edges[cursor as usize],
        }
    }

    /// Mutable counterpart of `edge_at`.
    #[inline]
    pub fn edge_at_mut(&mut self, _v: usize, cursor: u32) -> &mut E {
        match self.storage_built_mut() {
            Storage::Linked { edges, .. } => &mut edges[cursor as usize],
            Storage::TwoD { edges, .. } => &mut edges[_v][cursor as usize],
            Storage::Csr(csr) => &mut csr.edges[cursor as usize],
        }
    }

    /// Advance a cursor in `v`'s adjacency list. Returns the next cursor or
    /// `u32::MAX` at the end.
    #[inline]
    pub fn step_edge(&self, _v: usize, cursor: u32) -> u32 {
        match self.storage() {
            Storage::Linked { next, .. } => next[cursor as usize],
            Storage::TwoD { edges, .. } => {
                let nxt = cursor + 1;
                if (nxt as usize) < edges[_v].len() {
                    nxt
                } else {
                    u32::MAX
                }
            }
            Storage::Csr(csr) => {
                let nxt = cursor + 1;
                if nxt < csr.offsets[_v + 1] {
                    nxt
                } else {
                    u32::MAX
                }
            }
        }
    }
}

impl<E: BidirectionalEdgeTrait> Graph<E> {
    pub fn is_tree(&self) -> bool {
        if self.edge_count() + 1 != self.vertex_count() {
            false
        } else {
            self.is_connected()
        }
    }

    pub fn is_forest(&self) -> bool {
        let mut dsu = DSU::new(self.vertex_count());
        for i in 0..self.vertex_count() {
            for e in self.adj(i).iter() {
                if i <= e.to() && !dsu.union(i, e.to()) {
                    return false;
                }
            }
        }
        true
    }

    pub fn is_connected(&self) -> bool {
        let mut dsu = DSU::new(self.vertex_count());
        for i in 0..self.vertex_count() {
            for e in self.adj(i).iter() {
                dsu.union(i, e.to());
            }
        }
        dsu.set_count() == 1
    }
}

/// Immutable view over a vertex's adjacency list.
pub struct AdjView<'a, E: EdgeTrait> {
    inner: AdjViewInner<'a, E>,
}

enum AdjViewInner<'a, E: EdgeTrait> {
    Linked {
        storage: &'a Storage<E>,
        head: u32,
        len: u32,
    },
    /// `base` is the cursor of the first item (0 for TwoD, the row offset for Csr).
    Slice { items: &'a [E], base: u32 },
}

impl<'a, E: EdgeTrait> AdjView<'a, E> {
    pub fn iter(&self) -> AdjIter<'a, E> {
        let inner = match &self.inner {
            AdjViewInner::Linked { storage, head, .. } => AdjIterInner::Linked {
                storage: *storage,
                cur: *head,
            },
            AdjViewInner::Slice { items, .. } => AdjIterInner::Slice(items.iter()),
        };
        AdjIter { inner }
    }

    /// Iterator yielding `(cursor, &edge)`.
    pub fn iter_with_id(&self) -> AdjIterWithId<'a, E> {
        let inner = match &self.inner {
            AdjViewInner::Linked { storage, head, .. } => AdjIterWithIdInner::Linked {
                storage: *storage,
                cur: *head,
            },
            AdjViewInner::Slice { items, base } => AdjIterWithIdInner::Slice {
                iter: items.iter().enumerate(),
                base: *base as usize,
            },
        };
        AdjIterWithId { inner }
    }

    pub fn len(&self) -> usize {
        match &self.inner {
            AdjViewInner::Linked { len, .. } => *len as usize,
            AdjViewInner::Slice { items, .. } => items.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// O(i) walk for Linked; O(1) otherwise.
    pub fn get(&self, i: usize) -> Option<&'a E> {
        match &self.inner {
            AdjViewInner::Linked { .. } => self.iter().nth(i),
            AdjViewInner::Slice { items, .. } => items.get(i),
        }
    }

    pub fn head_id(&self) -> u32 {
        match &self.inner {
            AdjViewInner::Linked { head, .. } => *head,
            AdjViewInner::Slice { items, base } => {
                if items.is_empty() {
                    u32::MAX
                } else {
                    *base
                }
            }
        }
    }
}

impl<'a, E: EdgeTrait> IntoIterator for &AdjView<'a, E> {
    type Item = &'a E;
    type IntoIter = AdjIter<'a, E>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, E: EdgeTrait> IntoIterator for AdjView<'a, E> {
    type Item = &'a E;
    type IntoIter = AdjIter<'a, E>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct AdjIter<'a, E: EdgeTrait> {
    inner: AdjIterInner<'a, E>,
}

enum AdjIterInner<'a, E: EdgeTrait> {
    Linked { storage: &'a Storage<E>, cur: u32 },
    Slice(std::slice::Iter<'a, E>),
}

impl<'a, E: EdgeTrait> Iterator for AdjIter<'a, E> {
    type Item = &'a E;
    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            AdjIterInner::Linked { storage, cur } => {
                if *cur == u32::MAX {
                    return None;
                }
                match storage {
                    Storage::Linked { edges, next, .. } => {
                        let id = *cur as usize;
                        let e = &edges[id];
                        *cur = next[id];
                        Some(e)
                    }
                    _ => unreachable!("AdjIter::Linked never holds other storage"),
                }
            }
            AdjIterInner::Slice(it) => it.next(),
        }
    }
}

pub struct AdjIterWithId<'a, E: EdgeTrait> {
    inner: AdjIterWithIdInner<'a, E>,
}

enum AdjIterWithIdInner<'a, E: EdgeTrait> {
    Linked {
        storage: &'a Storage<E>,
        cur: u32,
    },
    Slice {
        iter: std::iter::Enumerate<std::slice::Iter<'a, E>>,
        base: usize,
    },
}

impl<'a, E: EdgeTrait> Iterator for AdjIterWithId<'a, E> {
    type Item = (usize, &'a E);
    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            AdjIterWithIdInner::Linked { storage, cur } => {
                if *cur == u32::MAX {
                    return None;
                }
                match storage {
                    Storage::Linked { edges, next, .. } => {
                        let id = *cur as usize;
                        let e = &edges[id];
                        *cur = next[id];
                        Some((id, e))
                    }
                    _ => unreachable!("AdjIterWithId::Linked never holds other storage"),
                }
            }
            AdjIterWithIdInner::Slice { iter, base } => iter.next().map(|(i, e)| (*base + i, e)),
        }
    }
}

/// Mutable adjacency view over a vertex's edges. Only `iter_mut` is offered;
/// for `.len()` / `.is_empty()` use the immutable `adj(v)` view instead.
pub struct AdjViewMut<'a, E: EdgeTrait> {
    inner: AdjViewMutInner<'a, E>,
}

enum AdjViewMutInner<'a, E: EdgeTrait> {
    Linked { graph: *mut Graph<E>, head: u32 },
    Slice(&'a mut [E]),
}

// PhantomData isn't strictly necessary here because `Slice` carries the
// lifetime, but the Linked variant needs to tie its raw pointer to `'a`.
impl<'a, E: EdgeTrait> AdjViewMut<'a, E> {
    pub fn iter_mut(&mut self) -> AdjIterMut<'_, E> {
        let inner = match &mut self.inner {
            AdjViewMutInner::Linked { graph, head } => AdjIterMutInner::Linked {
                graph: *graph,
                cur: *head,
                _marker: PhantomData,
            },
            AdjViewMutInner::Slice(s) => AdjIterMutInner::Slice(s.iter_mut()),
        };
        AdjIterMut { inner }
    }
}

pub struct AdjIterMut<'a, E: EdgeTrait> {
    inner: AdjIterMutInner<'a, E>,
}

enum AdjIterMutInner<'a, E: EdgeTrait> {
    Linked {
        graph: *mut Graph<E>,
        cur: u32,
        _marker: PhantomData<&'a mut E>,
    },
    Slice(std::slice::IterMut<'a, E>),
}

impl<'a, E: EdgeTrait> Iterator for AdjIterMut<'a, E> {
    type Item = &'a mut E;
    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.inner {
            AdjIterMutInner::Linked { graph, cur, .. } => {
                if *cur == u32::MAX {
                    return None;
                }
                let id = *cur as usize;
                // SAFETY: we hold an exclusive borrow of the graph for `'a`,
                // and each call advances `cur` along the linked list -- every
                // edge index is visited at most once, so the yielded `&mut E`
                // references do not alias.
                unsafe {
                    match &mut *(**graph).storage.get() {
                        Storage::Linked { edges, next, .. } => {
                            let edges_ptr = edges.as_mut_ptr();
                            let next_ptr = next.as_ptr();
                            *cur = *next_ptr.add(id);
                            Some(&mut *edges_ptr.add(id))
                        }
                        _ => unreachable!("AdjIterMut::Linked never holds other storage"),
                    }
                }
            }
            AdjIterMutInner::Slice(it) => it.next(),
        }
    }
}

macro_rules! with_edges_impl {
    ($edge: ident, $name: ident) => {
        impl Graph<$edge<()>> {
            pub fn $name(n: usize, edges: &[(usize, usize)]) -> Self {
                let mut graph = Self::new_csr(n);
                for &(from, to) in edges {
                    graph.add_edge($edge::new(from, to));
                }
                graph
            }
        }
    };
    ($edge: ident, $name: ident, payload) => {
        impl<P: Clone> Graph<$edge<P>> {
            pub fn $name(n: usize, edges: &[(usize, usize, P)]) -> Self {
                let mut graph = Self::new_csr(n);
                for (from, to, p) in edges.iter() {
                    graph.add_edge($edge::with_payload(*from, *to, p.clone()));
                }
                graph
            }
        }
    };
}

with_edges_impl!(Edge, with_edges);
with_edges_impl!(Edge, with_edges_with_payload, payload);
with_edges_impl!(BiEdge, with_biedges);
with_edges_impl!(BiEdge, with_biedges_with_payload, payload);

impl<W: Copy> Graph<WeightedEdge<W, ()>> {
    /// Builds a directed graph from `(from, to, weight)` triples.
    pub fn with_weighted_edges(n: usize, edges: &[(usize, usize, W)]) -> Self {
        let mut graph = Self::new_csr(n);
        for &(from, to, weight) in edges {
            graph.add_edge(WeightedEdge::new(from, to, weight));
        }
        graph
    }
}

impl<W: Copy> Graph<BiWeightedEdge<W, ()>> {
    /// Builds an undirected graph from `(from, to, weight)` triples.
    pub fn with_bi_weighted_edges(n: usize, edges: &[(usize, usize, W)]) -> Self {
        let mut graph = Self::new_csr(n);
        for &(from, to, weight) in edges {
            graph.add_edge(BiWeightedEdge::new(from, to, weight));
        }
        graph
    }
}

impl Graph<BiEdge<()>> {
    pub fn with_parents(p: &[usize]) -> Self {
        let mut graph = Self::new_csr(p.len() + 1);
        for (i, &parent) in p.iter().enumerate() {
            graph.add_edge(BiEdge::new(parent, i + 1));
        }
        graph
    }
}

pub struct CostAndFlow<C> {
    pub cost: C,
    pub flow: C,
}

#[cfg(test)]
mod weighted_constructor_tests {
    use crate::graph::distances::Distances;
    use crate::graph::edges::edge_trait::EdgeTrait;
    use crate::graph::edges::weighted_edge_trait::WeightedEdgeTrait;
    use crate::graph::minimal_spanning_tree::MinimalSpanningTree;
    use crate::graph::Graph;

    #[test]
    fn directed_weighted_edges() {
        let edges = [(0, 2, 9u32), (1, 2, 2), (0, 1, 6), (0, 1, 3)];
        let graph = Graph::with_weighted_edges(4, &edges);
        assert_eq!(graph.vertex_count(), 4);
        assert_eq!(graph.edge_count(), edges.len());
        let actual: Vec<_> = graph
            .edges()
            .map(|(from, edge)| (from, edge.to(), edge.weight()))
            .collect();
        assert_eq!(actual, [(0, 2, 9), (0, 1, 6), (0, 1, 3), (1, 2, 2)]);
        assert!(graph.adj(3).is_empty());
        assert_eq!(graph.distance(0, 2).map(|(weight, _)| weight), Some(5));
    }

    #[test]
    fn undirected_weighted_edges() {
        let edges = [(2, 0, 9i64), (0, 1, 6), (1, 2, 2), (0, 1, 3), (2, 2, -1)];
        let graph = Graph::with_bi_weighted_edges(3, &edges);
        assert_eq!(graph.vertex_count(), 3);
        assert_eq!(graph.edge_count(), edges.len());
        let actual: Vec<_> = graph
            .edges()
            .map(|(from, edge)| (from, edge.to(), edge.weight()))
            .collect();
        assert_eq!(
            actual,
            [
                (0, 2, 9),
                (0, 1, 6),
                (0, 1, 3),
                (1, 0, 6),
                (1, 2, 2),
                (1, 0, 3),
                (2, 0, 9),
                (2, 1, 2),
                (2, 2, -1),
                (2, 2, -1),
            ]
        );
        assert_eq!(graph.minimal_spanning_tree_weight(), 5);
    }

    #[test]
    fn empty_weighted_edges() {
        let edges: [(usize, usize, &str); 0] = [];
        let directed = Graph::with_weighted_edges(0, &edges);
        assert_eq!(directed.vertex_count(), 0);
        assert_eq!(directed.edge_count(), 0);

        let undirected = Graph::with_bi_weighted_edges(2, &edges);
        assert_eq!(undirected.vertex_count(), 2);
        assert_eq!(undirected.edge_count(), 0);
        assert_eq!(undirected.degrees(), [0, 0]);
    }
}

#[cfg(test)]
mod compact_tests {
    use crate::graph::edges::bi_edge::BiEdge;
    use crate::graph::edges::edge::Edge;
    use crate::graph::edges::edge_trait::EdgeTrait;
    use crate::graph::edges::flow_edge::FlowEdge;
    use crate::graph::edges::flow_edge_trait::FlowEdgeTrait;
    use crate::graph::max_flow::MaxFlow;
    use crate::graph::Graph;
    use crate::misc::random::{Random, RandomTrait};

    /// `(to, payload)` of every entry; the payload is the index of the edge.
    fn snapshot<E: EdgeTrait<Payload = usize>>(g: &Graph<E>) -> Vec<Vec<(usize, usize)>> {
        (0..g.vertex_count())
            .map(|v| g.adj(v).iter().map(|e| (e.to(), *e.payload())).collect())
            .collect()
    }

    #[test]
    fn compact_preserves_order_ids_and_reverse_links() {
        let mut rng = Random::new_with_seed(171);
        for _ in 0..100 {
            let n = rng.gen_range(1..=10usize);
            let m = rng.gen_range(0..=30usize);
            let pairs: Vec<(usize, usize)> = (0..m)
                .map(|_| (rng.gen_range(0..n), rng.gen_range(0..n)))
                .collect();

            let mut plain: Graph<Edge<usize>> = Graph::new_linked(n);
            let mut bi: Graph<BiEdge<usize>> = Graph::new_linked(n);
            let mut flow: Graph<FlowEdge<i64, usize>> = Graph::new_linked(n);
            for (i, &(a, b)) in pairs.iter().enumerate() {
                plain.add_edge(Edge::with_payload(a, b, i));
                bi.add_edge(BiEdge::with_payload(a, b, i));
                flow.add_edge(FlowEdge::with_payload(a, b, rng.gen_range(0..10i64), i));
            }
            let targets =
                |g: &dyn Fn(usize) -> Vec<usize>| -> Vec<Vec<usize>> { (0..n).map(g).collect() };
            let plain_targets =
                |g: &Graph<Edge<usize>>| targets(&|v| g.adj(v).iter().map(|e| e.to()).collect());
            let bi_targets =
                |g: &Graph<BiEdge<usize>>| targets(&|v| g.adj(v).iter().map(|e| e.to()).collect());
            let (sp, sb, sf) = (plain_targets(&plain), bi_targets(&bi), snapshot(&flow));
            let mut reference = flow.clone();
            plain.compact();
            bi.compact();
            flow.compact();
            flow.compact(); // idempotent
            assert_eq!(plain_targets(&plain), sp);
            assert_eq!(bi_targets(&bi), sb);
            assert_eq!(snapshot(&flow), sf);
            assert_eq!(plain.edge_count(), m);
            assert_eq!(bi.edge_count(), m);
            assert_eq!(flow.edge_count(), m);
            // reverse links point back at each other
            for (v, row) in sf.iter().enumerate() {
                for (cursor, e) in flow.adj(v).iter_with_id() {
                    let rev = flow.edge_at(e.to(), e.reverse_id() as u32);
                    assert_eq!(rev.to(), v);
                    assert_eq!(rev.reverse_id(), cursor);
                }
                assert_eq!(flow.degree(v), row.len());
            }
            if n >= 2 {
                // max_flow compacts internally; results and per-edge flows agree
                let mut compacted = flow.clone();
                let expected = reference.max_flow(0, n - 1);
                assert_eq!(compacted.max_flow(0, n - 1), expected);
                let flows = |g: &Graph<FlowEdge<i64, usize>>| -> Vec<Vec<i64>> {
                    (0..n)
                        .map(|v| g.adj(v).iter().map(|e| e.flow(g)).collect())
                        .collect()
                };
                assert_eq!(flows(&compacted), flows(&reference));
            }
            // adding edges after compaction still works
            flow.add_edge(FlowEdge::with_payload(0, n - 1, 5, m));
            assert_eq!(flow.edge_count(), m + 1);
        }
    }

    /// Everything a cursor walk sees must agree with the adjacency iterators.
    fn cursor_walk<E: EdgeTrait<Payload = usize>>(
        g: &Graph<E>,
        v: usize,
    ) -> Vec<(usize, usize, usize)> {
        let mut res = Vec::new();
        let mut cur = g.head_edge(v);
        while cur != u32::MAX {
            let e = g.edge_at(v, cur);
            res.push((cur as usize, e.to(), *e.payload()));
            cur = g.step_edge(v, cur);
        }
        res
    }

    #[test]
    fn csr_storage_agrees_with_the_other_layouts() {
        let mut rng = Random::new_with_seed(2026);
        for round in 0..200 {
            let n = rng.gen_range(1..=12usize);
            let m = rng.gen_range(0..=40usize);
            let pairs: Vec<(usize, usize)> = (0..m)
                .map(|_| (rng.gen_range(0..n), rng.gen_range(0..n)))
                .collect();
            let mut csr: Graph<BiEdge<usize>> = Graph::new(n, m);
            let mut two_d: Graph<BiEdge<usize>> = Graph::new_2d(n);
            let mut flow: Graph<FlowEdge<i64, usize>> = Graph::new_csr(n);
            let mut flow_linked: Graph<FlowEdge<i64, usize>> = Graph::new_linked(n);
            for (i, &(a, b)) in pairs.iter().enumerate() {
                csr.add_edge(BiEdge::with_payload(a, b, i));
                two_d.add_edge(BiEdge::with_payload(a, b, i));
                let c = rng.gen_range(0..10i64);
                flow.add_edge(FlowEdge::with_payload(a, b, c, i));
                flow_linked.add_edge(FlowEdge::with_payload(a, b, c, i));
            }
            assert_eq!(csr.edge_count(), m);
            assert_eq!(csr.vertex_count(), n);
            // same rows, in insertion order, as the dense layout
            assert_eq!(snapshot(&csr), snapshot(&two_d));
            assert_eq!(csr.degrees(), two_d.degrees());
            for v in 0..n {
                assert_eq!(csr.degree(v), csr.adj(v).len());
                let by_cursor = cursor_walk(&csr, v);
                let by_iter: Vec<(usize, usize, usize)> = csr
                    .adj(v)
                    .iter_with_id()
                    .map(|(cursor, e)| (cursor, e.to(), *e.payload()))
                    .collect();
                assert_eq!(by_cursor, by_iter);
                assert_eq!(csr.adj(v).head_id(), csr.head_edge(v));
                for (i, e) in csr.adj(v).iter().enumerate() {
                    assert_eq!(csr.adj(v).get(i).map(|x| x.to()), Some(e.to()));
                }
            }
            // reverse links of flow edges point back, before and after a rebuild
            let check_reverse = |g: &Graph<FlowEdge<i64, usize>>| {
                for v in 0..n {
                    for (cursor, e) in g.adj(v).iter_with_id() {
                        let rev = g.edge_at(e.to(), e.reverse_id() as u32);
                        assert_eq!(rev.to(), v);
                        assert_eq!(rev.reverse_id(), cursor);
                    }
                }
            };
            check_reverse(&flow);
            if n >= 2 {
                let expected = flow_linked.clone().max_flow(0, n - 1);
                assert_eq!(flow.clone().max_flow(0, n - 1), expected);
            }
            // edges added after a read: first a rebuild, then the switch to rows; both keep
            // order, ids, reverse links and the answers
            let extra = rng.gen_range(1..=5usize);
            for step in 0..3 {
                let before = snapshot(&flow);
                let mut added = Vec::new();
                for _ in 0..extra {
                    let (a, b) = (rng.gen_range(0..n), rng.gen_range(0..n));
                    let c = rng.gen_range(0..10i64);
                    let i = flow.edge_count();
                    flow.add_edge(FlowEdge::with_payload(a, b, c, i));
                    flow_linked.add_edge(FlowEdge::with_payload(a, b, c, i));
                    added.push((a, b));
                }
                let after = snapshot(&flow);
                for v in 0..n {
                    assert_eq!(
                        &after[v][..before[v].len()],
                        &before[v][..],
                        "round {} step {}",
                        round,
                        step
                    );
                }
                assert_eq!(flow.edge_count(), flow_linked.edge_count());
                check_reverse(&flow);
                if n >= 2 {
                    let expected = flow_linked.clone().max_flow(0, n - 1);
                    assert_eq!(flow.clone().max_flow(0, n - 1), expected);
                }
                for v in 0..n {
                    let by_cursor = cursor_walk(&flow, v);
                    let by_iter: Vec<(usize, usize, usize)> = flow
                        .adj(v)
                        .iter_with_id()
                        .map(|(cursor, e)| (cursor, e.to(), *e.payload()))
                        .collect();
                    assert_eq!(by_cursor, by_iter);
                }
            }
            // more vertices and edges to them
            flow.add_vertices(2);
            flow_linked.add_vertices(2);
            assert_eq!(flow.vertex_count(), n + 2);
            let i = flow.edge_count();
            flow.add_edge(FlowEdge::with_payload(0, n + 1, 3, i));
            flow_linked.add_edge(FlowEdge::with_payload(0, n + 1, 3, i));
            assert_eq!(flow.adj(n + 1).len(), 1);
            check_reverse(&flow);
            assert_eq!(
                flow.clone().max_flow(0, n + 1),
                flow_linked.clone().max_flow(0, n + 1)
            );
            // clearing starts over
            csr.clear();
            assert_eq!(csr.edge_count(), 0);
            assert!((0..n).all(|v| csr.adj(v).is_empty()));
            csr.add_edge(BiEdge::with_payload(0, n - 1, 0));
            assert_eq!(csr.adj(n - 1).len(), if n == 1 { 2 } else { 1 });
        }
    }

    #[test]
    fn compact_turns_rows_into_csr_too() {
        let mut g: Graph<BiEdge<usize>> = Graph::new_2d(4);
        for (i, &(a, b)) in [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)].iter().enumerate() {
            g.add_edge(BiEdge::with_payload(a, b, i));
        }
        let before = snapshot(&g);
        g.compact();
        assert_eq!(snapshot(&g), before);
        assert_eq!(g.edge_count(), 5);
        assert_eq!(cursor_walk(&g, 0).len(), 3);
        let mut f: Graph<FlowEdge<i64, ()>> = Graph::new_2d(3);
        f.add_edge(FlowEdge::new(0, 1, 4));
        f.add_edge(FlowEdge::new(1, 2, 2));
        f.add_edge(FlowEdge::new(0, 2, 1));
        f.compact();
        for v in 0..3 {
            for (cursor, e) in f.adj(v).iter_with_id() {
                let rev = f.edge_at(e.to(), e.reverse_id() as u32);
                assert_eq!((rev.to(), rev.reverse_id()), (v, cursor));
            }
        }
        assert_eq!(f.max_flow(0, 2), 3);
    }
}

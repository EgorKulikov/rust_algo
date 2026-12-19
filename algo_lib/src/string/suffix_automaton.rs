use crate::collections::fx_hash_map::FxHashMap;
use std::collections::btree_map::Entry as BTreeEntry;
use std::collections::hash_map::Entry as HashEntry;
use std::collections::BTreeMap;
use std::hash::Hash;
use std::num::NonZeroU32;

pub trait EdgeMap: Clone {
    type Key: Copy;
    fn new() -> Self;
    fn get(&self, key: &Self::Key) -> Option<usize>;
    fn contains_key(&self, key: &Self::Key) -> bool;
    fn insert(&mut self, key: Self::Key, value: usize);
    /// Inserts unless the key is present; whether it did. One lookup where
    /// `contains_key` plus `insert` would be two.
    fn insert_if_absent(&mut self, key: Self::Key, value: usize) -> bool {
        if self.contains_key(&key) {
            false
        } else {
            self.insert(key, value);
            true
        }
    }
    /// Replaces the value `old` under `key` by `new`; whether `key` held `old`.
    fn replace(&mut self, key: Self::Key, old: usize, new: usize) -> bool {
        if self.get(&key) == Some(old) {
            self.insert(key, new);
            true
        } else {
            false
        }
    }
    fn iter(&self) -> impl Iterator<Item = (Self::Key, usize)> + '_;
}

macro_rules! edge_map_impl {
    ($map: ident, $entry: ident, [$($bound: tt)+], $new: expr) => {
        impl<T: $($bound)+ + Copy> EdgeMap for $map<T, usize> {
            type Key = T;
            fn new() -> Self {
                $new
            }
            fn get(&self, key: &T) -> Option<usize> {
                $map::get(self, key).copied()
            }
            fn contains_key(&self, key: &T) -> bool {
                $map::contains_key(self, key)
            }
            fn insert(&mut self, key: T, value: usize) {
                $map::insert(self, key, value);
            }
            fn insert_if_absent(&mut self, key: T, value: usize) -> bool {
                match self.entry(key) {
                    $entry::Vacant(e) => {
                        e.insert(value);
                        true
                    }
                    $entry::Occupied(_) => false,
                }
            }
            fn replace(&mut self, key: T, old: usize, new: usize) -> bool {
                match $map::get_mut(self, &key) {
                    Some(v) if *v == old => {
                        *v = new;
                        true
                    }
                    _ => false,
                }
            }
            fn iter(&self) -> impl Iterator<Item = (T, usize)> + '_ {
                $map::iter(self).map(|(&k, &v)| (k, v))
            }
        }
    };
}

edge_map_impl!(BTreeMap, BTreeEntry, [Ord], BTreeMap::new());
edge_map_impl!(FxHashMap, HashEntry, [Hash + Eq], FxHashMap::default());

pub type SuffixAutomatonTree<T> = SuffixAutomaton<BTreeMap<T, usize>>;
pub type SuffixAutomatonHash<T> = SuffixAutomaton<FxHashMap<T, usize>>;

/// Edges in an array indexed by `key - BASE`, for keys in `BASE..BASE + K`: the
/// fastest map for a small alphabet, at `4 * K` bytes per state. Keys outside
/// the range panic. No edge ever leads to the root, so a state number fits a
/// `NonZeroU32` and `None` costs nothing.
#[derive(Clone)]
pub struct ArrayEdges<const K: usize, const BASE: u8 = 0>([Option<NonZeroU32>; K]);

#[inline]
fn state(v: usize) -> Option<NonZeroU32> {
    debug_assert!(v != 0, "no edge leads to the root");
    NonZeroU32::new(v as u32)
}

impl<const K: usize, const BASE: u8> EdgeMap for ArrayEdges<K, BASE> {
    type Key = u8;

    fn new() -> Self {
        Self([None; K])
    }

    fn get(&self, key: &u8) -> Option<usize> {
        self.0[(*key - BASE) as usize].map(|v| v.get() as usize)
    }

    fn contains_key(&self, key: &u8) -> bool {
        self.0[(*key - BASE) as usize].is_some()
    }

    fn insert(&mut self, key: u8, value: usize) {
        self.0[(key - BASE) as usize] = state(value);
    }

    fn insert_if_absent(&mut self, key: u8, value: usize) -> bool {
        let slot = &mut self.0[(key - BASE) as usize];
        if slot.is_none() {
            *slot = state(value);
            true
        } else {
            false
        }
    }

    fn replace(&mut self, key: u8, old: usize, new: usize) -> bool {
        let slot = &mut self.0[(key - BASE) as usize];
        if *slot == state(old) {
            *slot = state(new);
            true
        } else {
            false
        }
    }

    fn iter(&self) -> impl Iterator<Item = (u8, usize)> + '_ {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(k, v)| v.map(|v| (k as u8 + BASE, v.get() as usize)))
    }
}

/// Over an alphabet of `K` bytes starting at `BASE`: `SuffixAutomatonArray<26, b'a'>`
/// for lowercase letters.
pub type SuffixAutomatonArray<const K: usize, const BASE: u8 = 0> =
    SuffixAutomaton<ArrayEdges<K, BASE>>;

/// Edges of a state: up to `N` of them in a sorted array inside the state,
/// and in a dense array of `K` slots from the `N + 1`-st on. Keys are indices
/// in `0..K`, hence the conversions from and to `usize`; edges iterate in key
/// order in both representations.
///
/// Most states of a suffix automaton have one or two edges, so the inline
/// array serves nearly all of them without touching the heap, and the few hub
/// states that collect many edges get constant-time lookups. Measured on 1e6
/// random symbols against `BTreeMap` edges: 3 to 5 times faster to build at a
/// quarter of the memory, for alphabets from 2 to 2048 symbols with `N` of 4
/// or 8; it also matches [`ArrayEdges`] at 26 symbols with a quarter of its
/// memory. A dense state costs `4 * K` bytes, so for alphabets in the tens of
/// thousands either `N` must be large or the memory of the dense states adds
/// up.
#[derive(Clone)]
pub enum HybridEdges<T, const K: usize, const N: usize> {
    Few {
        len: u8,
        keys: [T; N],
        vals: [u32; N],
    },
    Many(Vec<Option<NonZeroU32>>),
}

impl<T: Copy + Ord + Default + TryFrom<usize>, const K: usize, const N: usize> HybridEdges<T, K, N>
where
    usize: TryFrom<T>,
{
    const N_FITS_A_BYTE: () = assert!(N <= u8::MAX as usize, "at most 255 inline edges");

    fn index(key: T) -> usize {
        usize::try_from(key).ok().expect("key out of range")
    }

    /// Where `key` is stored, if it is: an inline value, or a dense slot.
    fn slot(&mut self, key: T) -> Option<&mut u32> {
        match self {
            Self::Few { len, keys, vals } => keys[..*len as usize]
                .iter()
                .position(|k| *k == key)
                .map(|i| &mut vals[i]),
            Self::Many(_) => None,
        }
    }

    /// Adds `key`, known to be absent: into the inline array while it has room,
    /// else into a fresh dense array.
    fn insert_new(&mut self, key: T, value: usize) {
        match self {
            Self::Few { len, keys, vals } => {
                let n = *len as usize;
                if n < N {
                    let pos = keys[..n].iter().position(|k| *k > key).unwrap_or(n);
                    keys.copy_within(pos..n, pos + 1);
                    vals.copy_within(pos..n, pos + 1);
                    keys[pos] = key;
                    vals[pos] = value as u32;
                    *len += 1;
                } else {
                    let mut dense = vec![None; K];
                    for (k, v) in keys.iter().zip(vals.iter()) {
                        dense[Self::index(*k)] = state(*v as usize);
                    }
                    dense[Self::index(key)] = state(value);
                    *self = Self::Many(dense);
                }
            }
            Self::Many(dense) => dense[Self::index(key)] = state(value),
        }
    }
}

impl<T: Copy + Ord + Default + TryFrom<usize>, const K: usize, const N: usize> EdgeMap
    for HybridEdges<T, K, N>
where
    usize: TryFrom<T>,
{
    type Key = T;

    fn new() -> Self {
        #[allow(clippy::let_unit_value)]
        let _ = Self::N_FITS_A_BYTE;
        Self::Few {
            len: 0,
            keys: [T::default(); N],
            vals: [0; N],
        }
    }

    fn get(&self, key: &T) -> Option<usize> {
        match self {
            Self::Few { len, keys, vals } => keys[..*len as usize]
                .iter()
                .position(|k| k == key)
                .map(|i| vals[i] as usize),
            Self::Many(dense) => dense[Self::index(*key)].map(|v| v.get() as usize),
        }
    }

    fn contains_key(&self, key: &T) -> bool {
        self.get(key).is_some()
    }

    fn insert(&mut self, key: T, value: usize) {
        if let Self::Many(dense) = self {
            dense[Self::index(key)] = state(value);
        } else if let Some(v) = self.slot(key) {
            *v = value as u32;
        } else {
            self.insert_new(key, value);
        }
    }

    fn insert_if_absent(&mut self, key: T, value: usize) -> bool {
        if let Self::Many(dense) = self {
            let slot = &mut dense[Self::index(key)];
            if slot.is_none() {
                *slot = state(value);
                return true;
            }
            return false;
        }
        if self.slot(key).is_some() {
            false
        } else {
            self.insert_new(key, value);
            true
        }
    }

    fn replace(&mut self, key: T, old: usize, new: usize) -> bool {
        if let Self::Many(dense) = self {
            let slot = &mut dense[Self::index(key)];
            if *slot == state(old) {
                *slot = state(new);
                return true;
            }
            return false;
        }
        match self.slot(key) {
            Some(v) if *v as usize == old => {
                *v = new as u32;
                true
            }
            _ => false,
        }
    }

    fn iter(&self) -> impl Iterator<Item = (T, usize)> + '_ {
        match self {
            Self::Few { len, keys, vals } => {
                HybridIter::Few(keys[..*len as usize].iter().zip(vals.iter()))
            }
            Self::Many(dense) => HybridIter::Many(dense.iter().enumerate()),
        }
    }
}

enum HybridIter<'a, T> {
    Few(std::iter::Zip<std::slice::Iter<'a, T>, std::slice::Iter<'a, u32>>),
    Many(std::iter::Enumerate<std::slice::Iter<'a, Option<NonZeroU32>>>),
}

impl<T: Copy + TryFrom<usize>> Iterator for HybridIter<'_, T> {
    type Item = (T, usize);

    fn next(&mut self) -> Option<(T, usize)> {
        match self {
            Self::Few(iter) => iter.next().map(|(&k, &v)| (k, v as usize)),
            Self::Many(iter) => {
                iter.find_map(|(i, v)| v.map(|v| (T::try_from(i).ok().unwrap(), v.get() as usize)))
            }
        }
    }
}

/// Over keys in `0..K` with `N` inline edges per state, see [`HybridEdges`].
pub type SuffixAutomatonHybrid<T, const K: usize, const N: usize> =
    SuffixAutomaton<HybridEdges<T, K, N>>;

/// Suffix automaton of a sequence; states are numbered from 0 (the root) in
/// order of creation. Lengths and links are kept apart from the edge maps so
/// that walking suffix links touches little memory.
pub struct SuffixAutomaton<M: EdgeMap> {
    len: Vec<i32>,
    link: Vec<i32>,
    next: Vec<M>,
    last: usize,
}

impl<M: EdgeMap> SuffixAutomaton<M> {
    pub fn new(s: &[M::Key]) -> Self {
        let cap = 2 * s.len() + 1;
        let mut sa = Self {
            len: Vec::with_capacity(cap),
            link: Vec::with_capacity(cap),
            next: Vec::with_capacity(cap),
            last: 0,
        };
        sa.push_state(0, -1, M::new());
        for &c in s {
            sa.extend(c);
        }
        sa
    }

    fn push_state(&mut self, len: i32, link: i32, next: M) -> usize {
        self.len.push(len);
        self.link.push(link);
        self.next.push(next);
        self.len.len() - 1
    }

    pub fn extend(&mut self, c: M::Key) {
        let cur = self.push_state(self.len[self.last] + 1, -1, M::new());
        let mut p = self.last as i32;
        while p != -1 && self.next[p as usize].insert_if_absent(c, cur) {
            p = self.link[p as usize];
        }
        if p == -1 {
            self.link[cur] = 0;
        } else {
            let q = self.next[p as usize].get(&c).unwrap();
            if self.len[p as usize] + 1 == self.len[q] {
                self.link[cur] = q as i32;
            } else {
                let clone =
                    self.push_state(self.len[p as usize] + 1, self.link[q], self.next[q].clone());
                while p != -1 && self.next[p as usize].replace(c, q, clone) {
                    p = self.link[p as usize];
                }
                self.link[q] = clone as i32;
                self.link[cur] = clone as i32;
            }
        }
        self.last = cur;
    }

    pub fn state_count(&self) -> usize {
        self.len.len()
    }

    pub fn state_len(&self, state: usize) -> i32 {
        self.len[state]
    }

    pub fn state_link(&self, state: usize) -> Option<usize> {
        let link = self.link[state];
        if link == -1 {
            None
        } else {
            Some(link as usize)
        }
    }

    pub fn state_next(&self, state: usize, c: M::Key) -> Option<usize> {
        self.next[state].get(&c)
    }

    pub fn state_edges(&self, state: usize) -> impl Iterator<Item = (M::Key, usize)> + '_ {
        self.next[state].iter()
    }

    /// The states in an order in which every edge goes forward and every suffix
    /// link backward: by length, the root first. A counting sort, so linear.
    pub fn topological_order(&self) -> Vec<usize> {
        let n = self.state_count();
        // the last state has the greatest length, that of the whole sequence
        let max_len = self.len[self.last] as usize;
        let mut start = vec![0; max_len + 2];
        for &l in &self.len {
            start[l as usize + 1] += 1;
        }
        for i in 1..start.len() {
            start[i] += start[i - 1];
        }
        let mut order = vec![0; n];
        for v in 0..n {
            let slot = &mut start[self.len[v] as usize];
            order[*slot] = v;
            *slot += 1;
        }
        order
    }

    /// The weight of a state: its length minus its link's, 0 for the root.
    /// That is the number of distinct strings the state stands for, and the
    /// weights sum to `distinct_substrings`.
    pub fn weight(&self, state: usize) -> usize {
        match self.link[state] {
            -1 => 0,
            link => (self.len[state] - self.len[link as usize]) as usize,
        }
    }

    /// The same as [`Self::weight`].
    pub fn num_substrings(&self, state: usize) -> usize {
        self.weight(state)
    }

    pub fn distinct_substrings(&self) -> usize {
        (1..self.state_count()).map(|i| self.weight(i)).sum()
    }

    pub fn contains(&self, pattern: &[M::Key]) -> bool {
        let mut v = 0;
        for &c in pattern {
            match self.next[v].get(&c) {
                Some(next) => v = next,
                None => return false,
            }
        }
        true
    }

    pub fn terminal(&self) -> Vec<bool> {
        let mut res = vec![false; self.state_count()];
        let mut v = self.last as i32;
        while v != -1 {
            res[v as usize] = true;
            v = self.link[v as usize];
        }
        res
    }

    pub fn end_state(&self) -> usize {
        self.last
    }
}

#[cfg(test)]
mod test {
    use super::{SuffixAutomatonHash, SuffixAutomatonTree};

    #[test]
    fn distinct_substrings_ababa() {
        let sa = SuffixAutomatonTree::new(b"ABABA");
        assert_eq!(sa.distinct_substrings(), 9);
    }

    #[test]
    fn distinct_substrings_ccccc() {
        let sa = SuffixAutomatonTree::new(b"CCCCC");
        assert_eq!(sa.distinct_substrings(), 5);
    }

    #[test]
    fn distinct_substrings_empty() {
        let sa = SuffixAutomatonTree::new(b"");
        assert_eq!(sa.distinct_substrings(), 0);
    }

    #[test]
    fn distinct_substrings_single() {
        let sa = SuffixAutomatonTree::new(b"x");
        assert_eq!(sa.distinct_substrings(), 1);
    }

    #[test]
    fn contains_found() {
        let sa = SuffixAutomatonTree::new(b"abracadabra");
        assert!(sa.contains(b"abra"));
        assert!(sa.contains(b"cad"));
        assert!(sa.contains(b"a"));
        assert!(sa.contains(b"abracadabra"));
    }

    #[test]
    fn contains_not_found() {
        let sa = SuffixAutomatonTree::new(b"abracadabra");
        assert!(!sa.contains(b"xyz"));
        assert!(!sa.contains(b"abracadabrab"));
        assert!(!sa.contains(b"dd"));
    }

    #[test]
    fn contains_empty_pattern() {
        let sa = SuffixAutomatonTree::new(b"hello");
        assert!(sa.contains(b""));
    }

    #[test]
    fn state_count_bound() {
        let s = b"abcdefghij";
        let sa = SuffixAutomatonTree::new(s);
        assert!(sa.state_count() <= 2 * s.len());
    }

    #[test]
    fn state_edges_root() {
        let sa = SuffixAutomatonTree::new(b"abc");
        let edges: Vec<_> = sa.state_edges(0).collect();
        assert_eq!(edges.len(), 3);
        assert_eq!(edges[0].0, b'a');
        assert_eq!(edges[1].0, b'b');
        assert_eq!(edges[2].0, b'c');
    }

    #[test]
    fn terminal_states() {
        let sa = SuffixAutomatonTree::new(b"abc");
        let term = sa.terminal();
        assert!(term[0]);
        let mut v = 0;
        for &c in b"abc" {
            v = sa.state_next(v, c).unwrap();
        }
        assert!(term[v]);
        let mut v = 0;
        for &c in b"bc" {
            v = sa.state_next(v, c).unwrap();
        }
        assert!(term[v]);
        let mut v = 0;
        for &c in b"ab" {
            v = sa.state_next(v, c).unwrap();
        }
        assert!(!term[v]);
    }

    #[test]
    fn distinct_substrings_abcabc() {
        let sa = SuffixAutomatonTree::new(b"abcabc");
        assert_eq!(sa.distinct_substrings(), 15);
    }

    #[test]
    fn array_variant_matches_the_tree() {
        use super::SuffixAutomatonArray;
        use crate::misc::random::{Random, RandomTrait};
        let mut rng = Random::new_with_seed(5);
        for _ in 0..200 {
            let n = rng.gen_range(0..40usize);
            let k = rng.gen_range(1..=4usize);
            let s: Vec<u8> = (0..n).map(|_| b'a' + rng.gen_range(0..k) as u8).collect();
            let tree = SuffixAutomatonTree::new(&s);
            let array = SuffixAutomatonArray::<4, b'a'>::new(&s);
            assert_eq!(array.distinct_substrings(), tree.distinct_substrings());
            assert_eq!(array.state_count(), tree.state_count());
            for _ in 0..10 {
                let m = rng.gen_range(0..=6usize);
                let p: Vec<u8> = (0..m).map(|_| b'a' + rng.gen_range(0..k) as u8).collect();
                assert_eq!(array.contains(&p), tree.contains(&p), "{s:?} {p:?}");
            }
            for v in 0..tree.state_count() {
                let mut a: Vec<_> = array.state_edges(v).collect();
                let mut t: Vec<_> = tree.state_edges(v).collect();
                a.sort_unstable();
                t.sort_unstable();
                assert_eq!(a, t);
                assert_eq!(array.state_len(v), tree.state_len(v));
                assert_eq!(array.state_link(v), tree.state_link(v));
            }
        }
    }

    #[test]
    fn hybrid_matches_the_tree() {
        use super::SuffixAutomatonHybrid;
        use crate::misc::random::{Random, RandomTrait};
        let mut rng = Random::new_with_seed(9);
        for _ in 0..300 {
            let n = rng.gen_range(0..60usize);
            let k = rng.gen_range(1..=7usize);
            let s: Vec<u16> = (0..n).map(|_| rng.gen_range(0..k) as u16).collect();
            let tree = SuffixAutomatonTree::new(&s);
            // three inline edges, dense from the fourth: both representations and the move
            let hybrid = SuffixAutomatonHybrid::<u16, 7, 3>::new(&s);
            assert_eq!(hybrid.distinct_substrings(), tree.distinct_substrings());
            assert_eq!(hybrid.state_count(), tree.state_count());
            for v in 0..tree.state_count() {
                let h: Vec<_> = hybrid.state_edges(v).collect();
                let t: Vec<_> = tree.state_edges(v).collect();
                assert_eq!(h, t, "{s:?} state {v}");
                assert_eq!(hybrid.state_link(v), tree.state_link(v));
            }
            for _ in 0..10 {
                let m = rng.gen_range(0..=6usize);
                let p: Vec<u16> = (0..m).map(|_| rng.gen_range(0..k) as u16).collect();
                assert_eq!(hybrid.contains(&p), tree.contains(&p));
            }
        }
    }

    #[test]
    fn topological_order_and_weight() {
        use crate::misc::random::{Random, RandomTrait};
        let mut rng = Random::new_with_seed(13);
        for _ in 0..200 {
            let n = rng.gen_range(0..50usize);
            let k = rng.gen_range(1..=3usize);
            let s: Vec<u8> = (0..n).map(|_| b'a' + rng.gen_range(0..k) as u8).collect();
            let sa = SuffixAutomatonTree::new(&s);
            let order = sa.topological_order();
            let mut pos = vec![usize::MAX; sa.state_count()];
            for (i, &v) in order.iter().enumerate() {
                assert_eq!(pos[v], usize::MAX, "state {v} listed twice");
                pos[v] = i;
            }
            assert_eq!(order[0], 0);
            for v in 0..sa.state_count() {
                assert_ne!(pos[v], usize::MAX, "state {v} missing");
                for (_, u) in sa.state_edges(v) {
                    assert!(pos[v] < pos[u], "edge {v} -> {u} goes backward");
                }
                if let Some(link) = sa.state_link(v) {
                    assert!(pos[link] < pos[v], "link {v} -> {link} goes forward");
                }
            }
            assert_eq!(sa.weight(0), 0);
            let total: usize = (0..sa.state_count()).map(|v| sa.weight(v)).sum();
            assert_eq!(total, sa.distinct_substrings());
            for v in 1..sa.state_count() {
                let link = sa.state_link(v).unwrap();
                assert_eq!(
                    sa.weight(v),
                    (sa.state_len(v) - sa.state_len(link)) as usize
                );
            }
        }
    }

    #[test]
    fn hash_map_variant() {
        let sa = SuffixAutomatonHash::new(b"ABABA");
        assert_eq!(sa.distinct_substrings(), 9);
        assert!(sa.contains(b"ABA"));
        assert!(!sa.contains(b"CC"));
    }
}

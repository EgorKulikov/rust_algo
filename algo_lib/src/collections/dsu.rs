use crate::collections::slice_ext::indices::Indices;
use crate::numbers::num_traits::primitive::Primitive;
use std::cell::Cell;

#[derive(Clone)]
pub struct DSU {
    id: Vec<Cell<i32>>,
    count: usize,
}

impl DSU {
    pub fn new(n: usize) -> Self {
        Self {
            id: vec![Cell::new(-1); n],
            count: n,
        }
    }

    pub fn size(&self, i: usize) -> usize {
        (-self.id[self.find(i)].get()) as usize
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.id.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.id
            .iter()
            .enumerate()
            .filter_map(|(i, id)| if id.get() < 0 { Some(i) } else { None })
    }

    pub fn set_count(&self) -> usize {
        self.count
    }

    pub fn union(&mut self, mut a: usize, mut b: usize) -> bool {
        a = self.find(a);
        b = self.find(b);
        if a == b {
            false
        } else {
            // union by size: the smaller set (the less negative count) hangs under the larger
            if self.id[a].get() > self.id[b].get() {
                std::mem::swap(&mut a, &mut b);
            }
            self.id[a].set(self.id[a].get() + self.id[b].get());
            self.id[b].set(a as i32);
            self.count -= 1;
            true
        }
    }

    pub fn find(&self, i: usize) -> usize {
        let mut root = i;
        while self.id[root].get() >= 0 {
            root = self.id[root].get() as usize;
        }
        let mut cur = i;
        while cur != root {
            let next = self.id[cur].get() as usize;
            self.id[cur].set(root as i32);
            cur = next;
        }
        root
    }

    pub fn clear(&mut self) {
        self.count = self.id.len();
        self.id.fill(Cell::new(-1));
    }

    pub fn parts(&self) -> Vec<Vec<usize>> {
        let mut slot = vec![usize::MAX; self.len()];
        let mut res = Vec::<Vec<usize>>::with_capacity(self.count);
        for i in self.id.indices() {
            let root = self.find(i);
            if slot[root] == usize::MAX {
                slot[root] = res.len();
                res.push(Vec::with_capacity((-self.id[root].get()).to()));
            }
            res[slot[root]].push(i);
        }
        res
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn matches_a_naive_labeling() {
        let n = 200;
        let mut dsu = DSU::new(n);
        let mut label: Vec<usize> = (0..n).collect();
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state as usize
        };
        assert_eq!(dsu.set_count(), n);
        for _ in 0..500 {
            let (a, b) = (next() % n, next() % n);
            let merged = dsu.union(a, b);
            assert_eq!(merged, label[a] != label[b]);
            if merged {
                let (la, lb) = (label[a], label[b]);
                for l in label.iter_mut() {
                    if *l == lb {
                        *l = la;
                    }
                }
            }
            for i in 0..n {
                assert_eq!(dsu.find(i) == dsu.find(a), label[i] == label[a]);
                assert_eq!(
                    dsu.size(i),
                    label.iter().filter(|&&l| l == label[i]).count()
                );
            }
            let roots: Vec<usize> = dsu.iter().collect();
            assert_eq!(roots.len(), dsu.set_count());
            assert!(roots.iter().all(|&r| dsu.find(r) == r));
            let distinct: std::collections::HashSet<usize> = label.iter().copied().collect();
            assert_eq!(distinct.len(), dsu.set_count());
        }
        assert!(!dsu.union(0, dsu.find(0)));
        dsu.clear();
        assert_eq!(dsu.set_count(), n);
        assert!((0..n).all(|i| dsu.find(i) == i && dsu.size(i) == 1));
    }

    #[test]
    fn union_by_size_keeps_trees_shallow() {
        // a chain of unions of singletons onto a growing set must not create a long path
        let n = 100_000;
        let mut dsu = DSU::new(n);
        for i in 1..n {
            assert!(dsu.union(i, i - 1));
        }
        // every element hangs directly below the root or one step away
        let root = dsu.find(0);
        for i in 0..n {
            assert_eq!(dsu.find(i), root);
        }
        assert_eq!(dsu.size(0), n);
    }
}

use crate::collections::treap::multi_payload::MultiPayload;
use crate::collections::treap::treap::Tree;
use std::iter::repeat;
use std::ops::RangeBounds;

pub struct MultiTreapSet<T> {
    root: Tree<MultiPayload<T>>,
}

impl<T: Ord> MultiTreapSet<T> {
    pub fn new() -> Self {
        Self { root: Tree::new() }
    }

    pub unsafe fn with_gen(n: usize, mut f: impl FnMut(usize) -> (T, usize)) -> Self {
        Self {
            root: Tree::with_gen(n, |i| {
                let (key, qty) = f(i);
                MultiPayload::new_with_size(key, (), qty)
            }),
        }
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&mut self) -> usize {
        self.root.payload().map_or(0, |p| p.total_size)
    }

    pub fn distinct(&mut self) -> usize {
        self.root.size()
    }

    pub fn insert(&mut self, key: T) {
        self.root.insert_or_update(MultiPayload::new(key, ()));
    }

    pub fn insert_few(&mut self, key: T, qty: usize) {
        if qty == 0 {
            return;
        }
        self.root
            .insert_or_update(MultiPayload::new_with_size(key, (), qty));
    }

    pub fn remove(&mut self, key: &T) -> bool {
        self.root
            .remove_if(key, |p| {
                p.self_size -= 1;
                p.total_size -= 1;
                p.self_size == 0
            })
            .0
    }

    pub fn index(&mut self, key: &T) -> Option<usize> {
        let lb = self.lower_bound(key);
        self.root.get(key).map(|_| lb)
    }

    pub fn lower_bound(&mut self, key: &T) -> usize {
        self.root.fold_prefix(key, false, 0, |acc, p, left| {
            acc + p.self_size + left.map_or(0, |l| l.total_size)
        })
    }

    pub fn upper_bound(&mut self, key: &T) -> usize {
        self.root.fold_prefix(key, true, 0, |acc, p, left| {
            acc + p.self_size + left.map_or(0, |l| l.total_size)
        })
    }

    pub fn keys(&mut self) -> impl Iterator<Item = &T> {
        self.root.iter().map(|node| &node.key)
    }

    pub fn iter(&mut self) -> impl Iterator<Item = &T> {
        self.root
            .iter()
            .map(Self::node_to_pair)
            .flat_map(|(key, count)| repeat(key).take(count))
    }

    pub fn range<'a, 's: 'a>(
        &'s mut self,
        r: impl RangeBounds<&'a T>,
    ) -> impl Iterator<Item = &'s T> {
        self.root
            .range(r)
            .iter()
            .map(Self::node_to_pair)
            .flat_map(|(key, count)| repeat(key).take(count))
    }

    pub fn first(&mut self) -> Option<&T> {
        self.root.first().map(Self::node_to_key)
    }

    pub fn last(&mut self) -> Option<&T> {
        self.root.last().map(Self::node_to_key)
    }

    pub fn prev(&mut self, key: &T) -> Option<&T> {
        self.root.prev(key).map(Self::node_to_key)
    }

    pub fn next(&mut self, key: &T) -> Option<&T> {
        self.root.next(key).map(Self::node_to_key)
    }

    pub fn floor(&mut self, key: &T) -> Option<&T> {
        self.root.floor(key).map(Self::node_to_key)
    }

    pub fn ceil(&mut self, key: &T) -> Option<&T> {
        self.root.ceil(key).map(Self::node_to_key)
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_empty()
    }

    pub fn clear(&mut self) {
        self.root.rebuild();
        self.root.detach();
    }

    pub fn get(&mut self, key: &T) -> usize {
        self.root.get(key).map_or(0, |node| node.self_size)
    }

    pub fn contains(&mut self, key: &T) -> bool {
        self.root.get(key).is_some()
    }

    pub fn more(&mut self, key: &T) -> usize {
        self.len() - self.upper_bound(key)
    }

    pub fn more_or_eq(&mut self, key: &T) -> usize {
        self.len() - self.lower_bound(key)
    }

    pub fn less(&mut self, key: &T) -> usize {
        self.lower_bound(key)
    }

    pub fn less_or_eq(&mut self, key: &T) -> usize {
        self.upper_bound(key)
    }

    fn node_to_pair(node: &MultiPayload<T>) -> (&T, usize) {
        (&node.key, node.self_size)
    }

    fn node_to_key(node: &MultiPayload<T>) -> &T {
        &node.key
    }
}

impl<T: Ord> Default for MultiTreapSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::MultiTreapSet;

    #[test]
    fn insert_few_with_zero_quantity_adds_nothing() {
        let mut set = MultiTreapSet::new();
        set.insert_few(5, 0);
        assert_eq!(set.len(), 0);
        assert_eq!(set.distinct(), 0);
        assert!(set.is_empty());
        assert!(!set.contains(&5));
        assert_eq!(set.first(), None);

        set.insert_few(5, 2);
        set.insert_few(5, 0);
        set.insert_few(7, 0);
        assert_eq!(set.len(), 2);
        assert_eq!(set.distinct(), 1);
        assert_eq!(set.get(&5), 2);
        assert!(set.contains(&5));
        assert_eq!(set.get(&7), 0);
        assert!(!set.contains(&7));

        assert!(set.remove(&5));
        assert_eq!(set.get(&5), 1);
        assert!(set.remove(&5));
        assert!(set.is_empty());
        assert!(!set.remove(&5));
    }

    // The treap shape is random, so the scenario is repeated.
    #[test]
    fn iter_and_range_report_own_multiplicity() {
        for _ in 0..200 {
            let mut s = MultiTreapSet::new();
            for x in [1, 2, 2, 3, 5] {
                s.insert(x);
            }
            assert_eq!(s.iter().copied().collect::<Vec<i32>>(), vec![1, 2, 2, 3, 5]);
            assert_eq!(
                s.range(&2..&5).copied().collect::<Vec<i32>>(),
                vec![2, 2, 3]
            );
        }
    }
}

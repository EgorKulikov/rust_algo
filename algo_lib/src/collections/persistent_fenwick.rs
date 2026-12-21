use crate::collections::min_max::MinimMaxim;
use crate::collections::slice_ext::bounds::Bounds;
use crate::collections::slice_ext::indices::Indices;
use crate::numbers::num_traits::algebra::AdditionMonoidWithSub;
use std::cmp::Ordering;

/// A partially persistent Fenwick tree that supports queries at earlier epochs.
///
/// The base, update and query epochs must be mutually comparable, and queries
/// must use epochs at or after the base. Each updated node requires an epoch at
/// least as large as the latest epoch in its history (initially the base epoch).
/// Updates at the same epoch are allowed. Globally nondecreasing update epochs
/// starting at or after the base satisfy this requirement.
#[derive(Clone)]
pub struct PersistentFenwickTree<T, E> {
    base: E,
    value: Vec<Vec<Value<T, E>>>,
}

#[derive(Clone)]
struct Value<T, E> {
    epoch: E,
    value: T,
}

impl<T, E: PartialEq> PartialEq<Self> for Value<T, E> {
    fn eq(&self, other: &Self) -> bool {
        self.epoch.eq(&other.epoch)
    }
}

impl<T, E: PartialOrd> PartialOrd for Value<T, E> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.epoch.partial_cmp(&other.epoch)
    }
}

impl<T: AdditionMonoidWithSub + Copy, E: PartialOrd + Copy> PersistentFenwickTree<T, E> {
    pub fn new(size: usize, base: E) -> Self {
        Self {
            base,
            value: vec![
                vec![Value {
                    value: T::zero(),
                    epoch: base
                }];
                size
            ],
        }
    }

    pub fn get_to(&self, mut to: usize, epoch: E) -> T {
        if epoch < self.base {
            panic!("Queried epoch before base");
        }
        to.minim(self.value.len());
        let mut result = T::zero();
        while to > 0 {
            to -= 1;
            let pos = self.value[to].as_slice().upper_bound(&Value {
                epoch,
                value: T::zero(),
            }) - 1;
            result += self.value[to][pos].value;
            to &= to + 1;
        }
        result
    }

    pub fn get(&self, from: usize, to: usize, epoch: E) -> T {
        if from >= to {
            T::zero()
        } else {
            self.get_to(to, epoch) - self.get_to(from, epoch)
        }
    }

    /// Adds `v` at index `at` from the given epoch onward. Debug builds check the
    /// epoch against every affected node's history before modifying any of them.
    /// An index outside the tree has no effect.
    pub fn add(&mut self, mut at: usize, v: T, epoch: E) {
        #[cfg(debug_assertions)]
        {
            let mut index = at;
            while index < self.value.len() {
                debug_assert!(
                    self.value[index].last().unwrap().epoch <= epoch,
                    "Update epoch must be at least the latest epoch in every affected history"
                );
                index |= index + 1;
            }
        }
        while at < self.value.len() {
            if self.value[at].last().unwrap().epoch == epoch {
                self.value[at].last_mut().unwrap().value += v;
            } else {
                let vat = self.value[at].last().unwrap().value + v;
                self.value[at].push(Value { value: vat, epoch });
            }
            at |= at + 1;
        }
    }

    pub fn iter(&self, epoch: E) -> impl Iterator<Item = T> + '_ {
        self.value.indices().map(move |i| self.get(i, i + 1, epoch))
    }
}

#[cfg(test)]
mod tests {
    use super::PersistentFenwickTree;

    #[test]
    #[cfg(debug_assertions)]
    fn decreasing_epoch_rejected_before_mutation() {
        let mut tree = PersistentFenwickTree::new(4, 0);
        tree.add(1, 10, 2);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tree.add(0, 1, 1)));
        assert!(result.is_err());
        for (epoch, expected) in [
            (0, [0, 0, 0, 0]),
            (1, [0, 0, 0, 0]),
            (2, [0, 10, 0, 0]),
            (3, [0, 10, 0, 0]),
        ] {
            assert_eq!(tree.iter(epoch).collect::<Vec<_>>(), expected);
        }
    }

    #[test]
    #[cfg(debug_assertions)]
    fn epoch_must_be_at_least_the_base() {
        let mut tree = PersistentFenwickTree::new(1, 0.0);
        for epoch in [-1.0, f64::NAN] {
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tree.add(0, 1, epoch)));
            assert!(result.is_err());
            assert_eq!(tree.get_to(1, 0.0), 0);
        }
    }

    #[test]
    fn repeated_epoch_updates_preserve_earlier_values() {
        let mut tree = PersistentFenwickTree::new(2, 0);
        tree.add(0, 4, 0);
        tree.add(0, 10, 2);
        tree.add(0, -2, 2);
        tree.add(1, 7, 2);
        tree.add(0, 5, 4);
        for (epoch, expected) in [
            (0, [4, 0]),
            (1, [4, 0]),
            (2, [12, 7]),
            (3, [12, 7]),
            (4, [17, 7]),
        ] {
            assert_eq!(tree.iter(epoch).collect::<Vec<_>>(), expected);
        }
    }

    #[test]
    fn disjoint_histories_allow_decreasing_update_epochs() {
        let mut tree = PersistentFenwickTree::new(3, 0);
        tree.add(2, 10, 5);
        tree.add(0, 1, 2);
        assert_eq!(tree.iter(1).collect::<Vec<_>>(), [0, 0, 0]);
        assert_eq!(tree.iter(2).collect::<Vec<_>>(), [1, 0, 0]);
        assert_eq!(tree.iter(5).collect::<Vec<_>>(), [1, 0, 10]);
    }
}

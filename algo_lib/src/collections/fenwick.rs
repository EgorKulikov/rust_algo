use crate::collections::min_max::MinimMaxim;
use crate::numbers::num_traits::algebra::AdditionMonoidWithSub;
use std::ops::RangeBounds;

#[derive(Clone)]
pub struct FenwickTree<T> {
    value: Vec<T>,
}

impl<T: AdditionMonoidWithSub + Copy> FenwickTree<T> {
    pub fn new(size: usize) -> Self {
        Self {
            value: vec![T::zero(); size],
        }
    }

    pub fn get_to(&self, mut to: usize) -> T {
        to.minim(self.value.len());
        let mut result = T::zero();
        while to > 0 {
            to -= 1;
            result += unsafe { *self.value.get_unchecked(to) };
            to &= to + 1;
        }
        result
    }

    pub fn get(&self, bounds: impl RangeBounds<usize>) -> T {
        let from = match bounds.start_bound() {
            std::ops::Bound::Included(&x) => x,
            std::ops::Bound::Excluded(&x) => x + 1,
            std::ops::Bound::Unbounded => 0,
        };
        let to = match bounds.end_bound() {
            std::ops::Bound::Included(&x) => x + 1,
            std::ops::Bound::Excluded(&x) => x,
            std::ops::Bound::Unbounded => self.value.len(),
        };
        if from >= to {
            T::zero()
        } else {
            self.get_to(to) - self.get_to(from)
        }
    }

    pub fn add(&mut self, mut at: usize, v: T) {
        while at < self.value.len() {
            unsafe { *self.value.get_unchecked_mut(at) += v };
            at |= at + 1;
        }
    }

    /// Lazily yields the point values in index order.
    ///
    /// Uses O(1) extra space and O(k) time for the first `k` values.
    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        self.value
            .iter()
            .copied()
            .enumerate()
            .map(move |(i, mut value)| {
                // The trailing ones give the child offsets in reverse build order.
                let mut step = 1;
                while i & step != 0 {
                    value -= self.value[i - step];
                    step <<= 1;
                }
                value
            })
    }

    pub fn clear(&mut self) {
        self.value.fill(T::zero());
    }
}

impl<T: AdditionMonoidWithSub + Copy> From<&[T]> for FenwickTree<T> {
    fn from(slice: &[T]) -> Self {
        // O(n) bottom-up build propagates each cell into its Fenwick parent.
        let mut value: Vec<T> = slice.to_vec();
        for i in 0..value.len() {
            let parent = i | (i + 1);
            if parent < value.len() {
                let child = value[i];
                value[parent] += child;
            }
        }
        Self { value }
    }
}

#[cfg(test)]
mod tests {
    use super::FenwickTree;

    #[test]
    fn iter_empty() {
        let tree = FenwickTree::<i32>::from(&[][..]);
        assert_eq!(tree.iter().next(), None);
    }

    #[test]
    fn iter_repeats_after_updates() {
        let mut tree = FenwickTree::from(&[3, 0, -2, 7, 5, -4, 1][..]);
        tree.add(0, -5);
        tree.add(3, 2);
        tree.add(6, 6);

        let expected = [-2, 0, -2, 9, 5, -4, 7];
        assert!(tree.iter().take(4).eq(expected[..4].iter().copied()));
        assert_eq!(tree.get_to(4), expected[..4].iter().sum());
        assert!(tree.iter().eq(expected));
        assert!(tree.iter().eq(expected));
    }

    #[test]
    fn iter_subtracts_children_in_reverse_build_order() {
        // Subtracting the first two elements' sum before the third would overflow.
        let values = [100i8, 0, -100, -100];
        let tree = FenwickTree::from(&values[..]);
        assert!(tree.iter().eq(values));
    }
}

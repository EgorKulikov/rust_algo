use crate::collections::min_max::MinimMaxim;
use crate::numbers::num_traits::algebra::Zero;
use std::collections::VecDeque;
use std::ops::Add;

/// Maximum-value knapsack with single-use, bounded and unlimited rows.
///
/// Values use exact, order-preserving addition. All feasible value sums must
/// fit in `V`. Capacity plus one must fit in `usize` and the table must fit
/// in memory.
///
/// Finite zero-weight rows contribute all copies when profitable and are
/// otherwise skipped. Queries panic for a profitable unlimited zero-weight row.
///
/// For `n` rows and capacity `C`, queries take O((n + 1)(C + 1)) time, plus
/// O(log(k + 1)) for each profitable zero-weight row of limit `k`. Solving uses
/// O(C + 1) extra space and witness queries use O(n + C + 1) extra space.
pub struct Knapsack<V> {
    rows: Vec<Row<V>>,
}

#[derive(Clone, Copy)]
struct Row<V> {
    weight: usize,
    value: V,
    limit: Option<usize>,
}

impl<V> Default for Knapsack<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> Knapsack<V> {
    /// Creates an empty knapsack.
    pub fn new() -> Self {
        Self { rows: Vec::new() }
    }

    /// Appends a row with one available copy.
    pub fn add_once(&mut self, weight: usize, value: V) {
        self.add_bounded(weight, value, 1);
    }

    /// Appends a row with at most `limit` copies.
    pub fn add_bounded(&mut self, weight: usize, value: V, limit: usize) {
        self.rows.push(Row {
            weight,
            value,
            limit: Some(limit),
        });
    }

    /// Appends a row with unlimited copies.
    pub fn add_unlimited(&mut self, weight: usize, value: V) {
        self.rows.push(Row {
            weight,
            value,
            limit: None,
        });
    }
}

impl<V: Copy + Ord + Zero + Add<Output = V>> Knapsack<V> {
    /// Returns the best value at each exact weight from zero through `capacity`.
    /// An unreachable weight has value `None`.
    pub fn solve(&self, capacity: usize) -> Vec<Option<V>> {
        solve::<true, V>(self.rows.iter().copied(), capacity)
    }

    /// Returns the maximum value attainable within `capacity`, allowing an empty selection.
    pub fn best(&self, capacity: usize) -> V {
        best_weight(&self.solve(capacity)).1
    }

    /// Returns the optimal value and counts in original row order at exactly `weight`.
    /// Returns `None` if that weight is unreachable.
    pub fn reconstruct_exact(&self, weight: usize) -> Option<(V, Vec<usize>)> {
        let value = self.solve(weight)[weight]?;
        Some((value, self.counts(weight)))
    }

    /// Returns the optimal value and counts in original row order within `capacity`.
    /// Value ties favor the smaller total weight.
    pub fn reconstruct_at_most(&self, capacity: usize) -> (V, Vec<usize>) {
        let (weight, value) = best_weight(&self.solve(capacity));
        (value, self.counts(weight))
    }

    fn counts(&self, weight: usize) -> Vec<usize> {
        let mut counts = vec![0; self.rows.len()];
        for (row, count) in self.rows.iter().zip(&mut counts) {
            if row.weight == 0 {
                *count = row.zero_weight_count();
            }
        }
        reconstruct(&self.rows, weight, &mut counts);
        counts
    }
}

/// Returns the exact-weight table for single-use `(weight, value)` rows.
///
/// See [`Knapsack`] for numeric requirements, complexity and zero-weight behavior.
pub fn knapsack<V: Copy + Ord + Zero + Add<Output = V>>(
    rows: &[(usize, V)],
    capacity: usize,
) -> Vec<Option<V>> {
    solve::<true, V>(
        rows.iter().map(|&(weight, value)| Row {
            weight,
            value,
            limit: Some(1),
        }),
        capacity,
    )
}

/// Returns the exact-weight table for bounded `(weight, value, limit)` rows.
///
/// See [`Knapsack`] for numeric requirements, complexity and zero-weight behavior.
pub fn knapsack_bounded<V: Copy + Ord + Zero + Add<Output = V>>(
    rows: &[(usize, V, usize)],
    capacity: usize,
) -> Vec<Option<V>> {
    solve::<true, V>(
        rows.iter().map(|&(weight, value, limit)| Row {
            weight,
            value,
            limit: Some(limit),
        }),
        capacity,
    )
}

/// Returns the exact-weight table for unlimited `(weight, value)` rows.
///
/// See [`Knapsack`] for numeric requirements, complexity and zero-weight behavior.
pub fn knapsack_unlimited<V: Copy + Ord + Zero + Add<Output = V>>(
    rows: &[(usize, V)],
    capacity: usize,
) -> Vec<Option<V>> {
    solve::<true, V>(
        rows.iter().map(|&(weight, value)| Row {
            weight,
            value,
            limit: None,
        }),
        capacity,
    )
}

impl<V: Ord + Zero> Row<V> {
    fn zero_weight_count(&self) -> usize {
        if self.value > V::zero() {
            self.limit
                .expect("unbounded knapsack optimum: positive-value unlimited zero-weight item")
        } else {
            0
        }
    }
}

fn copies_value<V: Copy + Zero + Add<Output = V>>(mut value: V, mut count: usize) -> V {
    let mut total = V::zero();
    while count != 0 {
        if count & 1 != 0 {
            total = total + value;
        }
        count >>= 1;
        if count != 0 {
            value = value + value;
        }
    }
    total
}

fn solve<const INCLUDE_ZERO: bool, V: Copy + Ord + Zero + Add<Output = V>>(
    rows: impl IntoIterator<Item = Row<V>>,
    capacity: usize,
) -> Vec<Option<V>> {
    let len = capacity
        .checked_add(1)
        .expect("knapsack capacity is too large");
    let mut dp = vec![None; len];
    dp[0] = Some(V::zero());
    let mut zero_bonus = V::zero();
    for row in rows {
        let Row {
            weight,
            value,
            limit,
        } = row;
        if weight == 0 {
            if INCLUDE_ZERO {
                zero_bonus = zero_bonus + copies_value(value, row.zero_weight_count());
            }
            continue;
        }

        let fits = capacity / weight;
        let limit = limit.unwrap_or(fits).min(fits);
        match limit {
            0 => {}
            1 => {
                for sum in (weight..=capacity).rev() {
                    if let Some(previous) = dp[sum - weight] {
                        dp[sum].maxim(previous + value);
                    }
                }
            }
            _ if limit == fits => {
                for sum in weight..=capacity {
                    if let Some(previous) = dp[sum - weight] {
                        dp[sum].maxim(previous + value);
                    }
                }
            }
            _ => bounded(&mut dp, weight, value, limit),
        }
    }
    if INCLUDE_ZERO && zero_bonus != V::zero() {
        for value in dp.iter_mut().flatten() {
            *value = *value + zero_bonus;
        }
    }
    dp
}

fn bounded<V: Copy + Ord + Zero + Add<Output = V>>(
    dp: &mut [Option<V>],
    weight: usize,
    value: V,
    limit: usize,
) {
    let mut copies = Vec::with_capacity(limit + 1);
    let mut total = V::zero();
    copies.push(total);
    for _ in 0..limit {
        total = total + value;
        copies.push(total);
    }

    let mut queue = VecDeque::new();
    for residue in 0..weight {
        queue.clear();
        for (step, state) in dp.iter_mut().skip(residue).step_by(weight).enumerate() {
            let first = step.saturating_sub(limit);
            while queue.front().is_some_and(|&(from, _)| from < first) {
                queue.pop_front();
            }
            if let Some(value) = *state {
                // Both candidates are feasible at this weight. Adding equal copies
                // preserves their order, and the newer candidate expires later.
                while queue
                    .back()
                    .is_some_and(|&(from, old)| old + copies[step - from] <= value)
                {
                    queue.pop_back();
                }
                queue.push_back((step, value));
            }
            *state = queue
                .front()
                .map(|&(from, value)| value + copies[step - from]);
        }
    }
}

fn best_weight<V: Copy + Ord>(dp: &[Option<V>]) -> (usize, V) {
    // max_by_key takes the last maximum, so visit smaller weights last.
    dp.iter()
        .enumerate()
        .rev()
        .filter_map(|(weight, &value)| value.map(|value| (weight, value)))
        .max_by_key(|&(_, value)| value)
        .unwrap()
}

fn reconstruct<V: Copy + Ord + Zero + Add<Output = V>>(
    rows: &[Row<V>],
    weight: usize,
    counts: &mut [usize],
) {
    if weight == 0 {
        return;
    }
    if let [row] = rows {
        counts[0] = weight / row.weight;
        return;
    }
    let mid = rows.len() / 2;
    let (left, right) = rows.split_at(mid);
    let left_weight = {
        let left = solve::<false, V>(left.iter().copied(), weight);
        let right = solve::<false, V>(right.iter().copied(), weight);
        left.into_iter()
            .zip(right.into_iter().rev())
            .enumerate()
            .filter_map(|(weight, (left, right))| Some((weight, left? + right?)))
            .max_by_key(|&(_, value)| value)
            .unwrap()
            .0
    };
    let (left_counts, right_counts) = counts.split_at_mut(mid);
    reconstruct(left, left_weight, left_counts);
    reconstruct(right, weight - left_weight, right_counts);
}

#[cfg(test)]
mod tests {
    use crate::misc::knapsack::{knapsack, knapsack_bounded, knapsack_unlimited, Knapsack};

    type Row = (usize, i64, Option<usize>);

    fn bag(rows: &[Row]) -> Knapsack<i64> {
        let mut bag = Knapsack::new();
        for &(weight, value, limit) in rows {
            match limit {
                Some(1) => bag.add_once(weight, value),
                Some(limit) => bag.add_bounded(weight, value, limit),
                None => bag.add_unlimited(weight, value),
            }
        }
        bag
    }

    fn enumerate(rows: &[Row], capacity: usize) -> Vec<Option<i64>> {
        fn visit(rows: &[Row], weight: usize, value: i64, exact: &mut [Option<i64>]) {
            if let Some((&(w, v, limit), rest)) = rows.split_first() {
                let copies = if w == 0 {
                    limit.unwrap_or(0)
                } else {
                    limit
                        .unwrap_or(usize::MAX)
                        .min((exact.len() - 1 - weight) / w)
                };
                for count in 0..=copies {
                    visit(rest, weight + w * count, value + v * count as i64, exact);
                }
            } else {
                exact[weight] = Some(exact[weight].map_or(value, |old| old.max(value)));
            }
        }

        let mut exact = vec![None; capacity + 1];
        visit(rows, 0, 0, &mut exact);
        exact
    }

    fn check_counts(rows: &[Row], counts: &[usize], expected_weight: usize, expected_value: i64) {
        assert_eq!(rows.len(), counts.len());
        let mut total_weight = 0;
        let mut total_value = 0;
        for (&(weight, value, limit), &count) in rows.iter().zip(counts) {
            assert!(count <= limit.unwrap_or(usize::MAX));
            if weight == 0 {
                assert_eq!(count, if value > 0 { limit.unwrap() } else { 0 });
            }
            total_weight += weight * count;
            total_value += value * count as i64;
        }
        assert_eq!(
            (total_weight, total_value),
            (expected_weight, expected_value)
        );
    }

    #[test]
    fn exhaustive_mixed_rows() {
        fn visit(rows: &mut Vec<Row>) {
            let bag = bag(rows);
            let expected = enumerate(rows, 4);
            assert_eq!(bag.solve(4), expected, "{rows:?}");
            let mut best = (0, expected[0].unwrap());
            for (capacity, value) in expected.into_iter().enumerate() {
                let exact = bag.reconstruct_exact(capacity);
                assert_eq!(exact.as_ref().map(|(value, _)| *value), value, "{rows:?}");
                if let Some((value, counts)) = exact {
                    check_counts(rows, &counts, capacity, value);
                    if value > best.1 {
                        best = (capacity, value);
                    }
                }
                assert_eq!(bag.best(capacity), best.1, "{rows:?}");
                let (value, counts) = bag.reconstruct_at_most(capacity);
                assert_eq!(value, best.1, "{rows:?}");
                check_counts(rows, &counts, best.0, value);
            }
            if rows.len() == 3 {
                return;
            }
            for weight in [0, 1, 2] {
                for value in [-2, 0, 3] {
                    for limit in [Some(0), Some(1), Some(2), None] {
                        if weight == 0 && value > 0 && limit.is_none() {
                            continue;
                        }
                        rows.push((weight, value, limit));
                        visit(rows);
                        rows.pop();
                    }
                }
            }
        }

        visit(&mut Vec::new());
    }

    #[test]
    fn wrappers_match_enumeration() {
        let items = [(0, -5), (1, -3), (2, 7), (2, 7), (5, 0)];
        let bounded = [(0, 4, 2), (1, -3, 3), (2, 7, 0), (2, 7, 2), (5, 0, 1)];
        let once_rows = items.map(|(w, v)| (w, v, Some(1)));
        let bounded_rows = bounded.map(|(w, v, k)| (w, v, Some(k)));
        let unlimited_rows = items.map(|(w, v)| (w, v, None));
        for capacity in 0..=9 {
            for (rows, table) in [
                (once_rows, knapsack(&items, capacity)),
                (bounded_rows, knapsack_bounded(&bounded, capacity)),
                (unlimited_rows, knapsack_unlimited(&items, capacity)),
            ] {
                assert_eq!(table, enumerate(&rows, capacity));
                assert_eq!(table, bag(&rows).solve(capacity));
            }
        }
        assert_eq!(
            knapsack_unlimited(&[(5, 10), (6, 19)], 10)
                .into_iter()
                .flatten()
                .max(),
            Some(20)
        );
    }

    #[test]
    fn bounded_uses_only_feasible_sums() {
        let table = knapsack_bounded(&[(1, 100u8, 2)], 10);
        assert_eq!(knapsack_bounded(&[(1, 100u8, 2)], 10)[2], Some(200));
        assert_eq!(table[..3], [Some(0), Some(100), Some(200)]);
        assert!(table[3..].iter().all(Option::is_none));
        assert_eq!(knapsack_bounded(&[(0, 100u8, 2)], 0), [Some(200)]);
    }

    #[test]
    fn reconstructs_each_original_row_once() {
        let mut bag = Knapsack::default();
        bag.add_once(1, 1);
        bag.add_once(1, 2);
        assert_eq!(bag.reconstruct_exact(2), Some((3, vec![1, 1])));
        assert_eq!(bag.reconstruct_exact(0), Some((0, vec![0, 0])));
        assert_eq!(bag.reconstruct_exact(2), Some((3, vec![1, 1])));
    }

    #[test]
    fn huge_limits_and_overweight_rows() {
        let mut bag = Knapsack::new();
        bag.add_bounded(2, 3u32, usize::MAX);
        bag.add_unlimited(usize::MAX, u32::MAX);
        bag.add_bounded(3, 0, usize::MAX);
        assert_eq!(bag.reconstruct_exact(7), Some((6, vec![2, 0, 1])));
        assert_eq!(bag.reconstruct_at_most(7), (9, vec![3, 0, 0]));

        let mut zero = Knapsack::new();
        zero.add_bounded(0, 1usize, usize::MAX);
        zero.add_bounded(0, 0, usize::MAX);
        zero.add_unlimited(0, 0);
        assert_eq!(zero.solve(1), [Some(usize::MAX), None]);
        assert_eq!(
            zero.reconstruct_at_most(0),
            (usize::MAX, vec![usize::MAX, 0, 0])
        );
    }

    #[test]
    fn mixed_example() {
        let bag = bag(&[(5, 9, Some(1)), (3, 5, Some(2)), (2, 3, None)]);
        assert_eq!(bag.solve(11)[11], Some(19));
        assert_eq!(bag.reconstruct_at_most(11), (19, vec![1, 2, 0]));
    }

    #[test]
    #[should_panic(
        expected = "unbounded knapsack optimum: positive-value unlimited zero-weight item"
    )]
    fn rejects_unlimited_profitable_zero_weight() {
        knapsack_unlimited(&[(0, 1)], 0);
    }
}

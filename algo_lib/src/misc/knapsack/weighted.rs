use crate::collections::min_max::MinimMaxim;
use crate::numbers::gcd::gcd;
use crate::numbers::num_traits::algebra::Zero;
use std::cmp::Ordering;
use std::collections::VecDeque;
use std::ops::Add;

/// Maximum-value knapsack with single-use, bounded and unlimited rows.
///
/// Values use exact, order-preserving addition. All feasible value sums must
/// fit in `V`.
///
/// Finite zero-weight rows contribute all copies when profitable and are
/// otherwise skipped. Queries panic for a profitable unlimited zero-weight row.
///
/// The table algorithm takes O((n + 1)(C + 1)) time for `n` rows and capacity
/// `C`, plus O(log(k + 1)) for each profitable zero-weight row of limit `k`.
/// It requires `C + 1` to fit in `usize` and uses O(C + 1) extra space for
/// values or O(n + C + 1) with reconstruction.
///
/// Single-answer queries can use a residue algorithm when all rows are
/// unlimited. The algorithm considers positive weights up to capacity and,
/// for at-most queries, only positive values. Weights and capacity are scaled
/// down by the GCD of the considered weights. Let `W` be the largest scaled
/// weight and `b` the smallest scaled weight of maximum value per unit of
/// weight. If scaled capacity is at least `b * W`, the query takes
/// O(nW + log(C + 1)) time and O(n + W) extra space. Exact queries with
/// equal negative values can also try residues as a minimum-copy problem
/// below this threshold, falling back to the table if the best residue
/// representative exceeds capacity.
///
/// For bounded and mixed single-answer queries, let `W` be the largest usable
/// positive weight. When enough copies fit, the query reserves up to `W - 1`
/// copies per row and fixes additional copies in decreasing value density.
/// The remaining table has capacity at most the total reserved weight plus
/// `W - 1`. With `m` rows eligible to supply bulk copies, preprocessing takes
/// O(n + m log(m + 1) log(W + 1) + m log(C + 1)) time and O(n) extra space.
/// Small capacities use the table directly to avoid the cost of sorting.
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

    /// Returns the best value attainable at each capacity from zero through `capacity`.
    /// Entry `c` allows any total weight at most `c`, including an empty selection.
    pub fn solve_up_to(&self, capacity: usize) -> Vec<V> {
        let mut best = V::zero();
        self.solve(capacity)
            .into_iter()
            .map(|value| {
                if let Some(value) = value {
                    best.maxim(value);
                }
                best
            })
            .collect()
    }

    /// Returns the maximum value attainable within `capacity`, allowing an empty selection.
    pub fn best(&self, capacity: usize) -> V {
        self.query::<false, false>(capacity).unwrap().0
    }

    /// Returns the maximum value at exactly `weight`, or `None` if unreachable.
    pub fn best_exact(&self, weight: usize) -> Option<V> {
        self.query::<true, false>(weight).map(|(value, _)| value)
    }

    /// Returns the optimal value and counts in original row order at exactly `weight`.
    /// Returns `None` if that weight is unreachable.
    pub fn reconstruct_exact(&self, weight: usize) -> Option<(V, Vec<usize>)> {
        self.query::<true, true>(weight)
    }

    /// Returns the optimal value and counts in original row order within `capacity`.
    /// Value ties favor the smaller total weight.
    pub fn reconstruct_at_most(&self, capacity: usize) -> (V, Vec<usize>) {
        self.query::<false, true>(capacity).unwrap()
    }

    fn query<const EXACT: bool, const WITNESS: bool>(
        &self,
        capacity: usize,
    ) -> Option<(V, Vec<usize>)> {
        if self.rows.iter().any(|row| row.limit.is_some()) {
            return self.bounded_query::<EXACT, WITNESS>(capacity);
        }
        self.unlimited_query::<EXACT, WITNESS>(capacity)
            .unwrap_or_else(|| self.table_query::<EXACT, WITNESS>(capacity))
    }

    fn table_query<const EXACT: bool, const WITNESS: bool>(
        &self,
        capacity: usize,
    ) -> Option<(V, Vec<usize>)> {
        let dp = self.solve(capacity);
        let (weight, value) = if EXACT {
            (capacity, dp[capacity]?)
        } else {
            best_weight(&dp)
        };
        drop(dp);
        let counts = if WITNESS {
            self.counts(weight)
        } else {
            Vec::new()
        };
        Some((value, counts))
    }

    fn bounded_query<const EXACT: bool, const WITNESS: bool>(
        &self,
        capacity: usize,
    ) -> Option<(V, Vec<usize>)> {
        // For small tables even sorting the rows can cost more than the solve.
        if capacity <= self.rows.len().ilog2() as usize + 1 {
            return self.table_query::<EXACT, WITNESS>(capacity);
        }
        let usable_limit = |row: &Row<V>| {
            if row.weight == 0 || (!EXACT && row.value <= V::zero()) {
                return 0;
            }
            let fits = capacity / row.weight;
            row.limit.unwrap_or(fits).min(fits)
        };
        let mut max_weight = 1;
        let mut max_copies = 0;
        let mut available = 0usize;
        for row in &self.rows {
            if row.weight == 0 {
                row.zero_weight_count();
            }
            let limit = usable_limit(row);
            if limit != 0 {
                max_weight = max_weight.max(row.weight);
                max_copies = max_copies.max(limit);
                available = available.saturating_add(limit * row.weight).min(capacity);
            }
        }
        if EXACT && available < capacity {
            return None;
        }
        let table = || self.table_query::<EXACT, WITNESS>(available);
        if max_copies < max_weight {
            return table();
        }

        let reserve = max_weight - 1;
        let mut budget = available;
        let mut bulk = Vec::new();
        for (i, row) in self.rows.iter().enumerate() {
            let limit = usable_limit(row);
            budget = budget.saturating_sub(limit.min(reserve) * row.weight);
            if budget == 0 {
                return table();
            }
            if limit > reserve {
                bulk.push((i, limit));
            }
        }
        // Each bulk row can supply max_weight copies within capacity, so the
        // cross products for the density comparison use feasible value sums.
        bulk.sort_unstable_by(|&(i, _), &(j, _)| {
            density_cmp(&self.rows[j], &self.rows[i]).then(i.cmp(&j))
        });
        if budget < self.rows[bulk[0].0].weight {
            return table();
        }

        // Choose an optimum (lightest on at-most ties) that lexicographically
        // maximizes counts in bulk order. If it uses fewer than the fixed copies
        // at any row i, it leaves at least max_weight unused copies of i.
        // Any later bulk row j using max_weight copies
        // could trade w_i copies of j for w_j copies of i at equal weight,
        // improving value or lexicographic order. Thus all later rows use at
        // most their reserves. Earlier rows can use at most their full limits
        // and their whole bulk was fixed. The optimum weighs at most the total
        // reserve plus the previous fixed weight plus (fixed_i - 1) * w_i.
        // This leaves room for another copy of i, contradicting exact weight
        // or optimal at-most value.
        let mut reduced = Self {
            rows: self.rows.clone(),
        };
        let mut capacity = available;
        let mut fixed_value = V::zero();
        let mut fixed_counts = vec![0; if WITNESS { self.rows.len() } else { 0 }];
        for (i, limit) in bulk {
            let row = &mut reduced.rows[i];
            let count = (limit - reserve).min(budget / row.weight);
            let weight = count * row.weight;
            budget -= weight;
            capacity -= weight;
            row.limit = Some(limit - count);
            fixed_value = fixed_value + copies_value(row.value, count);
            if WITNESS {
                fixed_counts[i] = count;
            }
            if count < limit - reserve {
                break;
            }
        }
        // All residual combinations, including at-most rows excluded from bulk
        // selection, still fit within the original limits and capacity.
        reduced
            .table_query::<EXACT, WITNESS>(capacity)
            .map(|(value, mut counts)| {
                for (count, fixed) in counts.iter_mut().zip(fixed_counts) {
                    *count += fixed;
                }
                (value + fixed_value, counts)
            })
    }

    // Outer None requests the table fallback. Inner None is an unreachable weight.
    fn unlimited_query<const EXACT: bool, const WITNESS: bool>(
        &self,
        capacity: usize,
    ) -> Option<Option<(V, Vec<usize>)>> {
        let mut rows = Vec::new();
        let mut divisor = 0;
        let mut max_weight = 0;
        for (index, row) in self.rows.iter().copied().enumerate() {
            if row.weight == 0 {
                row.zero_weight_count();
            } else if row.weight <= capacity && (EXACT || row.value > V::zero()) {
                rows.push((index, row));
                divisor = gcd(divisor, row.weight);
                max_weight = max_weight.max(row.weight);
            }
        }
        let count_len = if WITNESS { self.rows.len() } else { 0 };
        if rows.is_empty() {
            return Some((!EXACT || capacity == 0).then(|| (V::zero(), vec![0; count_len])));
        }
        if EXACT && capacity % divisor != 0 {
            return Some(None);
        }
        let capacity = capacity / divisor;
        let max_weight = max_weight / divisor;
        for (_, row) in &mut rows {
            row.weight /= divisor;
        }

        let answer = try_residue_answer::<EXACT, V>(&rows, max_weight, capacity, count_len);
        if answer.is_some() || divisor == 1 {
            return answer;
        }

        let scaled = Self {
            rows: rows.iter().map(|&(_, row)| row).collect(),
        };
        Some(
            scaled
                .table_query::<EXACT, WITNESS>(capacity)
                .map(|(value, scaled_counts)| {
                    let mut counts = vec![0; count_len];
                    for ((original, _), count) in rows.into_iter().zip(scaled_counts) {
                        counts[original] = count;
                    }
                    (value, counts)
                }),
        )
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

fn density_cmp<V: Copy + Ord + Zero + Add<Output = V>>(a: &Row<V>, b: &Row<V>) -> Ordering {
    copies_value(a.value, b.weight).cmp(&copies_value(b.value, a.weight))
}

fn try_residue_answer<const EXACT: bool, V: Copy + Ord + Zero + Add<Output = V>>(
    rows: &[(usize, Row<V>)],
    max_weight: usize,
    capacity: usize,
    count_len: usize,
) -> Option<Option<(V, Vec<usize>)>> {
    // Cross-multiplying two densities uses values of feasible selections
    // when the product of their weights is within capacity.
    let pivot = rows
        .iter()
        .enumerate()
        .filter(|(_, (_, row))| row.weight <= capacity / max_weight)
        .max_by(|(_, (_, a)), (_, (_, b))| density_cmp(a, b).then_with(|| b.weight.cmp(&a.weight)));
    if let Some((pivot_index, (_, pivot))) = pivot {
        if rows.iter().all(|(_, row)| !density_cmp(row, pivot).is_gt()) {
            return residue_answer::<EXACT, V>(rows, pivot_index, max_weight, capacity, count_len);
        }
    }

    // Avoid allocating a residue table when it would be close to the size
    // of the ordinary table. Equal negative values allow cost comparisons
    // by copy count even when a representative would exceed capacity.
    let value = rows[0].1.value;
    if !EXACT
        || capacity / max_weight < 8
        || value >= V::zero()
        || rows.iter().any(|(_, row)| row.value != value)
    {
        return None;
    }
    let _ = max_weight.checked_mul(max_weight)?;
    let pivot_index = rows
        .iter()
        .position(|(_, row)| row.weight == max_weight)
        .unwrap();
    let unit_cost_rows: Vec<_> = rows
        .iter()
        .map(|&(index, row)| {
            (
                index,
                Row {
                    weight: row.weight,
                    value: -1i128,
                    limit: None,
                },
            )
        })
        .collect();
    residue_answer::<true, i128>(
        &unit_cost_rows,
        pivot_index,
        max_weight,
        capacity,
        count_len,
    )
    .map(|answer| {
        answer.map(|(negative_count, counts)| {
            (copies_value(value, (-negative_count) as usize), counts)
        })
    })
}

#[derive(Clone, Copy)]
struct ResidueState<V> {
    weight: usize,
    value: V,
    last_row: Option<usize>,
}

fn residue_answer<const EXACT: bool, V: Copy + Ord + Zero + Add<Output = V>>(
    rows: &[(usize, Row<V>)],
    pivot_index: usize,
    max_weight: usize,
    capacity: usize,
    count_len: usize,
) -> Option<Option<(V, Vec<usize>)>> {
    let (pivot_original, pivot) = rows[pivot_index];
    let b = pivot.weight;
    let mut pivot_values = Vec::new();
    // When W is much larger than b, O(b log W) additions per row
    // still fit the O(W) bound and avoid allocating a large cache.
    if b > 1 && max_weight / b < usize::BITS as usize {
        pivot_values.reserve_exact(max_weight + 1);
        pivot_values.push(V::zero());
        for _ in 0..max_weight {
            pivot_values.push(*pivot_values.last().unwrap() + pivot.value);
        }
    }
    let pivot_copies = |copies| {
        pivot_values
            .get(copies)
            .copied()
            .unwrap_or_else(|| copies_value(pivot.value, copies))
    };

    // The highest-density row (the pivot) fills the remaining capacity after
    // reaching the desired residue. Compare paths of the same residue after
    // adding pivot copies to equalize weight. This gives an additive order
    // equivalent to minimizing lost value relative to the pivot's density.
    // Break ties by smaller weight, so any nonempty cycle worsens a path.
    let mut states = vec![None; b];
    states[0] = Some(ResidueState {
        weight: 0,
        value: V::zero(),
        last_row: None,
    });
    for (row_index, &(_, row)) in rows.iter().enumerate() {
        let step = row.weight % b;
        if step == 0 {
            continue;
        }
        // Each row adds disjoint cycles of edges. Two forward passes let any
        // starting state propagate along its cycle, including past the start
        // of the traversal. A path using a full turn cannot improve a state.
        let cycles = gcd(b, step);
        for start in 0..cycles {
            let mut residue = start;
            for _ in 0..2 * (b / cycles) {
                let next = (residue + step) % b;
                if let Some(previous) = states[residue] {
                    // An accepted path has no repeated residue because its
                    // earlier prefix already set a better state there. Thus
                    // a state uses at most b - 1 rows and a candidate at most
                    // b rows. Its value sum fits for the generic path since
                    // b * max_weight is within capacity, and it fits in the
                    // minimum-copy path's unit-cost i128 representation.
                    let weight = previous.weight + row.weight;
                    let value = previous.value + row.value;
                    if states[next].map_or(true, |old| {
                        if weight < old.weight {
                            value + pivot_copies((old.weight - weight) / b) >= old.value
                        } else {
                            value > old.value + pivot_copies((weight - old.weight) / b)
                        }
                    }) {
                        states[next] = Some(ResidueState {
                            weight,
                            value,
                            last_row: Some(row_index),
                        });
                    }
                }
                residue = next;
            }
        }
    }

    let (mut residue, copies, value) = if EXACT {
        let residue = capacity % b;
        let Some(state) = states[residue] else {
            return Some(None);
        };
        let copies = capacity.checked_sub(state.weight)? / b;
        (
            residue,
            copies,
            state.value + copies_value(pivot.value, copies),
        )
    } else {
        // Each representative needs at most max_weight fewer copies than
        // the empty path. Factor out a common number to compare all residues
        // using small top-ups and one final large addition.
        let full = capacity / b;
        let common = full.saturating_sub(max_weight);
        let mut best = (0, full, pivot_copies(full - common), full * b);
        for (residue, state) in states.iter().enumerate().skip(1) {
            if let Some(state) = state {
                let copies = (capacity - state.weight) / b;
                let value = state.value + pivot_copies(copies - common);
                let weight = state.weight + copies * b;
                if value > best.2 || (value == best.2 && weight < best.3) {
                    best = (residue, copies, value, weight);
                }
            }
        }
        (best.0, best.1, best.2 + copies_value(pivot.value, common))
    };

    let mut counts = vec![0; count_len];
    if count_len != 0 {
        counts[pivot_original] = copies;
        // A better final predecessor would improve this state through its
        // last edge. Following the final parents therefore preserves value
        // and decreases weight at each step.
        while let Some(row_index) = states[residue].unwrap().last_row {
            let (original, row) = rows[row_index];
            counts[original] += 1;
            residue = (residue + b - row.weight % b) % b;
        }
    }
    Some(Some((value, counts)))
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

    fn check_queries(bag: &Knapsack<i64>, rows: &[Row], max_capacity: usize) {
        let table = bag.solve(max_capacity);
        let mut best = (0, table[0].unwrap());
        for (capacity, value) in table.into_iter().enumerate() {
            assert_eq!(bag.best_exact(capacity), value, "{rows:?}, {capacity}");
            let exact = bag.reconstruct_exact(capacity);
            assert_eq!(exact.as_ref().map(|(value, _)| *value), value);
            if let Some((value, counts)) = exact {
                check_counts(rows, &counts, capacity, value);
                if value > best.1 {
                    best = (capacity, value);
                }
            }
            assert_eq!(bag.best(capacity), best.1, "{rows:?}, {capacity}");
            let (value, counts) = bag.reconstruct_at_most(capacity);
            assert_eq!(value, best.1);
            check_counts(rows, &counts, best.0, value);
        }
    }

    #[test]
    fn exhaustive_mixed_rows() {
        fn visit(rows: &mut Vec<Row>) {
            let bag = bag(rows);
            let expected = enumerate(rows, 4);
            assert_eq!(bag.solve(4), expected, "{rows:?}");
            let at_most = bag.solve_up_to(4);
            assert_eq!(at_most.len(), expected.len());
            let mut best = (0, expected[0].unwrap());
            for (capacity, value) in expected.into_iter().enumerate() {
                assert_eq!(bag.best_exact(capacity), value, "{rows:?}");
                let exact = bag.reconstruct_exact(capacity);
                assert_eq!(exact.as_ref().map(|(value, _)| *value), value, "{rows:?}");
                if let Some((value, counts)) = exact {
                    check_counts(rows, &counts, capacity, value);
                    if value > best.1 {
                        best = (capacity, value);
                    }
                }
                assert_eq!(bag.best(capacity), best.1, "{rows:?}");
                assert_eq!(at_most[capacity], best.1, "{rows:?}, {capacity}");
                let (value, counts) = bag.reconstruct_at_most(capacity);
                assert_eq!(value, best.1, "{rows:?}");
                check_counts(rows, &counts, best.0, value);
            }
            assert_eq!(bag.solve_up_to(0), [at_most[0]], "{rows:?}");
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
    fn huge_mixed_queries_preserve_original_counts_and_at_most_ties() {
        let mut bag = Knapsack::new();
        bag.add_once(3, 1usize);
        bag.add_bounded(0, 5, 2);
        bag.add_unlimited(2, 1);
        bag.add_bounded(1, usize::MAX, 0);

        let capacity = usize::MAX;
        let pairs = capacity / 2;
        assert_eq!(bag.best_exact(capacity), Some(pairs + 10));
        assert_eq!(
            bag.reconstruct_exact(capacity),
            Some((pairs + 10, vec![1, 2, pairs - 1, 0]))
        );
        assert_eq!(bag.best(capacity), pairs + 10);
        assert_eq!(
            bag.reconstruct_at_most(capacity),
            (pairs + 10, vec![0, 2, pairs, 0])
        );
    }

    #[test]
    fn huge_bounded_queries_handle_unit_weights_and_unreachable_targets() {
        let mut units = Knapsack::new();
        units.add_bounded(1, 1usize, usize::MAX);
        assert_eq!(units.best_exact(usize::MAX), Some(usize::MAX));
        assert_eq!(units.best(usize::MAX), usize::MAX);

        let mut even = Knapsack::new();
        even.add_bounded(2, 1usize, usize::MAX);
        even.add_bounded(4, 1, 3);
        assert_eq!(even.best_exact(usize::MAX), None);

        let small = bag(&[(2, 3, Some(11)), (0, 4, Some(2)), (4, 0, None)]);
        assert_eq!(small.reconstruct_at_most(usize::MAX), (41, vec![11, 2, 0]));
        let short = bag(&[(2, 3, Some(11)), (0, 4, Some(2)), (4, 5, Some(1))]);
        assert_eq!(short.reconstruct_exact(usize::MAX), None);
    }

    #[test]
    fn bounded_density_comparison_uses_only_available_copies() {
        let mut bag = Knapsack::new();
        bag.add_once(4, 200u8);
        bag.add_bounded(6, 3, 8);
        bag.add_bounded(1, 1, 40);
        assert_eq!(bag.reconstruct_exact(48), Some((241, vec![1, 1, 38])));
        assert_eq!(bag.reconstruct_at_most(48), (241, vec![1, 1, 38]));
    }

    #[test]
    fn bounded_queries_match_tables() {
        let cases: &[&[Row]] = &[
            &[(3, 6, Some(13)), (2, 4, None), (6, 12, Some(9))],
            &[(7, -6, Some(2)), (3, -1, Some(37)), (2, -3, None)],
            &[
                (7, 9, Some(3)),
                (0, 8, Some(5)),
                (4, -5, None),
                (5, 12, Some(12)),
                (3, 11, Some(10)),
            ],
            &[(1, 2, Some(53)), (2, 3, Some(12)), (4, -5, Some(3))],
            &[(6, 30, Some(8)), (2, 2, None), (3, 6, Some(15))],
        ];
        for rows in cases {
            check_queries(&bag(rows), rows, 120);
        }
    }

    #[test]
    fn mixed_example() {
        let bag = bag(&[(5, 9, Some(1)), (3, 5, Some(2)), (2, 3, None)]);
        assert_eq!(bag.solve(11)[11], Some(19));
        assert_eq!(bag.reconstruct_at_most(11), (19, vec![1, 2, 0]));
    }

    #[test]
    fn residue_queries_match_tables() {
        let cases: &[&[Row]] = &[
            &[(4, -1, None), (6, -1, None), (10, -1, None)],
            &[(4, 5, None), (6, 8, None), (7, 9, None), (9, -1, None)],
            &[(4, 6, None), (6, 9, None), (10, 15, None), (3, 0, None)],
            &[(0, 0, None), (4, 9, None), (4, 9, None), (6, 6, None)],
        ];
        for rows in cases {
            let bag = bag(rows);
            for capacity in 81..=96 {
                assert!(bag.unlimited_query::<true, false>(capacity).is_some());
                assert!(bag.unlimited_query::<false, false>(capacity).is_some());
            }
            check_queries(&bag, rows, 96);
        }
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn huge_unlimited_queries() {
        let capacity = 1_000_000_000_000_000_000usize;
        let rows = [
            (0, -3, None),
            (5, 10, None),
            (6, 19, None),
            (6, 19, None),
            (usize::MAX, i64::MAX, None),
        ];
        let profits = bag(&rows);
        let expected = 19 * (capacity / 6) as i64 + 1;
        assert!(profits.unlimited_query::<true, false>(capacity).is_some());
        assert!(profits.unlimited_query::<false, false>(capacity).is_some());
        assert_eq!(profits.best_exact(capacity), Some(expected));
        let (value, counts) = profits.reconstruct_exact(capacity).unwrap();
        assert_eq!(value, expected);
        check_counts(&rows, &counts, capacity, expected);
        assert_eq!(profits.best(capacity), expected);
        let (value, counts) = profits.reconstruct_at_most(capacity);
        assert_eq!(value, expected);
        check_counts(&rows, &counts, capacity, expected);

        let change = bag(&[(1, -1, None), (4, -1, None), (5, -1, None)]);
        assert!(change
            .unlimited_query::<true, false>(capacity + 2)
            .is_some());
        assert_eq!(
            change.reconstruct_exact(capacity + 2),
            Some((-(capacity as i64 / 5 + 1), vec![0, 3, capacity / 5 - 2]))
        );

        let ties = bag(&[(5, 3, None), (7, 3, None)]);
        assert!(ties.unlimited_query::<false, false>(capacity + 2).is_some());
        assert_eq!(
            ties.reconstruct_at_most(capacity + 2),
            (3 * (capacity / 5) as i64, vec![capacity / 5, 0])
        );

        let noncoprime = bag(&[(6, -1, None), (10, -1, None)]);
        assert_eq!(noncoprime.best_exact(capacity + 1), None);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sparse_residues_use_small_top_ups_without_a_large_cache() {
        let capacity = 1_000_000_000_000_000_000usize;
        let heavy = 1_000_000_000_000_001usize;
        let bag = bag(&[(2, 1, None), (heavy, 1, None)]);
        assert!(bag.unlimited_query::<true, false>(capacity + 1).is_some());
        assert!(bag.unlimited_query::<false, false>(capacity + 1).is_some());
        let light_copies = (capacity + 1 - heavy) / 2;
        assert_eq!(
            bag.reconstruct_exact(capacity + 1),
            Some((light_copies as i64 + 1, vec![light_copies, 1]))
        );
        assert_eq!(
            bag.reconstruct_at_most(capacity + 1),
            ((capacity / 2) as i64, vec![capacity / 2, 0])
        );
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn unlimited_table_fallback_uses_scaled_weights() {
        let scale = 100_000_000_000_000_000usize;
        let capacity = 7 * scale;
        let change = bag(&[
            (0, -4, None),
            (scale, -1, None),
            (4 * scale, -1, None),
            (5 * scale, -1, None),
            (usize::MAX, i64::MAX, None),
        ]);
        assert!(change.unlimited_query::<true, false>(capacity).is_some());
        assert_eq!(change.best_exact(capacity), Some(-3));
        assert_eq!(
            change.reconstruct_exact(capacity),
            Some((-3, vec![0, 2, 0, 1, 0]))
        );

        let profit = bag(&[
            (scale, 1, None),
            (3 * scale, -1, None),
            (4 * scale, 10, None),
            (5 * scale, 19, None),
            (usize::MAX, i64::MAX, None),
        ]);
        assert!(profit
            .unlimited_query::<false, false>(capacity + 1)
            .is_some());
        assert_eq!(profit.best(capacity + 1), 21);
        assert_eq!(
            profit.reconstruct_at_most(capacity + 1),
            (21, vec![2, 0, 0, 1, 0])
        );
    }

    #[test]
    fn equal_negative_costs_use_residues_when_the_representative_fits() {
        let mut change = Knapsack::new();
        change.add_unlimited(59, -14i8);
        change.add_unlimited(60, -14i8);
        assert!(change.unlimited_query::<true, false>(8 * 60 + 58).is_some());
        assert_eq!(
            change.reconstruct_exact(8 * 60 + 58),
            Some((-126, vec![2, 7]))
        );

        let change = bag(&[(1, -1, None), (60, -1, None), (61, -1, None)]);
        let target = 8 * 61 + 2;
        assert!(change.unlimited_query::<true, false>(target).is_none());
        assert_eq!(change.reconstruct_exact(target), Some((-10, vec![2, 0, 8])));
    }

    #[test]
    fn residue_queries_use_only_feasible_sums() {
        let mut unsigned = Knapsack::new();
        unsigned.add_unlimited(2, 200u8);
        unsigned.add_unlimited(3, 250u8);
        assert_eq!(unsigned.best(3), 250);
        assert_eq!(unsigned.best_exact(2), Some(200));
        assert_eq!(unsigned.reconstruct_exact(3), Some((250, vec![0, 1])));

        let mut signed = Knapsack::new();
        signed.add_unlimited(2, 42i8);
        signed.add_unlimited(3, -64i8);
        assert!(signed.unlimited_query::<true, false>(6).is_some());
        assert_eq!(signed.reconstruct_exact(6), Some((126, vec![3, 0])));

        let mut unsigned = Knapsack::new();
        unsigned.add_unlimited(2, 85u8);
        unsigned.add_unlimited(3, 125u8);
        assert!(unsigned.unlimited_query::<false, false>(6).is_some());
        assert_eq!(unsigned.reconstruct_at_most(6), (255, vec![3, 0]));
    }

    #[test]
    fn unlimited_small_target_and_empty_queries() {
        let change = bag(&[(1, -1, None), (4, -1, None), (5, -1, None)]);
        assert_eq!(change.reconstruct_exact(7), Some((-3, vec![2, 0, 1])));
        assert_eq!(change.reconstruct_at_most(7), (0, vec![0, 0, 0]));
        assert_eq!(change.reconstruct_exact(0), Some((0, vec![0, 0, 0])));

        let empty = bag(&[]);
        assert_eq!(empty.best_exact(0), Some(0));
        assert_eq!(empty.best_exact(1), None);
        assert_eq!(empty.reconstruct_at_most(1), (0, vec![]));

        let zero = bag(&[(0, 0, None), (0, -1, None), (5, -1, None)]);
        assert_eq!(zero.reconstruct_exact(0), Some((0, vec![0, 0, 0])));
        assert_eq!(zero.reconstruct_at_most(5), (0, vec![0, 0, 0]));
    }

    #[test]
    fn single_answers_reject_profitable_unlimited_zero_weight() {
        let infinite = bag(&[(3, 0, None), (0, 1, None)]);
        assert!(std::panic::catch_unwind(|| infinite.best(0)).is_err());
        assert!(std::panic::catch_unwind(|| infinite.best_exact(0)).is_err());
        assert!(std::panic::catch_unwind(|| infinite.reconstruct_exact(0)).is_err());
        assert!(std::panic::catch_unwind(|| infinite.reconstruct_at_most(0)).is_err());
    }

    #[test]
    #[should_panic(
        expected = "unbounded knapsack optimum: positive-value unlimited zero-weight item"
    )]
    fn rejects_unlimited_profitable_zero_weight() {
        knapsack_unlimited(&[(0, 1)], 0);
    }
}

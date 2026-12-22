use crate::collections::bit_set::BitSet;

/// Reachable sums for a mix of single-use, bounded and unlimited rows.
///
/// Zero-weight rows are inert. A capacity must allow `capacity + 1` to fit in
/// `usize`, and the requested table must fit in memory.
#[derive(Default)]
pub struct SubsetSum {
    rows: Vec<(usize, usize)>,
}

impl SubsetSum {
    /// Starts with no rows. The empty selection reaches zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a row with one available copy of `weight`.
    pub fn add_once(&mut self, weight: usize) {
        self.add_bounded(weight, 1);
    }

    /// Appends a row with at most `count` copies of `weight`.
    pub fn add_bounded(&mut self, weight: usize, count: usize) {
        self.rows.push((weight, count));
    }

    /// Appends a row with unlimited copies of `weight`.
    pub fn add_unlimited(&mut self, weight: usize) {
        self.add_bounded(weight, usize::MAX);
    }

    /// Returns reachability for every exact sum from zero through `capacity`.
    pub fn solve(&self, capacity: usize) -> BitSet {
        solve(self.rows.iter().copied(), capacity, false).bits
    }

    /// Returns the largest reachable sum at most `capacity`.
    pub fn best(&self, capacity: usize) -> usize {
        best(&self.solve(capacity))
    }

    /// Returns one copy count per original row for the exact sum, if reachable.
    pub fn reconstruct_exact(&self, capacity: usize) -> Option<Vec<usize>> {
        if capacity == 0 {
            return Some(vec![0; self.rows.len()]);
        }
        let solution = solve(self.rows.iter().copied(), capacity, true);
        solution.bits[capacity].then(|| solution.counts(&self.rows, capacity))
    }

    /// Returns the largest reachable sum at most `capacity` and one copy count
    /// per original row in insertion order.
    pub fn reconstruct_at_most(&self, capacity: usize) -> (usize, Vec<usize>) {
        if capacity == 0 {
            return (0, vec![0; self.rows.len()]);
        }
        let solution = solve(self.rows.iter().copied(), capacity, true);
        let sum = best(&solution.bits);
        (sum, solution.counts(&self.rows, sum))
    }
}

/// Returns exact-sum reachability through `capacity` with one copy per entry.
pub fn subset_sum(weights: &[usize], capacity: usize) -> BitSet {
    solve(weights.iter().map(|&weight| (weight, 1)), capacity, false).bits
}

/// Returns exact-sum reachability through `capacity` for `(weight, count)` rows.
pub fn subset_sum_bounded(rows: &[(usize, usize)], capacity: usize) -> BitSet {
    solve(rows.iter().copied(), capacity, false).bits
}

/// Returns exact-sum reachability through `capacity` with unlimited copies.
pub fn subset_sum_unlimited(weights: &[usize], capacity: usize) -> BitSet {
    solve(
        weights.iter().map(|&weight| (weight, usize::MAX)),
        capacity,
        false,
    )
    .bits
}

fn best(bits: &BitSet) -> usize {
    let (index, word) = bits
        .raw_iter()
        .enumerate()
        .rfind(|&(_, word)| *word != 0)
        .unwrap();
    64 * index + 63 - word.leading_zeros() as usize
}

struct Chunk {
    weight: usize,
    group: usize,
}

enum Trace {
    Packed {
        first_chunk: Vec<usize>,
        chunks: Vec<Chunk>,
    },
    Linear {
        first_step: Vec<u32>,
        weights: Vec<usize>,
    },
}

struct Solution {
    bits: BitSet,
    groups: Vec<(usize, usize)>,
    trace: Option<Trace>,
}

impl Solution {
    fn counts(self, rows: &[(usize, usize)], mut sum: usize) -> Vec<usize> {
        let Self {
            mut groups, trace, ..
        } = self;
        for (_, used) in &mut groups {
            *used = 0;
        }
        match trace.unwrap() {
            Trace::Packed {
                first_chunk,
                chunks,
            } => {
                while sum != 0 {
                    let Chunk { weight, group } = chunks[first_chunk[sum]];
                    let (unit, used) = &mut groups[group];
                    *used += weight / *unit;
                    sum -= weight;
                }
            }
            Trace::Linear {
                first_step,
                weights,
            } => {
                while sum != 0 {
                    let weight = weights[first_step[sum] as usize - 1];
                    let group = groups.binary_search_by_key(&weight, |&(w, _)| w).unwrap();
                    groups[group].1 += 1;
                    sum -= weight;
                }
            }
        }
        rows.iter()
            .map(|&(weight, limit)| {
                let Ok(group) = groups.binary_search_by_key(&weight, |&(w, _)| w) else {
                    return 0;
                };
                let remaining = &mut groups[group].1;
                let copies = (*remaining).min(limit);
                *remaining -= copies;
                copies
            })
            .collect()
    }
}

fn solve(
    rows: impl ExactSizeIterator<Item = (usize, usize)> + Clone,
    capacity: usize,
    trace: bool,
) -> Solution {
    let len = capacity
        .checked_add(1)
        .expect("subset sum capacity is too large");
    let (groups, single_use) = group_rows(rows, capacity);
    let chunks = binary_chunks(&groups);
    let (bits, trace) = match linear_total(&groups, &chunks, capacity, single_use) {
        Some(total) => {
            let weights: Vec<_> = groups
                .iter()
                .flat_map(|&(weight, count)| std::iter::repeat(weight).take(count))
                .collect();
            let first_step = linear(&weights, total);
            let mut words = vec![0; len.div_ceil(64)];
            for (dest, steps) in words.iter_mut().zip(first_step.chunks(64)) {
                for (bit, &step) in steps.iter().enumerate() {
                    *dest |= u64::from(step != u32::MAX) << bit;
                }
            }
            (
                BitSet::from_words(len, words),
                trace.then_some(Trace::Linear {
                    first_step,
                    weights,
                }),
            )
        }
        None if trace => {
            let mut first_chunk = vec![0; len];
            let bits = packed::<true>(&chunks, capacity, &mut first_chunk);
            (
                bits,
                Some(Trace::Packed {
                    first_chunk,
                    chunks,
                }),
            )
        }
        None => (packed::<false>(&chunks, capacity, &mut []), None),
    };
    Solution {
        bits,
        groups,
        trace,
    }
}

fn group_rows(
    rows: impl ExactSizeIterator<Item = (usize, usize)> + Clone,
    capacity: usize,
) -> (Vec<(usize, usize)>, bool) {
    let row_count = rows.len();
    // Avoid a histogram pass when the input consists of identical single-use rows.
    if let Some(row @ (weight, 1)) = rows.clone().next() {
        if rows.clone().all(|other| other == row) {
            let groups = if weight == 0 || weight > capacity {
                Vec::new()
            } else {
                vec![(weight, row_count.min(capacity / weight))]
            };
            return (groups, true);
        }
    }

    let rows = rows.filter(|&(weight, count)| weight != 0 && weight <= capacity && count != 0);
    let (max_weight, useful_rows, single_use) = rows.clone().fold(
        (0, 0, true),
        |(max_weight, useful_rows, single_use), (weight, count)| {
            (
                max_weight.max(weight),
                useful_rows + 1,
                single_use && count == 1,
            )
        },
    );
    let groups = if max_weight <= useful_rows {
        // Scan a frequency table only when its range fits the useful input size.
        let mut counts = vec![0usize; max_weight + 1];
        for (weight, count) in rows {
            let copies = &mut counts[weight];
            *copies += count.min(capacity / weight - *copies);
        }
        counts
            .into_iter()
            .enumerate()
            .filter(|&(_, count)| count != 0)
            .collect()
    } else {
        let mut rows: Vec<_> = rows.collect();
        rows.sort_unstable_by_key(|&(weight, _)| weight);

        let mut groups: Vec<(usize, usize)> = Vec::new();
        let mut limit = 0;
        for (weight, count) in rows {
            if let Some((last, copies)) = groups.last_mut() {
                if weight == *last {
                    *copies += count.min(limit - *copies);
                    continue;
                }
            }
            limit = capacity / weight;
            groups.push((weight, count.min(limit)));
        }
        groups
    };
    (groups, single_use)
}

fn binary_chunks(groups: &[(usize, usize)]) -> Vec<Chunk> {
    let mut chunks = Vec::with_capacity(groups.len());
    for (group, &(weight, mut count)) in groups.iter().enumerate() {
        let mut copies = 1;
        while copies < count {
            chunks.push(Chunk {
                weight: weight * copies,
                group,
            });
            count -= copies;
            copies *= 2;
        }
        chunks.push(Chunk {
            weight: weight * count,
            group,
        });
    }
    chunks.sort_unstable_by_key(|chunk| chunk.weight);
    chunks
}

fn linear_total(
    groups: &[(usize, usize)],
    chunks: &[Chunk],
    capacity: usize,
    single_use: bool,
) -> Option<usize> {
    if !single_use || chunks.is_empty() {
        return None;
    }
    // The full recurrence keeps timestamps plus two frontiers of u32 entries.
    let budget = capacity.saturating_mul(2).min(8_000_000);
    let mut total = 0;
    for &(weight, count) in groups {
        let contribution = weight * count;
        if contribution > budget - total {
            return None;
        }
        total += contribution;
    }

    // One linear entry is costlier than one packed word update.
    let mut prefix = 0;
    let mut visits = 0;
    for &Chunk { weight, .. } in chunks {
        prefix += weight.min(capacity - prefix);
        visits += prefix / 64 - weight / 64 + 1;
        if visits >= 4 * (total + 1) {
            return Some(total);
        }
    }
    None
}

// Um_nik's first-reached-prefix recurrence (Codeforces blog 160077).
fn linear(weights: &[usize], total: usize) -> Vec<u32> {
    let mut first_step = vec![u32::MAX; total + 1];
    let mut previous = weights[0];
    let mut prefix = previous;
    first_step[0] = 0;
    first_step[previous] = 1;
    let mut old = vec![previous as u32];
    let mut new = Vec::new();
    for (index, &weight) in weights[1..].iter().enumerate() {
        let step = (index + 2) as u32;
        prefix += weight;
        new.clear();
        // New sums occur in runs of stride previous. Both candidates derive
        // from the sums first reached at the last step, across the full range.
        for &sum in &old {
            let sum = sum as usize;
            for mut next in [sum + previous, prefix - sum] {
                while next >= weight
                    && next <= prefix
                    && first_step[next] == u32::MAX
                    && first_step[next - weight] < step
                {
                    first_step[next] = step;
                    new.push(next as u32);
                    next += previous;
                }
            }
        }
        std::mem::swap(&mut old, &mut new);
        previous = weight;
    }
    first_step
}

fn packed<const TRACE: bool>(chunks: &[Chunk], cap: usize, first_chunk: &mut [usize]) -> BitSet {
    let mut words = vec![0; cap / 64 + 1];
    words[0] = 1;
    let mut prefix = 0;
    for (index, &Chunk { weight, .. }) in chunks.iter().enumerate() {
        prefix += weight.min(cap - prefix);
        let last = prefix / 64;
        let word_shift = weight / 64;
        let bit_shift = weight % 64;
        // Descending destinations preserve each chunk's source words.
        if bit_shift == 0 {
            for dest in (word_shift..=last).rev() {
                let shifted = words[dest - word_shift];
                merge_word::<TRACE>(&mut words[dest], shifted, dest, index, first_chunk);
            }
        } else {
            for dest in (word_shift + 1..=last).rev() {
                let source = dest - word_shift;
                let shifted =
                    (words[source] << bit_shift) | (words[source - 1] >> (64 - bit_shift));
                merge_word::<TRACE>(&mut words[dest], shifted, dest, index, first_chunk);
            }
            let shifted = words[0] << bit_shift;
            merge_word::<TRACE>(
                &mut words[word_shift],
                shifted,
                word_shift,
                index,
                first_chunk,
            );
        }
    }
    BitSet::from_words(cap + 1, words)
}

#[inline]
fn merge_word<const TRACE: bool>(
    word: &mut u64,
    shifted: u64,
    dest: usize,
    index: usize,
    first_chunk: &mut [usize],
) {
    if TRACE {
        let base = dest * 64;
        let mut discovered = shifted & !*word;
        while discovered != 0 {
            let sum = base + discovered.trailing_zeros() as usize;
            if sum >= first_chunk.len() {
                break;
            }
            first_chunk[sum] = index;
            discovered &= discovered - 1;
        }
    }
    *word |= shifted;
}

#[cfg(test)]
mod tests {
    use crate::collections::bit_set::BitSet;
    use crate::misc::knapsack::{subset_sum, subset_sum_bounded, subset_sum_unlimited, SubsetSum};

    #[derive(Copy, Clone)]
    enum Limit {
        Once,
        Bounded(usize),
        Unlimited,
    }

    impl Limit {
        fn max(self) -> usize {
            match self {
                Self::Once => 1,
                Self::Bounded(count) => count,
                Self::Unlimited => usize::MAX,
            }
        }
    }

    fn bag(rows: &[(usize, Limit)]) -> SubsetSum {
        let mut bag = SubsetSum::new();
        for &(weight, limit) in rows {
            match limit {
                Limit::Once => bag.add_once(weight),
                Limit::Bounded(count) => bag.add_bounded(weight, count),
                Limit::Unlimited => bag.add_unlimited(weight),
            }
        }
        bag
    }

    fn enumerate(rows: &[(usize, Limit)], sum: usize, reachable: &mut [bool]) {
        let Some((&(weight, limit), rest)) = rows.split_first() else {
            reachable[sum] = true;
            return;
        };
        let copies = if weight == 0 {
            0
        } else {
            limit.max().min((reachable.len() - 1 - sum) / weight)
        };
        for used in 0..=copies {
            enumerate(rest, sum + weight * used, reachable);
        }
    }

    fn assert_counts(rows: &[(usize, Limit)], counts: &[usize], expected: usize) {
        assert_eq!(counts.len(), rows.len());
        let mut sum = 0;
        for (&(weight, limit), &count) in rows.iter().zip(counts) {
            assert!(count <= limit.max());
            if weight == 0 {
                assert_eq!(count, 0);
            }
            sum += weight * count;
        }
        assert_eq!(sum, expected);
    }

    fn assert_table(table: &BitSet, expected: &[bool]) {
        assert_eq!(table.len(), expected.len());
        for (sum, &reachable) in expected.iter().enumerate() {
            assert_eq!(table[sum], reachable, "sum {sum}");
        }
        assert_eq!(table.count_ones(), expected.iter().filter(|&&b| b).count());
    }

    fn check(rows: &[(usize, Limit)], bag: &SubsetSum, capacity: usize) {
        let mut expected = vec![false; capacity + 1];
        enumerate(rows, 0, &mut expected);
        assert_table(&bag.solve(capacity), &expected);
        let best = expected.iter().rposition(|&b| b).unwrap();
        assert_eq!(bag.best(capacity), best);
        let (actual, counts) = bag.reconstruct_at_most(capacity);
        assert_eq!(actual, best);
        assert_counts(rows, &counts, best);
        match bag.reconstruct_exact(capacity) {
            Some(counts) => {
                assert!(expected[capacity]);
                assert_counts(rows, &counts, capacity);
            }
            None => assert!(!expected[capacity]),
        }
    }

    #[test]
    fn exhaustive_mixed_rows() {
        fn visit(rows: &mut Vec<(usize, Limit)>) {
            let bag = bag(rows);
            for capacity in 0..=9 {
                check(rows, &bag, capacity);
            }
            if rows.len() < 3 {
                for weight in [0, 1, 3] {
                    for limit in [
                        Limit::Once,
                        Limit::Bounded(0),
                        Limit::Bounded(2),
                        Limit::Unlimited,
                    ] {
                        rows.push((weight, limit));
                        visit(rows);
                        rows.pop();
                    }
                }
            }
        }
        visit(&mut Vec::new());
    }

    #[test]
    fn uniform_wrappers_match_enumeration() {
        for weights in [&[][..], &[0, 1, 1, 3, 5][..], &[2, 3, 4], &[usize::MAX, 2]] {
            let bounded: Vec<_> = weights
                .iter()
                .copied()
                .zip([usize::MAX, 0, 2, 1, 1])
                .collect();
            for capacity in 0..=10 {
                for (rows, table) in [
                    (
                        weights
                            .iter()
                            .map(|&w| (w, Limit::Once))
                            .collect::<Vec<_>>(),
                        subset_sum(weights, capacity),
                    ),
                    (
                        weights.iter().map(|&w| (w, Limit::Unlimited)).collect(),
                        subset_sum_unlimited(weights, capacity),
                    ),
                    (
                        bounded
                            .iter()
                            .map(|&(w, k)| (w, Limit::Bounded(k)))
                            .collect(),
                        subset_sum_bounded(&bounded, capacity),
                    ),
                ] {
                    let mut expected = vec![false; capacity + 1];
                    enumerate(&rows, 0, &mut expected);
                    assert_table(&table, &expected);
                }
            }
        }
        assert!(subset_sum(&[2, 3, 4], 4)[4]);
        assert!(SubsetSum::default().solve(0)[0]);
    }

    #[test]
    fn smart_shopper_samples() {
        for (weights, capacity, best) in [
            (&[3, 5, 4][..], 10, 9),
            (&[6, 8, 3, 11, 7][..], 20, 20),
            (&[12, 25, 8, 33, 17, 45, 6, 19, 30, 14][..], 100, 100),
        ] {
            let rows: Vec<_> = weights.iter().map(|&w| (w, Limit::Once)).collect();
            assert_eq!(bag(&rows).best(capacity), best);
        }
    }

    #[test]
    fn reused_builder_and_whole_word_shifts() {
        let rows = [
            (0, Limit::Bounded(usize::MAX)),
            (1, Limit::Once),
            (63, Limit::Once),
            (64, Limit::Bounded(usize::MAX)),
            (64, Limit::Once),
            (65, Limit::Once),
            (128, Limit::Once),
            (129, Limit::Bounded(0)),
            (usize::MAX, Limit::Unlimited),
        ];
        let bag = bag(&rows);
        for capacity in [129, 63, 0, 129] {
            check(&rows, &bag, capacity);
        }
    }

    #[test]
    fn backends_match_enumeration() {
        use super::{binary_chunks, group_rows, linear, packed};

        for weights in [&[2, 3, 4][..], &[5, 1, 3, 1, 6], &[128, 64, 65, 63, 1]] {
            let rows: Vec<_> = weights.iter().map(|&w| (w, Limit::Once)).collect();
            let total = weights.iter().sum();
            let first_step = linear(weights, total);
            for capacity in 0..=total {
                let mut expected = vec![false; capacity + 1];
                enumerate(&rows, 0, &mut expected);
                let (groups, _) = group_rows(weights.iter().map(|&w| (w, 1)), capacity);
                assert_table(
                    &packed::<false>(&binary_chunks(&groups), capacity, &mut []),
                    &expected,
                );
                for (sum, &reachable) in expected.iter().enumerate() {
                    assert_eq!(first_step[sum] != u32::MAX, reachable);
                }
            }
        }
    }

    #[test]
    fn linear_selector_respects_retained_sum_budget() {
        use super::{binary_chunks, group_rows, linear_total};

        let rows = (1..1_001).map(|w| (2 * w, 1));
        let (groups, single_use) = group_rows(rows, 500_499);
        let chunks = binary_chunks(&groups);
        assert!(single_use);
        assert_eq!(linear_total(&groups, &chunks, 500_499, single_use), None);
        assert_eq!(
            linear_total(&groups, &chunks, 500_500, single_use),
            Some(1_001_000)
        );
    }

    #[test]
    fn capped_dense_input_selects_linear() {
        use super::{solve, Trace};

        let capacity = 600_001;
        let rows: Vec<_> = (1..=1_000).map(|w| (2 * w, Limit::Once)).collect();
        let solution = solve(rows.iter().map(|&(w, _)| (w, 1)), capacity, true);
        let Some(Trace::Linear { first_step, .. }) = &solution.trace else {
            panic!("expected the linear backend on a dense input");
        };
        let total: usize = rows.iter().map(|&(w, _)| w).sum();
        assert_eq!(first_step.len(), total + 1);
        assert!(total > capacity);
        // The weights 1 through 1,000 fill the interval from 0 to their sum.
        for sum in 0..=capacity {
            assert_eq!(solution.bits[sum], sum % 2 == 0);
        }
        let bag = bag(&rows);
        let (best, counts) = bag.reconstruct_at_most(capacity);
        assert_eq!(best, capacity - 1);
        assert_counts(&rows, &counts, best);
        assert!(bag.reconstruct_exact(capacity).is_none());
        let counts = bag.reconstruct_exact(capacity - 1).unwrap();
        assert_counts(&rows, &counts, capacity - 1);
    }
}

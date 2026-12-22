//! Subset-sum methods for positive integer weights and small total sums.

use algo_lib::collections::bit_set::BitSet;

/// Um_nik's O(S) algorithm (Codeforces blog 160077).
/// Each entry records its first reachable prefix length, or `u32::MAX`.
pub fn linear(a: &[usize]) -> Vec<u32> {
    let total: usize = a.iter().sum();
    let mut first_step = vec![u32::MAX; total + 1];
    first_step[0] = 0;
    let Some((&first, rest)) = a.split_first() else {
        return first_step;
    };

    first_step[first] = 1;
    let mut previous = first;
    let mut prefix = first;
    let mut old = vec![first];
    let mut new = Vec::new();
    for (index, &weight) in rest.iter().enumerate() {
        let step = (index + 2) as u32;
        prefix += weight;
        new.clear();

        // The new sums form runs with stride `previous`. Every run starts at one of
        // the two candidates generated from a sum first reached at the last step.
        for &p in &old {
            for mut x in [p + previous, prefix - p] {
                while x >= weight
                    && x <= prefix
                    && first_step[x] == u32::MAX
                    && first_step[x - weight] < step
                {
                    first_step[x] = step;
                    new.push(x);
                    x += previous;
                }
            }
        }
        std::mem::swap(&mut old, &mut new);
        previous = weight;
    }
    first_step
}

/// Reachability through `cap` after removing overweight items and surplus copies.
/// First-reached timestamps refer to the filtered input.
pub fn trimmed(a: &[usize], cap: usize) -> Vec<u32> {
    let mut retained = Vec::new();
    let mut used = vec![0usize; cap + 1];
    for &weight in a {
        if weight <= cap && used[weight] <= cap - weight {
            used[weight] += weight;
            retained.push(weight);
        }
    }
    drop(used);

    // The linear recurrence still needs the entire range of retained sums.
    let mut first_step = linear(&retained);
    first_step.resize(cap + 1, u32::MAX);
    first_step
}

/// errorgorn's multiplicity reduction (Codeforces blog 98663, Subset Sum Speedup 1).
/// Preserves reachability through `limit`.
pub fn group(a: &[usize], limit: usize) -> Vec<usize> {
    group_impl::<true>(a, limit)
}

fn group_impl<const CAPPED: bool>(a: &[usize], limit: usize) -> Vec<usize> {
    let mut counts = vec![0u32; limit + 1];
    let mut last = 0;
    for &weight in a {
        if CAPPED && weight > limit {
            continue;
        }
        counts[weight] += 1;
        last = last.max(weight);
    }

    let mut weights = Vec::new();
    let mut weight = 1;
    while weight <= last {
        let count = counts[weight];
        if count != 0 {
            let keep = 2 - count % 2;
            weights.push(weight);
            if keep == 2 {
                weights.push(weight);
            }

            let carry = (count - keep) / 2;
            if carry != 0 && (!CAPPED || weight <= limit / 2) {
                let next = weight * 2;
                counts[next] += carry;
                if weight == last {
                    // This carry is the only remaining bucket.
                    weight = next;
                    last = next;
                    continue;
                }
                last = last.max(next);
            }
        }
        weight += 1;
    }
    weights
}

pub fn grouped(a: &[usize]) -> BitSet {
    let total: usize = a.iter().sum();
    grouped_impl::<false>(a, total)
}

pub fn grouped_up_to(a: &[usize], cap: usize) -> BitSet {
    grouped_impl::<true>(a, cap)
}

fn grouped_impl<const CAPPED: bool>(a: &[usize], limit: usize) -> BitSet {
    let mut bits = BitSet::new(limit + 1);
    bits.set(0);
    for weight in group_impl::<CAPPED>(a, limit) {
        bits.shift_left_or(weight);
    }
    bits
}

pub fn bounded(a: &[usize]) -> Vec<u64> {
    let total: usize = a.iter().sum();
    packed::<false>(&group_impl::<false>(a, total), total)
}

pub fn bounded_up_to(a: &[usize], cap: usize) -> Vec<u64> {
    packed::<true>(&group(a, cap), cap)
}

/// errorgorn's binary decomposition of equal-weight runs (Codeforces blog 98663).
pub fn binary(a: &[usize]) -> Vec<u64> {
    let total: usize = a.iter().sum();
    packed::<false>(&binary_group::<false>(a, total), total)
}

pub fn binary_up_to(a: &[usize], cap: usize) -> Vec<u64> {
    packed::<true>(&binary_group::<true>(a, cap), cap)
}

fn binary_group<const CAPPED: bool>(a: &[usize], limit: usize) -> Vec<usize> {
    let mut weights = if CAPPED {
        a.iter()
            .copied()
            .filter(|&weight| weight <= limit)
            .collect()
    } else {
        a.to_vec()
    };
    weights.sort_unstable();
    let mut read = 0;
    let mut write = 0;
    while read < weights.len() {
        let weight = weights[read];
        let start = read;
        read += 1;
        while read < weights.len() && weights[read] == weight {
            read += 1;
        }

        // A run emits at most as many entries as it consumed, so reuse its storage.
        let mut count = read - start;
        if CAPPED {
            count = count.min(limit / weight);
        }
        let mut chunk = 1;
        while chunk < count {
            weights[write] = weight * chunk;
            write += 1;
            count -= chunk;
            chunk *= 2;
        }
        weights[write] = weight * count;
        write += 1;
    }
    weights.truncate(write);
    weights.sort_unstable();
    weights
}

fn packed<const CAPPED: bool>(weights: &[usize], limit: usize) -> Vec<u64> {
    let mut bits = vec![0u64; limit / 64 + 1];
    bits[0] = 1;
    let mut prefix = 0;
    for &weight in weights {
        if CAPPED {
            if weight > limit {
                continue;
            }
            prefix += weight.min(limit - prefix);
        } else {
            prefix += weight;
        }
        let last = prefix / 64;
        let word_shift = weight / 64;
        let bit_shift = weight % 64;

        // Descending destination indices preserve the source words for this item.
        if bit_shift == 0 {
            for dest in (word_shift..=last).rev() {
                bits[dest] |= bits[dest - word_shift];
            }
        } else {
            for dest in (word_shift + 1..=last).rev() {
                let source = dest - word_shift;
                bits[dest] |= (bits[source] << bit_shift) | (bits[source - 1] >> (64 - bit_shift));
            }
            bits[word_shift] |= bits[0] << bit_shift;
        }
    }
    if CAPPED {
        *bits.last_mut().unwrap() &= u64::MAX >> (63 - limit % 64);
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(a: &[usize]) {
        let total: usize = a.iter().sum();
        let mut expected = vec![u32::MAX; total + 1];
        expected[0] = 0;
        let mut prefix = 0;
        for (index, &weight) in a.iter().enumerate() {
            prefix += weight;
            for sum in (weight..=prefix).rev() {
                if expected[sum] == u32::MAX && expected[sum - weight] != u32::MAX {
                    expected[sum] = (index + 1) as u32;
                }
            }
        }

        // First-reached timestamps compare reachability for every prefix.
        assert_eq!(linear(a), expected, "weights {a:?}");
        let mut words = vec![0u64; total / 64 + 1];
        for (sum, &step) in expected.iter().enumerate() {
            if step != u32::MAX {
                words[sum / 64] |= 1 << (sum % 64);
            }
        }
        let bits = grouped(a);
        assert_eq!(bits.len(), total + 1, "weights {a:?}");
        assert_eq!(
            bits.raw_iter().copied().collect::<Vec<_>>(),
            words,
            "weights {a:?}"
        );
        assert_eq!(bounded(a), words, "weights {a:?}");
        assert_eq!(binary(a), words, "weights {a:?}");
    }

    fn check_up_to(a: &[usize], cap: usize) {
        let mut expected = vec![false; cap + 1];
        expected[0] = true;
        for &weight in a {
            for sum in (weight..=cap).rev() {
                expected[sum] |= expected[sum - weight];
            }
        }

        let first_step = trimmed(a, cap);
        assert_eq!(first_step.len(), cap + 1, "weights {a:?}, cap {cap}");
        let mut words = vec![0u64; cap / 64 + 1];
        for (sum, &reachable) in expected.iter().enumerate() {
            assert_eq!(
                first_step[sum] != u32::MAX,
                reachable,
                "weights {a:?}, cap {cap}, sum {sum}"
            );
            if reachable {
                words[sum / 64] |= 1 << (sum % 64);
            }
        }
        let bits = grouped_up_to(a, cap);
        assert_eq!(bits.len(), cap + 1, "weights {a:?}, cap {cap}");
        assert!(
            bits.raw_iter().copied().eq(words.iter().copied()),
            "weights {a:?}, cap {cap}"
        );
        assert_eq!(bounded_up_to(a, cap), words, "weights {a:?}, cap {cap}");
        assert_eq!(binary_up_to(a, cap), words, "weights {a:?}, cap {cap}");
    }

    #[test]
    fn exhaustive_small_inputs() {
        fn visit(a: &mut Vec<usize>) {
            check(a);
            let total: usize = a.iter().sum();
            for cap in 0..=total + 1 {
                check_up_to(a, cap);
            }
            if a.len() < 6 {
                for weight in 1..=5 {
                    a.push(weight);
                    visit(a);
                    a.pop();
                }
            }
        }
        visit(&mut Vec::new());
    }

    #[test]
    fn packed_word_boundaries() {
        for sum in [63, 64, 65, 127, 128, 129] {
            check(&[sum]);
            check(&[1, sum - 1]);
            check(&[sum - 1, 1]);
        }
        check(&[63, 64, 65, 127, 128, 129]);
        check(&[192, 128, 64, 64, 64, 1]);
        for cap in [0, 1, 62, 63, 64, 65, 66, 126, 127, 128, 129, 130, 1024] {
            check_up_to(&[1, 63, 64, 65, 127, 128, 129], cap);
            check_up_to(&[192, 128, 64, 64, 64, 1], cap);
        }
    }

    #[test]
    fn repeated_weights_and_carries() {
        assert_eq!(group(&[1; 16], 16), [1, 1, 2, 4, 8]);
        assert_eq!(group(&[1, 1, 1, 2, 2, 2, 4], 13), [1, 2, 2, 4, 4]);
        assert_eq!(binary_group::<false>(&[1; 12], 12), [1, 2, 4, 5]);
        assert_eq!(binary_group::<false>(&[2, 1, 1, 1, 2, 2], 9), [1, 2, 2, 4]);
        for (count, weight) in [(255, 1), (1024, 1), (65, 2), (17, 63), (18, 64), (17, 65)] {
            let a = vec![weight; count];
            check(&a);
            for cap in [0, weight - 1, weight, 2 * weight, count * weight / 2] {
                check_up_to(&a, cap);
            }
        }
    }

    #[test]
    fn capped_filtering() {
        check_up_to(&[2, 2, 3], 3);
        check_up_to(&[usize::MAX, 2, usize::MAX, 2, 3], 3);
        check_up_to(&[usize::MAX, 1], 0);
        check_up_to(&[usize::MAX, 1], 13);
        assert_eq!(trimmed(&[2, 2, 3], 3), [0, u32::MAX, 1, 2]);
    }

    #[test]
    fn seeded_random_inputs() {
        let mut state = 0x71eb_19cb_09a8_b984u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 32) as usize
        };
        for max_weight in [3, 65, 257] {
            for _ in 0..80 {
                let len = next() % 40;
                let a: Vec<_> = (0..len).map(|_| next() % max_weight + 1).collect();
                check(&a);
                let total: usize = a.iter().sum();
                for cap in [max_weight / 3, total / 3, total / 2, total] {
                    check_up_to(&a, cap);
                }
            }
        }
    }
}

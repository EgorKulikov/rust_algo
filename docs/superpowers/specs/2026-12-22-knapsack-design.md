# Knapsack and subset sum

## Purpose

Add reusable one-dimensional backpack solvers to `algo_lib::misc::knapsack`, alongside the existing Hungarian algorithm. A contest solution should be able to compute a table through a capacity C, obtain the best answer within C, or recover the item counts for one requested answer. Single-use, bounded and unlimited items may appear together. The library stays dependency-free on Rust 1.78 and edition 2021.

## Approaches

Egor chose **both builders and short slice functions**. Builders handle mixed limits and preserve input order. Slice functions keep the common uniform cases short. Functions alone would require explicit tags even for a simple mixed instance. Builders alone would require a loop for the common slice case. Two separate builders keep the result types natural for reachability and value optimization.

Egor chose **one-answer reconstruction on demand**. The builders keep just the inputs. Ordinary solves return all exact results without a history table. Reconstructing runs a dedicated solve. Retaining enough history for repeated arbitrary queries would add memory to a different workload.

## Proposed public API

Both builders support `new()` and `Default`. Adding an item appends one input row. Calling solve or reconstruct borrows the builder immutably, so it remains reusable. All capacities, weights and counts are `usize`.

| Operation | `SubsetSum` | `Knapsack<V>` |
|---|---|---|
| One copy | `add_once(w)` | `add_once(w, value)` |
| At most k copies | `add_bounded(w, k)` | `add_bounded(w, value, k)` |
| Unlimited | `add_unlimited(w)` | `add_unlimited(w, value)` |
| `solve(c)` | `BitSet` | `Vec<Option<V>>` |
| `best(c)` | Largest reachable weight ≤ c | Highest value at weight ≤ c |
| `reconstruct_exact(c)` | `Option<Vec<usize>>` | `Option<(V, Vec<usize>)>` |
| `reconstruct_at_most(c)` | `(usize, Vec<usize>)` | `(V, Vec<usize>)` |

The six free functions return the same tables as `solve(c)`. Single-use `subset_sum(&[usize], c)` and `knapsack(&[(usize, V)], c)` take weights and weight/value pairs respectively. The `_unlimited` suffix uses the same slice shapes. The `_bounded` suffix appends the copy limit to each row, giving `(weight, limit)` and `(weight, value, limit)`. Share the solver implementations across all entry points.

```rust
let mut bag = Knapsack::new();
bag.add_once(5, 9i64);
bag.add_bounded(3, 5, 2);
bag.add_unlimited(2, 3);
assert_eq!(bag.solve(11)[11], Some(19));
assert_eq!(bag.reconstruct_at_most(11), (19, vec![1, 2, 0]));
assert!(subset_sum(&[2, 3, 4], 4)[4]);
```

## Contracts

- Tables include every exact weight from 0 to C. Unreachable weights have a clear bit or `None`. At-most queries allow the empty selection and prefer the smaller weight on a value tie. Any optimal selection at that weight is valid.
- Return one count per original row, including duplicate weights, skipped rows and zero limits. Single-use counts are zero or one. Repeated copies stay compact.
- Support finite zero-weight items. Unweighted zero weights can be ignored. Take all profitable finite zero-weight copies in the weighted solver and omit nonpositive ones. Reject an unlimited positive-value zero-weight item explicitly because its optimum is unbounded. Other unlimited zero-weight rows are inert.
- Support signed and unsigned ordered additive values, including negative values for exact targets. Require `Copy + Ord + Zero + Add<Output = V>` with exact, order-preserving addition. Feasible value sums must fit the chosen type. Avoid subtracting unsigned values, constructing numeric sentinels, or evaluating infeasible products. Capacity plus one must fit and the requested table must fit memory.
- Clip copy limits by division before arithmetic. Do not expand an unlimited or huge bound into individual items. Handle `usize::MAX` limits and overweight items without forming an overflowing total.

## Implementation and performance

Use the [local benchmark](../../subset-sum-bench/README.md) for positive-weight subset sum. Group equal weights, clamp their combined multiplicity to what fits, and split into binary chunks. Shift a packed bitset only through the current prefix and cap. For a small number of weights use sorting to avoid a full frequency scan. A trace records only the chunk responsible for each newly reached sum. Reconstruct the amount used per weight and distribute it across original rows respecting their individual limits. Ordinary solves skip this trace. With K chunks, shifts take O(K ⌈(C + 1)/64⌉) word operations at most. Reconstruction adds O(C) trace storage.

For single-use inputs, also use the existing benchmark's linear algorithm when its full retained sum fits a conservative O(C) memory budget and the measured work favors it. Never clip its internal table to C. Keep backend selection private. The implementer chooses the crossover using local release benchmarks, documenting the rule and any exceptions. Test both code paths. The returned reachability table always has C + 1 bits.

For value maximization, use one-dimensional exact-weight DP with descending updates for one copy, ascending updates for unlimited copies, and residue-class monotone queues for bounded copies. Compare candidates at the same weight using actual feasible copy values. Precomputed sums of up to the allowed number of copies avoid negative transformed keys and work with unsigned values. Handle profitable finite zero-weight items separately using repeated doubling with no unused final doubling.

For a weighted witness, use standard divide-and-conquer reconstruction. Split the rows, compute the two exact tables, pick a compatible optimal weight split, release the temporary tables, then recurse. Skip zero-target branches for positive weights. This avoids stale predecessors from overwritten states. Target O(n(C + 1)) time and O(C + n) working memory including returned counts, plus logarithmic time in the limits of profitable zero-weight rows. Ordinary positive-weight solves use O(C) DP memory beyond inputs.

## Validation and scope

Compare every exact answer, both best queries, and reconstructed row counts with exhaustive enumeration on small mixed inputs. Include zero capacity, empty input, ties, negative values, duplicate rows, huge bounds, packed-word boundaries, and a case that would reuse a single item through a stale predecessor. Verify builder and slice agreement. Exercise the archived Smart Shopper and Aladdin's Knapsack patterns. Run checked optimized tests on stable and the MSRV, the stable library suite, formatting and Clippy. Benchmark representative capped and full queries, with and without reconstruction.

[Library Checker’s catalog](https://v3.api.judge.yosupo.jp/problems) on 2026-12-22 had no matching task. [#p Subset Sum](https://judge.yosupo.jp/problem/sharp_p_subset_sum) asks for modular counts, already covered by `PolynomialOps::count_subset_sums`. Leave counting and multidimensional knapsack outside this API. No submission is planned without a matching task.

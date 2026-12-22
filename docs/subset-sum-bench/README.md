# Integer subset sum in Rust

At a total weight of one million, **the linear algorithm wins on many distinct weights**. Small repeated weights and short lists of large weights favor grouped bitsets. The order of the input also affects the linear algorithm.

For contest use, see [the library API and its measurements](#library-api). The results below compare the individual algorithms in isolation.

## Timings at S = 1,000,000

Median milliseconds per call. The best time in each row is bold. Each method computes all reachable sums. The full and prefix bitsets group equal weights with a frequency table. The sorted bitset uses binary grouping without a frequency table.

| Input | Weights | Reachable sums | Linear | Full bitset | Prefix bitset | Sorted bitset |
|---|---:|---:|---:|---:|---:|---:|
| All ones | 1,000,000 | 1,000,001 | 4.572 | 2.308 | **2.125** | 2.424 |
| All 64s | 15,625 | 15,626 | 0.146 | 0.188 | 0.142 | **0.033** |
| Uniform 1–64 | 30,954 | 1,000,001 | 3.898 | 3.925 | **1.352** | 1.392 |
| Uniform 1–1,000 | 1,972 | 1,000,001 | **2.996** | 15.312 | 5.388 | 5.439 |
| Distinct, ascending | 1,413 | 1,000,001 | **2.046** | 14.312 | 5.570 | 5.375 |
| Same weights, shuffled | 1,413 | 1,000,001 | **3.467** | 14.035 | 5.554 | 5.267 |
| One random permutation | 21 | 192,880 | 1.777 | 0.483 | 0.282 | **0.005** |
| Distinct cycle lengths, ascending | 1,412 | 999,999 | **1.998** | 14.412 | 5.493 | 5.248 |

On the ascending distinct input, linear was **7.0× faster** than grouping with the library’s full bitset and **2.63× faster** than the best bitset here. Shuffling the same input raised the linear time by 69%. Both prefix bitsets process weights in sorted order regardless of the input order.

For uniform weights from 1 to 64, shifting the full bitset and running the linear algorithm took nearly the same time. Limiting shifts to the current prefix made the bitset **2.88× faster** than linear.

## Where the result changes

Each cell is the fastest measured bitset time divided by the linear time. **Above 1 favors linear**. The fastest bitset can vary from row to row.

| S | Distinct, ascending | Distinct, shuffled | Uniform 1–⌊√S⌋ | Uniform 1–64 |
|---:|---:|---:|---:|---:|
| 10,000 | 0.28× | 0.22× | 0.24× | 0.25× |
| 100,000 | 0.86× | 0.42× | 0.52× | 0.26× |
| 200,000 | 1.23× | 0.65× | 0.72× | 0.27× |
| 500,000 | 1.95× | 1.14× | 1.10× | 0.32× |
| 1,000,000 | 2.63× | 1.52× | 1.80× | 0.35× |
| 4,000,000 | 4.60× | 3.15× | 3.39× | 0.33× |

The crossover for ascending distinct weights was between 100,000 and 200,000 on this machine. Shuffling the same weights moved it to between 200,000 and 500,000. For uniform weights from 1 to 64 a bitset won at every size tested. Use these ranges as workload-specific measurements. The random inputs in this table use one fixed seed per size.

### Cycle lengths from Codeforces 755F

Both tutorials link [PolandBall and Gifts](https://codeforces.com/problemset/problem/755/F), where cycle lengths are the weights. At the problem limit of one million elements, I also tested 31 random permutations without fixed points. They had 5–22 cycles (median 13) and 32–698,544 reachable sums (median 8,184).

| Method | Median across inputs | Range | Inputs faster than linear |
|---|---:|---:|---:|
| Linear | 94.75 µs | 74.46–6,041 µs | — |
| Full bitset | 362.71 µs | 265.58–465.72 µs | 2/31 |
| Prefix bitset | 242.89 µs | 158.49–300.40 µs | 4/31 |
| Sorted bitset | 7.45 µs | 1.50–16.86 µs | 31/31 |

The sorted bitset won on every random permutation. Its median speedup was **17.7×** using the ratio on each input, with a range of 5.7× to 383×. The frequency table variants can scan hundreds of thousands of empty buckets to group a handful of weights. Sorting those few weights avoids that scan. The difference matters even though the two prefix implementations share their [bitset update](methods.rs#L188).

The same problem also admits the distinct cycle lengths in the main table. That case needs 1,412 shifts, and the linear method wins. Random permutations alone give an incomplete picture of contest performance.

## Reachable sums up to a cap C

For positive weights the packed DP needs just C + 1 bits. Set bit 0 and update with `bits |= bits << w` for each retained item, dropping bits above C. Future shifts only increase the sum. With k shifts the updates cost at most O(k ⌈(C + 1)/64⌉) word operations, plus preprocessing. The histogram methods use O(n + C) preprocessing. The sorted method sorts the weights that fit and then sorts the resulting chunks. Grouping and sorting use extra storage beyond the bitset.

**The linear recurrence cannot simply discard newly reachable sums above C.** With weights `[2, 3, 4]` and C = 4, the second step discovers 3 and 5. At the third step the prefix total is 9. The algorithm discovers 4 from `9 − 5`. Keeping only 3 as the previous new sum gives candidates `3 + 3` and `9 − 3`, both 6. The answer for 4 would be wrong.

The [trimmed linear baseline](methods.rs#L48) ignores weights greater than C and retains at most ⌊C/w⌋ copies of each weight w, preserving their order. No subset with sum at most C can use more. It then runs the full linear algorithm and resizes its answer. The timestamps refer to the filtered input. If its total is S′, the implementation takes O(n + C + S′) time and O(C + S′) space. Even the distinct weights 1 through C have S′ = C(C + 1)/2. Truncating the output vector can leave its original allocation in place.

### Varying C at a fixed S = 1,000,000

Times are milliseconds for the same 1,413 ascending distinct weights as above. The full bitset scans the entire capped table. The other bitsets bound their shifts by both the running prefix sum and C. All timings include preprocessing. The driver checks every sum through C against the original full linear result outside the timed section.

| C | Trimmed linear | Full bitset | Prefix bitset | Sorted bitset |
|---:|---:|---:|---:|---:|
| 1,000 | 1.010 | 0.009 | **0.007** | 0.008 |
| 10,000 | 2.051 | 0.149 | 0.148 | **0.144** |
| 100,000 | 2.069 | 1.407 | **1.253** | 1.258 |
| 250,000 | **1.986** | 3.439 | 2.665 | 2.736 |
| 500,000 | **2.241** | 7.448 | 4.353 | 4.420 |

At C = 10,000, the bitset was **14.2× faster**. All weights already fit individually, so trimming left S′ at one million. At C = 500,000, the linear method was **1.94× faster** than the fastest bitset.

For the other workloads, the table uses the fastest bitset time divided by the trimmed linear time. **Above 1 favors linear.** The same inputs and random seeds are used at each cap.

| C | Distinct, ascending | Distinct, shuffled | Uniform 1–1,000 | Uniform 1–64 | All ones | All 64s |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.007× | 0.004× | 0.006× | 0.082× | 3.176× | 2.832× |
| 10,000 | 0.070× | 0.041× | 0.051× | 0.028× | 2.981× | 2.048× |
| 100,000 | 0.606× | 0.346× | 0.430× | 0.099× | 1.371× | 0.474× |
| 250,000 | 1.342× | 0.726× | 0.893× | 0.186× | 0.755× | 0.256× |
| 500,000 | 1.942× | 1.208× | 1.386× | 0.266× | 0.411× | 0.104× |

Trimming matters particularly for equal weights. With all ones at C = 10,000 the linear method retains just 10,000 items. Each input must still be read. The histogram bitsets count all copies and the sorted bitset sorts the filtered list before limiting the multiplicities.

These measurements use the same three runs of 12 trials as the main table, reversing the cap order on the second run. The capped routines also passed scalar DP checks on 375,977 input and cap combinations across all 19,531 short arrays, plus seeded and boundary cases, on Rust 1.98.1 and 1.78.0.

## What the benchmark measures

Given positive integer weights totaling S, build a table that answers which sums from 0 through S are reachable. The input is already in memory. All four routines return their native tables. The benchmark excludes input generation, parsing, output conversion and verification. It includes summing the weights, grouping where applicable, allocating and initializing storage, computing the table and dropping it.

- **Linear** follows [Um_nik’s O(S) algorithm](https://codeforces.com/blog/entry/160077). It records the first input position that reaches each sum, using `u32::MAX` for unreachable sums. Two reusable vectors hold the sums reached for the first time on consecutive steps.
- **Full bitset** follows [errorgorn’s Subset Sum Speedup 1](https://codeforces.com/blog/entry/98663). For each weight in ascending order, it keeps one copy if the count is odd or two if the positive count is even, carrying the remaining pairs to twice the weight. It calls [`BitSet::shift_left_or`](../../algo_lib/src/collections/bit_set.rs#L166) once per retained item.
- **Prefix bitset** uses the same grouping. Its packed 64-bit shift only visits the range that can contain sums of the weights processed so far.
- **Sorted bitset** uses the other grouping from the same tutorial. It sorts a copy of the input, splits each run into powers of two plus a remainder and sorts the resulting weights before using the same prefix bitset. This avoids allocating a frequency table of size S + 1.

The linear table also supports recovering a subset by walking back through the stored positions. At S = 1,000,000 its entries occupy about 3.81 MiB, and the packed results occupy about 122 KiB each. These sizes exclude temporary storage.

## Setup

I pinned the [driver](benchmark.rs) to logical CPU 0 on an Intel Core Ultra 9 285H under WSL2. Measurements used Rust 1.98.1, x86-64, edition 2021, optimization level 3 and release overflow checks as in this workspace. The [implementations](methods.rs) use safe Rust. Each method does one untimed correctness pass, then doubles the batch size until a batch takes at least 4 ms. Its trial time is elapsed time divided by calls in that batch. The first method rotates across 12 trials. The main table uses the median of three run medians, reversing the sequence of sizes on the second run. Each permutation in the separate 31-input experiment uses one median across 12 trials.

For the repeated and uniform inputs the last weight is clipped to reach S exactly. The distinct inputs start at 1 and increase by one until the next weight would exceed the remaining total. Any remainder goes into the last weight. The shuffled input is the same multiset. The distinct cycle case starts at 2. Random cycles come from shuffling permutations and rejecting any with fixed points. The resulting cycle lengths are in discovery order. Only the subset sum calculation is timed.

## Reproduce

Run from the root of `rust_algo` on Linux. Use an available logical CPU in the `taskset` commands.

```bash
out=$(mktemp -d)
flags=(--edition=2021 -C opt-level=3 -C overflow-checks=yes)
rustc "${flags[@]}" --crate-name algo_lib --crate-type rlib \
    algo_lib/src/lib.rs -o "$out/libalgo_lib.rlib"
flags+=(--extern "algo_lib=$out/libalgo_lib.rlib")
src=docs/subset-sum-bench/benchmark.rs
rustc "${flags[@]}" --test "$src" -o "$out/tests"
"$out/tests"
rustc "${flags[@]}" "$src" -o "$out/bench"
taskset -c 0 "$out/bench" 10000 100000 200000 500000 1000000 4000000 > "$out/times.csv"
taskset -c 0 "$out/bench" --permutations 1000000 > "$out/cycles.csv"
for cap in 1000 10000 100000 250000 500000; do
    taskset -c 0 "$out/bench" --cap "$cap" 1000000 > "$out/cap-$cap.csv"
done
```

In `--cap C` mode, the CSV adds a `cap` column, reports reachable sums only through C and labels the linear columns `trimmed_*`. The driver uses an uncapped reference during verification, so its test inputs must have a manageable total S even when C is small.

Each CSV row gives the input total, workload, input length, number of shifts after the frequency table grouping, number of reachable sums (including zero), trial, and each method's batch size, elapsed nanoseconds and nanoseconds per call. The `grouped` columns refer to the full bitset and `bounded` to the prefix bitset. The `binary` columns refer to the sorted bitset. Inputs are deterministic. For each S the seed is `0x243f6a8885a308d3 ^ S`. Both modes start with that seed. The regular run generates weights before shuffling the permutation. The permutation-only run starts shuffling immediately.

The tests compare against ordinary descending scalar DP for every ordered list of up to six weights in 1–5, 240 seeded random lists and selected word boundaries and carry chains. They also check the first step recorded for each sum. Before measuring any workload, the driver checks agreement at every sum from 0 to S. All tests passed with Rust 1.98.1 and 1.78.0. Two additional runs at S = 1,000,000 used Rust 1.78.0 with AVX2 and overflow checks, and Rust 1.98.1 with overflow checks disabled. Both agreed with the main run on which rows favored linear over the fastest bitset.

## Library API

[`algo_lib::misc::knapsack`](../../algo_lib/src/misc/knapsack/mod.rs) exposes builders for mixed limits and slice helpers for uniform limits. Each table includes every **exact** weight from 0 to C. A builder can also compute the best answer within C or reconstruct one selection. Its counts follow the input rows, including duplicates. A reconstruction call does its own solve.

| Input | Reachable sums as `BitSet` | Maximum values as `Vec<Option<V>>` |
|---|---|---|
| One copy | `subset_sum(&[w], c)` | `knapsack(&[(w, v)], c)` |
| At most k copies per row | `subset_sum_bounded(&[(w, k)], c)` | `knapsack_bounded(&[(w, v, k)], c)` |
| Unlimited | `subset_sum_unlimited(&[w], c)` | `knapsack_unlimited(&[(w, v)], c)` |

### Reachability

[`SubsetSum`](../../algo_lib/src/misc/knapsack/reachability.rs) groups useful rows by weight and clips multiplicities to ⌊C/w⌋. It sorts sparse weights and uses a histogram when the largest useful weight is at most the number of useful rows. Identical single-use rows have a direct counting path. The default algorithm shifts packed words through the current prefix for each binary chunk.

For single-use rows the solver estimates the number of destination words those shifts would visit. It switches to the linear algorithm when that estimate reaches 4(S′ + 1) and the retained total S′ is at most min(2C, 8,000,000). The second condition bounds the temporary timestamp and frontier storage. The full recurrence runs on sorted weights, then the solver packs the result through C. This crossover is a heuristic.

These are median milliseconds per call at S = 1,000,000. The two baselines return their native tables. The builder and slice columns include producing the library’s packed result. The last column times `reconstruct_at_most(c)` from scratch with the same builder.

| Input | C | Linear | Sorted bitset | Builder | Slice | Builder with counts |
|---|---:|---:|---:|---:|---:|---:|
| Distinct, ascending | 10,000 | 3.133 | 0.164 | 0.164 | 0.159 | 0.191 |
| Distinct, ascending | 500,000 | 3.102 | 4.390 | 3.314 | 3.117 | 3.163 |
| Distinct, ascending | 1,000,000 | 2.888 | 5.660 | 3.639 | 3.333 | 3.161 |
| Distinct, shuffled | 1,000,000 | 4.698 | 5.571 | 3.232 | 3.313 | 3.327 |
| Uniform 1–64 | 1,000,000 | 4.606 | 1.448 | 1.368 | 1.347 | 2.586 |
| Uniform 1–1,000 | 1,000,000 | 3.750 | 5.828 | 3.503 | 3.369 | 3.456 |
| All ones | 1,000,000 | 6.024 | 2.579 | 0.995 | 0.380 | 4.360 |
| One random permutation | 1,000,000 | 1.864 | 0.0054 | 0.0057 | 0.0055 | 0.369 |

At C = 10,000 the slice helper and the sorted bitset were within 6 µs on ascending distinct weights. At full capacity the slice helper beat that bitset by 1.70×. The native linear baseline was faster still on that input. Its timestamp vector needs no packing. For a short list of cycle lengths, allocating the first-discovery table for reconstruction costs substantially more than computing reachability alone.

### Maximum value

[`Knapsack<V>`](../../algo_lib/src/misc/knapsack/weighted.rs) uses a descending pass for single-use items, an ascending pass for unlimited items and monotone queues by weight residue for bounded items. Ordinary solves need O(C + 1) extra space. The solver recovers counts by splitting rows in half and recomputing the two tables at the requested weight. It releases both tables before descending into the two halves, keeping extra space at O(n + C + 1).

Each cell gives **solve / reconstruct at most** in milliseconds for 128 rows. The driver uses the same weights (1–64) and signed values (−40 through 120) in each row of the table. Bounded limits range from 2 through 8. Mixed inputs cycle through single-use, bounded and unlimited. At C = 32,768 every available copy fits in both finite workloads.

| Copy limits | C = 256 | C = 4,096 | C = 32,768 |
|---|---:|---:|---:|
| One | 0.040 / 0.154 | 0.726 / 1.988 | 5.039 / 6.424 |
| Bounded | 0.096 / 0.297 | 2.019 / 6.195 | 8.673 / 17.123 |
| Unlimited | 0.026 / 0.088 | 0.461 / 1.578 | 4.042 / 15.938 |
| Mixed | 0.049 / 0.155 | 0.975 / 2.928 | 8.200 / 27.714 |

### Reproduce the library measurements

The [library driver](library.rs) uses the same CPU and Rust settings as above. Each table reports the median of three run medians with seven trials per run. Each trial rotates the first method. Builder construction and checks are outside the timed section. Before measuring, the driver checks reachability against both baselines and validates the reconstructed counts. For weighted inputs it checks the returned weight, value and limits against the exact table. The library tests separately compare small instances with exhaustive enumeration.

Run from the repository root with an available logical CPU.

```bash
out=$(mktemp -d)
flags=(--edition=2021 -C opt-level=3 -C overflow-checks=yes)
rustc "${flags[@]}" --crate-name algo_lib --crate-type rlib \
    algo_lib/src/lib.rs -o "$out/libalgo_lib.rlib"
rustc "${flags[@]}" --extern "algo_lib=$out/libalgo_lib.rlib" \
    docs/subset-sum-bench/library.rs -o "$out/library"
for trial in 1 2 3; do
    taskset -c 0 "$out/library" 1000000 10000 500000 1000000 > "$out/sums-$trial.csv"
    taskset -c 0 "$out/library" --weighted 128 256 4096 32768 > "$out/values-$trial.csv"
done
```

### Smoke-check a contest submission

Run from the repository root in Bash on an x86-64 machine with AVX2, with
stable and 1.78.0 installed and the sibling
`../rust-competitive-helper` dependencies cached in Cargo. The task runs the
contest template's build script, which writes the minimized submission to the
scratch workspace's `main/src/main.rs`. The sample comes from the knapsack
module's doc example.

```bash
out=$(mktemp -d)
work="$out/workspace"
task="$work/tasks/knapsack_smoke"
mkdir -p "$task/src" "$work/main/src"
cp -R algo_lib "$work/"
ln -s "$(realpath ../rust-competitive-helper)" "$out/rust-competitive-helper"
cp templates/build.rs "$task/"
sed 's/\$TASK/knapsack_smoke/g' templates/Cargo.toml > "$task/Cargo.toml"
{
    echo 'fn main() {'
    awk '/^\/\/! ```$/ { example = !example; next } example { print substr($0, 5) }' \
        algo_lib/src/misc/knapsack/mod.rs
    echo '}'
} > "$task/src/main.rs"
(cd "$task" && CARGO_TARGET_DIR="$out/target" CHELPER_SUBMISSION= cargo +stable build --offline)
flags=(--edition=2021 -C opt-level=3 -C overflow-checks=yes)
rustc +stable "${flags[@]}" "$work/main/src/main.rs" -o "$out/stable"
"$out/stable"
rustc +1.78.0 "${flags[@]}" -C target-feature=+avx2 "$work/main/src/main.rs" -o "$out/msrv"
"$out/msrv"
```

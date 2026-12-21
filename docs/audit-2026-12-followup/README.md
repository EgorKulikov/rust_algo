# algo_lib correctness and performance follow-up · 2026-12-21

**12 correctness fixes, 5 documented limits and 5 performance improvements** since `90f36a9`. The [standalone tests](repros.rs) cover 23 cases. On the original snapshot, 22 fail and one checks the accepted rounding of tiny values in F3. After the changes, 15 pass and the eight examples outside the accepted limits still fail. Four additional tests record open API choices and are ignored by default.

**F1–F5** cover silent wrong answers and cyclic predecessors. **P5 and P6** remove quadratic work in repeated `TwoSat` solves and string splitting. See [measurements](#measured-performance) for the tradeoffs in P7–P9 and [verification](#verification-and-reproduction) for how to run the passing cases separately.

This review builds on the [September report](../audit-2026-09/README.md) and [December review](../audit-2026-12/README.md). Previously resolved findings and accepted limitations are excluded. The performance IDs continue the December numbering.

## Decisions since the review

**F1 · Full-width integer roots** (`8b3eec6`). All six methods now accept the full range of `u128` and nonnegative `i128` for positive exponents. Values that fit in `u64` use the existing floating-point estimate with integer corrections. Larger values use a bounded binary search with checked powers. The blanket implementation now requires `Primitive<u128>`. Both original examples pass on Rust 1.78.0 and 1.98.1.

**F2 · Bellman–Ford predecessors** (`cace6ed`). Both [relaxation](../../algo_lib/src/graph/negative_distances.rs#L29) and [negative-cycle detection](../../algo_lib/src/graph/negative_distances.rs#L49) now require a strictly shorter distance. The first predecessor survives ties. The public ordering of `Distance` stays unchanged. On Rust 1.78.0 and 1.98.1, the original example and 20,000 generated graphs passed checks of distances, negative cycles and complete predecessor chains across all three storage layouts.

**F3 · Large values in `WideReal` output** (`6f54ed7`). [Default output](../../algo_lib/src/numbers/wide_real.rs#L654) and [explicit precision](../../algo_lib/src/numbers/wide_real.rs#L175) preserve both components through rounding. Default output retains up to 32 decimal places and trims trailing fractional zeros. Rounding `±1e-40` to `0` is intentional because contest problems generally accept absolute or relative error. Explicit precision requests exactly that many decimal places. On each of Rust 1.78.0 and 1.98.1, 19,881 comparisons against exact arithmetic passed, covering both signs, rounding boundaries, large exponents and subnormal values.

**F4 and F16 · Geometric sums** (`102c9c5`). [The recurrence](../../algo_lib/src/numbers/series.rs#L11) groups adjacent terms, preserving one unpaired term for odd lengths. It needs only `SemiRing + Copy`, takes O(log n) time and O(1) space, and avoids division, ratio comparisons and unused final doubling. Intermediates must still fit in the numeric type. Both original examples and the September series checks passed on Rust 1.78.0 and 1.98.1.

The local benchmark replayed the three `ModInt7` sums per query in the archived U501904 solution, with 16,384 queries per trial and nine paired trials at n = 10⁵, 10⁹ and 10¹⁸. With one codegen unit, the archived workload was close to even on stable and faster on 1.78. Variable modular ratios also got faster. A runtime modular ratio of exactly one took roughly 15% longer at the largest size, an accepted tradeoff.

**F5 · Bulk insertion in multisets** (`088b2c7`, `927dcc9`). [`MultiTreapSet`](../../algo_lib/src/collections/treap/multi_treap_set.rs#L37) now ignores a zero quantity. [`MultiHashSet::insert_few(value, qty)`](../../algo_lib/src/collections/multi_set.rs#L26) returns before hashing for zero and adds positive quantities with one map lookup. Both match [`MultiTreeSet`](../../algo_lib/src/collections/multi_set.rs#L118) for absent and existing keys. On Rust 1.78.0 and 1.98.1, all three sets agreed with a reference map on counts and contents after bulk insertions.

**F6 · Circle intersections far from the origin** (`f72b494`). [`intersect_circle`](../../algo_lib/src/geometry/circle.rs#L44) computes the line through the intersections relative to the first center, intersects it with the circle at the origin and translates the points back in place. This also fixes [`tangent_points`](../../algo_lib/src/geometry/circle.rs#L61) for translated inputs. On Rust 1.78.0 and 1.98.1, 422,500 pairs translated by `(10⁹, −10⁹)` matched the original implementation near the origin in point count and order. The coordinates agreed within `1.2e-7`, about one representable step at that scale.

**F7 · Signed polygon area** (`1cf5851`). [`double_area`](../../algo_lib/src/geometry/polygon.rs#L29) uses the first vertex as the origin for `Real` and `WideReal`. Both opt in through [`Zero::IS_APPROXIMATE`](../../algo_lib/src/numbers/num_traits/algebra.rs#L9). Exact types retain the original arithmetic because translating coordinates can overflow even when the previous calculation fits. All types return zero for fewer than three vertices. On Rust 1.78.0 and 1.98.1, each floating-point type matched exact `i128` calculations for 18,150 combinations of polygon, orientation, starting vertex and offset. Narrow integer and rational checks passed as well.

**F8 · Accepted precision limit for short segments** (`96969ef`). The [line](../../algo_lib/src/geometry/line.rs#L14) and [segment](../../algo_lib/src/geometry/segment.rs#L9) documentation explains how the absolute tolerance affects products and squared lengths. Callers can scale all coordinates up by the same positive factor, then divide returned coordinates and distances by that factor and squared distances by its square. The calculations and default epsilon are unchanged. The three standalone F8 tests still demonstrate the limitation and are expected to fail at the smaller scale.

**F9 · Equal endpoints in heavy-light decomposition** (`0633c27`). [`HLDecomposition::iter`](../../algo_lib/src/graph/hl_decomposition.rs#L33) checks an excluded start against the destination before moving to the parent. Equal endpoints yield one vertex when both are included and no parts otherwise. The new tests cover a star and a chain rooted at a nonzero vertex. On Rust 1.78.0 and 1.98.1, 702,080 intervals matched independent parent walks and September’s 3,000-tree comparison passed.

**F10 · Accepted distance range for 0–1 BFS** (`6ff8610`). [`zero_one_distances_from`](../../algo_lib/src/graph/distances.rs#L33) and [`zero_one_distance`](../../algo_lib/src/graph/distances.rs#L42) require room for one more than the largest distance ever queued. A type that can represent the vertex count suffices. For example, after a chain of 254 unit edges, parallel edges of weights 1 then 0 queue distance 255 and improve it to 254. The last queue still advances the counter to 256. Even a query for vertex 1 processes the whole reachable graph. Both Rust 1.78.0 and 1.98.1 reproduced the `u8` overflow and returned the correct distances and paths with `u16`. The algorithm is unchanged, so the standalone F10 example is expected to fail with overflow checks enabled.

**F11 · Accepted cost range for min-cost flow** (`ab56a0f`). The [cost range documentation](../../algo_lib/src/graph/min_cost_flow.rs#L19) covers both flow methods. The type must accommodate intermediate costs, including potentials, reduced costs, distance updates, products and partial sums. This requirement is separate from the existing capacity limit. On Rust 1.78.0 and 1.98.1, the `i64` tests verified both the returned result and the flow stored on the edge for costs of `±2,000,000,000`. The algorithm is unchanged. The standalone `i32` example remains outside the documented range.

**F12 · Accepted range for `floor_sum`** (`d51cb9f`). [Every intermediate result](../../algo_lib/src/numbers/floor_sum.rs#L5) must fit in `i64` in every recursive call. In particular, the function forms `n * (n - 1)` before halving, even when `a / m` is zero. It also forms `a * (n - 1) + b` after reducing `a` and `b` modulo `m`. The implementation is unchanged. The two examples remain outside this range. September’s 300,000 direct comparisons and 200,000 comparisons against an `i128` implementation passed on stable Rust.

**F13 · Ceiling division** (`20d54b0`). [`UpperDiv`](../../algo_lib/src/numbers/num_utils.rs#L78) now divides first and adds one only when the remainder is positive. For positive divisors this also handles negative dividends, including `(-1i64).upper_div(2) == 0` as used in *Descending Platforms*. The blanket implementation now requires `PartialOrd`. Every `u8` and `i8` dividend paired with every positive divisor passed on Rust 1.78.0 and 1.98.1.

**F14 · Accepted range for `ArrayMap`** (`9201f1f`). [The key type](../../algo_lib/src/collections/array_map.rs#L6) must hold the first key and the offset `end - first`, even with an exclusive end. The length must fit in `usize`. For example, `-100i8..=27` works, while `-100i8..28` needs the offset 128 for the same keys. Use `i16` for `-100..=100`. The implementation is unchanged. Seven boundary checks and September’s `array_map_test` passed on Rust 1.78.0 and 1.98.1.

**F15 · Matrix powers** (`569dc63`). [`MatrixPowers::new`](../../algo_lib/src/numbers/matrix_series.rs#L11) moves the base into the first level and squares each stored matrix only when another level is needed. A table of `p > 0` levels now takes `p - 1` squarings and no matrix clones. Zero levels still produce an empty table. The overflow example, multiplication counts for 0 through 16 levels and September’s 1,000 comparisons against repeated multiplication passed on Rust 1.78.0 and 1.98.1.

**F17 · Empty cycles** (`a63e750`). [`prev_cur_next`](../../algo_lib/src/collections/iter_ext/cur_next.rs#L8) now computes the first predecessor with `n.saturating_sub(1)`. The middle iterator yields no items for `n = 0`, so both cycle helpers return empty iterators. On Rust 1.78.0 and 1.98.1, all triples matched the reference for lengths 0 through 1,024, as did the first two triples for `usize::MAX`.

## Silent wrong answers and inconsistent results

| ID | Example and result | Cause and suggested change |
|---|---|---|
| [F1](numeric_repros.rs#L11) | `IntegerSqrt::sqrt(1u128 << 64)` and its positive `i128` counterpart both returned `Some(0)`. The exact root is `4,294,967,296`. | The [original implementation](../../algo_lib/src/numbers/integer_sqrt.rs) converted the operand to `u64` and used the same [narrowing cast](../../algo_lib/src/numbers/num_traits/primitive.rs#L10) for verification. This affected all six methods. [Resolved](#decisions-since-the-review). |
| [F2](graph_repros.rs#L28) | With source 2 and edges `2→0 (0)`, `0→1 (1)` and `1→0 (−1)`, Bellman–Ford returned the correct distances `[0, 1, 0]`. Following the predecessors from 0 gave `0→1→0→1…`. The cycle costs zero. | Relaxation used the full [derived ordering](../../algo_lib/src/graph/negative_distances.rs#L69). An equal distance with a smaller predecessor replaced the path to the source. [Resolved](#decisions-since-the-review). |
| [F3](numeric_repros.rs#L31) | Default `WideReal` output printed `9007199254740992` for the exactly stored integer `9007199254740993`. Explicit output with 32 decimal places lost the same digit. | The original [formatter](../../algo_lib/src/numbers/wide_real.rs) fell back to `f64` for large scaled values, losing the low part. The separate example of `1e-40` printing as `0` is accepted under the 32-decimal-place default. |
| [F4](numeric_repros.rs#L47) | With `Real`, first term 1, ratio `1 + 2⁻³¹` and `2³⁰` terms, the geometric sum is about **1,393,118,320.526**. The library returned **1,073,741,824**. | The original ratio-one branch used [absolute epsilon equality](../../algo_lib/src/numbers/real.rs#L49). A small per-term difference accumulated. The test uses `expm1(n × log1p(δ)) / δ` as a reference. [Resolved with F16](#decisions-since-the-review). |
| [F5](collections_correctness.rs#L16) | After `MultiTreapSet::insert_few(7, 0)`, `len()` was zero, `distinct()` was one, `is_empty()` was false and `first()` returned 7. | The treap created a node with a count of zero. September B7 had already addressed this case in `MultiTreeSet`. [Resolved](#decisions-since-the-review). |

## Geometry at different origins and scales

The [geometry tests](geometry_repros.rs) check a control at the origin or unit scale before checking the transformed figure. The coordinates in F6 and F7 are exactly representable in `f64`.

| ID | Observed change | Suggested change |
|---|---|---|
| [F6](geometry_repros.rs#L29) | Two radius-5 circles centered at `(0, 0)` and `(6, 0)` intersect at `(3, ±4)`. After translating both centers by `(10⁹, 0)` and subtracting that translation from the answers, the original code gave `(0, ±5)`. | Subtracting the two large squared norms lost the small separation term. [Resolved](#decisions-since-the-review). |
| [F7](geometry_repros.rs#L47) | Translating a counterclockwise unit square by `(10⁹, 10⁹)` changed its [area](../../algo_lib/src/geometry/polygon.rs#L20) from 1 to 0. | The original formula lost the unit contribution when subtracting products near 10¹⁸. [Resolved](#decisions-since-the-review). |
| [F8](geometry_repros.rs#L60) | The diagonals of a square of side `10⁻⁵` intersect at one point. The library returns an entire segment, a distance of `10⁻⁵` between the diagonals and a distance of `7.071 × 10⁻⁶` from one diagonal to its own midpoint. | [Line comparisons](../../algo_lib/src/geometry/line.rs#L58) and [segment projection](../../algo_lib/src/geometry/segment.rs#L111) apply the same absolute tolerance to determinants, squared lengths and dot products. The squared diagonal is `2 × 10⁻¹⁰`, below the default `10⁻⁹`. [Accepted limitation](#decisions-since-the-review). |

## Panics with representable answers

The workspace [enables overflow checks in release builds](../../Cargo.toml#L11). The examples below use those settings. For F11 the reported answer also changes when checks are disabled.

| ID | Reproduction | Cause and suggested change |
|---|---|---|
| [F9](graph_repros.rs#L64) | On the tree `0–1, 0–2` rooted at 0, `hld.iter((Excluded(1), Included(1)))` panicked. Excluding both endpoints did too. On a single heavy path, the iterator could return a part with reversed bounds. | The original code moved to the parent before checking the destination. December C9 covered only an excluded root. [Resolved](#decisions-since-the-review). |
| [F10](graph_repros.rs#L11) | A directed path of 255 unit edges has distances `0..=255` from its first vertex. Dijkstra returns all of them in `u8`. The [0–1 BFS](../../algo_lib/src/graph/distances.rs#L143) panics after visiting the last vertex. With two more parallel edges `255→256` of weights 1 then 0, it panics [even earlier](../../algo_lib/src/graph/distances.rs#L136) despite a final distance of 255. | Both the final layer increment and a tentative distance can overflow. [Accepted range requirement](#decisions-since-the-review). |
| [F11](graph_repros.rs#L80) | One edge `0→1` has capacity 1 and cost `−2,000,000,000`. `min_cost_max_flow` gives `(flow 1, cost −2,000,000,000)` with `i64`. With `i32` it panics and, with checks disabled, gives `(0, 0)`. | The [artificial edge cost](../../algo_lib/src/graph/min_cost_flow.rs#L81) enters the potentials. [Reduced-cost arithmetic](../../algo_lib/src/graph/min_cost_flow.rs#L100) overflows at `p[from] + e.weight()`. [Accepted range requirement](#decisions-since-the-review). |
| [F12](numeric_repros.rs#L73) | `floor_sum(4_000_000_000, 1, 1, 0)` should give `7,999,999,998,000,000,000`. With `(n, m, a, b) = (3, 6×10¹⁸, 5×10¹⁸, 0)` the three summands are 0, 0 and 1. Both calls panic. | [The triangular product](../../algo_lib/src/numbers/floor_sum.rs#L16) overflows before halving. [The numerator](../../algo_lib/src/numbers/floor_sum.rs#L20) can independently overflow. [Accepted range requirement](#decisions-since-the-review). |
| [F13](numeric_repros.rs#L89) | `4_000_000_000u32.upper_div(1_000_000_000)` panicked. The exact quotient is 4. | The original implementation added the divisor before division and overflowed. [Resolved using the quotient and remainder](#decisions-since-the-review). |
| [F14](collections_correctness.rs#L9) | `ArrayMap::with_gen(-100i8..=100, \|i\| i)` panics although all 201 indices fit the key type. | [Range decoding](../../algo_lib/src/collections/array_map.rs#L40) computes the difference 200 in `i8`. Generation and both indexing implementations also use offsets in the key type. [Accepted range requirement](#decisions-since-the-review). |
| [F15](numeric_repros.rs#L65) | `MatrixPowers::new` with one level and a 1×1 `i32` matrix containing 100,000 panicked before the caller could request the first power. | The constructor squared the last stored power and discarded the result. [Resolved by squaring only between levels](#decisions-since-the-review). |
| [F16](numeric_repros.rs#L59) | `sum_geometric_series(5_000_000_000_000_000_000i64, 1, 1)` overflowed even though the sum is just the first term. | The exact ratio-one path doubled the term after consuming the last bit. [Resolved with F4](#decisions-since-the-review). |
| [F17](collections_correctness.rs#L40) | `prev_cur_next(0)` panicked, while `cur_next(0)` yielded no pairs. | Computing the initial predecessor as `n - 1` underflowed. [Resolved with saturating subtraction](#decisions-since-the-review). |

## API choices kept separate

Four ignored tests make three proposed interpretations explicit. They fail on this snapshot. These cases are excluded from the 17 findings.

- [`interleave`](../../algo_lib/src/collections/iter_ext/interleave.rs#L15) yields `[1, 2, 3]` when collecting `[1, 3, 5]` interleaved with `[2]`. Decide whether to retain the remaining 5 or document stopping when the next source is exhausted.
- [`WaveletMatrix` via `clamp`](../../algo_lib/src/collections/bounds.rs#L10) and [`FenwickTree`](../../algo_lib/src/collections/fenwick.rs#L35) clip `..=20` on a three-element input. Both panic for `..=usize::MAX` because they add one before clipping. If oversized bounds are supported, saturate or clamp before incrementing.
- [`Ray::intersect_ray`](../../algo_lib/src/geometry/ray.rs#L52) returns `None` for opposite collinear rays starting at the same origin. Over exact rationals the intersection is a single point. Decide whether the method covers unique intersections on coincident supporting lines.

## Measured performance

Measurements used Rust 1.98.1 on Linux x86-64, pinned to logical CPU 0 of an Intel Core Ultra 9 285H, at optimization level 3 with overflow checks enabled. These are local timings. The operation counts and scaling explain which workloads are affected.

### P5 · Reusing a TwoSat solver accumulated old vertices

[`TwoSat::max_one`](../../algo_lib/src/graph/two_sat.rs#L42) adds `2(k − 2)` helper vertices for k ≥ 2 literals. At `90f36a9`, `TwoSat::clear` called [`Graph::clear`](../../algo_lib/src/graph/mod.rs#L481), which removes edges and retains the vertex count. [Tarjan's algorithm](../../algo_lib/src/graph/strongly_connected_components.rs#L20) visited every isolated helper on every later solve. For r rounds with k literals per round, the extra vertex visits totaled `(k − 2)r(r − 1)`. The graph also retained O(rk) vertex slots.

The [benchmark](graph_performance.rs) constrains at most one of 1,024 variables to be true and forces a different variable true each round. Both variants returned the unique correct assignment every time. Each measurement includes the solver lifecycle, construction of the constraints, solving and storing the answers. Validation is outside timing. Two warmups precede seven measured trials with alternating order. Times are medians. Vertex counts are derived from the construction above.

| Rounds | Reuse with `clear` | Fresh solver | Vertices scanned across solves, reuse / fresh |
|---:|---:|---:|---:|
| 16 | 3.591 ms | 1.188 ms | 310,752 / 65,472 |
| 32 | 13.054 ms | 2.385 ms | 1,144,768 / 130,944 |
| 64 | 40.835 ms | 4.705 ms | 4,382,592 / 261,888 |
| 128 | 179.441 ms | 9.566 ms | 17,137,408 / 523,776 |

**Resolved in `c5fa925`.** [`TwoSat::clear`](../../algo_lib/src/graph/two_sat.rs#L79) restores `2n` vertices through a [private graph helper](../../algo_lib/src/graph/mod.rs#L485). The solver retains its allocated buffers and the public `Graph::clear` keeps all vertices. Checks after repeated clears confirmed unchanged pointers and capacities for all four linked buffers. September’s 40,000 solver comparisons against brute force and the graph clearing and reuse checks passed on Rust 1.78.0 and 1.98.1.

The same benchmark rerun before and after the change gave the following medians. At 128 rounds, clearing and reusing a solver was **18.8× faster** than before. Each solve now scans 4,092 vertices, the same count as a fresh solver.

| Rounds | Reuse before (`a63e750`) | Reuse after (`c5fa925`) | Fresh solver after |
|---:|---:|---:|---:|
| 16 | 3.270 ms | 1.186 ms | 1.405 ms |
| 32 | 12.234 ms | 2.301 ms | 2.909 ms |
| 64 | 38.510 ms | 4.397 ms | 5.746 ms |
| 128 | 170.087 ms | 9.058 ms | 11.446 ms |

### P6 · Splitting repeatedly compared the same long prefix

The original `str_split` called `starts_with` at every eligible position. In a text of n copies of `a`, a delimiter of m − 1 copies of `a` followed by `b` forced n − m + 1 full-length comparisons. With m = n/2 this was quadratic in n. At n = 262,144 the compared windows totaled 17,180,000,256 bytes. This counts window lengths, independent of how many bytes the machine compares in one instruction.

The [comparison](strings_performance.rs) uses streaming KMP with the existing prefix function and resets after each match to keep splits non-overlapping. Both methods matched `str::split` on all 31,682 pairs of binary texts of lengths 0–8 and nonempty binary delimiters of lengths 1–5. Timings are medians of three calls, including preprocessing, result allocation and disposal. Input creation and answer checks are outside the timer.

| Workload | Text bytes | Original split | KMP reference |
|---|---:|---:|---:|
| Long prefix, last byte differs | 32,768 | 2.185 ms | 0.071 ms |
| Same | 65,536 | 16.710 ms | 0.144 ms |
| Same | 131,072 | 67.606 ms | 0.289 ms |
| Same | 262,144 | 311.832 ms | 0.575 ms |
| Seven-letter words each followed by a space | 262,144 | 0.436 ms | 0.113 ms |
| Absent `qzx` in seeded lowercase text | 262,144 | 0.423 ms | 0.177 ms |

**Resolved in `5e5e020`.** [`str_split`](../../algo_lib/src/string/split.rs#L15) compares single bytes directly and uses streaming KMP for longer delimiters. It takes O(n + m) time and O(m) additional space beyond the result, with constant extra space for a single byte. An empty delimiter still produces a leading empty slice followed by one slice per byte.

On Rust 1.78.0 and 1.98.1, the new splitter matched the previous implementation's field contents and slice addresses on 1,193,920 exhaustive short inputs and 32,768 seeded cases, including empty delimiters and arbitrary bytes. September’s 3,000 randomized comparisons and the benchmark’s 31,682 pairs also passed. Rerunning the same benchmark on 262,144-byte inputs gave these medians.

| Workload | Before (`c5fa925`) | After (`5e5e020`) |
|---|---:|---:|
| Long prefix, last byte differs | 296.907 ms | 0.550 ms |
| Seven-letter words each followed by a space | 0.416 ms | 0.047 ms |
| Absent `qzx` in seeded lowercase text | 0.411 ms | 0.161 ms |

### P7 · Clearing a sparse indexed heap scanned its entire capacity

The original `IndexedHeap::clear` reset every slot, even if the heap contained only one ID. The [comparison](collections_performance.rs) inserts one item, clears it and checks the empty heap and the ID's absence, 1,024 times. The control removes the one live ID via the public API. Times exclude initial heap construction and final destruction and include the checks. Each column gives the median of five batches after one warmup.

| Capacity | `clear` | Remove sole ID |
|---:|---:|---:|
| 1,024 | 117.6 µs | 4.2 µs |
| 65,536 | 10.85 ms | 3.8 µs |
| 1,048,576 | 225.85 ms | 4.8 µs |

**Implemented in `abcfa7e`.** [`IndexedHeap::clear`](../../algo_lib/src/collections/indexed_heap.rs#L136) pops each live ID from the backing vector and takes its value from the corresponding slot before dropping it. This takes O(live items) time and O(1) extra space. The buffers keep their capacity. Drop order follows the heap array in reverse and is unspecified by the API. Checks covered reinsertion, exactly one drop per value, buffer reuse and 240,000 randomized operations from September.

At 1,048,576 slots the same 1,024 one-item resets dropped from **218.496 ms to 3.823 µs**. Full heaps paid for the extra ID lookups. With shuffled IDs, clearing alone took 9.4× as long and refilling plus clearing took 26% longer.

The [dense benchmark](collections_performance.rs#L37) uses increasing priorities so IDs remain in insertion order. At 1/8 occupancy the IDs are every eighth slot, ending at the highest ID. Each layout runs in ascending order and shuffled with seed 7. After one warmup each run records seven samples with a reused heap. Clearing and refilling plus clearing are timed separately. Every slot is checked after timing. The table gives the median of three run medians in microseconds, with the order of the two builds reversed for the middle run.

| Capacity | Live | ID order | Clear before | Clear after | Refill + clear before | Refill + clear after |
|---:|---:|---|---:|---:|---:|---:|
| 65,536 | 1/8 | Ordered | 10.3 | 5.4 | 32.7 | 26.5 |
| 65,536 | 1/8 | Shuffled | 11.5 | 5.8 | 35.3 | 28.9 |
| 65,536 | Full | Ordered | 10.3 | 26.2 | 167.6 | 192.3 |
| 65,536 | Full | Shuffled | 11.6 | 47.5 | 201.3 | 237.9 |
| 1,048,576 | 1/8 | Ordered | 207.6 | 195.9 | 581.1 | 580.6 |
| 1,048,576 | 1/8 | Shuffled | 190.5 | 240.2 | 981.9 | 1,007.9 |
| 1,048,576 | Full | Ordered | 294.1 | 614.6 | 3,233.0 | 3,493.3 |
| 1,048,576 | Full | Shuffled | 188.4 | 1,776.8 | 6,461.7 | 8,122.1 |

A separate experiment used `std::mem::take` on the entire slot. At full occupancy with 1,048,576 slots, ordered clears improved from 638 to 462 µs but shuffled clears slowed from 1,827 to 2,158 µs. The implementation retains `Opt::take`. There is no density threshold.

### P8 · Fenwick iteration reconstructed the entire tree up front

The original `FenwickTree::iter` cloned the backing vector and inverted every parent update before yielding the first item. The [counting test](collections_performance.rs#L135) measured 1,023, 65,535 and 1,048,575 subtractions for `iter().next()` at the three sizes above. `get(..1)` used one subtraction at each size.

**Implemented in `51d8705`.** [`FenwickTree::iter`](../../algo_lib/src/collections/fenwick.rs#L56) reconstructs each point by subtracting its direct children in reverse build order. The first k values take O(k) time, O(1) extra space and exactly `k - k.count_ones()` subtractions. Creating the iterator and reading its first element take zero subtractions. Rust 1.78.0 and 1.98.1 passed September's 3,000 randomized cases, checks of the operation counts and a signed test where changing the subtraction order would overflow.

The iterator borrows the backing slice. Its public signature is unchanged. Sending it across threads now requires `T: Sync`, which affects custom types that implement `Send` alone.

The [traversal benchmark](collections_performance.rs#L148) builds one tree of deterministic signed `i64` values per size, then checks against the input slice outside timing. Calls include iterator construction and destruction. Collecting also includes dropping the result. Each run calibrates a batch to at least 20 ms, warms up once and takes the median of five batches. The table shows the median of three runs in **µs per call**, before (`abcfa7e`) and after (`51d8705`). Build order alternated between runs.

| Elements | Sum first 64, before → after | Sum all, before → after | Collect all, before → after |
|---:|---:|---:|---:|
| 1,024 | 0.523 → 0.052 | 0.733 → 0.818 | 0.520 → 0.651 |
| 65,536 | 37.99 → 0.052 | 52.80 → 53.60 | 37.32 → 44.22 |
| 1,048,576 | 1,176.16 → 0.052 | 2,006.36 → 904.11 | 1,176.09 → 934.61 |

On the largest tree, summing all values was 2.2× faster. On the smallest, the full sum was 12% slower and collecting was 25% slower. Separate trials using XOR for child indices or handling the first child separately did not consistently improve the full traversal.

### P9 · Suffix searches rescanned long matching prefixes

The original [`SuffixArray::find`](../../algo_lib/src/string/suffix_array.rs#L144) started each binary-search comparison at the first symbol. That took O(m log n) comparisons in the worst case for a pattern of length m. With n copies of `a` in the text and n/2 in the pattern, the [instrumented query](strings_performance.rs#L169) returned the correct rank interval `[n/2, n+1)` at every size. The counts exclude suffix array construction.

| Text length | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| Comparisons before | 47,105 | 221,185 | 1,015,809 | 4,587,521 |
| Comparisons after | 2,048 | 8,192 | 32,768 | 131,072 |

**Implemented in `717f8dc`.** The [new search](../../algo_lib/src/string/suffix_array.rs#L178) remembers one suffix with the longest prefix matched so far. The longest common prefix (LCP) with that suffix either settles the next comparison by rank or lets it resume at the first unchecked symbol. Once the pattern matches, two binary searches use only LCP lengths to find the interval boundaries. The empty suffix stays excluded, even for an empty pattern. A miss returns the exact insertion rank twice.

Patterns shorter than 1,024 elements use the original search. For longer patterns, adjacent LCP entries tell whether another candidate shares the first 512 symbols. Early misses and unique prefixes avoid building the [range minimum query index](../../algo_lib/src/string/suffix_array.rs#L34). With these fixed thresholds the search uses O(m + log n) symbol comparisons and O(1) scratch space. Building the index once takes O(n + b log b) time and space for b = ⌈n/64⌉ blocks. Calls to `lcp` and `find` share this index.

The [timing fixture](strings_performance.rs#L218) uses 131,072 elements. It checks each result against two partition points on truncated suffixes. The first call includes any index initialization and excludes suffix array construction and destruction. Repeated calls use the same suffix array after an initial search. A third measurement first initializes the index with `lcp(1, n)`. Each run uses the median of seven fresh indexes for the first call and three calibrated batches per repeated measurement. The table gives medians across three runs, reversing the build order for the middle run.

| Workload | Pattern length | First call, µs before → after | Repeated, ns before → after | Index ready, ns before → after |
|---|---:|---:|---:|---:|
| Equal bytes, hit | 8 | 0.416 → 0.454 | 63.5 → 63.1 | 62.7 → 62.7 |
| Equal bytes, hit | 64 | 0.391 → 0.518 | 57.9 → 60.8 | 57.3 → 62.6 |
| Equal bytes, hit | 256 | 0.684 → 0.563 | 117.9 → 108.7 | 119.3 → 133.1 |
| Equal bytes, hit | 512 | 0.608 → 0.703 | 199.5 → 196.8 | 205.0 → 198.1 |
| Equal bytes, hit | 1,024 | 0.901 → 239.201 | 357.3 → 191.1 | 353.9 → 192.4 |
| Equal bytes, hit | 65,536 | 28.203 → 244.751 | 32,273.0 → 1,795.4 | 28,017.6 → 1,732.9 |
| Equal bytes, last byte differs | 65,536 | 17.290 → 253.869 | 17,729.1 → 1,699.7 | 15,458.4 → 1,740.3 |
| Random lowercase, hit | 8 | 0.892 → 1.152 | 65.9 → 63.7 | 67.4 → 65.9 |
| Random lowercase, hit | 65,536 | 7.418 → 5.968 | 1,597.6 → 1,836.0 | 2,099.8 → 1,779.1 |
| Random lowercase, early miss | 65,536 | 0.743 → 0.566 | 54.3 → 49.7 | 51.9 → 49.2 |
| Repeated `abacaba`, hit | 65,536 | 28.181 → 268.067 | 23,420.9 → 1,787.5 | 23,589.3 → 1,850.8 |
| Equal `i32` values, hit | 65,536 | 341.049 → 271.190 | 367,971.7 → 5,569.4 | 346,743.0 → 5,234.9 |

Compared with `51d8705`, the repeated 65,536-byte hit on equal text was **18× faster**. The first call took 245 µs instead of 28 µs. At these rates, about nine such searches on one suffix array cover the setup cost. The 1,024-byte hit needs roughly 1,435 searches to do so. The long random hit was 15% slower in the repeated measurement and faster in the other two measurements.

Two preliminary versions informed the cutoffs. Using LCP on every query increased a first random early miss from about 1 µs to 785 µs. Checking the adjacent prefixes removed that setup cost. Starting the LCP path at 512 elements also slowed repeated 512-byte hits from 195 to 213 ns, so they stay on the original path.

Rust 1.78.0 and 1.98.1 each passed September’s 9,000 randomized suffix arrays, 13,056 exact-rank comparisons and 44,874 searches on fresh, reused and explicitly initialized arrays. The latter used repeated and shuffled blocks, signed values and bytes, and lengths and mismatches around both cutoffs.

## Verification and reproduction

After P9 (`717f8dc`), the stable library suite had **684 passed, 0 failed and 2 ignored** across 202 targets. Both ignored tests are interpolation performance checks. Library Clippy passed with warnings denied. All three benchmark programs ran on Rust 1.78.0 and 1.98.1. On both versions the standalone audit passed 15 cases, failed eight and ignored four optional API cases. All eight failures exercise [accepted limitations](#decisions-since-the-review) in F8 (three cases), F10, F11, F12 (two cases) and F14.

On the original snapshot, `cargo test -p algo_lib --offline -j 3` ran in an isolated two-member workspace containing copies of `algo_lib` and `legacy_tester`. Cargo resolved dependencies in the copied lockfile. **632 passed, 0 failed, 2 ignored** across 202 targets, including 420 passing unit tests, 206 passing integration tests and 6 doctests. Separate small reference checks covered flow and arborescence witnesses on all three graph layouts, mixed heap and set operations, range queries and directional segment-tree searches.

The [test entry point](repros.rs) groups [numeric](numeric_repros.rs), [graph](graph_repros.rs), [geometry](geometry_repros.rs) and [collection](collections_correctness.rs) cases. After the F3 decision, the [tiny-value test](numeric_repros.rs#L39) checks that both signs round to unsigned zero. This leaves 22 default failures on the original snapshot with either compiler.

Run the following in Bash from the repository root. The Rust 1.78.0 checks on this x86-64 machine also used `-C target-feature=+avx2` in `flags`. To match the timing setup on Linux, prefix the benchmark invocation after `&&` with `taskset -c 0` if CPU 0 is available. Build products go into a temporary directory.

```bash
d=docs/audit-2026-12-followup
out=$(mktemp -d)
flags=(--edition=2021 -C opt-level=3 -C overflow-checks=yes)
rustc "${flags[@]}" --crate-name algo_lib --crate-type rlib \
    algo_lib/src/lib.rs -o "$out/libalgo_lib.rlib"
flags+=(--extern "algo_lib=$out/libalgo_lib.rlib")
rustc "${flags[@]}" --test "$d/repros.rs" -o "$out/repros"

for source in "$d"/*_performance.rs; do
    binary="$out/$(basename "$source" .rs)"
    rustc "${flags[@]}" "$source" -o "$binary" && "$binary"
done
```

For a before-and-after comparison, extract a revision with `git archive 90f36a9 algo_lib/src | tar -xf - -C "$out"` and use `"$out/algo_lib/src/lib.rs"` as the library source in the first compiler command. Keep the same test and benchmark sources. Substitute the revision immediately before a particular change to isolate that change. To time only P9, run `"$out/strings_performance" --suffix-only`.

Run the 15 passing cases on the updated library by excluding the eight documented examples outside the accepted limits.

```bash
"$out/repros" \
    --skip array_map_over_full_signed_span \
    --skip short_segment \
    --skip zero_one_distance_at_type_maximum \
    --skip min_cost_max_flow_large_representable_cost \
    --skip floor_sum_
```

For comparison, the first command below includes all eight examples and exits with status 101. The second isolates the now-passing F2 predecessor check. The last runs only the four unresolved API interpretations, which also exit with status 101.

```bash
"$out/repros"
"$out/repros" --exact graph_repros::negative_distance_witness
"$out/repros" --ignored
```

For the unchecked F11 result, rebuild both the library and the harness with `-C overflow-checks=no` in a separate temporary directory, then run `"$out/repros" --exact graph_repros::min_cost_max_flow_large_representable_cost`.

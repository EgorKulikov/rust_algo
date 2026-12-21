# algo_lib review, 2026-12-21

The original audit reviewed snapshot `bfad854c28ede9a2aa6adf2b257c2e4fcc1bccb1`,
including the library, tests and all three benchmark targets. The library source
size was about 37,000 lines. Findings and measurements below describe that
baseline. Dated resolutions document the subsequent fixes and decisions.

The library already has broad coverage: both segment-tree APIs, rollback and weighted
DSU, link-cut and Euler-tour trees, matching, flows, 0–1 BFS, dominators, wavelet
matrices, Li Chao, suffix structures, Aho–Corasick, palindromic trees, runs,
polynomial/FPS operations and linear algebra. The useful next work is fixing the
remaining contracts and safety defects, improving the measured costs below, and
adding a few reusable contest primitives.

Baseline validation recorded **589 passed, 0 failed, 2 ignored across 201 test
targets** with `cargo test -p algo_lib --tests --offline -j 2`, in an isolated copy
containing `algo_lib` and `legacy_tester`. The baseline lockfile required
resolution, so `--locked` stopped before running tests and only the copied
lockfile was updated.
Direct library compilation with installed Rust **1.78.0** also passed. This does
not establish that today's full workspace/dev-dependency graph supports 1.78.

Provenance labels identify local source verification and reproduction (**L**),
independent API and completeness review (**A**) and independent performance
review (**P**). Both independent reviewers used the baseline snapshot.
Correctness verification was performed locally after the independent correctness
review was unavailable. Three additional Claude reviewer attempts were
unsuccessful. Findings were source-checked. Unsupported CPU execution and Miri
were not performed.

## Safety findings and decisions

| ID | Severity / area | Location | Evidence, consequence and remedy | Provenance |
|---|---|---|---|---|
| C1 (resolved) | High / code | `algo_lib/src/collections/id.rs:59` | `Id::by_id()` allocates `map.len()` slots but writes at assigned IDs. `advance(1); get(7); by_id()` has one slot and writes at offset 1; larger gaps write farther outside the allocation. Reconcile sparse IDs explicitly: reject gaps or return a representation containing holes. Merely allocating `next` slots would leave holes uninitialized. Source proof; no invalid write was executed. | L |
| C2 (resolved) | High / code | `algo_lib/src/misc/bump_alloc.rs:18` | On a fresh thread, `cur=end=0`. A zero-sized allocation took the fast branch and called `NonNull::new_unchecked(null)`. Thus safe `bump_new(())` violated the pointer invariant. Source proof; no invalid allocation was executed. | L |
| C3 (out of scope) | High / code | `algo_lib/src/string/str.rs:107` | Safe `Str::from(vec![0xff])` accepts invalid UTF-8, and mutable byte access can invalidate otherwise valid text. `Display` then creates an invalid `&str` using `from_utf8_unchecked`. The probe verifies accepted invalid bytes and deliberately stops before the unsafe formatting. | L |
| C4 (accepted limitation) | High / code/build | `algo_lib/src/misc/simd.rs:8` | Safe `fast_apply`/`fast_fold` call AVX2-targeted functions unconditionally. Non-AVX2 x86 execution violates the target-feature precondition; the unguarded AVX2 attributes also obstruct non-x86 builds. Source verified; unsupported hardware was not tested. | A + L |

C1, C2 and C4 were carried over from section C of the September audit. C3 was
found in this review. Their edge cases were outside the review's passing test suite.

**C1 resolved 2026-12-21:** Removed the unused `Id::advance` method. IDs remain
dense, as required by `Id::by_id()`.

**C2 resolved 2026-12-21:** Zero-sized allocations are unsupported. `bump_new`
rejects zero-sized types at compile time, and the layout-based allocator is now
private.

**C3 out of scope 2026-12-21:** This programming-contest library assumes valid
string data. Invalid UTF-8 formatting is outside the intended contract, and `Str`
remains unchanged.

**C4 by design 2026-12-21:** `fast_apply` and `fast_fold` intentionally require
AVX2-capable hardware. Most judge environments support AVX2, and these helpers
are used where ordinary loops may exceed the time limit. Egor prefers to accept
the risk of failure on unsupported hardware over an ambiguous time-limit failure
caused by an automatic scalar fallback. The implementation remains unchanged. No
fallback or portability fix is required.

## Reproduced behavior and API defects

| ID | Severity / area | Location | Observed behavior and suggested remedy | Provenance |
|---|---|---|---|---|
| C5 (accepted limitation) | Medium / code | `algo_lib/src/misc/run_parallel.rs:21` | With CPU affinity restricted to one CPU, four cases reached **four simultaneous workers**. `free_slots` starts at zero and unconditional atomic subtraction wraps it to `usize::MAX`. Ensure at least one usable worker slot and acquire it before spawning, or run sequentially on one CPU. Also handle `spawn_scoped` errors before waiting for a worker-owned flag: currently a failed spawn leaves `input_locked=true` forever. The latter is a source-proven branch, not an exercised resource-exhaustion test. | A + L |
| C6 (resolved) | Medium / api | `algo_lib/src/geometry/line.rs:6` | `(1,0,2)` and `(2,0,4)` compare equal geometrically, but both remain in `HashSet` and `BTreeSet` (length 2). Derived field-wise `Hash`/`Ord` disagree with projective equality. Canonicalize consistently or remove those trait implementations. | A + L |
| C7 (resolved) | Medium / code | `algo_lib/src/collections/md_arr/arr5d.rs:102` | `Arr5d::new(2,1,1,1,1,0)[(0,0,0,1,0)] = 7` is accepted and changes `(1,0,0,0,0)`. `IndexMut` omits the fourth-coordinate bound checked by `Index`. Add the missing assertion; this is incorrect rejection/aliasing of an invalid index, not an out-of-allocation write. | L |
| C8 (resolved) | Medium / code | `algo_lib/src/misc/bin_search.rs:13` | `last_false(0u64,u64::MAX, \|x\| x>=5)` panics instead of returning 4 because `right-left+1` overflows. Both search helpers also need care for signed intervals whose subtraction overflows. Use checked/widened midpoint arithmetic or explicitly constrain representable intervals. Release overflow checks are enabled in this workspace. | L |
| C9 (resolved) | Medium / code | `algo_lib/src/graph/hl_decomposition.rs:36` | On a one-vertex tree, `iter((Excluded(root),Unbounded))` yielded one part, although the root was excluded. `parent[root] == root`, so the later sentinel guard never handled this case. | L |
| C10 (resolved) | Medium / api/doc | `algo_lib/src/geometry/polygon.rs:35` | The previous convex same-side algorithm rejected interior point `(1,5)` in the concave polygon `[(0,0),(6,0),(6,2),(2,2),(2,6),(0,6)]`. | A + L |
| C11 (accepted limitation) | Low / code | `algo_lib/src/misc/lazy_lock.rs:12` | A locally owned, forced `LazyLock<DropFlag>` never drops its initialized value. There is no `Drop` implementation for the `ManuallyDrop` union; unforced captured resources also leak. Static instances do not need destruction. | L |
| C12 (resolved) | Low / api | `algo_lib/src/string/string_algorithms/string_search.rs:14` | Empty text searched for an empty pattern returned `None`; all matches in `abc` were `[0,1,2]`, omitting the end position. Choose/document consistent empty-pattern semantics across string search and wildcard matching. | L |
| C13 (resolved) | Low / api/doc | `algo_lib/src/collections/persistent_fenwick.rs:71` | Previously, updates at epochs 2 then 1 silently corrupted chronological history: after adding 10 at epoch 2 and 1 at epoch 1, queries returned 0 and 11. Document partial persistence and check for decreasing affected histories in debug builds before mutation. Arbitrary version updates need another implementation. | A + L |
| C14 (resolved) | Low / doc | `algo_lib/src/collections/sparse_table.rs:12` | The combiner must be associative and idempotent because queries overlap blocks. The requirement was undocumented: a sum combiner returns 2 for singleton `[1]` and 8 for `[1,2,3]`. Document the requirement; use `SegTree` for general monoids or offer a disjoint sparse table. | A + L |

C6–C10 and C12 were also noted in September's open notes. On the followup
checkout, the executable [functional probes](functional_repros.rs) show the
corrected behavior for C6, C7, C9, C10, C12 and C13 (with debug assertions enabled
for C13). They also demonstrate documented unsupported inputs and accepted
limitations, without executing the memory-unsafe cases. The C8 probe has been
retired. [The parallel probe](parallel_repro.rs) records the maximum simultaneous
workers.

**C5 accepted limitation 2026-12-21:** `run_parallel` is used only locally on
Egor's machine, which has enough CPU cores. The implementation remains unchanged.
A failed thread spawn can still leave the runner waiting indefinitely.

**C6 resolved 2026-12-21:** `Line<T>` now implements `Hash`, `Ord` and
`PartialOrd` explicitly for integer coefficients. The traits share a canonical
key that reduces the coefficients by their GCD and normalizes their global sign.
This restores consistency with geometric equality for valid lines with
representable cross-products. Integer coefficients must implement `IntegerRing`
and `Ord`, plus `Hash` for hashing. Non-integer lines, including `Line<Real>`
and `Line<Rational<T>>`, lose their previously derived ordering and hashing
where applicable. Their existing geometric operations and equality remain
unchanged. The standalone C6 probe now reports
`equal=true, HashSet len=1, BTreeSet len=1`.

**C7 resolved 2026-12-21:** `Arr5d::index_mut` now checks the fourth coordinate
against its dimension, matching `Index`. The regression test verifies that an
invalid fourth coordinate panics and leaves the neighboring cell intact.

**C8 resolved 2026-12-21:** Removed the unused search helpers `first_true` and
`last_false`, followed by `bin_search_real` and the `misc::bin_search` module.
The archive files are preserved as historical snapshots, including the two
archived callers of `first_true` and older references to the module. The
obsolete search tests and C8 functional probe have been retired.

**C9 resolved 2026-12-21:** `HLDecomposition::iter` now returns an empty
iterator when the start bound excludes the root. Regression tests cover
one-vertex trees and a nonzero root, including explicit end bounds.

**C10 resolved 2026-12-21:** `Polygon::contains` now uses winding-number crossings
to support simple polygons, including concave polygons, in either vertex
orientation. Boundary points are included, and each query takes O(n) time and
O(1) extra space. Regression tests cover both orientations, slanted edges,
vertex-height queries, repeated vertices and approximate `Real` crossings.

`Polygon::is_convex` checks convexity in O(n) time and O(n) extra space.
`Polygon::contains_many` requires a convex polygon, checked by a debug assertion
using `is_convex`. It includes boundary points and returns results in query
order in O(n + m log m) time and O(n + m) extra space for n vertices and m query
points. Both methods require a consistent point ordering and representable line
arithmetic. Results with `Real` coordinates are approximate.

**C11 accepted limitation 2026-12-21:** Egor approved keeping the custom
`LazyLock` for static use. All identified library and archive uses are static
hash seeds, which require no destruction. The lack of `Drop` is accepted for
this use, and locally owned values and captured resources remain affected.

**C12 resolved 2026-12-21:** An empty pattern now matches every slice boundary,
including the end position, consistent with wildcard matching. `index_of`
returns `Some(0)`, `str_contains` returns `true`, and `all_matches` returns
all positions from zero through the text length, including `[0]` for empty text.

**C13 resolved 2026-12-21:** The partially persistent Fenwick tree now documents
its epoch-ordering contract. Each updated node requires a new epoch greater than
or equal to the latest epoch in its history (initially the base). Disjoint
histories may receive globally decreasing epochs. Debug builds check every
affected history before modifying any of them. Release builds rely on the caller
to satisfy this contract. Compile `algo_lib` with `-C debug-assertions=yes` when
running the standalone probe to observe `rejected=true, epoch1=0, epoch2=10`.

**C14 resolved 2026-12-21:** `SparseTable` now documents the associative and
idempotent combiner requirements for its overlapping-block queries. Egor
approved this documentation-only resolution. The sum probe demonstrates
an unsupported combiner.

## Performance priorities

1. **Maintain sizes in rollback DSU — Medium / code, A + L (resolved).**
   `algo_lib/src/collections/dsu_rollback.rs:56` scans every vertex and calls `find`
   for each component-size query: O(n log n) worst case per query, O(n) even for
   singleton components. At n=q=200,000 this means 40 billion finds before any
   union work. Store component sizes at roots and restore size changes through
   the rollback log; lookup then needs only one find. No timing is needed to
   establish this extra scan.

   **Resolved 2026-12-21:** `DSURollback::size` now reads the cached size after
   one find, taking O(log n) worst-case time. Each successful union adds the
   attached root's size to the parent, and each rollback subtracts it. This
   adds one `usize` per vertex (8 bytes on a 64-bit target) plus a vector
   header, and O(1) extra work per successful union or undone merge. Rank-based
   union and the existing rollback history entries are preserved.

2. **Reuse block RMQ for suffix LCP — Medium / code, P + L (resolved).**
   `algo_lib/src/string/suffix_array.rs:34` clones all LCP values and builds a full
   sparse table on the first nonadjacent LCP query. For a seeded random string of
   length 1,000,000, that query retained **75,806,260 extra bytes**. The existing
   `Rmq<u32>` needs about **12.81 MB including its owned input**, versus 75.81 MB
   for the extra sparse table. Construction over the same actual LCP values:

   | Current sparse table | Existing block RMQ | Check |
   |---:|---:|---|
   | 50.351 ms | 6.743 ms | Equal answers on 1,000 seeded ranges |

   This is preprocessing time, not the speedup of an entire suffix-array workload.
   Preserve lazy initialization if useful and measure steady queries too. The
   fixed-64-block RMQ uses O(n + (n/64)log(n/64)) work/storage; its module's strict
   O(n)-memory description is not an unbounded-size asymptotic guarantee.

   **Resolved 2026-12-21:** `SuffixArray::lcp` now builds `Rmq<u32>` lazily
   from a clone of the adjacent LCP values on the first nonadjacent query.
   Equal and adjacent positions retain their O(1) fast paths, and subsequent
   nonadjacent queries take O(1) time with the block RMQ. Regression tests
   check all pairs of suffixes against direct slice comparison, including the
   sentinel and ranges crossing RMQ block boundaries, and verify lazy
   initialization.

   The integrated before/after benchmark used a seeded random 26-symbol string
   of length 1,000,000. First-query timing excludes suffix-array construction
   and destruction, and steady query workloads use 1,000,000 pre-generated
   rank pairs each. Timing ranges span the medians from two runs in opposite
   measurement orders, each with two warmups and nine measured repetitions, on
   Rust 1.98.1 at optimization level 3 with overflow checks enabled.

   | Workload | Sparse table | Block RMQ |
   |---|---:|---:|
   | Extra retained heap bytes | 75,806,260 | 12,809,908 |
   | First nonadjacent query (ms) | 52.09–53.22 | 7.34–7.69 |
   | Steady uniform nonadjacent pairs (ns/query) | 25.79–29.20 | 28.35–33.83 |
   | Steady same-block pairs (ns/query) | 20.25–22.14 | 13.78–17.71 |
   | Steady single-boundary crossing pairs (ns/query) | 12.02–13.09 | 14.06–16.29 |

   The 83.1% decrease in requested extra retained heap bytes was the same for
   a length-1,000,000 string repeating a 127-character motif with occasional
   substitutions. On the tested 64-bit target, the inline `SuffixArray<u8>`
   size grew from 128 to 168 bytes. The sampled equal and adjacent queries,
   and the repeated nonadjacent query after initialization, allocated zero
   heap bytes in both implementations. On the second fixture the first
   nonadjacent query took 39.98–41.25 ms before and 3.18–3.19 ms after, and
   steady uniform queries took 24.60–25.80 ns before and 30.41–33.72 ns after.
   The block RMQ reduces setup time and improves same-block query latency.
   Uniform and cross-block queries can be slower, and the timing ranges
   overlap for uniform queries on the random string.

3. **Avoid binary searches in `DSU::parts` — Medium / code, P + L (resolved).**
   `algo_lib/src/collections/dsu.rs:79` binary-searches the root list for every
   vertex, adding O(n log k) grouping work. A direct root-to-output-position array
   preserves ordering and avoids those searches. Measurements for n=1,000,000:

   | Components | Current | Direct root map |
   |---:|---:|---:|
   | 1,000,000 | 42.682 ms | 15.441 ms |
   | 1,000 | 24.594 ms | 4.626 ms |
   | 1 | 2.340 ms | 2.864 ms |

   The alternative's root map costs **8n bytes on a 64-bit target**, replacing
   the current O(k) root list, and is slower with one component. Consider an
   adaptive path rather than assuming it always wins. `DSU2d::parts` inherits
   the current cost.

   **Resolved 2026-12-21:** `DSU::parts` returns an empty result for zero
   components and collects all vertices directly into one group for a single
   component. For 2–16 components it uses a linear scan of the sorted root
   list after one find per vertex, using O(k) temporary storage and at most
   16 root comparisons per vertex. For 17 or more components it
   enumerates roots in ascending order into a root-to-output-position array,
   then groups vertices using one find and a direct lookup per vertex. This
   uses one temporary `usize` per vertex (8n bytes on a 64-bit target) and
   O(n) grouping work excluding finds. It preserves ascending root and member
   order, including for `DSU2d::parts`.

   In two direct-map comparisons at n=1,000,000, the direct map took about
   7–21% longer with 2, 4 or 8 contiguous components, was close to parity at
   16, and was faster at 32. Interleaved groups benefited from the direct map
   at smaller component counts. At Egor's suggestion, linear root search was
   included in a subsequent comparison. For contiguous groups with 4 or 8
   components, the linear scan was 1.20–1.32 times as fast as binary search in
   two runs. At 16 components the linear scan was 1.09–1.14 times as fast for
   contiguous groups and 1.56–1.57 times as fast for shuffled groups, but
   took 5–8% longer for interleaved groups. At 32 components it took about
   34% longer for contiguous and interleaved groups than binary search, and
   the direct map was faster. The cutoff at 16 is a heuristic that balances
   these observations with the smaller temporary root list.

   The final method was benchmarked against the original method at
   n=1,000,000 using path-compressed forests with contiguous or interleaved
   groups. Each result was checked against the exact ordered groups. The
   medians below are from two warmups and nine measured trials (five for
   1,000,000 components), alternating method order. Setup, correctness checks
   and destruction were excluded, using Rust 1.98.1 at optimization level 3
   with overflow checks enabled. Times are in milliseconds.

   | Components | Contiguous original | Contiguous final | Interleaved original | Interleaved final |
   |---:|---:|---:|---:|---:|
   | 1 | 2.386 | 0.399 | 2.727 | 0.611 |
   | 2 | 2.528 | 2.094 | 3.267 | 2.909 |
   | 8 | 2.676 | 2.288 | 3.659 | 3.361 |
   | 16 | 3.352 | 2.896 | 4.769 | 4.891 |
   | 17 | 3.333 | 3.200 | 4.697 | 2.878 |
   | 32 | 3.439 | 3.221 | 4.890 | 2.790 |
   | 1,000 | 6.385 | 3.352 | 21.729 | 4.453 |
   | 1,000,000 | 44.525 | 13.819 | — | — |

   With 1,000 components built by balanced unions on shuffled vertices, the
   first `parts` call took 65.031 ms before and 15.717 ms after. With the paths
   compressed, the times were 46.573 ms and 6.237 ms. The final linear search
   took about 3% longer than binary search with 16 interleaved components.
   The measured improvement depends on component count, layout and path
   compression, and the direct map incurs the stated temporary storage cost
   regardless of timing.

4. **Avoid full-text scratch for first-match search — optional / code, P + L (resolved).**
   `algo_lib/src/string/string_algorithms/string_search.rs:14` builds the entire
   concatenated Z array even for a match at position zero. The allocation probe
   recorded 8,000,024 bytes at n=1,000,000 and 16,000,024 at n=2,000,000. A streaming
   KMP first-match path can use O(pattern length) scratch and stop at the match;
   keep the generic Z-based functionality where full matches are needed. No
   alternative timing was measured.

   **Resolved 2026-12-21:** `StringSearch::index_of` now builds a prefix
   function for the pattern and runs Knuth–Morris–Pratt over the text,
   returning immediately on the first match. For text length n and pattern
   length m, worst-case time is O(n + m) and extra space is O(m). Empty
   patterns return `Some(0)`, and patterns longer than the text return
   `None` without allocating. The generic `PartialEq` slice API and
   slice-element indices are preserved. `str_contains` uses this path,
   while `all_matches` continues to use the Z algorithm. Regression tests
   compare first-match and containment results against exhaustive searches
   over a binary alphabet, cover repeated prefixes, and count equality
   comparisons on a non-Copy element type to verify early termination.

   The integrated before/after benchmark checked `index_of` and
   `str_contains` against naive slice matching on ten fixtures. The text
   length was 1,000,000 except for the three-element text searched with a
   4,096-element pattern. The short-pattern fixtures used `abc` in a text
   filled with `x`. The repetitive fixtures used a pattern of 255
   `a` elements followed by `b`, in a text filled with `a`. The random
   fixture used a 26-symbol text and a 16-element pattern generated with
   xorshift64 (initial state `0x9E3779B97F4A7C15`), inserting the pattern
   at index 750,013.

   | Fixture | Full Z time | Streaming KMP time | Requested heap bytes (Z → KMP) |
   |---|---:|---:|---:|
   | `abc`, at start | 1.219–1.236 ms | 10.7–11.0 ns | 8,000,024 → 24 |
   | `abc`, at middle | 4.271–4.415 ms | 0.152–0.157 ms | 8,000,024 → 24 |
   | `abc`, at end | 1.500–1.542 ms | 0.323–0.326 ms | 8,000,024 → 24 |
   | `abc`, absent | 1.491–1.540 ms | 0.316–0.322 ms | 8,000,024 → 24 |
   | Repetitive, at start | 6.707–6.937 ms | 0.804–0.812 µs | 8,002,048 → 2,048 |
   | Repetitive, at end | 7.251–7.400 ms | 1.191–1.205 ms | 8,002,048 → 2,048 |
   | Repetitive, absent | 7.446–7.529 ms | 1.161–1.170 ms | 8,002,048 → 2,048 |
   | Random, late match | 1.865–1.990 ms | 0.503–0.509 ms | 8,000,128 → 128 |
   | Pattern longer than text | 26.944–27.360 µs | 1.870–1.875 ns | 32,792 → 0 |
   | Empty pattern | — | — | 0 → 0 |

   Timing ranges span the medians of two uninstrumented runs in opposite
   variant and fixture orders, with inputs and results passed through
   `black_box`. Each run used calibrated batches of calls, two warmups and
   nine measured batches per fixture. The timings include preprocessing
   and scratch disposal, on Rust 1.98.1 at optimization level 3 with
   overflow checks enabled, pinned to one logical CPU of an Intel Core
   Ultra 9 285H. Separate allocation-instrumented runs counted requested
   bytes, which equaled peak requested live bytes. Each nonzero figure was
   one heap allocation, and all scratch was released after each call.
   The KMP path was faster in every timed fixture, including the adversarial
   repetitive misses. Late matches and misses still require scanning the
   text, and nonempty patterns that fit the text require a fresh O(m)
   prefix array per call. The original delimiter-free concatenation also
   allows Z values to extend beyond the pattern length. For the middle
   `abc` match, the Z value extends through the 499,997 trailing `x`
   elements.

The uninstrumented comparisons used Rust 1.98.1, optimization level 3, overflow
checks enabled, System allocator, two warmups and the median of nine runs. Output
destruction was excluded equally. Allocation-probe timings include instrumentation
overhead and are not used in the comparison tables. These are local observations,
not portable speedup promises. See [performance_compare.rs](performance_compare.rs)
and [performance_probe.rs](performance_probe.rs).

## Repair benchmark coverage before broader tuning

| Severity / area | Location | Gap and remedy | Provenance |
|---|---|---|---|
| Low / test (**fixed 2026-12-21**) | `algo_lib/benches/graph.rs:676` | Added CSR to the Linked/TwoD Dijkstra, SCC and Dinic sweeps (57 cases with the original seeded inputs and density ranges). `Graph::new` defaults to CSR. Input generation and initial materialization are untimed in the sweeps. Dinic clones prebuilt input outside timing and includes `max_flow`'s internal conversion of Linked/TwoD to CSR. In the preserved Dijkstra fixtures at m/n=1 and 2, source 0 is isolated, so the timings mostly reflect distance-vector initialization. Added 24 lifecycle cases across all layouts for 10,000 vertices and 30,000 or 120,000 directed edges covering construction/insertion without an adjacency read, first traversal of a fresh unread graph (including deferred CSR materialization), steady full traversal, and three insertion/traversal batches (initial CSR build, rebuild and conversion to TwoD). Graph destruction is untimed in the lifecycle cases. Untimed checks compare distance weights, SCC partitions, known max flow and traversal counts/checksums. All 81 cases passed isolated offline Criterion test mode. Short local measurements completed for 45 cases (Dijkstra m/n=1, 2 and 16, SCC m/n=1 and 16, Dinic right=10 and 500, and all lifecycle cases), using Rust 1.98.1, 10 samples, 0.1 s warmup and a 0.2 s requested measurement time (extended by Criterion for slower cases). At m/n=12 the CSR lifecycle point estimates were 223 µs for construction, 434 µs for first traversal, 122 µs for steady traversal and 1.38 ms for interleaved insertion/traversal. Rustfmt and targeted Clippy passed. | P + A + L |
| Low / test (**fixed 2026-12-21**) | `algo_lib/benches/graph.rs:351` | Renamed the ordinary hop-distance benchmark to `edge_distances/BFS/n=1e5` and added `zero_one_distances_from/01_BFS/n=1e5`. Both use the original undirected Linked graph of 100,000 vertices and 200,000 edges with weights 0 or 1 (seed 2, source 0). Untimed checks compare the optional weighted distance for every vertex against Dijkstra and assert that over half the vertices are reachable and some finite weighted distances are smaller than their hop counts. Both cases passed isolated offline Criterion test mode. Short local measurements with Rust 1.98.1 (10 samples, 0.1 s warmup and a 0.2 s requested measurement time) gave point estimates of 4.68 ms for ordinary BFS and 9.66 ms for 0-1 BFS. Rustfmt and targeted Clippy passed. | P + A + L |
| Low / test (**fixed 2026-12-21**) | `algo_lib/benches/graph.rs:636` | Preserved the original Linked fixture as `flow_with_demand/infeasible/bipartite_100x100` (seed 41, total middle lower bounds 5,132, source capacity 100). Added `flow_with_demand/feasible/bipartite_100x100` with identical middle edges and outer capacities equal to the row and column sums of their lower bounds, forming a known feasible flow. Untimed checks on clones assert the expected return values, the original bounds on all 10,200 forward edges, conservation at all 200 intermediate vertices and equal source outflow and sink inflow of 5,132. Both cases time a solve on a fresh untimed clone, excluding graph destruction. Both passed isolated offline Criterion test mode. Short local measurements with Rust 1.98.1 (10 samples, 0.1 s warmup and a 0.2 s requested measurement time) gave point estimates of 363 µs for the infeasible case and 451 µs for the feasible case. Rustfmt and targeted Clippy passed. | P + A + L |

**IO benchmark coverage (fixed 2026-12-21).** The manual `optimizations` harness
retains its 1,000,000 unsigned integers, and Criterion `kernels` retains its
1,000,000 signed integers (seed 1). Both add the same 200,000 ASCII lowercase
tokens of lengths 1–48 (seed 8). Each corpus exceeds 2 MiB and is parsed from a
slice, an ordinary in-memory reader and a reader capped at 7 bytes per read.
Corpus generation, full value/token and EOF checks, slice copies, reader/buffer
setup and `Input` destruction are untimed. Parsing includes reader refills and
copying, and normal string token allocation and destruction. Untimed counted
readers confirmed multiple reads and token splits in every reader-backed case.
All six Criterion parsing cases passed isolated offline test mode. Short local
measurements with Rust 1.98.1 (10 samples, 0.1 s warmup, 0.2 s requested
measurement) gave point estimates of 14.47/15.02/38.73 ms for signed integers and
15.58/14.98/19.07 ms for strings (slice/ordinary/short reader). The manual
`--io-only` run completed all six parsing cases with 20 iterations each.

**MSRV CI coverage (fixed 2026-12-21).** Alongside the stable/beta/nightly Ubuntu
build and test matrix, the new library-only job reads `rust-version` and
`edition` from `algo_lib/Cargo.toml` (currently 1.78.0 and 2021), installs the
declared toolchain and compiles the library for `x86_64-unknown-linux-gnu` with
AVX2, optimization level 3 and overflow checks enabled. The library has no
regular dependencies, so direct `rustc` compilation avoids workspace and
dev-dependency resolution and Cargo lockfile format constraints. The manifest
extraction and compile command passed locally with Rust 1.78.0. The GitHub
Actions job has yet to run.

The complete Criterion suite was not run in this review.

## Missing capabilities worth adding

These are roadmap suggestions, not bugs. Searches covered public exports and
implementations, including existing building blocks with different names.

| Priority | Addition | Why it helps / existing foundation | Provenance |
|---|---|---|---|
| First | Integer XOR trie and incremental XOR basis | Max/min XOR, subset-XOR rank and independence need recurring custom code. Ordered sets, FWHT and modular Gaussian elimination do not supply these operations. | A + L |
| First | Virtual-tree construction | LCA already exposes preorder, ancestry and depths; a builder over marked vertices can return original vertex IDs, parent relationships and compressed lengths. | A + L |
| First | Offline dynamic-connectivity driver | Rollback DSU exists; edge-lifetime collection and traversal over a time segment tree do not. Dynamic forest structures do not replace general-graph connectivity with replacement edges. | A + L |
| Next | Directed Euler walks | The current `EulerPath` implementation requires `BidirectionalEdgeTrait`; `Graph<Edge<()>>` cannot use it. Add directed degree/connectivity handling, ideally with edge IDs for multigraph tasks. | A + L |
| Optional | Segment-tree beats, rerooting DP helper, Fenwick prefix selection, disjoint sparse table | No dedicated implementation found. Existing generic trees and traversals supply building blocks; prioritize using actual contest demand rather than adding all of these at once. | L |

Recommended order: repair the clear wrong-answer/API cases, fix rollback
DSU size and LCP preprocessing with targeted regressions, repair benchmark inputs,
then add the first-priority missing primitives. Documented September owner decisions
(for example supported flow-capacity and NTT-modulus ranges) are not reopened as
new defects. Remaining unchecked-unsafe paths, particularly recursive mutable
closures and public raw-node wrappers, merit a separate Miri/soundness pass; this
review does not certify their safety.

## Reproduce the standalone checks

From the repository root, write build products outside the checkout:

```bash
rustc --edition=2021 --crate-name algo_lib --crate-type rlib -C opt-level=3 -C overflow-checks=yes algo_lib/src/lib.rs -o /tmp/libalgo_lib_audit.rlib
rustc --edition=2021 -C opt-level=3 -C overflow-checks=yes docs/audit-2026-12/functional_repros.rs --extern algo_lib=/tmp/libalgo_lib_audit.rlib -o /tmp/algo_lib_functional
/tmp/algo_lib_functional
rustc --edition=2021 -C opt-level=3 -C overflow-checks=yes docs/audit-2026-12/performance_compare.rs --extern algo_lib=/tmp/libalgo_lib_audit.rlib -o /tmp/algo_lib_performance
/tmp/algo_lib_performance
rustc --edition=2021 -C opt-level=3 -C overflow-checks=yes docs/audit-2026-12/parallel_repro.rs --extern algo_lib=/tmp/libalgo_lib_audit.rlib -o /tmp/algo_lib_parallel
```

Run the last binary with affinity limited to an allowed CPU, for example:

```bash
python3 - <<'PY'
import os, subprocess
cpu = min(os.sched_getaffinity(0))
subprocess.run(['/tmp/algo_lib_parallel'], check=True,
               preexec_fn=lambda: os.sched_setaffinity(0, {cpu}))
PY
```

`performance_probe.rs` additionally requires the repo's existing `rand` and
`rand_chacha` dev-dependency artifacts. Pass the matching release `.rlib` files
using `--extern rand=... --extern rand_chacha=... -L dependency=target/release/deps`.
Its custom allocator measures requested live/allocation bytes, not process RSS.

## Followup validation

After the fixes, the final isolated library test suite recorded **624 passed,
0 failed, 2 ignored** (412 unit tests, 206 tests across 200 integration targets
and 6 doctests). Direct library compilation with Rust 1.78.0 and strict Clippy
checks for the library also passed. Integration-test lint findings were
pre-existing.

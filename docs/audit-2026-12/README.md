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

1. **Maintain sizes in rollback DSU — Medium / code, A + L.**
   `algo_lib/src/collections/dsu_rollback.rs:56` scans every vertex and calls `find`
   for each component-size query: O(n log n) worst case per query, O(n) even for
   singleton components. At n=q=200,000 this means 40 billion finds before any
   union work. Store component sizes at roots and restore size changes through
   the rollback log; lookup then needs only one find. No timing is needed to
   establish this extra scan; no replacement was implemented here.

2. **Reuse block RMQ for suffix LCP — Medium / code, P + L.**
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

3. **Avoid binary searches in `DSU::parts` — Medium / code, P + L.**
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

4. **Avoid full-text scratch for first-match search — optional / code, P + L.**
   `algo_lib/src/string/string_algorithms/string_search.rs:14` builds the entire
   concatenated Z array even for a match at position zero. The allocation probe
   recorded 8,000,024 bytes at n=1,000,000 and 16,000,024 at n=2,000,000. A streaming
   KMP first-match path can use O(pattern length) scratch and stop at the match;
   keep the generic Z-based functionality where full matches are needed. No
   alternative timing was measured.

The uninstrumented comparisons used Rust 1.98.1, optimization level 3, overflow
checks enabled, System allocator, two warmups and the median of nine runs. Output
destruction was excluded equally. Allocation-probe timings include instrumentation
overhead and are not used in the comparison tables. These are local observations,
not portable speedup promises. See [performance_compare.rs](performance_compare.rs)
and [performance_probe.rs](performance_probe.rs).

## Repair benchmark coverage before broader tuning

| Severity / area | Location | Gap and remedy | Provenance |
|---|---|---|---|
| Low / test | `algo_lib/benches/graph.rs:696` | Storage sweeps compare Linked and TwoD, but `Graph::new` now always selects CSR. Add CSR construction, first-read materialization, steady traversal and interleaved insertion/read workloads. Remove the obsolete density-selection explanation at line 685. | P + A + L |
| Low / test | `algo_lib/benches/graph.rs:353` | The benchmark labelled `01_BFS` calls `edge_distances`, an unweighted BFS. Call `zero_one_distances_from` for the weighted case; retain an accurately named unweighted benchmark. | P + A + L |
| Low / test | `algo_lib/benches/graph.rs:286` | Seed 41 generates total lower-bound demand 5,132 against only 100 units of source capacity; all 100 left vertices individually exceed incoming capacity. It returns `false` and misses successful lower-bound flow application. Generate a known feasible flow, assert feasibility outside timing, and name the infeasible case separately. | P + L |

Both IO benchmarks use `Input::slice`, so they miss reader refill and short-read
paths. Their timing boundaries differ: the manual benchmark times the slice copy,
while Criterion puts it in untimed setup. Add reader-backed IO and string workloads.
CI already runs stable/beta/nightly tests on Ubuntu. Add declared-MSRV checks on
the supported AVX2 target. The complete Criterion suite was not run in this review.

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

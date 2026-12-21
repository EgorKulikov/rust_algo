use algo_lib::collections::dsu::DSU;
use algo_lib::collections::rmq::Rmq;
use algo_lib::graph::edges::flow_edge::FlowEdge;
use algo_lib::graph::flow_with_demand::FlowWithDemand;
use algo_lib::graph::Graph;
use algo_lib::string::string_algorithms::string_search::StringSearch;
use algo_lib::string::suffix_array::SuffixArray;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
struct Track;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static ALLOC: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Track {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            LIVE.fetch_add(l.size(), Ordering::Relaxed);
            ALLOC.fetch_add(l.size(), Ordering::Relaxed);
            COUNT.fetch_add(1, Ordering::Relaxed);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = System.alloc_zeroed(l);
        if !p.is_null() {
            LIVE.fetch_add(l.size(), Ordering::Relaxed);
            ALLOC.fetch_add(l.size(), Ordering::Relaxed);
            COUNT.fetch_add(1, Ordering::Relaxed);
        }
        p
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = System.realloc(p, l, n);
        if !q.is_null() {
            LIVE.fetch_sub(l.size(), Ordering::Relaxed);
            LIVE.fetch_add(n, Ordering::Relaxed);
            ALLOC.fetch_add(n, Ordering::Relaxed);
            COUNT.fetch_add(1, Ordering::Relaxed);
        }
        q
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Ordering::Relaxed);
        System.dealloc(p, l);
    }
}
#[global_allocator]
static TRACK: Track = Track;
fn measure<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let (a, c, l) = (
        ALLOC.load(Ordering::Relaxed),
        COUNT.load(Ordering::Relaxed),
        LIVE.load(Ordering::Relaxed),
    );
    let t = Instant::now();
    let res = black_box(f());
    let elapsed = t.elapsed();
    let (a, c, retained) = (
        ALLOC.load(Ordering::Relaxed) - a,
        COUNT.load(Ordering::Relaxed) - c,
        LIVE.load(Ordering::Relaxed) as isize - l as isize,
    );
    println!("{label}: elapsed={elapsed:?}, allocated={a}, alloc_calls={c}, retained={retained}");
    res
}
fn linear_parts(d: &DSU) -> Vec<Vec<usize>> {
    let mut slot = vec![usize::MAX; d.len()];
    let mut res = vec![Vec::new(); d.set_count()];
    for (i, root) in d.iter().enumerate() {
        slot[root] = i;
    }
    for i in 0..d.len() {
        res[slot[d.find(i)]].push(i);
    }
    res
}
fn flow_bench_check() {
    let (left, right, seed) = (100usize, 100usize, 41u64);
    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let (source, sink) = (left + right, left + right + 1);
    let mut g: Graph<FlowEdge<u64, u64>> = Graph::new_linked(left + right + 2);
    for i in 0..left {
        g.add_edge(FlowEdge::with_payload(source, i, 1, 0));
    }
    for j in 0..right {
        g.add_edge(FlowEdge::with_payload(left + j, sink, 1, 0));
    }
    let mut total_demand = 0;
    let mut max_row = 0;
    let mut bad_rows = 0;
    for i in 0..left {
        let mut row = 0;
        for j in 0..right {
            let cap = rng.gen_range(2u64..=100);
            let demand = rng.gen_range(0u64..=1);
            row += demand;
            g.add_edge(FlowEdge::with_payload(i, left + j, cap, demand));
        }
        total_demand += row;
        max_row = max_row.max(row);
        bad_rows += usize::from(row > 1);
    }
    println!("flow workload seed=41 total_demand={total_demand} max_row={max_row} bad_rows={bad_rows} feasible={}",g.flow_with_demand(source,sink));
}
fn main() {
    flow_bench_check();
    for n in [200_000usize, 1_000_000] {
        let d = DSU::new(n);
        let original = measure(&format!("dsu parts singleton n={n}"), || d.parts());
        let linear = measure(&format!("dsu parts linear n={n}"), || linear_parts(&d));
        assert_eq!(original, linear);
    }
    for n in [1_000_000usize, 2_000_000] {
        let mut text = vec![b'a'; n];
        text[..3].copy_from_slice(b"abc");
        let result = measure(&format!("index_of prefix n={n}"), || {
            black_box(text.as_slice()).index_of(black_box(b"abc"))
        });
        assert_eq!(result, Some(0));
    }
    let n = 1_000_000usize;
    let mut state = 0x9E3779B97F4A7C15u64;
    let text: Vec<u8> = (0..n)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            b'a' + (state % 26) as u8
        })
        .collect();
    let sa = measure("suffix array build n=1e6", || {
        SuffixArray::new(black_box(&text))
    });
    assert_eq!(
        measure("suffix array first lcp(0,n)", || sa
            .lcp(black_box(0), black_box(n))),
        0
    );
    assert_eq!(
        measure("suffix array repeated lcp(0,n)", || sa
            .lcp(black_box(0), black_box(n))),
        0
    );
    let v: Vec<u32> = (0..n).map(|i| (i % 100) as u32).collect();
    let rmq = measure("existing Rmq build n=1e6", || Rmq::new(v));
    black_box(rmq);
}

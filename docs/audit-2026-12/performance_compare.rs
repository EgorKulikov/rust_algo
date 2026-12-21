use algo_lib::collections::dsu::DSU;
use algo_lib::collections::rmq::Rmq;
use algo_lib::collections::sparse_table::SparseTable;
use algo_lib::string::suffix_array::SuffixArray;
use std::hint::black_box;
use std::time::{Duration, Instant};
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
fn median<T>(mut f: impl FnMut() -> T) -> Duration {
    for _ in 0..2 {
        black_box(f());
    }
    let mut times = Vec::new();
    for _ in 0..9 {
        let t = Instant::now();
        let res = black_box(f());
        times.push(t.elapsed());
        drop(res);
    }
    times.sort_unstable();
    times[times.len() / 2]
}
fn ref_min(a: &u32, b: &u32) -> u32 {
    *a.min(b)
}
fn main() {
    println!("opt3, overflow-checks=yes, default System allocator, 2 warmups + median of 9, output drop excluded for both candidates");
    let n = 1_000_000;
    for k in [n, 1000, 1] {
        let mut d = DSU::new(n);
        for i in k..n {
            d.union(i % k, i);
        }
        assert_eq!(d.parts(), linear_parts(&d));
        println!(
            "DSU::parts n={n} k={k}: current={:?}, root-index alternative={:?}",
            median(|| d.parts()),
            median(|| linear_parts(&d))
        );
    }
    let mut state = 0x9E3779B97F4A7C15u64;
    let text: Vec<u8> = (0..n)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            b'a' + (state % 26) as u8
        })
        .collect();
    let sa = SuffixArray::new(black_box(&text));
    let lcp: Vec<u32> = (0..n).map(|p| sa.lcp(p, p + 1) as u32).collect();
    let sparse: SparseTable<u32> = SparseTable::new(lcp.clone(), ref_min);
    let rmq = Rmq::new(lcp.clone());
    for _ in 0..1000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let l = state as usize % n;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let r = l + 1 + state as usize % (n - l);
        assert_eq!(sparse.query(l..r), rmq.min(l..r));
    }
    println!("LCP RMQ preprocessing n={n} (includes identical input clone): current SparseTable={:?}, existing Rmq={:?}",median(||{let st:SparseTable<u32>=SparseTable::new(lcp.clone(),ref_min);st}),median(||Rmq::new(lcp.clone())));
}

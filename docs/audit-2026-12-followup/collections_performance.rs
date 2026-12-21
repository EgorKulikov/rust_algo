use algo_lib::collections::fenwick::FenwickTree;
use algo_lib::collections::indexed_heap::IndexedHeap;
use algo_lib::misc::random::{Random, Shuffle};
use algo_lib::numbers::num_traits::algebra::Zero;
use std::cell::Cell;
use std::hint::black_box;
use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::time::{Duration, Instant};

fn time_sparse_resets(capacity: usize, reset: impl Fn(&mut IndexedHeap<u32>)) -> Duration {
    let mut heap = IndexedHeap::new(capacity);
    let start = Instant::now();
    for i in 0..1_024 {
        heap.add_or_adjust(i % capacity, i as u32);
        reset(black_box(&mut heap));
        assert!(heap.is_empty());
        assert_eq!(heap.value(i % capacity), None);
    }
    start.elapsed()
}

fn clear_one_live_id(heap: &mut IndexedHeap<u32>) {
    let id = heap.iter().next().unwrap();
    assert!(heap.remove(id).is_some());
}

fn median_sparse_reset_time(capacity: usize, reset: impl Fn(&mut IndexedHeap<u32>)) -> Duration {
    time_sparse_resets(capacity, &reset);
    let mut times = [Duration::ZERO; 5];
    for time in &mut times {
        *time = time_sparse_resets(capacity, &reset);
    }
    times.sort_unstable();
    times[times.len() / 2]
}

fn bench_heap_clear(capacity: usize, ids: &[usize], order: &str) {
    const SAMPLES: usize = 7;
    let mut heap = IndexedHeap::new(capacity);
    let mut time_reset = || {
        let refill_start = Instant::now();
        // Increasing priorities keep the heap array in insertion order.
        for (priority, &id) in ids.iter().enumerate() {
            heap.add_or_adjust(id, priority as u32);
        }
        let filled_heap = black_box(&mut heap);
        let clear_start = Instant::now();
        filled_heap.clear();
        let clear_end = Instant::now();

        assert!(heap.is_empty());
        for id in 0..capacity {
            assert_eq!(
                heap.value(id),
                None,
                "capacity={capacity}, order={order}, id={id}"
            );
        }
        (
            clear_end.duration_since(clear_start),
            clear_end.duration_since(refill_start),
        )
    };

    time_reset();
    let mut clear_times = [Duration::ZERO; SAMPLES];
    let mut refill_clear_times = clear_times;
    for (clear, refill_clear) in clear_times.iter_mut().zip(&mut refill_clear_times) {
        (*clear, *refill_clear) = time_reset();
    }
    clear_times.sort_unstable();
    refill_clear_times.sort_unstable();
    println!(
        "IndexedHeap capacity={capacity}, live={}, order={order}, median of {SAMPLES} samples: clear={:?}; refill+clear={:?}",
        ids.len(),
        clear_times[SAMPLES / 2],
        refill_clear_times[SAMPLES / 2],
    );
}

fn bench_dense_heap_resets() {
    for capacity in [1 << 16, 1 << 20] {
        for stride in [8, 1] {
            // Both orders use the same IDs spread across the whole capacity.
            let mut ids: Vec<_> = (stride - 1..capacity).step_by(stride).collect();
            bench_heap_clear(capacity, &ids, "ordered");
            ids.shuffle_with(&mut Random::new_with_seed(7));
            bench_heap_clear(capacity, &ids, "shuffled(seed=7)");
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct CountedSum(u64);

thread_local! {
    static SUBTRACTIONS: Cell<usize> = const { Cell::new(0) };
}

impl Zero for CountedSum {
    fn zero() -> Self {
        Self(0)
    }
}

impl Add for CountedSum {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for CountedSum {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for CountedSum {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        SUBTRACTIONS.with(|count| count.set(count.get() + 1));
        Self(self.0 - rhs.0)
    }
}

impl SubAssign for CountedSum {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

fn count_fenwick_first_element(n: usize) {
    let tree = FenwickTree::from(&vec![CountedSum(1); n][..]);
    SUBTRACTIONS.with(|count| count.set(0));
    assert_eq!(tree.iter().next(), Some(CountedSum(1)));
    let iter_subtractions = SUBTRACTIONS.with(Cell::get);
    SUBTRACTIONS.with(|count| count.set(0));
    assert_eq!(tree.get(..1), CountedSum(1));
    let prefix_subtractions = SUBTRACTIONS.with(Cell::get);
    println!(
        "Fenwick n={n}: subtractions to read first element, iter={iter_subtractions} get={prefix_subtractions}"
    );
}

fn bench_fenwick_traversal<T>(
    tree: &FenwickTree<i64>,
    n: usize,
    traversal: &str,
    k: usize,
    run: impl Fn(&FenwickTree<i64>) -> T,
) {
    const SAMPLES: usize = 5;
    const TARGET_BATCH_TIME: Duration = Duration::from_millis(20);
    let time_batch = |calls| {
        let start = Instant::now();
        for _ in 0..calls {
            black_box(run(black_box(tree)));
        }
        start.elapsed()
    };
    let mut calls = 1usize;
    while time_batch(calls) < TARGET_BATCH_TIME {
        calls *= 2;
    }
    time_batch(calls);

    let mut times = [Duration::ZERO; SAMPLES];
    for time in &mut times {
        *time = time_batch(calls);
    }
    times.sort_unstable();
    let nanos = times[SAMPLES / 2].as_secs_f64() * 1e9 / calls as f64;
    println!(
        "Fenwick n={n}, k={k}, traversal={traversal}, median of {SAMPLES} batches ({calls} calls each) = {nanos:.3} ns/call"
    );
}

fn bench_fenwick_iteration(n: usize) {
    const PREFIX_LEN: usize = 64;
    let values: Vec<i64> = (0..n).map(|i| (i as i64 * 73 + 19) % 251 - 125).collect();
    let tree = FenwickTree::from(values.as_slice());
    let first = |tree: &FenwickTree<i64>| tree.iter().next().unwrap();
    let prefix = |tree: &FenwickTree<i64>| tree.iter().take(PREFIX_LEN).sum::<i64>();
    let full = |tree: &FenwickTree<i64>| tree.iter().sum::<i64>();
    let collect = |tree: &FenwickTree<i64>| tree.iter().collect::<Vec<_>>();

    assert_eq!(first(&tree), values[0], "first n={n}");
    assert_eq!(
        prefix(&tree),
        values[..PREFIX_LEN].iter().sum::<i64>(),
        "prefix n={n}"
    );
    assert_eq!(full(&tree), values.iter().sum::<i64>(), "full n={n}");
    assert!(collect(&tree) == values, "collect n={n}");

    bench_fenwick_traversal(&tree, n, "first", 1, first);
    bench_fenwick_traversal(&tree, n, "prefix", PREFIX_LEN, prefix);
    bench_fenwick_traversal(&tree, n, "full", n, full);
    bench_fenwick_traversal(&tree, n, "collect", n, collect);
}

fn main() {
    for capacity in [1 << 10, 1 << 16, 1 << 20] {
        let current = median_sparse_reset_time(capacity, IndexedHeap::clear);
        let tracked = median_sparse_reset_time(capacity, clear_one_live_id);
        println!(
            "IndexedHeap capacity={capacity}, median of 5 runs with 1024 one-item resets: clear={current:?}; remove live ID={tracked:?}"
        );
    }
    bench_dense_heap_resets();
    for n in [1 << 10, 1 << 16, 1 << 20] {
        count_fenwick_first_element(n);
        bench_fenwick_iteration(n);
    }
}

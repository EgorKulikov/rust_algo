//! Compare the library API with the baseline methods on the same inputs.
//!
//! Build and run from the checkout root:
//!
//! ```sh
//! out=$(mktemp -d)
//! flags=(--edition=2021 -C opt-level=3 -C overflow-checks=yes)
//! rustc "${flags[@]}" --crate-name algo_lib --crate-type rlib \
//!     algo_lib/src/lib.rs -o "$out/libalgo_lib.rlib"
//! rustc "${flags[@]}" --extern "algo_lib=$out/libalgo_lib.rlib" \
//!     docs/subset-sum-bench/library.rs -o "$out/library"
//! taskset -c 0 "$out/library" 1000000 1000 10000 100000 250000 500000 1000000
//! taskset -c 0 "$out/library" --weighted 128 256 4096 32768
//! ```

mod inputs;
#[allow(dead_code)]
mod methods;

use algo_lib::misc::knapsack::{subset_sum, Knapsack, SubsetSum};
use algo_lib::misc::random::Random;
use algo_lib::numbers::integer_sqrt::IntegerSqrt;
use inputs::{distinct_weights, permutation_cycles, random_below, shuffle, weights_to_total, SEED};
use std::hint::black_box;
use std::time::{Duration, Instant};

const TRIALS: usize = 7;

fn workloads(total: usize) -> [(&'static str, Vec<usize>); 7] {
    let mut rng = Random::new_with_seed(SEED ^ total as u64);
    let uniform_64 = weights_to_total(total, || random_below(&mut rng, 64) + 1);
    let sqrt = total.lower_sqrt();
    let uniform_sqrt = weights_to_total(total, || random_below(&mut rng, sqrt) + 1);
    let distinct = distinct_weights(total, 1);
    let mut shuffled = distinct.clone();
    shuffle(&mut shuffled, &mut rng);

    [
        ("ones", vec![1; total]),
        ("repeated_64", weights_to_total(total, || 64)),
        ("random_64", uniform_64),
        ("random_sqrt", uniform_sqrt),
        ("distinct_ascending", distinct),
        ("distinct_shuffled", shuffled),
        ("permutation_cycles", permutation_cycles(total, &mut rng)),
    ]
}

fn check_witness(weights: &[usize], counts: &[usize], best: usize) {
    assert_eq!(weights.len(), counts.len());
    assert!(counts.iter().all(|&count| count <= 1));
    assert_eq!(
        weights
            .iter()
            .zip(counts)
            .map(|(w, k)| w * k)
            .sum::<usize>(),
        best
    );
}

// Recover original row counts using the baseline's first-reached timestamps.
fn linear_witness(weights: &[usize], cap: usize, full: bool) -> (usize, Vec<usize>) {
    let mut indices = Vec::new();
    let first_step = if full {
        methods::linear(weights)
    } else {
        let mut used = vec![0; cap + 1];
        let mut retained = Vec::new();
        for (index, &weight) in weights.iter().enumerate() {
            if weight <= cap && used[weight] <= cap - weight {
                used[weight] += weight;
                indices.push(index);
                retained.push(weight);
            }
        }
        drop(used);
        methods::linear(&retained)
    };
    let best = first_step[..first_step.len().min(cap + 1)]
        .iter()
        .rposition(|&step| step != u32::MAX)
        .unwrap();
    let mut remaining = best;
    let mut counts = vec![0; weights.len()];
    while remaining != 0 {
        let step = first_step[remaining] as usize - 1;
        let index = if full { step } else { indices[step] };
        counts[index] = 1;
        remaining -= weights[index];
    }
    (best, counts)
}

fn time_batch<T>(count: usize, mut run: impl FnMut() -> T) -> Duration {
    let start = Instant::now();
    for _ in 0..count {
        drop(black_box(run()));
    }
    start.elapsed()
}

fn median_times<const N: usize>(methods: [&dyn Fn(usize) -> Duration; N]) -> [f64; N] {
    let counts = methods.map(|method| {
        let mut count = 1;
        while method(count) < Duration::from_millis(4) {
            count *= 2;
        }
        count
    });
    let mut samples = [[0.0; TRIALS]; N];
    for trial in 0..TRIALS {
        for offset in 0..N {
            let index = (trial + offset) % N;
            let count = counts[index];
            samples[index][trial] = methods[index](count).as_secs_f64() * 1_000.0 / count as f64;
        }
    }
    samples.map(|mut times| {
        times.sort_unstable_by(f64::total_cmp);
        times[TRIALS / 2]
    })
}

fn benchmark(name: &str, weights: &[usize], total: usize, cap: usize) {
    let full = cap == total;
    let mut builder = SubsetSum::new();
    for &weight in weights {
        builder.add_once(weight);
    }

    let linear = |a| {
        if full {
            methods::linear(a)
        } else {
            methods::trimmed(a, cap)
        }
    };
    let binary = |a| {
        if full {
            methods::binary(a)
        } else {
            methods::binary_up_to(a, cap)
        }
    };

    let expected = linear(weights);
    let words = binary(weights);
    let bits = builder.solve(cap);
    assert_eq!(bits.len(), cap + 1);
    assert!(bits.raw_iter().copied().eq(words));
    assert!(bits.raw_iter().eq(subset_sum(weights, cap).raw_iter()));
    for (sum, &step) in expected.iter().enumerate() {
        assert_eq!(bits[sum], step != u32::MAX, "{name} cap={cap} sum={sum}");
    }
    let best = expected.iter().rposition(|&step| step != u32::MAX).unwrap();
    for (actual, counts) in [
        builder.reconstruct_at_most(cap),
        linear_witness(weights, cap, full),
    ] {
        assert_eq!(actual, best);
        check_witness(weights, &counts, best);
    }

    let times = median_times([
        &|n| time_batch(n, || linear(black_box(weights))),
        &|n| time_batch(n, || binary(black_box(weights))),
        &|n| time_batch(n, || black_box(&builder).solve(black_box(cap))),
        &|n| time_batch(n, || subset_sum(black_box(weights), black_box(cap))),
        &|n| {
            time_batch(n, || {
                linear_witness(black_box(weights), black_box(cap), full)
            })
        },
        &|n| {
            time_batch(n, || {
                black_box(&builder).reconstruct_at_most(black_box(cap))
            })
        },
    ]);
    print!("{total},{cap},{name},{}", weights.len());
    for elapsed in times {
        print!(",{elapsed:.6}");
    }
    println!();
}

fn benchmark_weighted(mut args: impl Iterator<Item = usize>) {
    let row_count = args.next().unwrap_or(128);
    let mut caps: Vec<_> = args.collect();
    if caps.is_empty() {
        caps = vec![256, 4096, 32768];
    }

    let mut rng = Random::new_with_seed(SEED ^ row_count as u64);
    let rows: Vec<_> = (0..row_count)
        .map(|_| {
            (
                random_below(&mut rng, 64) + 1,
                random_below(&mut rng, 161) as i64 - 40,
                random_below(&mut rng, 7) + 2,
            )
        })
        .collect();

    println!("cap,workload,rows,solve_ms,witness_ms");
    for (workload, name) in ["once", "bounded", "unlimited", "mixed"]
        .into_iter()
        .enumerate()
    {
        let mut bag = Knapsack::new();
        let mut limits = Vec::with_capacity(row_count);
        for (index, &(weight, value, limit)) in rows.iter().enumerate() {
            let mode = if workload == 3 { index % 3 } else { workload };
            limits.push(match mode {
                0 => {
                    bag.add_once(weight, value);
                    1
                }
                1 => {
                    bag.add_bounded(weight, value, limit);
                    limit
                }
                _ => {
                    bag.add_unlimited(weight, value);
                    usize::MAX
                }
            });
        }

        for &cap in &caps {
            let table = bag.solve(cap);
            let (best, counts) = bag.reconstruct_at_most(cap);
            assert_eq!(counts.len(), row_count);
            let mut weight = 0;
            let mut value = 0;
            for ((&(w, v, _), &limit), count) in rows.iter().zip(&limits).zip(counts) {
                assert!(count <= limit);
                weight += w * count;
                value += v * count as i64;
            }
            assert_eq!(Some(best), table.iter().copied().flatten().max());
            assert_eq!(
                table.iter().position(|&value| value == Some(best)),
                Some(weight)
            );
            assert_eq!(value, best);

            let [solve, witness] = median_times([
                &|n| time_batch(n, || black_box(&bag).solve(black_box(cap))),
                &|n| time_batch(n, || black_box(&bag).reconstruct_at_most(black_box(cap))),
            ]);
            println!("{cap},{name},{row_count},{solve:.6},{witness:.6}");
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let weighted = args.next_if(|arg| arg == "--weighted").is_some();
    let mut args = args.map(|arg| arg.parse::<usize>().unwrap());
    if weighted {
        benchmark_weighted(args);
        return;
    }
    let total = args.next().unwrap_or(1_000_000);
    assert!(total >= 2);
    let mut caps: Vec<_> = args.collect();
    if caps.is_empty() {
        caps = vec![total / 100, total / 2, total];
    }
    let workloads = workloads(total);
    println!("total,cap,workload,rows,linear_ms,binary_ms,builder_ms,slice_ms,linear_witness_ms,builder_witness_ms");
    for cap in caps {
        assert!(cap <= total);
        for (name, weights) in &workloads {
            benchmark(name, weights, total, cap);
        }
    }
}

mod methods;

use algo_lib::misc::random::{Random, RandomTrait};
use algo_lib::numbers::integer_sqrt::IntegerSqrt;
use std::hint::black_box;
use std::time::{Duration, Instant};

const SEED: u64 = 0x243f_6a88_85a3_08d3;
const METHODS: usize = 4;
const TRIALS: usize = 12;
const PERMUTATIONS: usize = 31;
const BATCH_TARGET: Duration = Duration::from_millis(4);

fn random_below(rng: &mut Random, bound: usize) -> usize {
    let bound = bound as u64;
    // Keep an exact multiple of bound outcomes to avoid modulo bias.
    let limit = u64::MAX - u64::MAX % bound;
    loop {
        let value = rng.gen_impl();
        if value < limit {
            return (value % bound) as usize;
        }
    }
}

fn shuffle(values: &mut [usize], rng: &mut Random) {
    for i in (1..values.len()).rev() {
        values.swap(i, random_below(rng, i + 1));
    }
}

fn weights_to_total(mut remaining: usize, mut next: impl FnMut() -> usize) -> Vec<usize> {
    let mut weights = Vec::new();
    while remaining > 0 {
        let weight = next().min(remaining);
        weights.push(weight);
        remaining -= weight;
    }
    weights
}

fn distinct_weights(mut remaining: usize, first: usize) -> Vec<usize> {
    let mut weights = Vec::new();
    let mut next = first;
    while next <= remaining {
        weights.push(next);
        remaining -= next;
        next += 1;
    }
    *weights.last_mut().unwrap() += remaining;
    weights
}

fn permutation_cycles(total: usize, rng: &mut Random) -> Vec<usize> {
    let mut permutation: Vec<_> = (0..total).collect();
    loop {
        shuffle(&mut permutation, rng);
        if permutation.iter().enumerate().all(|(i, &to)| i != to) {
            break;
        }
    }

    let mut lengths = Vec::new();
    for start in 0..total {
        if permutation[start] == total {
            continue;
        }
        let mut at = start;
        let mut len = 0;
        while permutation[at] != total {
            at = std::mem::replace(&mut permutation[at], total);
            len += 1;
        }
        lengths.push(len);
    }
    lengths
}

fn warmup(name: &str, weights: &[usize], total: usize, cap: Option<usize>) -> usize {
    assert!(weights.iter().all(|&weight| weight > 0));
    assert_eq!(weights.iter().sum::<usize>(), total);
    let linear = methods::linear(weights);
    let (trimmed, grouped, bounded, binary) = match cap {
        Some(cap) => (
            Some(methods::trimmed(weights, cap)),
            methods::grouped_up_to(weights, cap),
            methods::bounded_up_to(weights, cap),
            methods::binary_up_to(weights, cap),
        ),
        None => (
            None,
            methods::grouped(weights),
            methods::bounded(weights),
            methods::binary(weights),
        ),
    };
    let limit = cap.unwrap_or(total);
    assert_eq!(linear.len(), total + 1);
    assert_eq!(grouped.len(), limit + 1);
    assert_eq!(bounded.len(), limit / 64 + 1);
    assert_eq!(linear[0], 0);
    assert_ne!(linear[total], u32::MAX);
    assert_eq!(
        binary, bounded,
        "binary disagrees with bounded for {name} S={total} limit={limit}"
    );
    if let Some(trimmed) = &trimmed {
        assert_eq!(trimmed.len(), limit + 1);
    }

    let mut reachable = 0;
    for sum in 0..=limit {
        let expected = linear.get(sum).is_some_and(|&state| state != u32::MAX);
        if let Some(trimmed) = &trimmed {
            assert_eq!(
                trimmed[sum] != u32::MAX,
                expected,
                "trimmed disagrees with linear for {name} S={total} limit={limit} at sum {sum}"
            );
        }
        assert_eq!(
            grouped[sum], expected,
            "grouped disagrees with linear for {name} S={total} limit={limit} at sum {sum}"
        );
        assert_eq!(
            bounded[sum / 64] >> (sum % 64) & 1 != 0,
            expected,
            "bounded disagrees with linear for {name} S={total} limit={limit} at sum {sum}"
        );
        reachable += usize::from(expected);
    }
    reachable
}

fn time_batch<T>(weights: &[usize], iterations: usize, method: impl Fn(&[usize]) -> T) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        drop(black_box(method(black_box(weights))));
    }
    start.elapsed()
}

fn calibrate(batch: &dyn Fn(usize) -> Duration) -> usize {
    let mut iterations = 1;
    while batch(iterations) < BATCH_TARGET {
        iterations *= 2;
    }
    iterations
}

fn time_methods(
    batches: [&dyn Fn(usize) -> Duration; METHODS],
) -> ([[Duration; METHODS]; TRIALS], [usize; METHODS]) {
    let iterations = batches.map(calibrate);
    let mut timings = [[Duration::ZERO; METHODS]; TRIALS];
    for (trial, elapsed) in timings.iter_mut().enumerate() {
        for offset in 0..METHODS {
            let method = (trial + offset) % METHODS;
            elapsed[method] = batches[method](iterations[method]);
        }
    }
    (timings, iterations)
}

fn benchmark(name: &str, weights: &[usize], total: usize, cap: Option<usize>) {
    let grouped_len = methods::group(weights, cap.unwrap_or(total)).len();
    let reachable = warmup(name, weights, total, cap);
    let (timings, iterations) = match cap {
        Some(cap) => time_methods([
            &|count| time_batch(weights, count, |a| methods::trimmed(a, cap)),
            &|count| time_batch(weights, count, |a| methods::grouped_up_to(a, cap)),
            &|count| time_batch(weights, count, |a| methods::bounded_up_to(a, cap)),
            &|count| time_batch(weights, count, |a| methods::binary_up_to(a, cap)),
        ]),
        None => time_methods([
            &|count| time_batch(weights, count, methods::linear),
            &|count| time_batch(weights, count, methods::grouped),
            &|count| time_batch(weights, count, methods::bounded),
            &|count| time_batch(weights, count, methods::binary),
        ]),
    };

    for (trial, elapsed) in timings.into_iter().enumerate() {
        print!("{total},");
        if let Some(cap) = cap {
            print!("{cap},");
        }
        print!(
            "{name},{},{grouped_len},{reachable},{}",
            weights.len(),
            trial + 1
        );
        for (elapsed, count) in elapsed.into_iter().zip(iterations) {
            let ns = elapsed.as_nanos();
            print!(",{count},{ns},{}", ns as f64 / count as f64);
        }
        println!();
    }
}

fn benchmark_total(total: usize, cap: Option<usize>) {
    let mut rng = Random::new_with_seed(SEED ^ total as u64);

    benchmark("ones", &vec![1; total], total, cap);
    benchmark("repeated_64", &weights_to_total(total, || 64), total, cap);
    benchmark(
        "random_64",
        &weights_to_total(total, || random_below(&mut rng, 64) + 1),
        total,
        cap,
    );
    let sqrt = total.lower_sqrt();
    benchmark(
        "random_sqrt",
        &weights_to_total(total, || random_below(&mut rng, sqrt) + 1),
        total,
        cap,
    );

    let mut distinct = distinct_weights(total, 1);
    benchmark("distinct_ascending", &distinct, total, cap);
    shuffle(&mut distinct, &mut rng);
    benchmark("distinct_shuffled", &distinct, total, cap);

    if total >= 2 {
        benchmark(
            "permutation_cycles",
            &permutation_cycles(total, &mut rng),
            total,
            cap,
        );
        benchmark(
            "distinct_cycles_ascending",
            &distinct_weights(total, 2),
            total,
            cap,
        );
    }
}

fn benchmark_permutations(total: usize) {
    let mut rng = Random::new_with_seed(SEED ^ total as u64);
    for sample in 1..=PERMUTATIONS {
        benchmark(
            &format!("permutation_{sample:02}"),
            &permutation_cycles(total, &mut rng),
            total,
            None,
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let permutations = args.next_if(|arg| arg == "--permutations").is_some();
    let cap = if permutations {
        None
    } else {
        args.next_if(|arg| arg == "--cap").map(|_| {
            let arg = args.next().expect("--cap requires a cap C");
            arg.parse::<usize>()
                .ok()
                .filter(|&cap| cap < u32::MAX as usize)
                .unwrap_or_else(|| panic!("expected 0 <= C < {}, got {arg:?}", u32::MAX))
        })
    };
    let min_total = if permutations { 2 } else { 1 };
    let mut totals: Vec<_> = args
        .map(|arg| {
            arg.parse::<usize>()
                .ok()
                .filter(|&total| (min_total..u32::MAX as usize).contains(&total))
                .unwrap_or_else(|| panic!("expected {min_total} <= S < {}, got {arg:?}", u32::MAX))
        })
        .collect();
    if totals.is_empty() {
        assert!(!permutations, "--permutations requires a total S");
        totals.extend([10_000, 100_000, 1_000_000]);
    }

    let (cap_column, first_method) = if cap.is_some() {
        ("cap,", "trimmed")
    } else {
        ("", "linear")
    };
    println!(
        "s,{cap_column}workload,n,grouped_n,reachable,trial,\
         {first_method}_iterations,{first_method}_elapsed_ns,{first_method}_ns_per_call,\
         grouped_iterations,grouped_elapsed_ns,grouped_ns_per_call,\
         bounded_iterations,bounded_elapsed_ns,bounded_ns_per_call,\
         binary_iterations,binary_elapsed_ns,binary_ns_per_call"
    );
    for total in totals {
        if permutations {
            benchmark_permutations(total);
        } else {
            benchmark_total(total, cap);
        }
    }
}

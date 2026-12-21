use algo_lib::graph::two_sat::TwoSat;
use std::hint::black_box;
use std::time::{Duration, Instant};

fn measure(literals: &[(usize, bool)], rounds: usize, reuse: bool) -> (Duration, Vec<Vec<bool>>) {
    let n = literals.len();
    let mut answers = Vec::with_capacity(rounds);
    let start = Instant::now();
    if reuse {
        let mut sat = TwoSat::new(n);
        for round in 0..rounds {
            sat.max_one(literals);
            sat.set_true(round % n);
            answers.push(black_box(sat.solve()).unwrap());
            sat.clear();
        }
    } else {
        for round in 0..rounds {
            let mut sat = TwoSat::new(n);
            sat.max_one(literals);
            sat.set_true(round % n);
            answers.push(black_box(sat.solve()).unwrap());
        }
    }
    (start.elapsed(), answers)
}

fn verify(answers: &[Vec<bool>], n: usize) {
    for (round, answer) in answers.iter().enumerate() {
        assert_eq!(answer.len(), n);
        assert!(answer
            .iter()
            .enumerate()
            .all(|(v, &value)| value == (v == round % n)));
    }
}

fn main() {
    let n = 1_024;
    let literals: Vec<_> = (0..n).map(|v| (v, true)).collect();
    println!("{n} variables and {n} literals per solve, one forced true per round");
    println!(
        "{:>6}  {:>8}  {:>8}  {:>38}  {:>27}",
        "rounds",
        "reuse ms",
        "fresh ms",
        "modeled vertices if helpers accumulate",
        "modeled vertices with reset"
    );
    for rounds in [16, 32, 64, 128] {
        let mut reuse_times = Vec::new();
        let mut fresh_times = Vec::new();
        for trial in 0..9 {
            let first_reuses = trial % 2 == 0;
            let (first, first_answers) = measure(&literals, rounds, first_reuses);
            let (second, second_answers) = measure(&literals, rounds, !first_reuses);
            verify(&first_answers, n);
            assert_eq!(first_answers, second_answers);
            if trial >= 2 {
                let (reuse, fresh) = if first_reuses {
                    (first, second)
                } else {
                    (second, first)
                };
                reuse_times.push(reuse);
                fresh_times.push(fresh);
            }
        }
        reuse_times.sort_unstable();
        fresh_times.sort_unstable();
        let millis = |times: &[Duration]| times[times.len() / 2].as_secs_f64() * 1_000.0;
        let helper_vertices = 2 * (n - 2);
        let vertices_with_reset = rounds * (2 * n + helper_vertices);
        let vertices_if_helpers_accumulate =
            vertices_with_reset + helper_vertices * rounds * (rounds - 1) / 2;
        println!(
            "{rounds:>6}  {:>8.3}  {:>8.3}  {vertices_if_helpers_accumulate:>38}  {vertices_with_reset:>27}",
            millis(&reuse_times),
            millis(&fresh_times)
        );
    }
}

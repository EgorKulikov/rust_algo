// The stress set of permutation_grid: prints a test. Stress Test starts it with the number of the test, 1, 2,
// 3, ..., and runs the solution on what it printed until a test fails; that test is then kept with
// the tests of the task. The answers come from permutation_grid_brute.rs, if the task has one; without it a
// test fails if the solution crashes, runs out of time, or its checker says so.
#![allow(unused_variables, unused_mut, unused_imports)]

use algo_lib::collections::iter_ext::collect::IterCollect;
use algo_lib::io::output::Output;
use algo_lib::misc::random::RandomTrait;
use algo_lib::misc::random::{Random, Shuffle};
use std::mem::swap;

fn generate(number: u64, mut out: Output) {
    let mut r = Random::new_with_seed(number);

    out.print_line(1);
    let n = r.gen_range(1..=5);
    out.print_line((n, 1));
    let mut p = (1..=n).collect_vec();
    p.shuffle_with(&mut r);
    out.print_line(p);
    let mut x = r.gen_range(1..=n);
    let mut y = r.gen_range(1..=n);
    let mut z = r.gen_range(1..=n);
    let mut w = r.gen_range(1..=n);
    if x > z {
        swap(&mut x, &mut z);
    }
    if y > w {
        swap(&mut y, &mut w);
    }
    out.print_line((x, y, z, w));
    out.flush();
}

fn main() {
    // A stress run starts this once and asks it for one test after another, see tester/src/serve.rs:
    // a line of the input names the files of a test. Without the text CHELPER_SERVE in this file
    // it is started for every test instead.
    if std::env::var_os("CHELPER_SERVE").is_some() {
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let (number, file) = line.split_once('\t').unwrap();
            let file = std::fs::File::create(file).unwrap();
            generate(number.parse().unwrap(), Output::file_small(file));
            println!("##chelper ok");
        }
        return;
    }
    let number: u64 = std::env::args()
        .nth(1)
        .map_or(1, |number| number.parse().unwrap());
    generate(number, Output::stdout_small());
}

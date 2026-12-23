// More tests of sakuraba_sequence, made by a program instead of kept in files: a maximal test, say. They are
// run after the tests of the task every time. Started with no arguments it prints how many tests
// it has; started with the number of one, 1, 2, 3, ..., it prints that test. The answers come from
// sakuraba_sequence_brute.rs, if the task has one; without it a test fails if the solution crashes, runs out
// of time, or its checker says so.
#![allow(unused_variables, unused_mut, unused_imports)]

use algo_lib::io::output::Output;
use algo_lib::misc::random::Random;
use algo_lib::misc::random::RandomTrait;

const TESTS: u64 = 200;

fn main() {
    let mut out = Output::stdout();
    let Some(number) = std::env::args().nth(1) else {
        out.print_line(TESTS);
        out.flush();
        return;
    };
    let number: u64 = number.parse().unwrap();
    // the same test every time
    let mut r = Random::new_with_seed(239 + number);
    let n = (number - 1) / 2 + 4;
    let k = number % 2 + 2;
    out.print_line((n, k));

    out.flush();
}

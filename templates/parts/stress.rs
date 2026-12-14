// The stress set of $TASK: prints a test. Stress Test starts it with the number of the test, 1, 2,
// 3, ..., and runs the solution on what it printed until a test fails; that test is then kept with
// the tests of the task. The answers come from $TASK_brute.rs, if the task has one; without it a
// test fails if the solution crashes, runs out of time, or its checker says so.
#![allow(unused_variables, unused_mut, unused_imports)]

use algo_lib::io::output::Output;
use algo_lib::misc::random::Random;
use algo_lib::misc::random::RandomTrait;

fn main() {
    let number: u64 = std::env::args()
        .nth(1)
        .map_or(1, |number| number.parse().unwrap());
    let mut r = Random::new_with_seed(number);
    let mut out = Output::stdout();
    // let n = random.gen_range(1..=10);
    // out.print_line(n);

    out.flush();
}

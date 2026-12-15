// More tests of d_trios_with_one_win_and_one_loss, made by a program instead of kept in files: a maximal test, say. They are
// run after the tests of the task every time. Started with no arguments it prints how many tests
// it has; started with the number of one, 1, 2, 3, ..., it prints that test. The answers come from
// d_trios_with_one_win_and_one_loss_brute.rs, if the task has one; without it a test fails if the solution crashes, runs out
// of time, or its checker says so.
#![allow(unused_variables, unused_mut, unused_imports)]

use algo_lib::collections::md_arr::arr2d::{Arr2d, Arr2dCharWrite};
use algo_lib::io::output::Output;
use algo_lib::misc::random::Random;
use algo_lib::misc::random::RandomTrait;
use algo_lib::string::str::Str;

const TESTS: u64 = 1;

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

    out.print_line(4000);
    let mut s = Arr2d::new(4000, 4000, b'0');
    for i in 0..4000 {
        for j in 0..i {
            if r.gen_bool() {
                s[(i, j)] = b'1';
            } else {
                s[(j, i)] = b'1';
            }
        }
    }
    out.print_table(&s);

    out.flush();
}

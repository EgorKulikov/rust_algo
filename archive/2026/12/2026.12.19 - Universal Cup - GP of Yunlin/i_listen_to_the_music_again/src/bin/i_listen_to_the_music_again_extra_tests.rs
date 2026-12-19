// More tests of i_listen_to_the_music_again, made by a program instead of kept in files: a maximal test, say. They are
// run after the tests of the task every time. Started with no arguments it prints how many tests
// it has; started with the number of one, 1, 2, 3, ..., it prints that test. The answers come from
// i_listen_to_the_music_again_brute.rs, if the task has one; without it a test fails if the solution crashes, runs out
// of time, or its checker says so.
#![allow(unused_variables, unused_mut, unused_imports)]

use algo_lib::collections::vec_ext::gen_vec::VecGen;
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
    let n = 300_000;
    let s = Str::from(Vec::with_gen(n, |_| r.gen_range(b'a'..=b'b')));
    let t = Str::from(Vec::with_gen(n, |i| {
        if i < n / 3 || i >= 2 * n / 3 {
            s[i]
        } else {
            r.gen_range(b'a'..=b'b')
        }
    }));
    out.print_line(n);
    out.print_line(s);
    out.print_line(t);
    out.flush();
}

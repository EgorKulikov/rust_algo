// The interactor of sending_a_permutation, a task whose solution is run twice: the second run is given what the
// first one printed. It is started as
//
//     sending_a_permutation_run_twice <the test> <a file it may write to> <the answer of the test>
//
// What it prints the solution reads, and what the solution prints it reads: flush after every
// message. The line "##chelper next" has the tester end the solution and start it anew: the
// tester then sends the rest of what that run printed and the line "##chelper end", and what is
// printed from then on the new run reads. It accepts by ending with 0, and what the last run
// printed is then checked as the output of the test; anything else, exit(1) say, is a wrong
// answer, and what it said to eprintln! is the reason.
//
// As it is it does the usual thing: the first run reads "first" and the test, the second one
// "second" and what the first run printed.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::iter_ext::collect::IterCollect;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::string::str::StrReader;
use std::fs::File;
use std::process::exit;

/// Whether the test starts with the number of test cases: the second run is then given that
/// number too, after "second".
const MULTI_TEST: bool = false;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() < 2 {
        eprintln!("usage: sending_a_permutation_run_twice <input> [<output> [<answer>]]");
        exit(3);
    }
    // the test; a test copied from the statement may start with the line "first"
    let mut input = Input::file(File::open(&arguments[1]).unwrap());
    // what the solution prints, and what it reads
    let mut solution = Input::stdin();
    let mut out = Output::stdout();

    let n = input.read_size();
    let p = input.read_size_vec(n);
    out.print_line((b'A', n));
    out.print_line(&p);
    // the first run
    out.print_line("##chelper next");
    out.flush();

    let q = solution.read_size_vec(n);
    let qq = q.clone().sorted();
    if qq != (1..=n).collect_vec() {
        panic!("the first run did not produce a permutation");
    }
    let line = solution.read_line();
    if line.as_slice() != b"##chelper end" {
        panic!("the first run was not ended with ##chelper end");
    }

    let r = Vec::with_gen(n, |i| {
        let res = p[i] + q[i];
        if res > 3 * n / 2 + 1 {
            panic!("the sum of p[i] and q[i] is too large");
        }
        res
    });

    // the second run
    out.print_line((b'B', n));
    out.print_line(r);
    out.flush();
}

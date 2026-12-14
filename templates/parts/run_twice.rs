// The interactor of $TASK, a task whose solution is run twice: the second run is given what the
// first one printed. It is started as
//
//     $TASK_run_twice <the test> <a file it may write to> <the answer of the test>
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
        eprintln!("usage: $TASK_run_twice <input> [<output> [<answer>]]");
        exit(3);
    }
    // the test; a test copied from the statement may start with the line "first"
    let mut test = Input::file(File::open(&arguments[1]).unwrap()).read_lines();
    if test.first().is_some_and(|line| line.as_slice() == b"first") {
        test.remove(0);
    }
    // the number of test cases is the first token of the test
    let test_count = test
        .iter()
        .flat_map(|line| line.as_slice().split(|c| c.is_ascii_whitespace()))
        .find(|token| !token.is_empty())
        .map(|token| token.to_vec());
    // what the solution prints, and what it reads
    let mut solution = Input::stdin();
    let mut out = Output::stdout();

    // the first run
    out.print_line("first");
    for line in test {
        out.print_line(line);
    }
    out.print_line("##chelper next");
    out.flush();
    let mut printed = Vec::new();
    loop {
        if solution.is_exhausted() {
            eprintln!("the first run was not ended with ##chelper end");
            exit(1);
        }
        let line = solution.read_line();
        if line.as_slice() == b"##chelper end" {
            break;
        }
        printed.push(line);
    }

    // the second run
    out.print_line("second");
    if MULTI_TEST {
        if let Some(count) = test_count {
            out.print_line(String::from_utf8_lossy(&count).to_string());
        }
    }
    for line in printed {
        out.print_line(line);
    }
    out.flush();
}

// A solution of prefix_overwrite that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests prefix_overwrite_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::string::str::StrReader;

fn solve(mut input: Input, mut out: Output) {
    let n = input.read_size();
    let s = input.read_str();
    let t = input.read_str();

    let mut set = FxHashSet::default();
    set.insert(s.clone());
    let mut queue = vec![s];
    while let Some(s) = queue.pop() {
        for j in 0..n {
            for k in j..n {
                let mut s = s.clone();
                for l in j..=k {
                    s[l] = t[l - j];
                }
                if set.insert(s.clone()) {
                    queue.push(s);
                }
            }
        }
    }
    out.print_line(set.len());
    out.flush();
}

fn main() {
    // A stress run starts this once and asks it for one test after another, see tester/src/serve.rs:
    // a line of the input names the files of a test. Without the text CHELPER_SERVE in this file
    // it is started for every test instead.
    if std::env::var_os("CHELPER_SERVE").is_some() {
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let (test, file) = line.split_once('\t').unwrap();
            let test = std::fs::File::open(test).unwrap();
            let file = std::fs::File::create(file).unwrap();
            solve(Input::file_small(test), Output::file_small(file));
            println!("##chelper ok");
        }
        return;
    }
    solve(Input::stdin_small(), Output::stdout_small());
}

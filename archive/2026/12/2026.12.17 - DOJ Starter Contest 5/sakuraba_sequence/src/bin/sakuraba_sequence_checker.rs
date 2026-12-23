// The checker of sakuraba_sequence: says whether what the solution printed is right. It is started as
//
//     sakuraba_sequence_checker <the test> <what the solution printed> <the answer of the test>
//
// and accepts by ending with 0; anything else is a wrong answer, and what it printed is the reason.
// Here that is what `check` returns: nothing to accept, the reason not to.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::iter_ext::collect::IterCollect;
use algo_lib::io::input::Input;
use algo_lib::numbers::num_utils::PartialSums;
use std::fs::File;
use std::process::exit;

fn check(mut input: Input, mut output: Input, mut answer: Input) -> Result<(), String> {
    let n = input.read_size();
    let k = input.read_size();
    let mut p = output.read_size_vec(n);

    let s = p.partial_sums();
    for i in 0..=n - k {
        let cur = s[i + k] - s[i];
        if cur <= n || cur >= 2 * n {
            return Err(format!("{} is not in range [{}..{}]", cur, n, 2 * n));
        }
    }
    p.sort();
    if p != (1..=n).collect_vec() {
        return Err(format!("p is not sorted or not equal to [1..={}]", n,));
    }
    Ok(())
}

fn main() {
    let open = |path: &str| Input::file_small(File::open(path).unwrap());
    // A stress run starts this once and asks it for one test after another, see tester/src/serve.rs:
    // a line of the input names the files of a test. Without the text CHELPER_SERVE in this file
    // it is started for every test instead.
    if std::env::var_os("CHELPER_SERVE").is_some() {
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let files: Vec<&str> = line.split('\t').collect();
            match check(open(files[0]), open(files[1]), open(files[2])) {
                Ok(()) => println!("##chelper ok"),
                Err(reason) => println!("##chelper wrong {}", reason.replace(['\n', '\r'], " ")),
            }
        }
        return;
    }
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() < 4 {
        eprintln!("usage: sakuraba_sequence_checker <input> <output> <answer>");
        exit(3);
    }
    if let Err(reason) = check(
        open(&arguments[1]),
        open(&arguments[2]),
        open(&arguments[3]),
    ) {
        println!("{reason}");
        exit(1);
    }
}

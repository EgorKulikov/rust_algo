// The checker of c_record_swap: says whether what the solution printed is right. It is started as
//
//     c_record_swap_checker <the test> <what the solution printed> <the answer of the test>
//
// and accepts by ending with 0; anything else is a wrong answer, and what it printed is the reason.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::string::str::StrReader;
use std::fs::File;
use std::process::exit;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() < 4 {
        eprintln!("usage: c_record_swap_checker <input> <output> <answer>");
        exit(3);
    }
    let open = |path: &str| Input::file(File::open(path).unwrap());
    let mut input = open(&arguments[1]);
    let mut output = open(&arguments[2]);
    let mut answer = open(&arguments[3]);
    let mut has_ans = !answer.is_exhausted();

    let t = input.read_size();

    for id in 1..=t {
        let n = input.read_size();
        let mut p = input.read_size_vec(n);
        let ans = output.read_str();
        if ans.as_slice() == b"Yes" {
            let len = output.read_size();
            for idx in 0..len {
                let a = output.read_size() - 1;
                let b = output.read_size() - 1;
                let mut max = 0;
                let mut min = n + 1;
                for i in 0..n {
                    max.maxim(p[i]);
                    min.minim(p[i]);
                    if i == a || i == b {
                        if p[i] != min && p[i] != max {
                            println!("Test {}: invalid move {}", id, idx);
                            exit(1);
                        }
                    }
                }
                p.swap(a, b);
            }
            for i in 0..n {
                if p[i] != i + 1 {
                    println!("Test {}: not sorted", id);
                    exit(1);
                }
            }
        }
        if has_ans {
            let exp_ans = answer.read_str();
            if ans != exp_ans {
                println!("Test {}, expected {}, got {}", id, exp_ans, ans);
                exit(1);
            }
            let len = answer.read_size();
            answer.read_size_pair_vec(len);
        }
    }

    if !output.is_exhausted() {
        println!("the output goes on after the answer ends");
        exit(1);
    }
}

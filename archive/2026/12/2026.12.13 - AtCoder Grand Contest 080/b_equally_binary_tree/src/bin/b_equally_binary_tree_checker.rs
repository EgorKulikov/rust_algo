// The checker of b_equally_binary_tree: says whether what the solution printed is right. It is started as
//
//     b_equally_binary_tree_checker <the test> <what the solution printed> <the answer of the test>
//
// and accepts by ending with 0; anything else is a wrong answer, and what it printed is the reason.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::consecutive_iter::ConsecutiveIterCopy;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use std::fs::File;
use std::process::exit;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() < 4 {
        eprintln!("usage: b_equally_binary_tree_checker <input> <output> <answer>");
        exit(3);
    }
    let open = |path: &str| Input::file(File::open(path).unwrap());
    let mut input = open(&arguments[1]);
    let mut output = open(&arguments[2]);
    let mut answer = open(&arguments[3]);
    let n = input.read_size();
    let a = output.read_size_vec((1 << n) - 1);

    let b = a.clone().sorted();
    if b[0] != 1 {
        println!("Not permutation");
        exit(1);
    }
    for (x, y) in b.consecutive_iter_copy() {
        if y - x != 1 {
            println!("Not permutation");
            exit(1);
        }
    }
    let from = (1 << (n - 1)) - 1;
    let mut min = usize::MAX;
    let mut max = 0;
    for mut i in from..a.len() {
        let mut cur = 0;
        while i != 0 {
            cur += a[i];
            i = (i - 1) / 2;
        }
        min.minim(cur);
        max.maxim(cur);
    }
    if max - min > 1 {
        println!("Not optimal");
        exit(1);
    }

    if !output.is_exhausted() {
        println!("the output goes on after the answer ends");
        exit(1);
    }
}

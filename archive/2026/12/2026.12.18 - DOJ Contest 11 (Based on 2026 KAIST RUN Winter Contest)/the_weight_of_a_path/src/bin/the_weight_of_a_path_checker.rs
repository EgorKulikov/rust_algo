// The checker of the_weight_of_a_path: says whether what the solution printed is right. It is started as
//
//     the_weight_of_a_path_checker <the test> <what the solution printed> <the answer of the test>
//
// and accepts by ending with 0; anything else is a wrong answer, and what it printed is the reason.
// Here that is what `check` returns: nothing to accept, the reason not to.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::io::input::Input;
use algo_lib::misc::memo::memoization_3d::Memoization3d;
use algo_lib::misc::recursive_function::Callable3;
use std::fs::File;
use std::process::exit;

fn check(mut input: Input, mut output: Input, mut answer: Input) -> Result<(), String> {
    if output.read_size() != 1024 {
        return Err("wrong number of rows".to_string());
    }
    let ans = Arr2d::with_gen(
        1024,
        1024,
        |i, j| {
            if i >= j { 0 } else { output.read_size() }
        },
    );
    if ans.copy_max() > 13 {
        return Err("max weight is too large".to_string());
    }
    let mut mem = Memoization3d::new(1024, 9, 14, |mem, vert, len, cur| -> bool {
        if len == 8 {
            true
        } else {
            for i in vert + 1..1024 {
                if ans[(vert, i)] >= cur && mem.call(i, len + 1, ans[(vert, i)]) {
                    return true;
                }
            }
            false
        }
    });
    for i in 0..1024 {
        if mem.call(i, 0, 0) {
            return Err("non decreasing path found".to_string());
        }
    }
    let mut mem = Memoization3d::new(1024, 8, 15, |mem, vert, len, cur| -> bool {
        if len == 7 {
            true
        } else {
            for i in vert + 1..1024 {
                if ans[(vert, i)] < cur && mem.call(i, len + 1, ans[(vert, i)]) {
                    return true;
                }
            }
            false
        }
    });
    for i in 0..1024 {
        if mem.call(i, 0, 0) {
            return Err("increasing path found".to_string());
        }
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
        eprintln!("usage: the_weight_of_a_path_checker <input> <output> <answer>");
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

// The checker of $TASK: says whether what the solution printed is right. It is started as
//
//     $TASK_checker <the test> <what the solution printed> <the answer of the test>
//
// and accepts by ending with 0; anything else is a wrong answer, and what it printed is the reason.
// Here that is what `check` returns: nothing to accept, the reason not to.
#![allow(unused_variables, unused_mut)]

use algo_lib::io::input::Input;
use std::fs::File;
use std::process::exit;

fn check(mut input: Input, mut output: Input, mut answer: Input) -> Result<(), String> {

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
        eprintln!("usage: $TASK_checker <input> <output> <answer>");
        exit(3);
    }
    if let Err(reason) = check(open(&arguments[1]), open(&arguments[2]), open(&arguments[3])) {
        println!("{reason}");
        exit(1);
    }
}

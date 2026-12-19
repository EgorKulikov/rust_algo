// A solution of i_listen_to_the_music_again that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests i_listen_to_the_music_again_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::string::str::StrReader;

fn solve(mut input: Input, mut out: Output) {
    let n = input.read_size();
    let s = input.read_str();
    let t = input.read_str();

    let mut ans = 0;
    for i in 0..n {
        for j in 0..n {
            for len in 1..=(n - i).min(n - j) {
                let mut ss = Vec::new();
                ss.extend_from_slice(&s[..i]);
                ss.extend_from_slice(&s[i + len..]);
                let mut tt = Vec::new();
                tt.extend_from_slice(&t[..j]);
                tt.extend_from_slice(&t[j + len..]);
                if ss == tt {
                    ans += 1;
                    eprintln!("{} {} {}", i, j, len);
                }
            }
        }
    }
    out.print_line(ans);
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

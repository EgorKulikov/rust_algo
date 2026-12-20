// A solution of parkky that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests parkky_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::string::str::{Str, StrReader};

fn solve(mut input: Input, mut out: Output) {
    let s = input.read_str();

    fn gen_parky(len: usize) -> Str {
        assert!(len >= 5);
        let mut ans = Str::from(vec![b'k'; len]);
        ans[0] = b'p';
        ans[1] = b'a';
        ans[2] = b'r';
        ans[Back(0)] = b'y';
        ans
    }
    if s.len() < 5 {
        out.print_line(false);
        out.flush();
        return;
    }
    let mut q = vec![gen_parky(s.len())];
    let mut set = FxHashSet::default();
    set.insert(gen_parky(s.len()));
    while let Some(cur) = q.pop() {
        if cur == s {
            out.print_line(true);
            out.flush();
            return;
        }
        for i in cur.indices() {
            for j in i + 5..=cur.len() {
                let mut next = cur.clone();
                let r = gen_parky(j - i);
                for k in r.indices() {
                    next[i + k] = r[k];
                }
                if set.insert(next.clone()) {
                    q.push(next);
                }
            }
        }
    }
    out.print_line(false);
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

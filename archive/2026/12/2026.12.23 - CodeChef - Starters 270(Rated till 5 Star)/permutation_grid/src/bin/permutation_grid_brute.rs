// A solution of permutation_grid that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests permutation_grid_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::debug;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve(mut input: Input, mut out: Output) {
    input.read_int();
    let n = input.read_size();
    input.read_int();
    let p = input.read_size_vec(n).dec();
    let x = input.read_size() - 1;
    let y = input.read_size() - 1;
    let z = input.read_size() - 1;
    let w = input.read_size() - 1;

    let mut ans = Arr2d::new(n, n, 0);
    for i in 0..n {
        ans[(i, p[i])] = 1;
    }
    eprintln!("x = {}, y = {}, z = {}, w = {}", x, y, z, w);
    debug!(p);
    for i in x..=z {
        for j in y..=w {
            let base = ans[(i, j)];
            eprintln!("i = {}, j = {}, base = {}", i, j, base);
            if i != x || j != y {
                ans[(i, j)] = usize::MAX;
                if i > x {
                    let cand = base + ans[(i - 1, j)];
                    ans[(i, j)].minim(cand);
                }
                if j > y {
                    let cand = base + ans[(i, j - 1)];
                    ans[(i, j)].minim(cand);
                }
            }
        }
    }
    out.print_line(ans[(z, w)]);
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

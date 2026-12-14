// A solution of d_weight_of_all_permutations that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests d_weight_of_all_permutations_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::slice_ext::next_permutation::NextPermutation;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn main() {
    let mut input = Input::stdin();
    let mut out = Output::stdout();

    input.read_int();
    let n = input.read_size();
    let a = input.read_int_vec(n);

    let mut p = (0..n).collect::<Vec<_>>();
    let mut ans = 0;
    loop {
        let mut last = 0;
        for i in 0..n {
            if a[p[i]] != last {
                ans += 1;
                last = a[p[i]];
            }
        }
        if !p.next_permutation() {
            break;
        }
    }
    out.print_line(ans);

    out.flush();
}

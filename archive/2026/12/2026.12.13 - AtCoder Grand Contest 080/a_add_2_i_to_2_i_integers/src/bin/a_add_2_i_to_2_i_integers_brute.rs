// A solution of a_add_2_i_to_2_i_integers that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests a_add_2_i_to_2_i_integers_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::recursive_function::{Callable2, RecursiveFunction2};
use algo_lib::numbers::num_traits::bit_ops::BitOps;

fn main() {
    let mut input = Input::stdin();
    let mut out = Output::stdout();

    input.read_int();
    let n = input.read_size();
    let a = input.read_long_vec(1 << n);

    let mut rec = RecursiveFunction2::new(|rec, step: usize, v: Vec<(usize, i64)>| -> i64 {
        if step == n {
            let mut res = 0;
            for (mask, qty) in v {
                res += a[mask] * qty;
            }
            res
        } else {
            let mut rem = 1i64 << step;
            let mut next = Vec::new();
            let mut rec2 = RecursiveFunction2::new(|rec2, step2: usize, rem: i64| -> i64 {
                if step2 == v.len() {
                    if rem != 0 {
                        next.push((1 << step, rem));
                    }
                    let res = rec.call(step + 1, next.clone());
                    if rem != 0 {
                        next.pop();
                    }
                    res
                } else {
                    let (vv, q) = v[step2];
                    let mut res = 0;
                    for i in 0..=q.min(rem) {
                        if i != 0 {
                            next.push((vv.with_bit(step), i));
                        }
                        if i != q {
                            next.push((vv, q - i));
                        }
                        res.maxim(rec2.call(step2 + 1, rem - i));
                        if i != 0 {
                            next.pop();
                        }
                        if i != q {
                            next.pop();
                        }
                    }
                    res
                }
            });
            rec2.call(0, rem)
        }
    });
    out.print_line(rec.call(0, Vec::new()));
    out.flush();
}

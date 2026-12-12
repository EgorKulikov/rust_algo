// A solution of j_jingjiang_s_currents that is slow and right: it reads a test and prints its answer. Stress Test
// compares the solution with it on the tests j_jingjiang_s_currents_stress.rs prints.
#![allow(unused_variables, unused_mut)]

use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::numbers::num_traits::bit_ops::BitOps;
use std::collections::VecDeque;

fn main() {
    let mut input = Input::stdin();
    let mut out = Output::stdout();

    let n = input.read_size();
    let m = input.read_size();
    let edges = input.read_vec::<(usize, usize, i32, i32)>(m).dec();
    let mut cur = 0;
    let mut target = 0;
    for i in 0..m {
        let (_, _, a, b) = edges[i];
        if a == 1 {
            cur.set_bit(i);
        }
        if b == 1 {
            target.set_bit(i);
        }
    }
    let mut ans = vec![usize::MAX; 1 << m];
    let mut queue = VecDeque::from(vec![cur]);
    ans[cur] = 0;
    while let Some(cur) = queue.pop_front() {
        if cur == target {
            out.print_line(ans[cur]);
            out.flush();
            return;
        }
        for i in 0..n {
            let mut change = 0;
            let mut good = true;
            for j in 0..m {
                let (u, v, _, _) = edges[j];
                if i == u {
                    if !cur.is_set(j) {
                        good = false;
                        break;
                    }
                    change.set_bit(j);
                } else if i == v {
                    if cur.is_set(j) {
                        good = false;
                        break;
                    }
                    change.set_bit(j);
                }
            }
            if good {
                let to = cur ^ change;
                if ans[to] == usize::MAX {
                    ans[to] = ans[cur] + 1;
                    queue.push_back(to);
                }
            }
        }
    }
    out.print_line(-1);

    out.flush();
}

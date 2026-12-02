use algo_lib::collections::btree_ext::BTreeExt;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::vec_ext::sorted::order_by;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use std::collections::BTreeSet;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let q = input.read_size();
    let h = input.read_int_vec(n);
    let kx = input.read_size_pair_vec(q);

    let mut qty = vec![0; n + 1];
    qty[n] = 1;
    let mut ans = vec![None; q];
    let mut by_k = vec![Vec::new(); n + 1];
    for i in 0..q {
        let (k, x) = kx[i];
        by_k[x].push((k, i));
    }
    for k in 1..=n {
        by_k[k].sort();
        by_k[k].reverse();
    }
    let mut set = BTreeSet::new();
    let order = order_by(n, |i| h[i]);
    let mut cur = 0;
    let mut total = 1;
    for size in 1..=n {
        while let Some(&(k, id)) = by_k[size].last() {
            if k <= 1 {
                ans[id] = Some(0);
                by_k[size].pop();
            } else {
                break;
            }
        }
    }
    for i in 0..n {
        let j = order[i];
        let left = set.prev(&j).map_or(0, |x| *x + 1);
        let right = set.next(&j).map_or(n - 1, |x| *x - 1);
        qty[right - left + 1] -= 1;
        total -= 1;
        if j != left {
            qty[j - left] += 1;
            total += 1;
        }
        if j != right {
            qty[right - j] += 1;
            total += 1;
        }
        set.insert(j);
        cur.maxim((j - left).min(right - j));
        if i == n - 1 || h[order[i]] != h[order[i + 1]] {
            let mut sum = 0;
            for j in 1..=cur {
                sum += qty[j];
            }
            let mut isl = total - sum;
            for j in (1..=cur).rev() {
                isl += qty[j];
                while let Some(&(k, id)) = by_k[j].last() {
                    if k <= isl {
                        ans[id] = Some(h[order[i]]);
                        by_k[j].pop();
                    } else {
                        break;
                    }
                }
            }
            cur = 0;
        }
    }
    out.print_per_line(&ans);
}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");
    let mut pre_calc = ();
    // output.set_bool_output(BoolOutput::YesNo);

    match TEST_TYPE {
        TestType::Single => solve(&mut input, &mut output, 1, &mut pre_calc),
        TestType::MultiNumber => {
            let t = input.read();
            for i in 1..=t {
                solve(&mut input, &mut output, i, &mut pre_calc);
            }
        }
        TestType::MultiEof => {
            let mut i = 1;
            while input.peek().is_some() {
                solve(&mut input, &mut output, i, &mut pre_calc);
                i += 1;
            }
        }
        _ => {
            unreachable!();
        }
    }
    eprint!("\x1B[0m");
    output.flush();
    input.check_empty()
}

#[cfg(feature = "local")]
mod tester;

#[cfg(feature = "local")]
fn main() {
    tester::run_tests();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

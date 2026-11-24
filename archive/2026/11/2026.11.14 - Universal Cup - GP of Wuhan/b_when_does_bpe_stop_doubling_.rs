use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;
use std::cmp::Reverse;
use std::collections::BTreeSet;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let d = input.read_size();
    let n = input.read_str_vec(d);

    let max_len = n.iter().map(|s| s.len()).max().unwrap();
    let mut last = vec![None; d];
    let mut xk = vec![0; max_len + 1];
    let mut xk_set = BTreeSet::new();
    let mut kl = DefaultHashMap::new(0);
    let mut kl_max = 0;
    let mut present = (0..d).collect::<FxHashSet<_>>();
    for x in 0..max_len {
        if x + 20 > max_len {
            let mut total = 0;
            for i in present.copy_iter() {
                let mut cur = 0;
                for j in 0..n[i].len() - x {
                    cur *= 2;
                    cur += (n[i][j] - b'0') as usize;
                }
                total += cur - 1;
            }
            let mut other = kl_max;
            if let Some(&(val, _)) = xk_set.last() {
                other.maxim(val);
            }
            if other >= total {
                let mut res = None;
                for (key, val) in kl {
                    res.maxim((val, Reverse(key)));
                }
                for (val, key) in xk_set {
                    res.maxim((val, Reverse((x, key))));
                }
                out.print_line(res.map(|(val, Reverse(key))| (x, key, val)));
                return;
            }
        }
        let mut to_remove = Vec::new();
        let mut cur_xk = 0;
        for i in present.copy_iter() {
            if n[i][Back(x)] == b'1' {
                if let Some(p) = last[i] {
                    xk_set.remove(&(xk[p], p));
                    xk[p] -= 1;
                    if xk[p] != 0 {
                        xk_set.insert((xk[p], p));
                    }
                    kl[(x, p)] += 1;
                    kl_max.maxim(kl[(x, p)]);
                }
                cur_xk += 1;
                last[i] = Some(x);
            }
            if x + 1 == n[i].len() {
                cur_xk -= 1;
                to_remove.push(i);
            }
        }
        for i in to_remove {
            present.remove(&i);
        }
        if cur_xk != 0 {
            xk[x] = cur_xk;
            xk_set.insert((cur_xk, x));
        }
    }
    // let mut ans = None;
    // assert!(xk_set.is_empty());
    // for (key, val) in kl {
    //     ans.maxim((val, Reverse(key)));
    // }
    // out.print_line(ans.map(|(val, Reverse(key))| (max_len, key, val)));
    unreachable!();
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

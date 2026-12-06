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
    let b = input.read_size_vec(n);
    let a = input.read_size_vec(n);

    fn best(a: &[usize]) -> Vec<usize> {
        let n = a.len();
        let mut res = vec![0; n + 1];
        let mut set = BTreeSet::new();
        set.insert(0);
        set.insert(n + 1);
        let order = order_by(n, |i| a[i]);
        for i in order {
            let left = *set.prev(&(i + 1)).unwrap();
            let right = *set.next(&(i + 1)).unwrap();
            res[right - left - 1].maxim(a[i]);
            set.insert(i + 1);
        }
        for i in (0..n).rev() {
            let cand = res[i + 1];
            res[i].maxim(cand);
        }
        res
    }
    let down = best(&b);
    let mut aa = a.clone();
    aa.extend_from_slice(&a);
    let up = best(&aa);
    let mut ans = 0;
    for i in 1..=n {
        ans.maxim((down[i] + up[i]) * i);
    }
    out.print_line(ans);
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

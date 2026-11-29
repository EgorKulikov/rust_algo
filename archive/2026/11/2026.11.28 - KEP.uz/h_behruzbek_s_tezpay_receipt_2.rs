use algo_lib::collections::multi_set::MultiHashSet;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let k = input.read_size();
    let tc = input.read_long_pair_vec(n).sorted();

    let mut left = 0;
    let mut right = 1_000_000_001;
    let mut qty = Vec::with_gen(10_000, |_| MultiHashSet::new());
    while left < right {
        let mid = (left + right) / 2;
        for i in 0..10_000 {
            qty[i].clear();
        }
        let mut at = 0;
        let mut cur = 0;
        for i in 0..n {
            let (t, c) = tc[i];
            while tc[at].0 < t - mid {
                let cc = tc[at].1 as usize % 10000;
                let d = qty[cc].num_distinct();
                cur -= d * (d - 1) / 2;
                qty[cc].remove(&tc[at].1);
                let d = qty[cc].num_distinct();
                cur += d * d.saturating_sub(1) / 2;
                at += 1;
            }
            let cc = c as usize % 10000;
            let d = qty[cc].num_distinct();
            cur -= d * d.saturating_sub(1) / 2;
            qty[cc].insert(c);
            let d = qty[cc].num_distinct();
            cur += d * (d - 1) / 2;
            if cur >= k {
                break;
            }
        }
        if cur >= k {
            right = mid;
        } else {
            left = mid + 1;
        }
    }
    if left == 1_000_000_001 {
        out.print_line(-1);
    } else {
        out.print_line(left);
    }
}

pub static TEST_TYPE: TestType = TestType::Single;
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

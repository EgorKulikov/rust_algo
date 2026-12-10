use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::io::input::Input;
use algo_lib::io::output::BoolOutput;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::num_traits::bit_ops::BitOps;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let ab = input.read_long_pair_vec(n);

    fn build(ab: &[(i64, i64)]) -> Vec<(i64, i64)> {
        let mut ans = Vec::new();
        for i in usize::iter_all(ab.len()) {
            let mut a = 0;
            let mut b = 0;
            for j in ab.indices() {
                if i.is_set(j) {
                    b += ab[j].1;
                } else {
                    a += ab[j].0;
                }
            }
            ans.push((a, b));
        }
        ans.sort();
        let mut res = Vec::new();
        let mut limit = i64::MAX;
        for (a, b) in ans {
            if b < limit {
                res.push((a, b));
                limit = b;
            }
        }
        res
    }
    let left = build(&ab[..n / 2]);
    let right = build(&ab[n / 2..]);
    let mut ans = None;
    let mut at = 0;
    for (a, b) in left {
        while at + 1 < right.len() && a + right[Back(at + 1)].0 >= b + right[Back(at + 1)].1 {
            at += 1;
        }
        ans.minim((a + right[Back(at)].0).max(b + right[Back(at)].1));
        if at + 1 < right.len() {
            ans.minim((a + right[Back(at + 1)].0).max(b + right[Back(at + 1)].1));
        }
    }
    out.print_line(ans);
}

pub static TEST_TYPE: TestType = TestType::Single;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");
    let mut pre_calc = ();
    output.set_bool_output(BoolOutput::YesNo);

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
// The optional parts of the task, each a file in src/ made from templates/parts and used if it is there:
// checker.rs, interactor.rs, stress.rs (the stress set) and extra_tests.rs (generated tests run every time).
#[cfg(checker)]
mod checker;
#[cfg(feature = "local")]
#[cfg(extra_tests)]
mod extra_tests;
#[cfg(feature = "local")]
#[cfg(interactor)]
mod interactor;
#[cfg(feature = "local")]
#[cfg(stress)]
mod stress;

/// The tester of the task, with the parts the task has.
#[cfg(feature = "local")]
fn tester() -> tester::Task {
    #[allow(unused_mut)]
    let mut tester = tester::Task::new(
        "e_specimen_testing_in_two_rooms",
        run,
        &TEST_TYPE,
        &TASK_TYPE,
    );
    #[cfg(checker)]
    tester.checker(checker::check);
    #[cfg(interactor)]
    tester.interactor(interactor::interact);
    #[cfg(stress)]
    tester.stress(stress::StressTest);
    #[cfg(extra_tests)]
    tester.extra_tests("Extra tests", extra_tests::ExtraTests);
    tester
}

#[cfg(feature = "local")]
fn main() {
    tester().run();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

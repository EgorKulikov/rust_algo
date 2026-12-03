use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;
use std::cmp::Reverse;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let mut s = input.read_str();

    let order = b"roygbv";
    let mut cur = b'r';
    let mut ans = 0;
    for c in s.copy_iter() {
        let p1 = order.copy_position(|x| x == cur).unwrap();
        let p2 = order.copy_position(|x| x == c).unwrap();

        if p1 < p2 {
            ans += p2 - p1;
        } else {
            ans += 6 + p2 - p1;
        }
        cur = c;
    }
    out.print_line(ans);

    s.sort_by_key(|x| {
        let mut p = order.copy_position(|y| y == *x).unwrap();
        if p == 0 {
            p = 6;
        }
        Reverse(p)
    });
    let mut cur = b'r';
    let mut ans = 0;
    for c in s.copy_iter() {
        let p1 = order.copy_position(|x| x == cur).unwrap();
        let p2 = order.copy_position(|x| x == c).unwrap();

        if p1 < p2 {
            ans += p2 - p1;
        } else {
            ans += 6 + p2 - p1;
        }
        cur = c;
    }
    out.print_line(ans);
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

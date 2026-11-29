use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let b = input.read_size();
    let a = input.read_size();
    let k = input.read_size() - 1;

    if n == 1 {
        out.print_line(1);
        return;
    }
    if a + b == 2 || a + b > n + 1 {
        out.print_line(-1);
        return;
    }
    if a >= 2 {
        if k < b {
            out.print_line(n + 1 - b + k);
        } else if k + 2 < a + b {
            out.print_line(n - b - (k - b));
        } else if k + 2 == a + b {
            out.print_line(1);
        } else {
            let base = n + 1 - b - (a - 1);
            out.print_line(base - ((k + 1) - (a + b)));
        }
    } else {
        if k == 0 {
            out.print_line(1);
        } else if k < b {
            out.print_line(n - (b - 1 - k));
        } else {
            out.print_line(n - (b - 1) - (k - b));
        }
    }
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

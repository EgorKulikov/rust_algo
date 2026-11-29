use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::gcd::gcd;
use algo_lib::numbers::primes::factorize::all_divisors;

type PreCalc = Vec<Vec<usize>>;

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, data: &mut PreCalc) {
    let a = input.read_size();
    let b = input.read_size();
    let m = input.read_size();

    if gcd(a, m) != gcd(b, m) {
        out.print_line(m);
        return;
    }
    let a = a / gcd(a, m);
    let b = b / gcd(b, m);
    if a == b {
        out.print_line(-1);
        return;
    }
    for i in 0..data[a].len().min(data[b].len()) {
        if data[a][i] != data[b][i] {
            out.print_line(m * data[a][i].min(data[b][i]));
            return;
        }
    }
    if data[a].len() > data[b].len() {
        out.print_line(m * data[a][data[b].len()]);
    } else {
        out.print_line(m * data[b][data[a].len()]);
    }
}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");

    // output.set_bool_output(BoolOutput::YesNo);
    let mut pre_calc = all_divisors(1_000_001, true);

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

use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::memo::memoization_2d::Memoization2d;
use algo_lib::misc::recursive_function::Callable2;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::real::{Real, RealReader};

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let a = input.read_real_vec(n);
    let w = input.read_real_vec(n);
    let b = input.read_int_vec(n);

    let mut mem = Memoization2d::new(n + 1, n + 1, |mem, pos, streak| -> Real {
        if pos == n {
            Real(0.)
        } else {
            let mut res = mem.call(pos + 1, streak);
            if b[pos] == 1 {
                res.maxim(mem.call(pos + 1, streak + 1) + a[pos] * w[streak]);
            } else {
                res.maxim(
                    (mem.call(pos + 1, streak + 1) + a[pos] * w[streak] + mem.call(pos + 1, 0)) / 2,
                );
            }
            res
        }
    });
    out.print_line(mem.call(0, 0));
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

/// Built here the solution reads its test from the standard input and prints to the standard
/// output, whatever the task says of files: that is where the tester gives it a test. A test that
/// was not read to the end is a failed one. None of this is in the submission.
///
/// A stress run starts it once and asks it for one test after another, see tester/src/serve.rs: a
/// line of the input names the file of a test and the file to print to. Without the text
/// CHELPER_SERVE in this file it is started for every test instead.
#[cfg(feature = "local")]
fn main() {
    let unread = || {
        eprintln!("\x1B[31mThe input was not read to the end\x1B[0m");
        std::process::exit(1);
    };
    if std::env::var_os("CHELPER_SERVE").is_some() {
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let (test, file) = line.split_once('\t').unwrap();
            let test = std::fs::File::open(test).unwrap();
            let file = std::fs::File::create(file).unwrap();
            if !run(Input::file_small(test), Output::file_small(file)) {
                unread();
            }
            println!("##chelper ok");
        }
        return;
    }
    if !run(Input::stdin(), Output::stdout()) {
        unread();
    }
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

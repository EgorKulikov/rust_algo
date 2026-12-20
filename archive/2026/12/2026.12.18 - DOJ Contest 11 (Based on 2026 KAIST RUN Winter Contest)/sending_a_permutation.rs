use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let p = input.read_size_vec(n);

    eprintln!("Here");
    if n % 2 == 1 {
        let q = Vec::with_gen(n, |i| {
            let i = p[i];
            if i <= n / 2 {
                i + (n + 1) / 2
            } else {
                i - n / 2
            }
        });
        out.print_line(q);
    } else {
        let q = Vec::with_gen(n, |i| {
            let i = p[i];
            if i % 2 == 1 {
                n / 2 - i / 2
            } else {
                n + 1 - i / 2
            }
        });
        out.print_line(q);
    }
}

fn solve2(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let r = input.read_size_vec(n);

    if n % 2 == 1 {
        let min = r.copy_min();
        let p = Vec::with_gen(n, |i| {
            let i = r[i];
            if i % 2 == min % 2 {
                (n + 1) / 2 + (i - min) / 2
            } else {
                1 + (i - min) / 2
            }
        });
        out.print_line(p);
    } else {
        let p = Vec::with_gen(n, |i| {
            let i = r[i];
            if i <= n {
                (i - n / 2) * 2 - 1
            } else {
                (i - n - 1) * 2
            }
        });
        out.print_line(p);
    }
}

pub static TEST_TYPE: TestType = TestType::Single;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");

    let mut pre_calc = ();
    // output.set_bool_output(BoolOutput::YesNo);

    let c = input.read_char();

    match TEST_TYPE {
        TestType::Single => match c {
            b'A' => solve(&mut input, &mut output, 1, &mut pre_calc),
            b'B' => solve2(&mut input, &mut output, 1, &mut pre_calc),
            _ => unreachable!(),
        },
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

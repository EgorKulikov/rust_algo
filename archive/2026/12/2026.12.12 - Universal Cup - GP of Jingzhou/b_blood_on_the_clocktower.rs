use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use std::collections::BTreeSet;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let abcd = input.read_vec::<(usize, usize, i32, usize)>(m);

    let mut add = 0;
    let mut val = vec![0; n];
    let mut set = (0..n).map(|i| (0, i)).collect::<BTreeSet<_>>();
    for x in abcd.iter() {
        set.remove(&(0, x.3 - 1));
    }
    for i in (0..m).rev() {
        let (a, b, c, d) = abcd[i];
        let best = set.first().unwrap().0;
        val[d - 1] = best;
        set.insert((best, d - 1));
        add += c;
        set.remove(&(val[a - 1], a - 1));
        if c == 0 {
            val[a - 1] += 1;
        } else {
            val[a - 1] -= 1;
        }
        set.insert((val[a - 1], a - 1));
        set.remove(&(val[b - 1], b - 1));
        if c == 0 {
            val[b - 1] += 1;
        } else {
            val[b - 1] -= 1;
        }
        set.insert((val[b - 1], b - 1));
    }
    out.print_line(add + set.first().unwrap().0);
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
#[cfg(feature = "local")]
fn main() {
    let input = Input::stdin();
    let output = Output::stdout();
    if !run(input, output) {
        eprintln!("\x1B[31mThe input was not read to the end\x1B[0m");
        std::process::exit(1);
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

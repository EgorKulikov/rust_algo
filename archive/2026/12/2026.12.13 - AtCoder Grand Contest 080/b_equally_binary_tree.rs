use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::collections::vec_ext::sorted::{Sorted, order_by};
use algo_lib::io::input::Input;
use algo_lib::io::output::BoolOutput;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();

    let mut delta = vec![0];
    let mut sum = vec![0];
    let shift = 1 << (n - 2);
    let mut from = 0;
    for i in 0..n - 2 {
        let d = 1 << (n - 3 - i);
        let mut cur = d;
        let was_len = delta.len();
        let order = order_by(delta.len() - from, |i| sum[i + from]).reversed();
        for _ in 0..was_len - from {
            delta.push(0);
            delta.push(0);
        }
        for j in order {
            let j = j + from;
            delta[2 * j + 1] = cur;
            delta[2 * j + 2] = cur - shift;
            cur += 2 * d;
        }
        for j in was_len..delta.len() {
            sum.push(delta[j] + sum[(j - 1) / 2]);
        }
        from = was_len;
    }
    let mut ans = vec![0; (1 << n) - 1];
    for i in delta.indices() {
        ans[i] = shift + delta[i];
    }
    let order = order_by(delta.len() - from, |i| sum[i + from]).reversed();
    let mut at = 2 * shift;
    for j in order {
        let j = j + from;
        ans[2 * j + 1] = at;
        ans[2 * j + 2] = at + 1;
        at += 2;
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

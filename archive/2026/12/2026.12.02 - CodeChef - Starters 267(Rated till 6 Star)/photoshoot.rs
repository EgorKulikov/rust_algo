use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let mut a = input.read_size_vec(n);

    for i in 0..n / 2 {
        let v1 = n - 2 * i;
        let v2 = v1 - 1;
        if a[i] != 0 && a[i] != v1 && a[i] != v2 {
            out.print_line(-1);
            return;
        }
        if a[Back(i)] != 0 && a[Back(i)] != v1 && a[Back(i)] != v2 {
            out.print_line(-1);
            return;
        }
        let mut rem = vec![v1, v2];
        if a[i] != 0 {
            rem.remove(rem.copy_position(|x| x == a[i]).unwrap());
        }
        if a[Back(i)] != 0 {
            rem.remove(rem.copy_position(|x| x == a[Back(i)]).unwrap());
        }
        if a[i] == 0 {
            a[i] = rem.pop().unwrap();
        }
        if a[Back(i)] == 0 {
            a[Back(i)] = rem.pop().unwrap();
        }
    }
    if n % 2 == 1 && a[n / 2] > 1 {
        out.print_line(-1);
        return;
    }
    if n % 2 == 1 {
        a[n / 2] = 1;
    }
    out.print_line(a);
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

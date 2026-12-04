use algo_lib::io::input::Input;
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::Str;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let s = input.iter_str().collect::<Vec<_>>();

    let mut ss = Str::new();
    let mut ans = 0;
    for s in s {
        ss += &s;
        for len in 1..=s.len() {
            let mut good = true;
            for j in 0..len {
                let mut cur = None;
                for k in (j..s.len()).step_by(len) {
                    if s[k] != b'?' {
                        if cur.is_none() {
                            cur = Some(s[k]);
                        } else if cur != Some(s[k]) {
                            good = false;
                            break;
                        }
                    }
                }
            }
            if good {
                ans += len;
                break;
            }
        }
    }
    out.print_line(ans);

    let s = ss;
    for len in 1..=s.len() {
        let mut good = true;
        for j in 0..len {
            let mut cur = None;
            for k in (j..s.len()).step_by(len) {
                if s[k] != b'?' {
                    if cur.is_none() {
                        cur = Some(s[k]);
                    } else if cur != Some(s[k]) {
                        good = false;
                        break;
                    }
                }
            }
        }
        if good {
            out.print_line(len);
            return;
        }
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

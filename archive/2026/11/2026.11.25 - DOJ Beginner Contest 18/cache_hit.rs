use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::io::input::Input;
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::recursive_function::{Callable, RecursiveFunction};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::Str;
use std::collections::VecDeque;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let c = input.read_size();
    let k = input.read_size();
    let ar = input
        .iter::<(usize, Str)>()
        .take(n)
        .map(|(a, r)| (a - 1, r.as_slice() == b"HIT"))
        .collect::<Vec<_>>();

    let mut rec = RecursiveFunction::new(|rec, dev: Vec<usize>| -> bool {
        let mut cache = VecDeque::new();

        for (a, r) in ar.copy_iter() {
            if dev.contains(&a) {
                continue;
            }
            let exp = cache.contains(&a);
            if exp != r {
                if dev.len() == k {
                    return false;
                }
                cache.push_back(a);
                for v in cache {
                    let mut n_dev = dev.clone();
                    n_dev.push(v);
                    if rec.call(n_dev) {
                        return true;
                    }
                }
                return false;
            }
            if r {
                cache.remove(cache.iter().position(|&x| x == a).unwrap());
            }
            cache.push_back(a);
            if cache.len() > c {
                cache.pop_front();
            }
        }
        true
    });
    out.print_line(rec.call(Vec::new()));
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

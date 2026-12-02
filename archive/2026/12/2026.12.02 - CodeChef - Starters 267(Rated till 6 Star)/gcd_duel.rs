use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::gcd::{gcd, lcm};

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let k = input.read_long();
    let a = input.read_long_vec(n);

    let mut moves = 0;
    let mut d = 1;
    let mut add = Vec::new();
    for i in 0..n {
        if a[i] == 1 {
            continue;
        }
        let mut l = 1;
        for j in 0..n {
            if j != i {
                l = lcm(l, a[j]);
                if l > k * k {
                    out.print_line("Bob");
                    return;
                }
            }
        }
        if l <= k && gcd(l, a[i]) == 1 {
            moves += 1;
            d *= a[i];
        } else if gcd(l, a[i]) == 1 {
            add.push((l, a[i]));
        }
    }
    add.sort();
    for (l, c) in add {
        if l / d <= k {
            d *= c;
            moves += 1;
        }
    }
    if moves % 2 == 0 {
        out.print_line("Bob");
    } else {
        out.print_line("Alice");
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

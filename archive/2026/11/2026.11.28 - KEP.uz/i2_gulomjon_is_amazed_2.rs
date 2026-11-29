use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::memo::memoization::Memoization2;
use algo_lib::misc::recursive_function::Callable2;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::gcd::gcd;
use algo_lib::numbers::primes::factorize::all_divisors;

type PreCalc = Vec<Vec<usize>>;

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();

    let mut cand = Vec::new();

    for _ in 0..n {
        let a = input.read_size();
        let b = input.read_size();

        if gcd(a, m) != gcd(b, m) {
            cand.push(vec![1]);
            continue;
        }
        let a = a / gcd(a, m);
        let b = b / gcd(b, m);
        if a == b {
            out.print_line(-1);
            return;
        }
        let mut i = 0;
        let mut j = 0;
        let mut cur = Vec::new();
        while i < data[a].len() && j < data[b].len() {
            if data[a][i] < data[b][j] {
                cur.push(data[a][i]);
                i += 1;
            } else if data[a][i] > data[b][j] {
                cur.push(data[b][j]);
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }
        while i < data[a].len() {
            cur.push(data[a][i]);
            i += 1;
        }
        while j < data[b].len() {
            cur.push(data[b][j]);
            j += 1;
        }
        let mut good = Vec::new();
        for i in cur.indices() {
            let mut need = true;
            for j in 0..i {
                if cur[i] % cur[j] == 0 {
                    need = false;
                    break;
                }
            }
            if need {
                good.push(cur[i]);
            }
        }
        cand.push(good);
    }

    let lim = 1_000_000_000_000_000_000 / m;
    let mut mem = Memoization2::new(|mem, step: usize, val: usize| -> Option<usize> {
        if val > lim {
            None
        } else if step == n {
            Some(val * m)
        } else {
            let mut res = None;
            for i in cand[step].copy_iter() {
                let g = gcd(val, i);
                let d = i / g;
                if lim / d < val {
                    continue;
                }
                if let Some(cand) = mem.call(step + 1, val * d) {
                    res.minim(cand);
                }
            }
            res
        }
    });
    out.print_line(mem.call(0, 1));
}

pub static TEST_TYPE: TestType = TestType::Single;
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

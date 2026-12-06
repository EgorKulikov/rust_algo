use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::recursive_function::{Callable2, RecursiveFunction2};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let b = input.read_size_vec(n);
    let a = input.read_size_vec(n);

    fn build(a: &[usize]) -> Arr2d<(usize, usize)> {
        let n = a.len();
        let mut res = Arr2d::new(n, n, (0, 0));
        for i in 0..n {
            let mut min = (a[i], i);
            for j in i..n {
                min.minim((a[j], j));
                res[(i, j)] = min;
            }
        }
        res
    }
    let down = build(&b);
    let mut aa = a.clone();
    aa.extend_from_slice(&a);
    let up = build(&aa);

    let mut seen = Arr2d::new(n, n, n);

    let ans = Vec::with_gen(n, |k| {
        let mut res = 0;
        let mut rec = RecursiveFunction2::new(|rec, i: usize, j: usize| {
            if seen[(i, j)] == k {
                return;
            }
            seen[(i, j)] = k;
            res.maxim((up[(i + k, j + k)].0 + down[(i, j)].0) * (j - i + 1));
            let i1 = up[(i + k, j + k)].1 - k;
            let i2 = down[(i, j)].1;
            let a = i1.min(i2);
            let b = i1 + i2 - a;
            if i < b {
                rec.call(i, b - 1);
            }
            if a < j {
                rec.call(a + 1, j);
            }
        });
        rec.call(0, n - 1);
        res
    });
    out.print_line(ans);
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

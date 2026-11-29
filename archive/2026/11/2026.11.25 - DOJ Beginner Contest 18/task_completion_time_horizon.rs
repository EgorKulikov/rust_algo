use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::gauss::gauss;
use algo_lib::numbers::mod_int::ModIntF;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    type Mod = ModIntF;

    let n = input.read_size();
    let m = input.read_size();
    let b = input.read_size();
    let q = input.read_size();
    let d: Mod = input.read();
    let mut wh = vec![Vec::new(); n];
    for _ in 0..m {
        let i = input.read_size() - 1;
        let j = input.read_size() - 1;
        let w: Mod = input.read();
        wh[i].push((j, w));
    }

    let mut val = Arr2d::new(n, b + 1, Mod::new(0));
    for i in (0..n).rev() {
        val[(i, b)] = Mod::new(1);
        for (j, w) in wh[i].copy_iter() {
            let c = w / d;
            if j >= b {
                for k in 0..=b {
                    let add = val[(j, k)] * c;
                    val[(i, k)] += add;
                }
            } else {
                val[(i, j)] += c;
            }
        }
    }
    let mut d = Arr2d::with_gen(
        b,
        b + 1,
        |i, j| {
            if i != j { val[(i, j)] } else { val[(i, j)] - 1 }
        },
    );

    gauss(&mut d);

    for _ in 0..q {
        let id = input.read_size() - 1;
        let mut ans = val[(id, b)];
        for i in 0..b {
            ans -= d[(i, b)] * val[(id, i)];
        }
        out.print_line(ans);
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

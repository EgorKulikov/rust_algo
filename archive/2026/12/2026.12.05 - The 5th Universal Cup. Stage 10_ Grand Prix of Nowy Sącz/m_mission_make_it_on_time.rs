use algo_lib::collections::iter_ext::iters::Iters;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::number_ext::Power;
use algo_lib::numbers::real::{Real, RealReader};

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let e = input.read_size();
    let p = input.read_real();
    let abst = input.read_vec::<(usize, usize, usize, usize)>(m).dec();

    // let mut ans = vec![VecDeque::new(); n];
    // ans[n - 1].push_back((Real(1.), e));
    let mut last = vec![Real(0.); n];
    let mut last_at = vec![e + 1; n];
    let mut val = vec![Real(0.); n];
    last[n - 1] = Real(1.);
    last_at[n - 1] = e;
    enum Edge {
        Arrive(usize),
        Depart(usize),
    }
    let mut order = Vec::with_gen(2 * m, |i| {
        if i % 2 == 0 {
            Edge::Arrive(i / 2)
        } else {
            Edge::Depart(i / 2)
        }
    });
    order.sort_by_key(|edge| match edge {
        Edge::Arrive(i) => (abst[*i].3, 0),
        Edge::Depart(i) => (abst[*i].2, 1),
    });
    let mut value = vec![Real(0.); m];
    for edge in order.iter_rev() {
        match edge {
            Edge::Arrive(id) => {
                let v = abst[id].1;
                let tt = abst[id].3;
                if tt > e {
                    continue;
                }
                let x = last_at[v] - tt + 1;
                let px = p.power(x);
                // debug!(id, v, tt, x, px, val[v], last[v]);
                value[id] = val[v] * px + last[v] * (Real(1.) - px);
            }
            Edge::Depart(id) => {
                let v = abst[id].0;
                let tt = abst[id].2;
                if value[id] > last[v] {
                    if last_at[v] == tt {
                        last[v] = value[id];
                    } else {
                        let x = last_at[v] - tt;
                        let px = p.power(x);
                        val[v] = val[v] * px + last[v] * (Real(1.) - px);
                        last_at[v] = tt;
                        last[v] = value[id];
                    }
                }
            }
        }
    }
    // for i in 0..n {
    //     debug!(ans[i].as_slices());
    // }
    // debug!(value);

    out.set_precision(10);
    out.print_line(last[0]);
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

use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let edges = input.read_size_pair_vec(n - 1).dec();
    let e = input.read_size_vec(m).dec();

    let mut qty = vec![(0, 0); m];
    let mut val = vec![1usize; n];
    let mut last = vec![m; n - 1];
    let mut delta = vec![(0, 0); m];
    for i in (0..m).rev() {
        let cur = e[i];
        let (u, v) = edges[cur];
        let mut nval_u = val[u] + val[v];
        if last[cur] != m {
            nval_u -= qty[last[cur]].1;
        }
        let mut nval_v = val[u] + val[v];
        if last[cur] != m {
            nval_v -= qty[last[cur]].0;
        }
        delta[i] = (nval_u - val[u], nval_v - val[v]);
        qty[i] = (nval_u, nval_v);
        val[u] = nval_u;
        val[v] = nval_v;
        last[cur] = i;
    }
    qty = vec![(0, 0); m];
    val = vec![1; n];
    last = vec![m; n - 1];
    let mut delta2 = vec![(0, 0); m];
    for i in 0..m {
        let cur = e[i];
        let (u, v) = edges[cur];
        let mut nval_u = val[u] + val[v];
        if last[cur] != m {
            nval_u -= qty[last[cur]].1;
        }
        let mut nval_v = val[u] + val[v];
        if last[cur] != m {
            nval_v -= qty[last[cur]].0;
        }
        delta2[i] = (nval_u - val[u], nval_v - val[v]);
        qty[i] = (nval_u, nval_v);
        val[u] = nval_u;
        val[v] = nval_v;
        last[cur] = i;
    }
    out.print_line(Vec::with_gen(m, |i| {
        let (a, b) = delta[i];
        let (c, d) = delta2[i];
        a * d + b * c
    }))
}

#[allow(unused_variables)]
fn solve2(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");
    let mut pre_calc = ();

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
        TestType::RunTwiceSingle => {
            let mode = input.read_str();
            match mode.as_slice() {
                b"first" => solve(&mut input, &mut output, 1, &mut pre_calc),
                b"second" => solve2(&mut input, &mut output, 1, &mut pre_calc),
                _ => unreachable!(),
            }
        }
        TestType::RunTwiceMultiNumber => {
            let mode = input.read_str();
            let t = input.read();
            for i in 1..=t {
                match mode.as_slice() {
                    b"first" => solve(&mut input, &mut output, i, &mut pre_calc),
                    b"second" => solve2(&mut input, &mut output, i, &mut pre_calc),
                    _ => unreachable!(),
                }
            }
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

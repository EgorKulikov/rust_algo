use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;
use std::collections::VecDeque;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let s = input.read_size() - 1;
    let h = input.read_int_vec(n);
    let edges = input.read_size_pair_vec(m).dec();

    let mut g = vec![Vec::new(); n];
    let graph = Graph::with_biedges(n, &edges);
    for (u, v) in edges {
        g[u].push((h[v], v));
        g[v].push((h[u], u));
    }
    for i in 0..n {
        g[i].sort();
    }
    let mut at = vec![0; n];
    let mut queue = VecDeque::new();
    queue.push_back(s);
    let mut ans = vec![None; n];
    ans[s] = Some(0);
    while let Some(vert) = queue.pop_front() {
        let cur = ans[vert].unwrap();
        for e in graph.adj(vert) {
            let to = e.to();
            if h[to] > h[vert] {
                continue;
            }
            if ans[to].minim(cur + 1) {
                queue.push_back(to);
            }
            let max = 2 * h[vert] - h[to];
            while at[to] < g[to].len() && g[to][at[to]].0 <= max {
                let next = g[to][at[to]].1;
                if ans[next].minim(cur + 1) {
                    queue.push_back(next);
                }
                at[to] += 1;
            }
        }
    }
    out.print_line(ans);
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
// The optional parts of the task, each a file in src/ made from templates/parts and used if it is there:
// checker.rs, interactor.rs, stress.rs (the stress set) and extra_tests.rs (generated tests run every time).
#[cfg(checker)]
mod checker;
#[cfg(feature = "local")]
#[cfg(extra_tests)]
mod extra_tests;
#[cfg(feature = "local")]
#[cfg(interactor)]
mod interactor;
#[cfg(feature = "local")]
#[cfg(stress)]
mod stress;

/// The tester of the task, with the parts the task has.
#[cfg(feature = "local")]
fn tester() -> tester::Task {
    #[allow(unused_mut)]
    let mut tester = tester::Task::new("f_monkey_jumps", run, &TEST_TYPE, &TASK_TYPE);
    #[cfg(checker)]
    tester.checker(checker::check);
    #[cfg(interactor)]
    tester.interactor(interactor::interact);
    #[cfg(stress)]
    tester.stress(stress::StressTest);
    #[cfg(extra_tests)]
    tester.extra_tests("Extra tests", extra_tests::ExtraTests);
    tester
}

#[cfg(feature = "local")]
fn main() {
    tester().run();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

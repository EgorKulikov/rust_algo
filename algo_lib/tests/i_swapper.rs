#![allow(unexpected_cfgs)]
//{"name":"I. Swapper","group":"Codeforces - Treaps","url":"https://codeforces.com/gym/539514/problem/I","interactive":false,"timeLimit":1000,"tests":[{"input":"5 5\n1 2 3 4 5\n1 2 5\n2 2 4\n1 1 4\n2 1 3\n2 4 4\n0 0\n","output":"Swapper 1:\n10\n9\n2\n"}],"testType":"single","input":{"type":"stdin","fileName":null,"pattern":null},"output":{"type":"stdout","fileName":null,"pattern":null}}

use algo_lib::collections::payload::Payload;
use algo_lib::collections::treap::treap::Tree;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::num_utils::UpperDiv;
use algo_lib::string::str::StrReader;
use std::io::Write;
use std::mem::swap;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let a = input.read_long_vec(n);

    if n == 0 && m == 0 {
        return;
    }

    if test_case != 1 {
        out.print_line(());
    }
    writeln!(out, "Swapper {}:", test_case).unwrap();
    struct Node {
        self_v: i64,
        v: i64,
    }
    impl Node {
        fn new(value: i64) -> Self {
            Self {
                self_v: value,
                v: value,
            }
        }
    }
    impl Payload for Node {
        const NEED_UPDATE: bool = true;

        fn update(&mut self, left: Option<&Self>, right: Option<&Self>) {
            self.v = self.self_v + left.map_or(0, |p| p.v) + right.map_or(0, |p| p.v);
        }
    }
    let mut even = Tree::with_gen(n.upper_div(2), |i| Node::new(a[i * 2]));
    let mut odd = Tree::with_gen(n / 2, |i| Node::new(a[i * 2 + 1]));
    for _ in 0..m {
        let t = input.read_int();
        let from = input.read_size() - 1;
        let to = input.read_size();
        match t {
            1 => {
                let e = even.range_index(from.upper_div(2)..to.upper_div(2));
                let o = odd.range_index(from / 2..to / 2);
                swap(e, o);
            }
            2 => {
                out.print_line(
                    even.range_index(from.upper_div(2)..to.upper_div(2))
                        .payload()
                        .map_or(0, |p| p.v)
                        + odd
                            .range_index(from / 2..to / 2)
                            .payload()
                            .map_or(0, |p| p.v),
                );
            }
            _ => unreachable!(),
        }
    }
}

#[allow(unused_variables)]
fn solve2(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {}

pub static TEST_TYPE: TestType = TestType::MultiEof;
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
            while !input.is_empty() {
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
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}
mod tester {
    #![allow(unused_variables)]
    #![allow(unused_mut)]
    #![allow(dead_code)]
    #![allow(unused_imports)]

    use crate::{run, TestType, TASK_TYPE, TEST_TYPE};
    use algo_lib::io::input::Input;
    use algo_lib::io::output::Output;
    use algo_lib::misc::random::Random;
    use algo_lib::string::str::StrReader;
    use std::io::{Read, Write};
    use std::thread::yield_now;
    use legacy_tester::classic::default_checker;
    use legacy_tester::interactive::std_interactor;
    use legacy_tester::interactive::SolutionRunner;
    use legacy_tester::test_set::GeneratedTestSet;
    use legacy_tester::Tester;

    const PRINT_LIMIT: usize = 1000;

    fn interact(
        mut input: Input,
        expected: Option<Input>,
        mut runner: SolutionRunner,
    ) -> Result<Option<i64>, String> {
        let (mut sol, mut out) = runner.run();
        Ok(None)
    }

    fn run_twice(
        mut input: Input,
        expected: Option<Input>,
        mut runner: SolutionRunner,
    ) -> Result<Option<i64>, String> {
        let (mut sol, mut out) = runner.run();
        input.read_line();
        out.print_line("first");
        let t = match TEST_TYPE {
            TestType::RunTwiceSingle => None,
            TestType::RunTwiceMultiNumber => {
                let t = input.read_size();
                out.print_line(t);
                Some(t)
            }
            _ => unreachable!(),
        };
        let mut input_vec = Vec::new();
        input.read_to_end(&mut input_vec).unwrap();
        out.write_all(&input_vec).unwrap();
        out.flush();
        while !runner.is_finished() {
            yield_now();
        }
        let mut first_output = Vec::new();
        sol.read_to_end(&mut first_output).unwrap();

        let (mut sol, mut out) = runner.run();
        out.print_line("second");
        if let Some(t) = t {
            out.print_line(t);
        }
        out.write_all(&first_output).unwrap();
        out.flush();
        let mut ans = Vec::new();
        sol.read_to_end(&mut ans).unwrap();
        default_checker(Input::slice(&input_vec), expected, Input::slice(&ans))
        // check(Input::slice(&input_vec), expected, Input::slice(&ans))
    }

    fn check(mut input: Input, expected: Option<Input>, mut output: Input) -> Result<Option<i64>, String> {
        Ok(None)
    }

    struct StressTest;

    impl GeneratedTestSet for StressTest {
        type TestId = usize;

        fn tests(&self) -> impl Iterator<Item = Self::TestId> {
            1..
        }

        fn input(&self, test: &Self::TestId, out: &mut Output) {
            let mut r = Random::new();
        }

        fn output(&self, test: &Self::TestId, input: &mut Input, out: &mut Output) -> bool {
            false
        }
    }

    struct MaxTest;

    impl GeneratedTestSet for MaxTest {
        type TestId = usize;

        fn tests(&self) -> impl Iterator<Item = Self::TestId> {
            1..=1
        }

        fn input(&self, test: &Self::TestId, out: &mut Output) {
            let mut r = Random::new_with_seed(239);
        }

        fn output(&self, test: &Self::TestId, input: &mut Input, out: &mut Output) -> bool {
            false
        }
    }

    pub(crate) fn run_tests() -> bool {
        let path = "./i_swapper";
        let tl = 1000;
        let tester = match TASK_TYPE {
            crate::TaskType::Interactive => {
                Tester::new_interactive(tl, PRINT_LIMIT, path.to_string(), run, std_interactor)
                // Tester::new_interactive(tl, PRINT_LIMIT, path.to_string(), run, interact)
                // Tester::new_interactive(tl, PRINT_LIMIT, path.to_string(), run, run_twice)
            }
            crate::TaskType::Classic => {
                Tester::new_classic(tl, PRINT_LIMIT, path.to_string(), run, default_checker)
                // Tester::new_classic(tl, PRINT_LIMIT, path.to_string(), run, check)
            }
        };
        let passed = tester.test_samples();
        // tester.test_generated("Max test", true, MaxTest);
        // tester.test_generated("Stress test", false, StressTest);
        passed
    }
}
#[test]
fn i_swapper() {
    assert!(tester::run_tests());
}

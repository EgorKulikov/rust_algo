use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::memo::memoization_vec::Memoization1d;
use algo_lib::misc::recursive_function::Callable;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;
use algo_lib::string::suffix_automaton::SuffixAutomatonHash;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let _n = input.read_size();
    let _m = input.read_size();
    let s = input.read_str();
    let t = input.read_str();

    let mut special = s.clone();
    special.push(0);
    special.extend_from_slice(&t);
    special.push(1);
    let sa = SuffixAutomatonHash::new(&special);

    let mut in_first = Memoization1d::new(sa.state_count(), |mem, i| {
        for (c, to) in sa.state_edges(i) {
            if c == 0 {
                return true;
            } else if c != 1 && mem.call(to) {
                return true;
            }
        }
        false
    });
    let mut in_second = Memoization1d::new(sa.state_count(), |mem, i| {
        for (c, to) in sa.state_edges(i) {
            if c == 1 {
                return true;
            } else if c != 0 && mem.call(to) {
                return true;
            }
        }
        false
    });

    let mut res = Memoization1d::new(sa.state_count(), |mem, i| {
        if !in_first.call(i) || !in_second.call(i) {
            0
        } else {
            let mut res = 1;
            for (_, to) in sa.state_edges(i) {
                res.maxim(1 + mem.call(to));
            }
            res
        }
    });
    out.print_line(res.call(0) - 1);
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

use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let p = input.read_size_vec(n).dec();

    let mut qty_first = vec![0; n];
    for i in 0..n {
        qty_first[p[i]] += 1;
    }
    let mut qty_second = vec![0; n];
    for i in 0..n {
        if qty_first[i] > 1 {
            qty_second[i] += qty_first[i];
        } else {
            qty_second[p[i]] += qty_first[i];
        }
    }
    let base = qty_second.copy_filter(|&x| x >= 1).count();
    let mut ans = None;
    for i in 0..n {
        if i == p[i] {
            ans.maxim(base);
            continue;
        }
        let mut qsi_delta = 0;
        let mut qspi_delta = 0;
        let mut qsppi_delta = 0;
        if qty_first[i] == 0 {
            qspi_delta += 1;
        } else if qty_first[i] == 1 {
            qspi_delta -= 1;
            qsi_delta += 2;
        } else {
            qsi_delta += 1;
        }
        if qty_first[p[i]] == 1 {
            qsppi_delta -= 1;
        } else if qty_first[p[i]] == 2 {
            qspi_delta -= 2;
            qsppi_delta += 1;
        } else {
            qspi_delta -= 1;
        }
        let mut cur = base;
        let mut to_check = Vec::new();
        if p[p[i]] == i {
            to_check.push((i, qsi_delta + qsppi_delta));
            to_check.push((p[i], qspi_delta));
        } else if p[p[i]] == p[i] {
            to_check.push((i, qsi_delta));
            to_check.push((p[i], qspi_delta + qsppi_delta));
        } else {
            to_check.push((i, qsi_delta));
            to_check.push((p[i], qspi_delta));
            to_check.push((p[p[i]], qsppi_delta));
        }
        for (j, delta) in to_check {
            if qty_second[j] > 0 {
                cur -= 1;
            }
            if qty_second[j] + delta > 0 {
                cur += 1;
            }
        }
        ans.maxim(cur);
    }
    out.print_line(ans);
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

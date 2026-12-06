use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::slice_ext::consecutive_iter::ConsecutiveIterCopy;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let v = input.read_size() / 2;
    let x = input.read_int_vec(n).sorted();

    let d = x
        .consecutive_iter_copy()
        .map(|(a, b)| (b - a) as usize)
        .collect::<Vec<_>>();

    let len = (x[n - 1] - x[0]) as usize;
    if v < len {
        out.print_line(-1);
        return;
    }
    let lim = v - len;
    let mut sets = vec![BitSet::new(lim + 1)];
    sets[0].set(0);
    for i in 1..n - 1 {
        let mut n_sets = Vec::new();
        n_sets.push(sets[0].clone());
        if sets.len() > 1 {
            n_sets[0] |= &sets[1];
        }
        for j in sets.indices() {
            let mut cur = sets[j].clone();
            if j + 1 < sets.len() {
                cur |= &sets[j + 1];
            }
            if j + 2 < sets.len() {
                cur |= &sets[j + 2];
            }
            n_sets.push(cur);
        }
        sets = n_sets;
        sets.truncate(n - 1 - i);
        for j in sets.indices() {
            sets[j] <<= j * d[i];
        }
    }
    for i in (0..=lim).rev() {
        if sets[0][i] {
            out.print_line(2 * i + 2 * len);
            return;
        }
    }
    out.print_line(-1);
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

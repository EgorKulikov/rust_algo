use algo_lib::collections::indexed_heap::IndexedHeap;
use algo_lib::collections::md_arr::arr2d::{Arr2d, Arr2dRead};
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let b = input.read_long();
    let f = input.read_long_vec(n);
    let s = input.read_char_table(n, n);
    let u = input.read_size() - 1;
    let v = input.read_size() - 1;

    let mut cost = Arr2d::new(n, n, None);
    for i in 0..n {
        for j in 0..n {
            if s[(i, j)] != b'1' {
                continue;
            }
            for k in 0..n {
                if s[(j, k)] == b'1' && s[(k, i)] == b'1' {
                    cost[(i, j)].minim(b + f[i] + f[j] + f[k]);
                }
            }
        }
    }
    let mut heap = IndexedHeap::new(n * n);
    for i in 0..n {
        for j in 0..n {
            if let Some(c) = cost[(i, j)] {
                heap.add_or_adjust(i * n + j, c);
            }
        }
    }
    while let Some((i, c)) = heap.pop() {
        let j = i % n;
        let i = i / n;
        for k in 0..n {
            if s[(i, k)] == b'1' && s[(k, j)] == b'1' {
                let cc = c + b + f[k];
                if cost[(i, k)].minim(cc) {
                    heap.add_or_adjust(i * n + k, cc);
                }
                if cost[(k, j)].minim(cc) {
                    heap.add_or_adjust(k * n + j, cc);
                }
            }
        }
    }
    out.print_line(cost[(u, v)]);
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

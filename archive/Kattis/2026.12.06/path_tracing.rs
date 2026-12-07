use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::collections::md_arr::arr2d::{Arr2d, Arr2dCharWrite};
use algo_lib::io::input::Input;
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let mut set = FxHashSet::default();
    let mut x = 0;
    let mut y = 0;
    let mut min_x = 0;
    let mut max_x = 0;
    let mut min_y = 0;
    let mut max_y = 0;
    for s in input.iter_str() {
        match s.as_slice() {
            b"left" => {
                x -= 1;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
            b"right" => {
                x += 1;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
            b"up" => {
                y -= 1;
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
            b"down" => {
                y += 1;
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
            _ => unreachable!(),
        }
        set.insert((x, y));
    }
    let ans = Arr2d::with_gen(
        3 + (max_y - min_y) as usize,
        3 + (max_x - min_x) as usize,
        |i, j| {
            if i == 0
                || j == 0
                || i == 2 + (max_y - min_y) as usize
                || j == 2 + (max_x - min_x) as usize
            {
                b'#'
            } else {
                let xx = (j - 1) as i32 + min_x;
                let yy = (i - 1) as i32 + min_y;
                if xx == 0 && yy == 0 {
                    b'S'
                } else if xx == x && yy == y {
                    b'E'
                } else if set.contains(&(xx, yy)) {
                    b'*'
                } else {
                    b' '
                }
            }
        },
    );
    out.print_table(&ans);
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

use algo_lib::collections::bit_set::BitSet;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use std::collections::BTreeSet;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let d = input.read_long();
    let a = input.read_long_vec(n);

    let mut can1 = true;
    let mut at = 0;
    for i in 0..n {
        while a[i] - a[at] >= 2 * d {
            at += 1;
        }
        if a[i] - a[at] >= d {
            can1 = false;
            break;
        }
    }
    if can1 {
        out.print_line(1);
        return;
    }
    let mut can2single = true;
    let mut at = 0;
    for i in 0..n {
        while a[i] - a[at] >= 3 * d {
            at += 1;
        }
        if a[i] - a[at] >= 2 * d {
            can2single = false;
            break;
        }
    }
    if can2single {
        out.print_line(2);
        return;
    }

    let mut red = BTreeSet::new();
    let mut blue = BTreeSet::new();
    for i in 0..n {
        red.insert((a[i], i));
        blue.insert((a[i], i));
    }
    let mut col = vec![0; n];
    let mut queue = Vec::new();
    let mut done = BitSet::new(n);
    for i in 0..n {
        if done[i] {
            continue;
        }
        col[i] = 1;
        red.remove(&(a[i], i));
        blue.remove(&(a[i], i));
        done.set(i);
        queue.push(i);
        while let Some(cur) = queue.pop() {
            let op = if col[cur] == 1 { &mut blue } else { &mut red };
            while let Some(&(_, id)) = op.range((a[cur] + d, 0)..(a[cur] + 2 * d, 0)).next() {
                if col[id] != 0 {
                    out.print_line(3);
                    return;
                }
                col[id] = -col[cur];
                op.remove(&(a[id], id));
                done.set(id);
                queue.push(id);
            }
            while let Some(&(_, id)) = op.range((a[cur] - 2 * d, n)..(a[cur] - d, n)).next() {
                if col[id] != 0 {
                    out.print_line(3);
                    return;
                }
                col[id] = -col[cur];
                op.remove(&(a[id], id));
                done.set(id);
                queue.push(id);
            }
        }
    }
    out.print_line(2);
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

use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::BoolOutput;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use std::mem::swap;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let mut p = input.read_size_vec(n).dec();

    for i in 0..n / 2 {
        let v = p[Back(i)];
        if v > i && v + i < n - 1 {
            out.print_line(false);
            return;
        }
    }
    let mut ans = Vec::new();
    let mut end = n;
    for i in 0..(n + 1) / 2 {
        let target = n - i - 1;
        if p[target] != i || p[target] == target {
            let pos = p.copy_position(|x| x == target).unwrap();
            let mut cur = pos;
            for j in pos + 1..=target {
                if p[j] < i {
                    ans.push((cur, j));
                    p.swap(cur, j);
                    cur = j;
                }
            }
        } else {
            let mut wh = p.copy_position(|x| x == target).unwrap();
            let mut pos = Vec::new();
            for j in 0..n {
                if p[j] < i {
                    pos.push(j);
                }
            }
            for x in (0..i).rev() {
                if pos[x] < wh {
                    ans.push((pos[x], wh));
                    p.swap(pos[x], wh);
                    swap(&mut wh, &mut pos[x]);
                }
            }
            for x in 0..i {
                ans.push((n - i + x, pos[x]));
                p.swap(n - i + x, pos[x]);
            }
            pos.push(wh);
            pos.rotate_right(1);
            for x in 0..=i {
                ans.push((n - i - 1 + x, pos[x]));
                p.swap(n - i - 1 + x, pos[x]);
            }
            end -= 1;
            continue;
            /*for x in 0..i {
                ans.push((n - i + x, pos[x]));
                p.swap(n - i + x, pos[x]);
            }*/
        }
        end -= 1;
        if target != i {
            let mut pos = Vec::new();
            for j in 0..n {
                if p[j] < i {
                    pos.push(j);
                }
            }
            for x in 0..i {
                ans.push((n - i + x, pos[x]));
                p.swap(n - i + x, pos[x]);
            }
            let mut wh = p.copy_position(|x| x == i).unwrap();
            for x in (0..i).rev() {
                if pos[x] < wh {
                    ans.push((pos[x], wh));
                    p.swap(pos[x], wh);
                    swap(&mut wh, &mut pos[x]);
                }
            }
            for x in 0..i {
                ans.push((n - i + x, pos[x]));
                p.swap(n - i + x, pos[x]);
            }
        }
    }
    let mut x = 0;
    let mut y = end - 1;
    let mut tail = Vec::new();
    while x < y {
        tail.push((x, y));
        x += 1;
        y -= 1;
    }
    tail.reverse();
    ans.extend(tail);
    out.print_line(true);
    out.print_line(ans.len());
    out.print_per_line(&ans.inc());
}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");
    let mut pre_calc = ();
    output.set_bool_output(BoolOutput::YesNo);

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

/// Built here the solution reads its test from the standard input and prints to the standard
/// output, whatever the task says of files: that is where the tester gives it a test. A test that
/// was not read to the end is a failed one. None of this is in the submission.
#[cfg(feature = "local")]
fn main() {
    let input = Input::stdin();
    let output = Output::stdout();
    if !run(input, output) {
        eprintln!("\x1B[31mThe input was not read to the end\x1B[0m");
        std::process::exit(1);
    }
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::mod_int::ModIntF;
use algo_lib::numbers::number_ext::Power;
use algo_lib::string::str::StrReader;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let k = input.read_size();
    let m = input.read_str();
    let y = input.read_str();

    #[derive(Copy, Clone, Eq, PartialEq)]
    enum State {
        Free,
        Same,
        Diff,
        Zero,
        One,
    }

    impl State {
        fn flip(self) -> Self {
            match self {
                State::Zero => State::One,
                State::One => State::Zero,
                _ => unreachable!(),
            }
        }
    }

    for i in 0..n {
        if i < k && i + k >= n && y[i] == b'1' {
            out.print_line(0);
            return;
        }
    }

    let mut target = vec![State::Free; n];
    for i in k..(2 * k).min(n) {
        if y[i - k] == b'0' {
            target[i] = State::Zero;
        } else {
            target[i] = State::One;
        }
        for j in (i + 2 * k..n).step_by(2 * k) {
            if y[j - k] == b'0' {
                target[j] = target[j - 2 * k];
            } else {
                target[j] = target[j - 2 * k].flip();
            }
        }
    }
    for i in n.saturating_sub(2 * k)..n.saturating_sub(k) {
        if y[i + k] == b'0' {
            if target[i] != State::Free && target[i] != State::Zero {
                out.print_line(0);
                return;
            }
            target[i] = State::Zero;
        } else {
            if target[i] != State::Free && target[i] != State::One {
                out.print_line(0);
                return;
            }
            target[i] = State::One;
        }
        if i >= 2 * k {
            for j in (0..=i - 2 * k).rev().step_by(2 * k) {
                if y[j + k] == b'0' {
                    target[j] = target[j + 2 * k];
                } else {
                    target[j] = target[j + 2 * k].flip();
                }
            }
        }
    }
    for i in 2 * k..n {
        if target[i] == State::Free {
            if y[i - k] == b'0' {
                target[i] = State::Same;
            } else {
                target[i] = State::Diff;
            }
        }
    }
    let mut free = target.copy_count(State::Free);
    type Mod = ModIntF;
    let mut ans = Mod::new(1);
    for i in 0..n {
        let val = match target[i] {
            State::Free => {
                free -= 1;
                if m[i] == b'1' {
                    ans += Mod::new(2).power(free);
                }
                continue;
            }
            State::Same => m[i - 2 * k],
            State::Diff => b'0' + b'1' - m[i - 2 * k],
            State::Zero => b'0',
            State::One => b'1',
        };
        if val > m[i] {
            ans -= 1;
            break;
        }
        if val < m[i] {
            ans -= 1;
            ans += Mod::new(2).power(free);
            break;
        }
    }
    out.print_line(ans);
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

use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::memo::memoization_3d::Memoization3d;
use algo_lib::misc::memo::memoization_vec::Memoization1d;
use algo_lib::misc::recursive_function::{Callable, Callable3};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::mod_int::ModIntF;
use algo_lib::string::str::StrReader;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let s = input.read_str();
    let t = input.read_str();

    let mut next_s = Arr2d::new(2, n + 1, n);
    for i in (0..n).rev() {
        next_s[(0, i)] = next_s[(0, i + 1)];
        next_s[(1, i)] = next_s[(1, i + 1)];
        if s[i] == b'0' {
            next_s[(0, i)] = i;
        } else {
            next_s[(1, i)] = i;
        }
    }
    let mut next_t = Arr2d::new(2, m + 1, m);
    for i in (0..m).rev() {
        next_t[(0, i)] = next_t[(0, i + 1)];
        next_t[(1, i)] = next_t[(1, i + 1)];
        if t[i] == b'0' {
            next_t[(0, i)] = i;
        } else {
            next_t[(1, i)] = i;
        }
    }
    type Mod = ModIntF;
    let mut single = Memoization1d::new(m + 1, |mem, i| -> (Mod, Mod) {
        if i == m {
            (Mod::new(0), Mod::new(0))
        } else {
            let (zero, one) = mem.call(i + 1);
            if t[i] == b'0' {
                (zero + one + 1, one)
            } else {
                (zero, zero + one + 1)
            }
        }
    });
    let mut ans = Memoization3d::new(n + 1, m + 1, 2, |mem, i, j, is_more| -> Mod {
        let mut res = Mod::new(0);
        if is_more == 1 {
            let (zero, one) = single.call(j);
            res += zero + one;
        }
        for x in 0..2 {
            for y in 0..2 {
                if is_more == 0 && x == 0 && y == 1 {
                    continue;
                }
                if i == 0 && j == 0 && (x != 1 || y != 1) {
                    continue;
                }
                let i1 = next_s[(x, i)];
                let i2 = next_t[(y, j)];
                if i1 == n || i2 == m {
                    continue;
                }
                res += mem.call(i1 + 1, i2 + 1, is_more | if x > y { 1 } else { 0 });
            }
        }
        res
    });
    out.print_line(ans.call(0, 0, 0));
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

/// Built here the solution reads its test from the standard input and prints to the standard
/// output, whatever the task says of files: that is where the tester gives it a test. A test that
/// was not read to the end is a failed one. None of this is in the submission.
///
/// A stress run starts it once and asks it for one test after another, see tester/src/serve.rs: a
/// line of the input names the file of a test and the file to print to. Without the text
/// CHELPER_SERVE in this file it is started for every test instead.
#[cfg(feature = "local")]
fn main() {
    let unread = || {
        eprintln!("\x1B[31mThe input was not read to the end\x1B[0m");
        std::process::exit(1);
    };
    if std::env::var_os("CHELPER_SERVE").is_some() {
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let (test, file) = line.split_once('\t').unwrap();
            let test = std::fs::File::open(test).unwrap();
            let file = std::fs::File::create(file).unwrap();
            if !run(Input::file_small(test), Output::file_small(file)) {
                unread();
            }
            println!("##chelper ok");
        }
        return;
    }
    if !run(Input::stdin(), Output::stdout()) {
        unread();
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

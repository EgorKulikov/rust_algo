use algo_lib::collections::slice_ext::qty::Qty;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::mod_int::ModIntF;
use algo_lib::numbers::mod_int::mod_utils::Combinations;
use std::mem::swap;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let k = input.read_size();
    let a = input.read_size_vec(n).dec();

    let qty = a.qty_bound(n).sorted();
    let max_lines = qty[n - k + 1];
    let min_lines = qty[n - k];
    type Mod = ModIntF;
    let c = Combinations::<Mod>::new(n);

    let mut ans = Mod::new(0);
    let mut s = 0;
    for lines in min_lines..=max_lines {
        let mut ways = vec![Mod::new(0); lines + 1];
        let mut next = vec![Mod::new(0); lines + 1];
        ways[0] = Mod::new(1);
        let mut sum = 0;
        for i in 0..=n - k {
            sum += qty[i];
            let q = qty[i];
            next.fill(Mod::new(0));
            for j in 0..=q {
                for k in 0..=lines {
                    let total = k + j;
                    if total <= lines {
                        next[total] += ways[k] * c.c(k, q - j) * c.c(lines - k, j);
                    }
                }
            }
            swap(&mut ways, &mut next);
        }
        s = sum;
        let i = lines;
        let mut cur = ways[i];
        let mut d = i;
        for j in n - k + 1..n {
            let f = qty[j] - i;
            cur *= c.c(d + f, f);
            d += f;
        }
        ans += cur;
    }
    out.print_line((s, ans));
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

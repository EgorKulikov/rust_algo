use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::io::input::Input;
use algo_lib::io::output::BoolOutput;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::primes::sieve::divisor_table;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let a = input.read_size_vec(n);

    let d = divisor_table(1_000_001);
    let mut by_signature = DefaultHashMap::new(Vec::new());
    for i in 0..n {
        let mut cur = a[i];
        let mut signature = Vec::new();
        while cur > 1 {
            let p = d[cur];
            let mut q = 0;
            while cur % p == 0 {
                q += 1;
                cur /= p;
            }
            if q % 3 != 0 {
                signature.push((p, q % 3));
            }
        }
        signature.sort();
        by_signature[signature].push(a[i]);
    }
    let mut ans = 0;
    for (signature, values) in by_signature.iter() {
        let mut values = values.clone();
        values.sort();
        values.reverse();
        if signature.is_empty() {
            for i in (0..values.len() - 1).step_by(2) {
                ans += values[i] * values[i + 1];
            }
        } else if signature[0].1 == 1 {
            let other = Vec::with_gen(signature.len(), |i| {
                let (p, q) = signature[i];
                (p, 3 - q)
            });
            let mut v2 = by_signature[other].clone();
            v2.sort();
            v2.reverse();
            for (a, b) in values.copy_zip(&v2) {
                ans += a * b;
            }
        }
    }
    out.print_line(ans);
}

pub static TEST_TYPE: TestType = TestType::Single;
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

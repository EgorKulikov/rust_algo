use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::num_traits::bit_ops::BitOps;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let a = input.read_long_vec(n).sorted();

    fn is_power_of_two(a: i64) -> bool {
        a > 0 && a & (a - 1) == 0
    }

    let mut qty = vec![0; 60];
    let mut needed = Arr2d::new(60, 60, 0);
    let mut special_needed = DefaultHashMap::new(Vec::new());
    let mut ans = Vec::new();
    for i in (0..n).rev() {
        if !special_needed[a[i]].is_empty() {
            let other = special_needed[a[i]].pop().unwrap();
            let sum = a[i] + other;
            ans.push((a[i], other));
            assert!(is_power_of_two(sum));
            qty[sum.highest_bit()] += 1;
        } else if is_power_of_two(a[i]) {
            qty[a[i].highest_bit()] += 1;
        } else {
            let other = (1 << (a[i].highest_bit() + 1)) - a[i];
            if is_power_of_two(other) {
                needed[(other.highest_bit(), a[i].highest_bit() + 1)] += 1;
            } else {
                special_needed[other].push(a[i]);
            }
        }
    }
    for v in special_needed.into_values() {
        if !v.is_empty() {
            out.print_line(false);
            return;
        }
    }
    for i in 0..60 {
        for j in i + 1..60 {
            let q = needed[(i, j)];
            if q > qty[i] {
                out.print_line(false);
                return;
            }
            for _ in 0..q {
                ans.push((1 << i, (1 << j) - (1 << i)));
            }
            qty[j] += q;
            qty[i] -= q;
        }
        let q = qty[i] / 2;
        for _ in 0..q {
            qty[i] -= 2;
            ans.push((1 << i, 1 << i));
            qty[i + 1] += 1;
        }
    }
    if qty.copy_sum() == 1 {
        out.print_line(true);
        out.print_per_line(&ans);
    } else {
        out.print_line(false);
    }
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

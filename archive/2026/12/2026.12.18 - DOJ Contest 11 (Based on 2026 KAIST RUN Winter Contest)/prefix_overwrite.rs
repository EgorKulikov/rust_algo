use algo_lib::collections::array_map::ArrayMap;
use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::slice_ext::bounds::Bounds;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::mod_int::ModInt7;
use algo_lib::string::str::StrReader;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let s = input.read_str();
    let t = input.read_str();

    let mut first = ArrayMap::with_gen(b'a'..=b'z', |_| n);
    for i in (0..n).rev() {
        first[t[i]] = i;
    }
    let mut lens = first.to_vec().sorted();
    type Mod = ModInt7;
    let mut sum = vec![Mod::new(0); 27];
    let mut cur = Mod::new(1);
    let mut v = Vec::new();
    v.push(Mod::new(1));
    let mut qty = 0;
    for i in 0..n {
        if lens.lower_bound(&i) != lens.upper_bound(&i) {
            qty += 1;
        }
        cur *= qty;
        v.push(cur);
    }
    // for i in 1..26 {
    //     lens[i] += 1;
    // }
    let mut ans = vec![Mod::new(0); n];
    let mut enabled = BitSet::new(n);
    for i in (0..n).rev() {
        enabled.set(i);
        ans[i] += v[n - 1 - i];
        for j in 1..=26 {
            ans[i] += sum[j];
        }
        sum[0] += ans[i];
        for j in 1..=26 {
            sum[j] *= j;
        }
        for j in 0..26 {
            let delta = lens[j];
            let shift = i + lens[j];
            if shift >= n {
                break;
            }
            let c = s[shift];
            if enabled[shift] {
                sum[j] -= ans[shift] * v[delta];
                sum[j + 1] += ans[shift] * v[delta];
            }
            if enabled[shift] && t[delta] == c {
                enabled.unset(shift);
                sum[j + 1] -= ans[shift] * v[delta];
            }
            // if first[c] > delta {
            // }
        }
        // for j in 0..26 {
        //     let delta = lens[j];
        //     let shift = i + lens[j];
        //     if shift >= n {
        //         break;
        //     }
        //     let c = s[shift];
        // }
        // debug!(sum);
    }
    let mut res = v[n];
    for i in 1..=26 {
        res += sum[i];
    }
    out.print_line(res);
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

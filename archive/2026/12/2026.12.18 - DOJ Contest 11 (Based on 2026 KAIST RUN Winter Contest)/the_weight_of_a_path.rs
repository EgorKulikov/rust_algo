use algo_lib::collections::iter_ext::collect::IterCollect;
use algo_lib::collections::iter_ext::iters::Iters;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::num_utils::PartialSums;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let mut v0 = vec![1; 8];
    let mut v1 = (1..=8).collect_vec();
    let mut v2 = v1.partial_sums().iter_skip(1).collect_vec();
    let mut v3 = v2.partial_sums().iter_skip(1).collect_vec();
    let mut v4 = v3.partial_sums().iter_skip(1).collect_vec();
    let mut v5 = v4.partial_sums().iter_skip(1).collect_vec();
    let mut v6 = v5.partial_sums().iter_skip(1).collect_vec();
    v1.reverse();
    v2.reverse();
    v3.reverse();
    v4.reverse();
    v5.reverse();
    v6.reverse();
    let v = [v0, v1, v2, v3, v4, v5, v6];

    let mask = Vec::with_gen(1024, |i| {
        let mut shift = 0;
        let mut id = i;
        let mut cur = Vec::new();
        for j in (0..7).rev() {
            while v[j][shift] <= id {
                id -= v[j][shift];
                shift += 1;
            }
            cur.push(shift);
        }
        assert_eq!(id, 0);
        cur
    });
    let ans = Arr2d::with_gen(1024, 1024, |i, j| {
        if i >= j {
            0
        } else {
            for k in 0..7 {
                if mask[i][k] != mask[j][k] {
                    return k + 1;
                }
            }
            unreachable!();
        }
    });
    out.print_line(1024);
    for i in 0..1024 {
        out.print_line_iter(ans.row(i).skip(i + 1));
    }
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

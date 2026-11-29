use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use std::collections::BTreeSet;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let k = input.read_size();
    let d = input.read_long();
    let ab = input.read_long_pair_vec(n);

    let mut first_issued = vec![None; n];
    let mut active: Vec<usize> = Vec::new();
    let mut active_time = vec![0; n];
    let mut next_time = BTreeSet::new();
    let mut ready_at = DefaultHashMap::new(Vec::new());
    for i in 0..n {
        let (a, _) = ab[i];
        if a >= 0 {
            next_time.insert(a);
            ready_at[a].push(i);
        }
    }
    let mut remove_at = DefaultHashMap::new(Vec::new());
    let mut last = 0;
    let mut ready = BTreeSet::new();
    let mut advanced = 0;
    let mut is_advanced = vec![0; n];
    while let Some(t) = next_time.pop_first() {
        for i in active.copy_iter() {
            active_time[i] += t - last;
            let b = ab[i].1;
            assert!(b == 0 || active_time[i] <= b.abs());
            if b > 0 && active_time[i] == b {
                is_advanced[i] = 1;
                advanced += 1;
                ready.remove(&i);
            } else if b < 0 && active_time[i] == -b {
                ready.remove(&i);
            }
        }
        last = t;
        if advanced == k {
            break;
        }
        for i in ready_at[t].copy_iter() {
            ready.insert(i);
        }
        for i in remove_at[t].copy_iter() {
            ready.remove(&i);
        }
        active.clear();
        for i in ready.copy_iter() {
            if first_issued[i].is_none() {
                first_issued[i] = Some(t);
                next_time.insert(t + d);
                remove_at[t + d].push(i);
            }
            let b = ab[i].1;
            active.push(i);
            if b != 0 {
                next_time.insert(t + b.abs() - active_time[i]);
            }
            if active.len() + advanced == k {
                break;
            }
        }
    }
    for i in 0..n {
        out.print_line((first_issued[i], is_advanced[i]));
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

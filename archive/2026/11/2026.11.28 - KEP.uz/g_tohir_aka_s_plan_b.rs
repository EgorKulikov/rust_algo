use algo_lib::collections::default_map::qty;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let l = input.read_int();
    let r = input.read_int();
    let a = input.read_int_vec(n).sorted();
    let s = input.read_int_pair_vec(m).sorted();

    let qty = qty(&s);
    let mut ans = 0;
    let mut start = 0;
    let mut end = 0;
    let mut special = 0;
    let mut diff = false;
    for i in (0..n).rev() {
        while end < m && s[Back(end)].0 > a[i] + r {
            end += 1;
            diff = false;
        }
        while start < m && s[Back(start)].0 >= a[i] + l {
            start += 1;
        }
        special.maxim(end + 1);
        while special < start {
            if s[Back(special)].1 == s[Back(end)].1 && !diff {
                special += 1;
            } else if s[Back(special)].0 == s[Back(end)].0 {
                diff = true;
                special += 1;
            } else {
                break;
            }
        }
        if special >= start {
            continue;
        }
        let mut add = start - special;
        if !diff && start != special && s[Back(special)].1 > s[Back(end)].1 {
            add -= qty[(s[Back(special)].0, s[Back(end)].1)];
        }
        ans += add;
    }
    out.print_line(ans);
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

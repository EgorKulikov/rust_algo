use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::primes::sieve::divisor_table;

type PreCalc = Vec<usize>;

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, d: &mut PreCalc) {
    let n = input.read_size();
    let a = input.read_size_vec(n);

    let mut ids = DefaultHashMap::new(Vec::new());
    for i in 0..n {
        let mut c = a[i];
        while c > 1 {
            let p = d[c];
            ids[p].push(i);
            while c % p == 0 {
                c /= p;
            }
        }
    }
    let mut forbidden = vec![0; n];
    let mut pairs = FxHashSet::default();
    for v in ids.into_values() {
        if v.len() > 2 {
            for x in v.copy_iter() {
                forbidden[x] += 1;
            }
        } else if v.len() == 2 {
            let p = (v[0], v[1]);
            if !pairs.contains(&p) {
                pairs.insert(p);
                forbidden[p.0] += 1;
                forbidden[p.1] += 1;
            }
        }
    }
    let ans = forbidden.copy_count(0);
    let mut add = 0;
    for (a, b) in pairs {
        let mut cur = 0;
        if forbidden[a] == 1 {
            cur += 1;
        }
        if forbidden[b] == 1 {
            cur += 1;
        }
        add.maxim(cur);
    }
    out.print_line(ans + add);
}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");

    let mut pre_calc = divisor_table(300_001);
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

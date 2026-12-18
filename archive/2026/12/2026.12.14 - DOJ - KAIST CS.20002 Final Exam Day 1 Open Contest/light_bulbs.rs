use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let q = input.read_size();
    let mut a = input.read_size_vec(n);
    let b = input.read_size_vec(n);

    let mut set = BitSet::new(n + 2);
    let mut sets = Vec::new();
    for i in 0..n {
        sets.push(set.clone());
        set.flip(a[i]);
    }
    sets.push(set.clone());
    let mut qty = vec![0; (n + 1) / 2 + 1];
    let mut val = vec![0; n + 1];
    let mut best = vec![0; n + 1];
    for i in 0..=n {
        let mut cur = sets[i].clone();
        let mut v = 0;
        for j in 1..=n {
            if cur[j] && !cur[j - 1] {
                v += 1;
            }
        }
        val[i] = v;
        let mut cur_best = v;
        for j in 0..n {
            let k = b[j];
            if cur[k] {
                v -= 1;
                if cur[k - 1] {
                    v += 1;
                }
                if cur[k + 1] {
                    v += 1;
                }
            } else {
                v += 1;
                if cur[k - 1] {
                    v -= 1;
                }
                if cur[k + 1] {
                    v -= 1;
                }
            }
            cur.flip(k);
            cur_best.maxim(v);
        }
        best[i] = cur_best;
        qty[cur_best] += 1;
    }

    let mut ans = 0;
    for i in qty.indices().rev() {
        if qty[i] != 0 {
            ans = i;
            break;
        }
    }
    let mut cur = BitSet::new(n + 2);
    for _ in 0..q {
        let i = input.read_size();
        let mut v = val[i];
        for k in [a[i - 1], a[i]] {
            if sets[i][k] {
                v -= 1;
                if sets[i][k - 1] {
                    v += 1;
                }
                if sets[i][k + 1] {
                    v += 1;
                }
            } else {
                v += 1;
                if sets[i][k - 1] {
                    v -= 1;
                }
                if sets[i][k + 1] {
                    v -= 1;
                }
            }
            sets[i].flip(k);
        }
        val[i] = v;
        let mut cur_best = v;
        a.swap(i - 1, i);
        sets[i].copy_to(&mut cur);
        for j in 0..n {
            let k = b[j];
            let slice = cur.slice(k - 1, 3);
            match slice {
                0 | 7 => v += 1,
                2 | 5 => v -= 1,
                _ => {}
            }
            cur.flip(k);
            cur_best.maxim(v);
        }
        qty[best[i]] -= 1;
        best[i] = cur_best;
        qty[cur_best] += 1;
        ans += 2;
        ans.minim(qty.len() - 1);
        while qty[ans] == 0 {
            ans -= 1;
        }
        out.print_line(ans);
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

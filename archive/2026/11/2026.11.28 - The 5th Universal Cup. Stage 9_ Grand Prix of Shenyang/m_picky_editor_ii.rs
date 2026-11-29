use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::hash::{SimpleHash, StringHash};
use algo_lib::string::str::{Str, StrReader};
use std::num::Wrapping;

type PreCalc = ();

pub const BUBEN: usize = 250;

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let s = input.read_str();

    const MULT: Wrapping<u64> = Wrapping(239);
    let mut inv = MULT;
    while MULT * inv != Wrapping(1) {
        inv *= inv * MULT;
    }
    let mut easy_hash = vec![Wrapping(1)];
    let mut easy_inv = vec![Wrapping(1)];
    let mut hash = SimpleHash::new(&[] as &[u8]);
    let mut big = DefaultHashMap::new(Vec::new());
    let mut ans = Vec::new();
    let mut cur = Wrapping(1);
    for c in s {
        if c == b'-' {
            if ans.len() >= BUBEN {
                big[hash.hash(ans.len() - BUBEN..)].pop();
            }
            if ans.len() > 0 {
                easy_hash.pop();
                easy_inv.pop();
                cur *= inv;
            }
            ans.pop();
            hash.pop();
        } else {
            hash.push(c);
            ans.push(c);
            let next_easy = cur * Wrapping(c as u64) + easy_hash[Back(0)];
            cur *= MULT;
            let next_inv = easy_inv[Back(0)] * inv;
            easy_inv.push(next_inv);
            easy_hash.push(next_easy);
            let mut good = true;
            for i in 1..BUBEN {
                if 2 * i > ans.len() {
                    break;
                }
                if (easy_hash[ans.len() - i] - easy_hash[ans.len() - 2 * i])
                    == (easy_hash[ans.len()] - easy_hash[ans.len() - i]) * easy_inv[i]
                {
                    if hash.hash(ans.len() - 2 * i..ans.len() - i) == hash.hash(ans.len() - i..) {
                        good = false;
                        break;
                    }
                }
            }
            if good && ans.len() >= BUBEN {
                let b = hash.hash(ans.len() - BUBEN..);
                for pos in big[b].copy_iter() {
                    if 2 * pos >= ans.len() {
                        let len = ans.len() - pos;
                        if easy_hash[pos] - easy_hash[pos - len]
                            == (easy_hash[ans.len()] - easy_hash[pos]) * easy_inv[len]
                        {
                            if hash.hash(pos - len..pos) == hash.hash(pos..) {
                                good = false;
                                break;
                            }
                        }
                    }
                }
                if good {
                    big[b].push(ans.len());
                }
            }
            if !good {
                ans.pop();
                hash.pop();
                easy_hash.pop();
                easy_inv.pop();
                cur *= inv;
            }
        }
    }
    if ans.is_empty() {
        out.print_line(b'-');
    } else {
        out.print_line(Str::from(ans));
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

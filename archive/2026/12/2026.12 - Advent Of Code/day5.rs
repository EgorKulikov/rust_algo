use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::io::input::{Input, Readable};
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::io::scan::Parse;
use algo_lib::misc::memo::memoization::Memoization2;
use algo_lib::misc::recursive_function::{Callable, Callable2, RecursiveFunction};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::number_ext::Power;
use algo_lib::string::str::{Str, StrReader};
use algo_lib::string::string_algorithms::string_search::StringSearch;
use algo_lib::{str_scan, when};

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    enum Button {
        Append(usize),
        Multiply(usize),
        Divide(usize),
        Replace(usize, usize),
        Octal,
        Backspace,
    }
    impl Button {
        fn apply(&self, val: usize) -> usize {
            match self {
                Button::Append(a) => {
                    let len = a.to_string().len();
                    val * 10.power(len) + a
                }
                Button::Multiply(a) => val * a,
                Button::Divide(a) => val / a,
                Button::Replace(a, b) => {
                    let s = val.to_string();
                    let s = s.replace(&a.to_string(), &b.to_string());
                    s.parse().unwrap()
                }
                Button::Octal => {
                    let mut res = 0;
                    let mut mult = 1;
                    let mut val = val;
                    while val > 0 {
                        let d = val % 8;
                        res += d * mult;
                        mult *= 10;
                        val /= 8;
                    }
                    res
                }
                Button::Backspace => val / 10,
            }
        }
    }
    impl Readable for Button {
        fn read(input: &mut Input) -> Self {
            let s = input.read_str();
            str_scan!(&s, "[@]", s: Str);
            when! {
                s.as_slice() == b"oct" => {
                    Button::Octal
                },
                s.as_slice() == b"bksp" => {
                    Button::Backspace
                },
                s[0] == b'*' => {
                    str_scan!(&s, "*@", a: usize);
                    Button::Multiply(a)
                },
                s[0] == b'/' => {
                    str_scan!(&s, "/@", a: usize);
                    Button::Divide(a)
                },
                s.str_contains(b"->") => {
                    str_scan!(&s, "@->@", a: usize, b: usize);
                    Button::Replace(a, b)
                },
                else => {
                    Button::Append(s.parse())
                }
            }
        }
    }

    let commands = input.iter::<Button>().collect::<Vec<_>>();
    let mut set = FxHashSet::default();
    let mut mem = Memoization2::new(|mem, val: usize, step: usize| {
        set.insert(val);
        if step == 3 {
            return;
        }
        for c in commands.iter() {
            mem.call(c.apply(val), step + 1);
        }
    });
    mem.call(0, 0);
    out.print_line(set.copy_sum());
    let mut set = FxHashSet::default();
    let mut mem = RecursiveFunction::new(|mem, val: usize| {
        if val >= 10000 {
            return;
        }
        if !set.insert(val) {
            return;
        }
        for c in commands.iter() {
            mem.call(c.apply(val));
        }
    });
    mem.call(0);
    out.print_line(set.copy_sum());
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

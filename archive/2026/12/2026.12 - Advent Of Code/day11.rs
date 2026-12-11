use algo_lib::collections::segment_set::SegmentSet;
use algo_lib::io::input::{Input, Readable};
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::str_scan;
use algo_lib::string::str::StrReader;
use algo_lib::string::string_algorithms::string_search::StringSearch;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    enum OpType {
        Add,
        Subtract,
    }
    enum ConditionType {
        More,
        Less,
    }
    struct Condition {
        argument: i64,
        condition_type: ConditionType,
    }
    struct Op {
        argument: i64,
        op_type: OpType,
        condition: Option<Condition>,
    }
    impl Op {
        fn calc(&self, val: i64) -> i64 {
            if let Some(cond) = self.condition.as_ref() {
                let satisfied = match &cond.condition_type {
                    ConditionType::More => val > cond.argument,
                    ConditionType::Less => val < cond.argument,
                };
                if !satisfied {
                    return val;
                }
            }
            match self.op_type {
                OpType::Add => val + self.argument,
                OpType::Subtract => self.argument - val,
            }
        }

        fn apply_back(&self, s: SegmentSet<i64>) -> SegmentSet<i64> {
            let vec = s.into_vec();
            let mut res = Vec::new();
            for (x, y) in vec {
                res.push(match self.op_type {
                    OpType::Add => (x - self.argument, y - self.argument),
                    OpType::Subtract => (self.argument - y + 1, self.argument - x + 1),
                })
            }
            SegmentSet::from_segments(res)
        }

        fn backward(&self, s: SegmentSet<i64>) -> SegmentSet<i64> {
            if let Some(cond) = self.condition.as_ref() {
                let (satisfy, not_satisfy) = match &cond.condition_type {
                    ConditionType::More => {
                        ((cond.argument + 1, i64::MAX), (i64::MIN, cond.argument + 1))
                    }
                    ConditionType::Less => ((i64::MIN, cond.argument), (cond.argument, i64::MAX)),
                };
                let retain = s.intersection(&SegmentSet::from_segments(vec![not_satisfy]));
                let applied = self.apply_back(s);
                let good = applied.intersection(&SegmentSet::from_segments(vec![satisfy]));
                retain.union(&good)
            } else {
                self.apply_back(s)
            }
        }
    }
    impl Readable for Op {
        fn read(input: &mut Input) -> Self {
            let s = input.read_line();
            if s.contains(&b'+') {
                if s.str_contains(b"if") {
                    str_scan!(&s, "acc = acc + @ if acc @ @", add: i64, sign: u8, arg: i64);
                    Op {
                        argument: add,
                        op_type: OpType::Add,
                        condition: Some(Condition {
                            argument: arg,
                            condition_type: if sign == b'<' {
                                ConditionType::Less
                            } else {
                                ConditionType::More
                            },
                        }),
                    }
                } else {
                    str_scan!(&s, "acc = acc + @", add: i64);
                    Op {
                        argument: add,
                        op_type: OpType::Add,
                        condition: None,
                    }
                }
            } else {
                if s.str_contains(b"if") {
                    str_scan!(&s, "acc = @ - acc if acc @ @", add: i64, sign: u8, arg: i64);
                    Op {
                        argument: add,
                        op_type: OpType::Subtract,
                        condition: Some(Condition {
                            argument: arg,
                            condition_type: if sign == b'<' {
                                ConditionType::Less
                            } else {
                                ConditionType::More
                            },
                        }),
                    }
                } else {
                    str_scan!(&s, "acc = @ - acc", add: i64);
                    Op {
                        argument: add,
                        op_type: OpType::Subtract,
                        condition: None,
                    }
                }
            }
        }
    }

    let mut ops = input.iter::<Op>().collect::<Vec<_>>();
    let mut cur = 2026;
    for op in &mut ops {
        cur = op.calc(cur);
    }
    out.print_line(cur);

    let mut seg = SegmentSet::from_segments(vec![(2026, 2027)]);
    let mut i = 0;
    for op in ops.iter().rev() {
        seg = op.backward(seg);
        let j = ops.len() - i;
        i += 1;
        eprintln!("{} {}", j, seg.len());
        // debug!(j, cand.len());
    }
    out.print_line(seg.total_len());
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
// The optional parts of the task, each a file in src/ made from templates/parts and used if it is there:
// checker.rs, interactor.rs, stress.rs (the stress set) and extra_tests.rs (generated tests run every time).
#[cfg(checker)]
mod checker;
#[cfg(feature = "local")]
#[cfg(extra_tests)]
mod extra_tests;
#[cfg(feature = "local")]
#[cfg(interactor)]
mod interactor;
#[cfg(feature = "local")]
#[cfg(stress)]
mod stress;

/// The tester of the task, with the parts the task has.
#[cfg(feature = "local")]
fn tester() -> tester::Task {
    #[allow(unused_mut)]
    let mut tester = tester::Task::new("day11", run, &TEST_TYPE, &TASK_TYPE);
    #[cfg(checker)]
    tester.checker(checker::check);
    #[cfg(interactor)]
    tester.interactor(interactor::interact);
    #[cfg(stress)]
    tester.stress(stress::StressTest);
    #[cfg(extra_tests)]
    tester.extra_tests("Extra tests", extra_tests::ExtraTests);
    tester
}

#[cfg(feature = "local")]
fn main() {
    tester().run();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

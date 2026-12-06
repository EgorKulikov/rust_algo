use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::slice_ext::bounds::Bounds;
use algo_lib::debug;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let c = input.read_long();
    let l = input.read_long();
    let t = input.read_size();
    let tl = input.read_vec::<(usize, i64)>(n);

    let mut x = 0;
    let mut y = 0;
    let mut poi = Vec::new();
    for i in 0..n {
        let tt = tl[i].0;
        poi.push(tt % t);
    }
    poi.sort();
    poi.dedup();

    #[derive(Clone)]
    struct Node {
        val: i32,
        delta: i32,
        clear: bool,
    }
    impl Default for Node {
        fn default() -> Self {
            Self {
                val: i32::MAX / 2,
                delta: 0,
                clear: false,
            }
        }
    }
    impl SegmentTreeNode for Node {
        fn update(&mut self, left_val: &Self, right_val: &Self) {
            self.val = left_val.val.min(right_val.val);
        }

        fn accumulate(&mut self, value: &Self) {
            if value.clear {
                self.val = 0;
                self.clear = true;
                self.delta = 0;
            }
            self.val += value.delta;
            self.delta += value.delta;
        }

        fn reset_delta(&mut self) {
            self.delta = 0;
            self.clear = false;
        }
    }
    let mut st = SegmentTree::with_gen(poi.len(), |_| Node {
        val: 0,
        delta: 0,
        clear: false,
    });
    let mut last = usize::MAX;
    let mut sum = 0;
    let mut ans = i32::MAX;
    let mut cand = i32::MAX;
    while x < n || y < n {
        let cur = if x < n {
            if y < n {
                if tl[Back(x)].0 + t < tl[Back(y)].0 {
                    tl[Back(y)].0
                } else {
                    tl[Back(x)].0 + t
                }
            } else {
                tl[Back(x)].0 + t
            }
        } else {
            tl[Back(y)].0
        };
        let len = last - cur;
        let p1 = poi.lower_bound(&(cur % t));
        let clean = if len > t {
            assert_eq!(sum, 0);
            let cur = st.query(..).val;
            if cur >= i32::MAX / 2 {
                out.print_line("NIE");
                return;
            }
            st.update(
                ..,
                &Node {
                    val: 0,
                    delta: cur,
                    clear: true,
                },
            );
            cur
        } else {
            let p2 = poi.lower_bound(&(last % t));
            if p1 < p2 {
                let was = st.query(p1 + 1..p2).val.min(cand);
                if sum + c <= l {
                    st.update(
                        p1 + 1..p2,
                        &Node {
                            val: 0,
                            delta: 1,
                            clear: false,
                        },
                    );
                } else {
                    st.update(
                        p1 + 1..p2,
                        &Node {
                            val: i32::MAX / 2,
                            delta: i32::MAX / 2,
                            clear: true,
                        },
                    );
                }
                was
            } else {
                let was = st.query(p1 + 1..).val.min(st.query(..p2).val).min(cand);
                if sum + c <= l {
                    st.update(
                        p1 + 1..,
                        &Node {
                            val: 0,
                            delta: 1,
                            clear: false,
                        },
                    );
                    st.update(
                        ..p2,
                        &Node {
                            val: 0,
                            delta: 1,
                            clear: false,
                        },
                    );
                } else {
                    st.update(
                        ..p2,
                        &Node {
                            val: i32::MAX / 2,
                            delta: i32::MAX / 2,
                            clear: true,
                        },
                    );
                    st.update(
                        p1 + 1..,
                        &Node {
                            val: i32::MAX / 2,
                            delta: i32::MAX / 2,
                            clear: true,
                        },
                    );
                }
                was
            }
        };
        debug!(cur, clean);
        if y < n && tl[Back(y)].0 == cur {
            sum -= tl[Back(y)].1;
            y += 1;
        }
        if x < n && tl[Back(x)].0 + t == cur {
            sum += tl[Back(x)].1;
            debug!(st.point_query(p1).val);
            let was = st.point_query(p1).val.min(clean);
            if sum > l {
                cand = was;
                st.point_update(
                    p1,
                    Node {
                        val: i32::MAX / 2,
                        delta: 0,
                        clear: false,
                    },
                );
            } else {
                cand = i32::MAX / 2;
                st.point_update(
                    p1,
                    Node {
                        val: was,
                        delta: 0,
                        clear: false,
                    },
                );
            }
            x += 1;
            if x == n {
                if sum <= l {
                    ans.minim(was);
                    // if was == 1 {
                    //     debug!(cur);
                    // }
                }
            }
        } else {
            cand.minim(clean);
            if sum + c <= l {
                let was = st.point_query(p1).val;
                st.point_update(
                    p1,
                    Node {
                        val: was + 1,
                        delta: 0,
                        clear: false,
                    },
                );
                if x == n && cur >= t {
                    ans.minim(was + 1);
                    // if was + 1 == 1 {
                    //     debug!(cur, sum);
                    // }
                }
            } else {
                st.point_update(
                    p1,
                    Node {
                        val: i32::MAX / 2,
                        delta: 0,
                        clear: false,
                    },
                );
            }
        }
        last = cur;
    }
    // let ans = st.query(..).val;
    if ans >= i32::MAX / 2 {
        out.print_line("NIE");
    } else {
        out.print_line(ans);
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

use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::slice_ext::permutation::Permutation;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use std::mem::swap;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let q = input.read_size();
    let a = input.read_size_vec(n).dec();
    let queries = input.read_vec::<(usize, usize, usize)>(q).dec();

    let mut by_k = vec![Vec::new(); n];
    for (i, (k, l, r)) in queries.copy_enumerate() {
        by_k[k].push((i, l, r));
    }
    let p = a.inv();
    let mut ans = vec![0; q];
    #[derive(Default, Clone)]
    struct Node {
        mid_enabled: i64,
        mid_disabled: i64,
        enabled: i64,
        has_peak: bool,
        has_vale: bool,
        delta: bool,
    }
    impl SegmentTreeNode for Node {
        fn update(&mut self, left_val: &Self, right_val: &Self) {
            self.mid_enabled = left_val.mid_enabled + right_val.mid_enabled;
            self.mid_disabled = left_val.mid_disabled + right_val.mid_disabled;
            self.enabled = left_val.enabled + right_val.enabled;
            self.has_peak = left_val.has_peak || right_val.has_peak;
            self.has_vale = left_val.has_vale || right_val.has_vale;
        }

        fn accumulate(&mut self, value: &Self) {
            if value.delta {
                self.delta ^= true;
                swap(&mut self.mid_enabled, &mut self.mid_disabled);
            }
        }

        fn reset_delta(&mut self) {
            self.delta = false;
        }
    }

    fn is_vale(a: &[usize], i: usize) -> bool {
        (i == 0 || a[i] < a[i - 1]) && (i + 1 == a.len() || a[i] < a[i + 1])
    }
    fn is_peak(a: &[usize], i: usize) -> bool {
        (i == 0 || a[i] > a[i - 1]) && (i + 1 == a.len() || a[i] > a[i + 1])
    }

    let mut enabled = vec![false; n];
    for i in 0..n {
        if is_vale(&a, i) {
            enabled[i] = true;
        } else if !is_peak(&a, i) && a[i] > a[i - 1] {
            enabled[i] = !enabled[i - 1];
        }
    }
    for i in (0..n).rev() {
        if !is_vale(&a, i) && !is_peak(&a, i) && a[i] < a[i - 1] {
            enabled[i] = !enabled[i + 1];
        }
    }
    for i in 0..n {
        if is_peak(&a, i) {
            enabled[i] = true;
            if i > 0 && enabled[i - 1] {
                enabled[i] = false;
            }
            if i + 1 < n && enabled[i + 1] {
                enabled[i] = false;
            }
        }
    }
    let mut st = SegmentTree::with_gen(n, |i| {
        let vale = is_vale(&a, i);
        let peak = is_peak(&a, i);
        Node {
            mid_enabled: if !vale && !peak && enabled[i] { 1 } else { 0 },
            mid_disabled: if !vale && !peak && !enabled[i] { 1 } else { 0 },
            enabled: if (vale || peak) && enabled[i] { 1 } else { 0 },
            has_peak: peak,
            has_vale: vale,
            delta: false,
        }
    });
    for i in 0..n {
        for (id, l, r) in by_k[i].copy_iter() {
            let res = st.query(l..r);
            ans[id] = res.enabled + res.mid_enabled;
        }
        let pos = p[i];
        let next_peak = st.binary_search_in(pos + 1.., |node| node.has_peak, |_, x| x);
        if let Some(next_peak) = next_peak {
            st.update(
                pos + 1..next_peak,
                &Node {
                    delta: true,
                    ..Node::default()
                },
            );
            let mut good = (next_peak - pos) % 2 == 1;
            let next_vale = st.binary_search_in(next_peak + 1.., |node| node.has_vale, |_, x| x);
            if let Some(next_vale) = next_vale {
                if (next_vale - next_peak) % 2 != 0 {
                    good = false;
                }
            }
            if next_peak == pos + 1 {
                if next_vale.is_some() {
                    st.point_update(
                        pos + 1,
                        Node {
                            mid_enabled: if good { 1 } else { 0 },
                            mid_disabled: if good { 0 } else { 1 },
                            enabled: 0,
                            has_peak: false,
                            has_vale: false,
                            delta: false,
                        },
                    );
                } else {
                    st.point_update(
                        pos + 1,
                        Node {
                            mid_enabled: 0,
                            mid_disabled: 0,
                            enabled: 1,
                            has_peak: false,
                            has_vale: true,
                            delta: false,
                        },
                    );
                }
            } else {
                st.point_update(
                    next_peak,
                    Node {
                        mid_enabled: 0,
                        mid_disabled: 0,
                        enabled: if good { 1 } else { 0 },
                        has_peak: true,
                        has_vale: false,
                        delta: false,
                    },
                );
                st.point_update(
                    pos + 1,
                    Node {
                        mid_enabled: 0,
                        mid_disabled: 0,
                        enabled: 1,
                        has_peak: false,
                        has_vale: true,
                        delta: false,
                    },
                );
            }
        }
        let prev_peak = st.binary_search_in_rtl(..pos, |node| node.has_peak, |_, x| x);
        if let Some(prev_peak) = prev_peak {
            st.update(
                prev_peak + 1..pos,
                &Node {
                    delta: true,
                    ..Node::default()
                },
            );
            let mut good = (pos - prev_peak) % 2 == 1;
            let prev_vale = st.binary_search_in_rtl(..prev_peak, |node| node.has_vale, |_, x| x);
            if let Some(prev_vale) = prev_vale {
                if (prev_peak - prev_vale) % 2 != 0 {
                    good = false;
                }
            }
            if prev_peak + 1 == pos {
                if prev_vale.is_some() {
                    st.point_update(
                        pos - 1,
                        Node {
                            mid_enabled: if good { 1 } else { 0 },
                            mid_disabled: if good { 0 } else { 1 },
                            enabled: 0,
                            has_peak: false,
                            has_vale: false,
                            delta: false,
                        },
                    );
                } else {
                    st.point_update(
                        pos - 1,
                        Node {
                            mid_enabled: 0,
                            mid_disabled: 0,
                            enabled: 1,
                            has_peak: false,
                            has_vale: true,
                            delta: false,
                        },
                    );
                }
            } else {
                st.point_update(
                    prev_peak,
                    Node {
                        mid_enabled: 0,
                        mid_disabled: 0,
                        enabled: if good { 1 } else { 0 },
                        has_peak: true,
                        has_vale: false,
                        delta: false,
                    },
                );
                st.point_update(
                    pos - 1,
                    Node {
                        mid_enabled: 0,
                        mid_disabled: 0,
                        enabled: 1,
                        has_peak: false,
                        has_vale: true,
                        delta: false,
                    },
                );
            }
        }
        let next_peak = st.binary_search_in(pos + 1.., |node| node.has_vale, |_, x| x);
        let prev_peak = st.binary_search_in_rtl(..pos, |node| node.has_vale, |_, x| x);
        let mut we_good = true;
        if let Some(next_peak) = next_peak {
            if (next_peak - pos) % 2 != 0 {
                we_good = false;
            }
        }
        if let Some(prev_peak) = prev_peak {
            if (pos - prev_peak) % 2 != 0 {
                we_good = false;
            }
        }
        st.point_update(
            pos,
            Node {
                mid_enabled: 0,
                mid_disabled: 0,
                enabled: if we_good { 1 } else { 0 },
                has_peak: true,
                has_vale: false,
                delta: false,
            },
        );
    }
    out.print_per_line(&ans);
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

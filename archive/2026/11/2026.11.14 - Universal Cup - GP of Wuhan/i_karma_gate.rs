use algo_lib::collections::euler_tour_tree::EulerTourForest;
use algo_lib::collections::payload::PurePayload;
use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let m = input.read_size();
    let edges = input.read_size_pair_vec(m).dec();

    let mut qty = vec![0; n];
    let mut forest = EulerTourForest::new();
    for _ in 0..n {
        forest.add_node(PurePayload(()));
    }
    let mut to = vec![0; m];
    let mut from = 0;
    for i in 0..m {
        let (u, v) = edges[i];
        qty[u] += 1;
        qty[v] += 1;
        while qty[u] >= 3 || qty[v] >= 3 || forest.is_connected(u, v) {
            to[from] = i;
            let (x, y) = edges[from];
            qty[x] -= 1;
            qty[y] -= 1;
            forest.remove_edge(x, y);
            from += 1;
        }
        forest.add_edge(u, v, PurePayload(()), PurePayload(()));
    }
    for i in from..m {
        to[i] = m;
    }
    #[derive(Clone)]
    struct Node {
        min: i64,
        q_min: i64,
        delta: i64,
    }
    impl Default for Node {
        fn default() -> Self {
            Self {
                min: i64::MAX / 2,
                q_min: 0,
                delta: 0,
            }
        }
    }
    impl SegmentTreeNode for Node {
        fn update(&mut self, left_val: &Self, right_val: &Self) {
            self.min = left_val.min.min(right_val.min);
            self.q_min = 0;
            if self.min == left_val.min {
                self.q_min += left_val.q_min;
            }
            if self.min == right_val.min {
                self.q_min += right_val.q_min;
            }
        }

        fn accumulate(&mut self, value: &Self) {
            self.min += value.delta;
            self.delta += value.delta;
        }

        fn reset_delta(&mut self) {
            self.delta = 0;
        }
    }
    let mut st = SegmentTree::with_gen(m, |_| Node {
        min: 0,
        q_min: 1,
        delta: 0,
    });
    let mut next = vec![m; n];
    let mut ans = 0;
    for i in (0..m).rev() {
        st.update(
            i..,
            &Node {
                delta: -1,
                ..Node::default()
            },
        );
        let (u, v) = edges[i];
        st.update(
            i..next[u],
            &Node {
                delta: 1,
                ..Node::default()
            },
        );
        st.update(
            i..next[v],
            &Node {
                delta: 1,
                ..Node::default()
            },
        );
        next[u] = i;
        next[v] = i;
        st.binary_search_in(
            i..to[i],
            |node| {
                if node.min <= 0 {
                    true
                } else {
                    if node.min == 1 {
                        ans += node.q_min;
                    }
                    false
                }
            },
            |_, _| (),
        );
    }
    out.print_line(ans);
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

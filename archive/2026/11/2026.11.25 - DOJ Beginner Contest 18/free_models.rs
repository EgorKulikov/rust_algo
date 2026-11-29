use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let k = input.read_size();

    let mut order = Vec::new();
    let mut add = 0;
    let mut remove = 0;
    let mut base = 0;
    let mut models = Vec::new();
    let mut last = 0;
    for _ in 0..n {
        let t = input.read_int();
        match t {
            1 => {
                let s = input.read_size();
                order.push(s);
                add += s;
                base += s;
            }
            2 => {
                let s = order.pop().unwrap();
                base -= s;
                if last <= order.len() {
                    add -= s;
                } else {
                    remove += s;
                    last = order.len();
                }
            }
            3 => {
                models.push((add, remove));
                add = 0;
                remove = 0;
                last = order.len();
            }
            _ => unreachable!(),
        }
    }
    base += remove;
    base -= add;
    #[derive(Default)]
    struct Node {
        val: usize,
    }
    impl SegmentTreeNode for Node {
        fn update(&mut self, left_val: &Self, right_val: &Self) {
            self.val = left_val.val + right_val.val;
        }
    }
    let mut st = SegmentTree::<Node>::new(models.len());
    let mut ans = 0;
    for i in models.indices().rev() {
        let (add, remove) = models[i];
        base += remove;
        base -= add;
        st.point_update(i, Node { val: add });
        if k + remove >= base {
            let mut delta = k + remove - base;
            let last = st
                .binary_search_in(
                    i..,
                    |node| {
                        if node.val > delta {
                            true
                        } else {
                            delta -= node.val;
                            false
                        }
                    },
                    |_, pos| pos,
                )
                .unwrap_or(models.len());
            ans.maxim(last - i);
        }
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

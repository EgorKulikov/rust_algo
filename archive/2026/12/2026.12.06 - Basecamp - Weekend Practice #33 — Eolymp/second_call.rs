use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::fenwick::FenwickTree;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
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
    let lrp = input.read_vec::<(usize, usize, usize)>(m);

    let mut bad = vec![0; n];
    for (_, _, p) in lrp.copy_iter() {
        bad[p - 1] += 1;
    }
    #[derive(Default)]
    struct Node {
        rem: usize,
        affected: Vec<usize>,
    }
    impl SegmentTreeNode for Node {}
    let mut st = SegmentTree::with_gen_full(n, |i, j| Node {
        rem: j - i,
        affected: Vec::new(),
    });
    let mut done = BitSet::new(m);
    for (i, (l, r, p)) in lrp.copy_iter().enumerate() {
        if r - l <= 1 {
            bad[p - 1] -= 1;
            done.set(i);
        } else {
            st.for_each_mut(l - 1..r, |_, node| {
                node.affected.push(i);
            });
        }
    }
    let mut queue = Vec::new();
    let mut qty = FenwickTree::new(n);
    for i in 0..n {
        qty.add(i, 1);
    }
    for i in 0..n {
        if bad[i] == 0 {
            queue.push(i);
        }
    }
    let mut ans = Vec::new();
    while let Some(v) = queue.pop() {
        ans.push(v);
        qty.add(v, -1);
        st.point_through_update(v, |node| {
            node.rem -= 1;
            if node.rem <= 2 {
                for i in node.affected.copy_iter() {
                    if !done[i] {
                        let total = qty.get(lrp[i].0 - 1..lrp[i].1);
                        if total <= 2 {
                            done.set(i);
                            bad[lrp[i].2 - 1] -= 1;
                            if bad[lrp[i].2 - 1] == 0 {
                                queue.push(lrp[i].2 - 1);
                            }
                        }
                    }
                }
            }
        });
    }
    if ans.len() != n {
        out.print_line(-1);
    } else {
        ans.reverse();
        out.print_line(ans.inc());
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

use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::treap::treap_map::TreapSet;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let r = input.read_size();
    let a = input.read_size_vec(2 * n).dec();

    let mut link = vec![None; 2 * n];
    let mut pairs = vec![Vec::new(); n];
    for i in 0..2 * n {
        pairs[a[i]].push(i);
    }
    for i in r..n {
        link[pairs[i][0]] = Some(pairs[i][1]);
    }
    /*
    #[derive(Default)]
    struct Node {
        set: TreapSet<usize>,
    }
    impl SegmentTreeNode for Node {}

    let mut st = SegmentTree::with_gen_full(2 * n, |i, j| {
        let mut set = TreapSet::new();
        for k in i..j {
            if let Some(to) = link[k] {
                set.insert(to);
            }
        }
        Node { set }
    });
    */
    #[derive(Default)]
    struct SumNode {
        delta: i64,
    }
    impl SegmentTreeNode for SumNode {
        fn accumulate(&mut self, value: &Self) {
            self.delta += value.delta;
        }
        fn reset_delta(&mut self) {
            self.delta = 0;
        }
    }
    #[derive(Clone)]
    enum State {
        Start(usize),
        End(usize),
        None,
    }
    let mut state = vec![State::None; 2 * n];
    for i in 0..r {
        state[pairs[i][0]] = State::Start(i);
        state[pairs[i][1]] = State::End(i);
    }
    let mut inside = vec![0; r];
    let mut outside = vec![0; r];
    let mut set = TreapSet::new();
    for i in 0..2 * n {
        if let Some(link) = link[i] {
            set.insert(link);
        }
        match &state[i] {
            State::Start(id) => {
                outside[*id] += (set.less(&pairs[*id][0]) + set.more(&pairs[*id][1])) as i64;
                inside[*id] -= set.less(&pairs[*id][1]) as i64;
            }
            State::End(id) => {
                inside[*id] += set.less(&pairs[*id][1]) as i64;
                outside[*id] -= set.more(&pairs[*id][1]) as i64;
            }
            State::None => {}
        }
    }
    let mut res = SegmentTree::<SumNode>::new(2 * n);
    for i in 0..r {
        outside[i] += set.more(&pairs[i][1]) as i64;
        let f = pairs[i][0];
        let t = pairs[i][1];
        res.update(f..t, &SumNode { delta: outside[i] });
        res.update(..f, &SumNode { delta: inside[i] });
        res.update(t.., &SumNode { delta: inside[i] });
    }
    /*
    for i in 0..r {
        let f = pairs[i][0];
        let t = pairs[i][1];
        let mut inside = 0;
        st.for_each_mut(f..t, |_, node| {
            inside += node.set.less(&t);
        });
        let mut outside = 0;
        st.for_each_mut(..f, |_, node| {
            outside += node.set.less(&f) + node.set.more(&t);
        });
        st.for_each_mut(t.., |_, node| {
            outside += node.set.more(&t);
        });
        res.update(f..t, &SumNode { delta: outside });
        res.update(..f, &SumNode { delta: inside });
        res.update(t.., &SumNode { delta: inside });
    }*/
    let mut best = None;
    let mut ans = 0;
    for i in 0..2 * n {
        let val = res.point_query(i).delta;
        if best.minim(val) {
            ans = 1;
        } else if best == Some(val) {
            ans += 1;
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

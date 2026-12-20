use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::recursive_function::{Callable2, RecursiveFunction2};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::mod_int::ModIntF;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let edges = input.read_size_pair_vec(n - 1).dec();

    let graph = Graph::with_biedges(n, &edges);
    #[derive(Default)]
    struct Node {
        val: i32,
    }
    impl SegmentTreeNode for Node {
        fn accumulate(&mut self, value: &Self) {
            self.val += value.val;
        }
        fn reset_delta(&mut self) {
            self.val = 0;
        }
    }
    let mut st = SegmentTree::<Node>::new(n);
    for (u, v) in edges.copy_iter() {
        st.update(u.min(v) + 1..u.max(v), &Node { val: 1 });
    }
    type Mod = ModIntF;
    let mut rigid = BitSet::new(n);
    for i in 0..n {
        if st.point_query(i).val == 0 {
            rigid.set(i);
        }
    }
    let total_rigid = rigid.count_ones();
    let mut dfs = RecursiveFunction2::new(|f, vert: usize, prev: usize| -> usize {
        let mut down = if rigid[vert] { 1 } else { 0 };
        let mut q_down = 0;
        for e in graph.adj(vert) {
            if e.to() == prev {
                continue;
            }
            let call = f.call(e.to(), vert);
            down += call;
            if call != 0 {
                q_down += 1;
            }
        }
        if down != total_rigid {
            q_down += 1;
        }
        if q_down >= 2 {
            rigid.set(vert);
        }
        down
    });
    dfs.call(0, 0);
    let mut st = SegmentTree::<Node>::new(n);
    for (u, v) in edges.copy_iter() {
        if rigid[u] && rigid[v] {
            st.update(u.min(v) + 1..u.max(v), &Node { val: 1 });
        }
    }

    let mut ans = Mod::new(1);
    for i in 0..n {
        if !rigid[i] {
            ans *= st.point_query(i).val;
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

/// Built here the solution reads its test from the standard input and prints to the standard
/// output, whatever the task says of files: that is where the tester gives it a test. A test that
/// was not read to the end is a failed one. None of this is in the submission.
///
/// A stress run starts it once and asks it for one test after another, see tester/src/serve.rs: a
/// line of the input names the file of a test and the file to print to. Without the text
/// CHELPER_SERVE in this file it is started for every test instead.
#[cfg(feature = "local")]
fn main() {
    let unread = || {
        eprintln!("\x1B[31mThe input was not read to the end\x1B[0m");
        std::process::exit(1);
    };
    if std::env::var_os("CHELPER_SERVE").is_some() {
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let (test, file) = line.split_once('\t').unwrap();
            let test = std::fs::File::open(test).unwrap();
            let file = std::fs::File::create(file).unwrap();
            if !run(Input::file_small(test), Output::file_small(file)) {
                unread();
            }
            println!("##chelper ok");
        }
        return;
    }
    if !run(Input::stdin(), Output::stdout()) {
        unread();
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

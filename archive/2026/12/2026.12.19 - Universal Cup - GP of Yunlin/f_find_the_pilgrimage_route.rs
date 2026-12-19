use algo_lib::collections::dsu::DSU;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::segment_tree::SegmentTreeNode;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::graph::lca::LCATrait;
use algo_lib::graph::path_segment_tree::PathSegmentTreeTrait;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::recursive_function::{Callable2, RecursiveFunction2};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let q = input.read_size();
    let uvw = input.read_vec::<(usize, usize, i64)>(n - 1).dec();

    let graph = Graph::with_biedges_with_payload(n, &uvw);
    let mut dsu = DSU::new(n);
    let lca = graph.lca();
    for (u, v, w) in uvw.copy_iter() {
        if w != 1 {
            dsu.union(u, v);
        }
    }
    let mut delta = vec![0; n];
    for (u, _, w) in uvw.copy_iter() {
        delta[dsu.find(u)] += w / 2 * 2;
    }
    let mut val = vec![0; n];
    let mut dfs = RecursiveFunction2::new(|f, vert: usize, prev: usize| {
        for e in graph.adj(vert) {
            let to = e.to();
            if to == prev {
                continue;
            }
            if *e.payload() == 1 {
                val[to] += delta[dsu.find(to)];
            }
            if *e.payload() % 2 == 1 {
                val[to] += 1;
            } else {
                val[to] -= 1;
            }
            f.call(to, vert);
        }
    });
    dfs.call(0, 0);

    #[derive(Default, Clone)]
    struct Node {
        val: i64,
    }
    impl SegmentTreeNode for Node {
        fn update(&mut self, left_val: &Self, right_val: &Self) {
            self.val = left_val.val + right_val.val;
        }
    }
    let mut st = graph.path_segment_tree_with_gen(false, |i| Node { val: val[i] });

    for _ in 0..q {
        let x = input.read_size() - 1;
        let y = input.read_size() - 1;
        let ans = st.query(x..=y).val + delta[dsu.find(lca.lca(x, y))];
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

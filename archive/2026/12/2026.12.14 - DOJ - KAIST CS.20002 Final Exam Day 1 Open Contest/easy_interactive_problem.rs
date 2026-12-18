use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::iter_ext::iters::Iters;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::bi_edge::BiEdge;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::recursive_function::{
    Callable2, Callable3, RecursiveFunction2, RecursiveFunction3,
};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let edges = input.read_size_pair_vec(n - 1).dec();

    let mut graph = Graph::new(n, n - 1);
    for (i, (u, v)) in edges.iter_enumerate() {
        graph.add_edge(BiEdge::with_payload(u, v, i));
    }
    let mut base = vec![None; n - 1];
    for i in (0..n - 2).step_by(2) {
        let mut col = vec![0; n];
        let mut dfs = RecursiveFunction3::new(|f, vert: usize, prev: usize, c: usize| {
            col[vert] = c;
            for e in graph.adj(vert) {
                if e.to() == prev {
                    continue;
                }
                f.call(e.to(), vert, c ^ 1);
            }
        });
        dfs.call(0, 0, i);
        out.print(('?', n));
        for j in 0..n {
            out.print(' ');
            out.print((j + 1, col[j] + 1));
        }
        out.print_line(());
        out.flush();
        let len = input.read_size();
        let id = input.read_size_vec(len).dec();
        for j in id {
            base[j] = Some(i);
        }
    }
    for i in 0..n - 1 {
        if base[i].is_none() {
            base[i] = Some(n - 1 - (n - 1) % 2);
        }
    }
    let mut col = vec![0; n];
    let mut dfs = RecursiveFunction2::new(|f, vert: usize, prev: usize| {
        for e in graph.adj(vert) {
            if e.to() == prev {
                continue;
            }
            col[e.to()] = base[*e.payload()].unwrap();
            f.call(e.to(), vert);
        }
    });
    dfs.call(0, 0);
    out.print(('?', n - 1));
    for i in 1..n {
        out.print(' ');
        out.print((i + 1, col[i] + 1));
    }
    out.print_line(());
    out.flush();
    let len = input.read_size();
    let id = input.read_size_vec(len).dec();
    let mut present = BitSet::new(n);
    for i in id {
        present.set(i);
    }
    let mut ans = vec![0; n - 1];
    for i in 0..n - 1 {
        if !present[i] {
            ans[i] = base[i].unwrap() + 1;
        } else {
            ans[i] = base[i].unwrap();
        }
    }
    out.print_line((b'!', ans.inc()));
}

pub static TEST_TYPE: TestType = TestType::Single;
pub static TASK_TYPE: TaskType = TaskType::Interactive;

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

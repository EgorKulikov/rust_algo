use algo_lib::collections::bit_set::BitSet;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::edge::Edge;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::mod_int::ModIntF;
use algo_lib::numbers::mod_int::mod_utils::Combinations;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let f = input.read_size_vec(n - 1).dec();
    let a = input.read_int_vec(n);
    let b = input.read_int_vec(n);

    let mut graph = Graph::new(n, n - 1);
    for i in 0..n - 1 {
        if a[i + 1] > a[f[i]] {
            out.print_line(0);
            return;
        }
        if b[i + 1] > b[f[i]] {
            out.print_line(0);
            return;
        }
        if a[i + 1] > b[f[i]] && b[i + 1] > a[f[i]] {
            out.print_line(0);
            return;
        }
        if a[i + 1].max(b[i + 1]) > a[f[i]].min(b[f[i]]) {
            graph.add_edge(Edge::new(f[i], i + 1));
        }
    }
    let mut seen = BitSet::new(n);
    type Mod = ModIntF;
    let c = Combinations::<Mod>::new(n + 1);
    let mut ways = vec![Mod::new(1); n];
    let mut size = vec![1; n];
    for i in (0..n).rev() {
        for e in graph.adj(i) {
            seen.set(e.to());
            let mul = ways[e.to()] * c.c(size[i] + size[e.to()] - 1, size[e.to()]);
            ways[i] *= mul;
            size[i] += size[e.to()];
        }
    }
    let mut ans = Mod::new(1);
    let mut s = 0;
    for i in 0..n {
        if !seen[i] {
            ans *= ways[i] * c.c(s + size[i], s);
            s += size[i];
        }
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

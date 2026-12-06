use algo_lib::collections::default_map::DefaultHashMap;
use algo_lib::collections::id::Id;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::graph::Graph;
use algo_lib::graph::edge_distances::EdgeAlgos;
use algo_lib::graph::edges::bi_edge::BiEdge;
use algo_lib::io::eol::EolVec;
use algo_lib::io::input::Input;
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::{scan, str_scan};

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    scan!(input, "@,@", r1: i32, c1: i32);
    scan!(input, "@,@", r2: i32, c2: i32);
    scan!(input, "@,@", r3: i32, c3: i32);
    let target = input.read_size();
    let mut edges = DefaultHashMap::new(Vec::new());
    for mut s in input.iter_str() {
        for c in s.iter_mut() {
            if *c == b',' {
                *c = b' ';
            }
        }
        str_scan!(&s, "@-@", from: usize, to: EolVec<usize>);
        for v in to.unwrap() {
            edges[from].push(v);
        }
    }

    let mut id = Id::new();
    for (k, v) in edges.iter() {
        id.get(*k);
        for v in v.copy_iter() {
            id.get(v);
        }
    }
    let mut graph = Graph::new_2d(id.len());
    for (k, v) in edges {
        for v in v {
            graph.add_edge(BiEdge::new(id.get(k), id.get(v)));
        }
    }
    let mut best = None;
    let mut at = 0;
    let mut dd = Vec::new();
    for i in 0..graph.vertex_count() {
        let d = graph.edge_distances(i);
        let md = d.copy_max();
        if best.minim(md) {
            at = i;
        }
        dd.push(d);
    }
    let by_id = id.by_id();
    out.print_line(by_id[at]);

    let mut ans = vec![None; graph.vertex_count()];
    ans[id.get(1)] = Some((r1, c1));
    ans[id.get(2)] = Some((r2, c2));
    ans[id.get(3)] = Some((r3, c3));
    let mut known = Vec::new();
    for i in 1..=3 {
        known.push(id.get(i));
    }

    loop {
        let mut updated = false;
        for i in ans.indices() {
            if ans[i].is_some() {
                continue;
            }
            let mut cand = Vec::new();
            for r in 0..=100 {
                for c in 0..=100 {
                    let mut good = true;
                    for j in known.copy_iter() {
                        let (r1, c1) = ans[j].unwrap();
                        let td1 = (r - r1).abs() + (c - c1).abs();
                        if td1 as u32 != dd[i][j] {
                            good = false;
                            break;
                        }
                    }
                    if good {
                        cand.push((r, c));
                    }
                }
            }
            assert!(!cand.is_empty());
            if cand.len() == 1 {
                ans[i] = Some(cand[0]);
                known.push(i);
                updated = true;
            }
        }
        if !updated {
            break;
        }
    }

    let (r, c) = ans[id.get(target)].unwrap();
    out.print_line(format!("{},{}", r, c));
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

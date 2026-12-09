use algo_lib::collections::dsu2d::DSU2d;
use algo_lib::collections::fx_hash_map::FxHashSet;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::debug;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::edge_trait::EdgeTrait;
use algo_lib::graph::edges::flow_edge::FlowEdge;
use algo_lib::graph::edges::flow_edge_trait::FlowEdgeTrait;
use algo_lib::graph::max_flow::MaxFlow;
use algo_lib::io::input::Input;
use algo_lib::io::input_iter::InputIterable;
use algo_lib::io::output::Output;
use algo_lib::misc::dirs::D4;
use algo_lib::misc::random::{Random, Shuffle};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::num_traits::bit_ops::BitOps;
use algo_lib::string::str::Str;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let mut s = input.iter_str().collect::<Vec<_>>();

    #[derive(Copy, Clone, Eq, PartialEq)]
    enum State {
        NotConnection,
        Any,
        Present,
        Absent,
        Current,
        NotCurrent,
    }
    let n = s.len();
    let m = s[0].len();
    let mut state = Arr2d::with_gen(2 * n + 1, 2 * m + 1, |i, j| {
        if i % 2 == j % 2 {
            State::NotConnection
        } else {
            State::Any
        }
    });
    for i in 0..n {
        state[(2 * i + 1, 0)] = State::Absent;
        state[(2 * i + 1, 2 * m)] = State::Absent;
    }
    for i in 0..m {
        state[(0, 2 * i + 1)] = State::Absent;
        state[(2 * n, 2 * i + 1)] = State::Absent;
    }
    for i in 0..n {
        for j in 0..m {
            match s[i][j] {
                b'#' => {
                    state[(2 * i + 1, 2 * j)] = State::Absent;
                    state[(2 * i + 1, 2 * j + 2)] = State::Absent;
                    state[(2 * i, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 2, 2 * j + 1)] = State::Absent;
                }
                b'|' => {
                    state[(2 * i + 1, 2 * j)] = State::Absent;
                    state[(2 * i + 1, 2 * j + 2)] = State::Absent;
                    state[(2 * i, 2 * j + 1)] = State::Present;
                    state[(2 * i + 2, 2 * j + 1)] = State::Present;
                }
                b'-' => {
                    state[(2 * i, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 2, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 1, 2 * j)] = State::Present;
                    state[(2 * i + 1, 2 * j + 2)] = State::Present;
                }
                b'F' => {
                    state[(2 * i, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 2, 2 * j + 1)] = State::Present;
                    state[(2 * i + 1, 2 * j)] = State::Absent;
                    state[(2 * i + 1, 2 * j + 2)] = State::Present;
                }
                b'7' => {
                    state[(2 * i, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 2, 2 * j + 1)] = State::Present;
                    state[(2 * i + 1, 2 * j)] = State::Present;
                    state[(2 * i + 1, 2 * j + 2)] = State::Absent;
                }
                b'L' => {
                    state[(2 * i, 2 * j + 1)] = State::Present;
                    state[(2 * i + 2, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 1, 2 * j)] = State::Absent;
                    state[(2 * i + 1, 2 * j + 2)] = State::Present;
                }
                b'J' => {
                    state[(2 * i, 2 * j + 1)] = State::Present;
                    state[(2 * i + 2, 2 * j + 1)] = State::Absent;
                    state[(2 * i + 1, 2 * j)] = State::Present;
                    state[(2 * i + 1, 2 * j + 2)] = State::Absent;
                }
                b'.' => {}
                _ => unreachable!(),
            }
        }
    }

    fn process(s: &mut Vec<Str>, state: &mut Arr2d<State>, strict: bool) {
        loop {
            let mut updated = false;
            for i in s.indices() {
                for j in s[i].indices() {
                    if s[i][j] != b'.' {
                        continue;
                    }
                    let mut can_mask: i32 = 0;
                    let mut have_mask: i32 = 0;
                    for (id, (r, c)) in
                        D4::iter(2 * i + 1, 2 * j + 1, state.d1(), state.d2()).enumerate()
                    {
                        match state[(r, c)] {
                            State::Absent | State::NotCurrent => {
                                // Nothing here
                            }
                            State::Current | State::Present => {
                                have_mask.set_bit(id);
                            }
                            State::Any => {
                                can_mask.set_bit(id);
                            }
                            State::NotConnection => unreachable!(),
                        }
                    }
                    if have_mask.count_ones() == 2 || (have_mask + can_mask).count_ones() == 2 {
                        let mask = if have_mask.count_ones() == 2 {
                            have_mask
                        } else {
                            have_mask + can_mask
                        };
                        updated = true;
                        s[i][j] = match mask {
                            3 => b'F',
                            6 => b'7',
                            12 => b'J',
                            9 => b'L',
                            5 => b'-',
                            10 => b'|',
                            _ => unreachable!(),
                        };
                        for (id, (r, c)) in
                            D4::iter(2 * i + 1, 2 * j + 1, state.d1(), state.d2()).enumerate()
                        {
                            if state[(r, c)] == State::Any {
                                if mask.is_set(id) {
                                    if strict {
                                        state[(r, c)] = State::Present;
                                    } else {
                                        state[(r, c)] = State::Current;
                                    }
                                } else {
                                    if strict {
                                        state[(r, c)] = State::Absent;
                                    } else {
                                        state[(r, c)] = State::NotCurrent;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !updated {
                break;
            }
        }
    }

    process(&mut s, &mut state, true);

    fn cost(s: &mut Vec<Str>) -> usize {
        let mut ans = 0;
        for i in s.indices() {
            for j in s[i].indices() {
                let val = match s[i][j] {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => 0,
                };
                ans += (1 + i + j * 1000) * val;
            }
        }
        ans
    }

    let ans = cost(&mut s);

    out.print_line(ans);

    let mut graph = Graph::new_2d(n * m + 2);
    let mut random = Random::new_with_seed(12764);
    for i in 0..n {
        for j in 0..m {
            let mut rem = 2;
            let mut order =
                D4::iter(2 * i + 1, 2 * j + 1, 2 * n + 1, 2 * m + 1).collect::<Vec<_>>();
            order.shuffle_with(&mut random);
            for (r, c) in order {
                match state[(r, c)] {
                    State::NotConnection => unreachable!(),
                    State::Any => {
                        if i % 2 == j % 2 {
                            let i1 = if r == 2 * i + 1 {
                                i
                            } else if r < 2 * i + 1 {
                                i - 1
                            } else {
                                i + 1
                            };
                            let j1 = if c == 2 * j + 1 {
                                j
                            } else if c < 2 * j + 1 {
                                j - 1
                            } else {
                                j + 1
                            };
                            graph.add_edge(FlowEdge::with_payload(
                                i * n + j,
                                i1 * n + j1,
                                1,
                                (r, c),
                            ));
                        }
                    }
                    State::Present => {
                        rem -= 1;
                    }
                    State::Absent => {}
                    State::Current => unreachable!(),
                    State::NotCurrent => unreachable!(),
                }
            }
            assert!(rem >= 0);
            if i % 2 == j % 2 {
                graph.add_edge(FlowEdge::with_payload(
                    n * m,
                    i * n + j,
                    rem,
                    (2 * n + 1, 2 * m + 1),
                ));
            } else {
                graph.add_edge(FlowEdge::with_payload(
                    i * n + j,
                    n * m + 1,
                    rem,
                    (2 * n + 1, 2 * m + 1),
                ));
            }
        }
    }

    graph.max_flow(n * m, n * m + 1);

    for i in 0..n {
        for j in 0..m {
            if i % 2 != j % 2 {
                continue;
            }
            for e in graph.adj(i * n + j) {
                if e.to() < n * m && e.flow(&graph) == 1 {
                    state[*e.payload()] = State::Current;
                }
            }
        }
    }

    process(&mut s, &mut state, false);

    let mut dsu = DSU2d::new(2 * n + 1, 2 * m + 1);
    for (i, j) in state.indices() {
        if state[(i, j)] == State::Present || state[(i, j)] == State::Current {
            if i % 2 == 0 {
                dsu.union(i, j, i - 1, j);
                dsu.union(i, j, i + 1, j);
            } else {
                dsu.union(i, j, i, j - 1);
                dsu.union(i, j, i, j + 1);
            }
        }
    }
    loop {
        let mut updated = false;
        for i in 0..n - 1 {
            for j in 0..m - 1 {
                if state[(2 * i + 2, 2 * j + 1)] == State::Current
                    && state[(2 * i + 2, 2 * j + 3)] == State::Current
                    && state[(2 * i + 1, 2 * j + 2)] == State::NotCurrent
                    && state[(2 * i + 3, 2 * j + 2)] == State::NotCurrent
                    && dsu.find(2 * i + 1, 2 * j + 1) != dsu.find(2 * i + 3, 2 * j + 3)
                {
                    state[(2 * i + 2, 2 * j + 1)] = State::NotCurrent;
                    state[(2 * i + 2, 2 * j + 3)] = State::NotCurrent;
                    state[(2 * i + 1, 2 * j + 2)] = State::Current;
                    state[(2 * i + 3, 2 * j + 2)] = State::Current;
                    dsu.union(2 * i + 1, 2 * j + 1, 2 * i + 3, 2 * j + 3);
                    updated = true;
                }
                if state[(2 * i + 2, 2 * j + 1)] == State::NotCurrent
                    && state[(2 * i + 2, 2 * j + 3)] == State::NotCurrent
                    && state[(2 * i + 1, 2 * j + 2)] == State::Current
                    && state[(2 * i + 3, 2 * j + 2)] == State::Current
                    && dsu.find(2 * i + 1, 2 * j + 1) != dsu.find(2 * i + 3, 2 * j + 3)
                {
                    state[(2 * i + 2, 2 * j + 1)] = State::Current;
                    state[(2 * i + 2, 2 * j + 3)] = State::Current;
                    state[(2 * i + 1, 2 * j + 2)] = State::NotCurrent;
                    state[(2 * i + 3, 2 * j + 2)] = State::NotCurrent;
                    dsu.union(2 * i + 1, 2 * j + 1, 2 * i + 3, 2 * j + 3);
                    updated = true;
                }
            }
        }
        if !updated {
            break;
        }
    }

    for i in s.indices() {
        for j in s[i].indices() {
            if s[i][j] != b'#' {
                s[i][j] = b'.';
            }
        }
    }

    process(&mut s, &mut state, false);

    for i in s.indices() {
        debug!(s[i]);
    }

    let mut set = FxHashSet::default();
    for i in 0..n {
        for j in 0..m {
            if s[i][j] != b'#' {
                set.insert(dsu.find(2 * i + 1, 2 * j + 1));
                // assert_eq!(dsu.find(1, 1), dsu.find(2 * i + 1, 2 * j + 1));
            }
        }
    }

    debug!(set.len());

    let ans = cost(&mut s);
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
// The optional parts of the task, each a file in src/ made from templates/parts and used if it is there:
// checker.rs, interactor.rs, stress.rs (the stress set) and extra_tests.rs (generated tests run every time).
#[cfg(checker)]
mod checker;
#[cfg(feature = "local")]
#[cfg(extra_tests)]
mod extra_tests;
#[cfg(feature = "local")]
#[cfg(interactor)]
mod interactor;
#[cfg(feature = "local")]
#[cfg(stress)]
mod stress;

/// The tester of the task, with the parts the task has.
#[cfg(feature = "local")]
fn tester() -> tester::Task {
    #[allow(unused_mut)]
    let mut tester = tester::Task::new("day9", run, &TEST_TYPE, &TASK_TYPE);
    #[cfg(checker)]
    tester.checker(checker::check);
    #[cfg(interactor)]
    tester.interactor(interactor::interact);
    #[cfg(stress)]
    tester.stress(stress::StressTest);
    #[cfg(extra_tests)]
    tester.extra_tests("Extra tests", extra_tests::ExtraTests);
    tester
}

#[cfg(feature = "local")]
fn main() {
    tester().run();
}

#[cfg(not(feature = "local"))]
fn main() {
    #[cfg(debug_assertions)]
    eprintln!("Library code is available at https://github.com/EgorKulikov/rust_algo");
    let input = algo_lib::io::input::Input::stdin();
    let output = algo_lib::io::output::Output::stdout();
    run(input, output);
}

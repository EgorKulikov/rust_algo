use algo_lib::collections::fx_hash_map::FxHashMap;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::graph::Graph;
use algo_lib::graph::distances::Distances;
use algo_lib::graph::edges::weighted_edge::WeightedEdge;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::dirs::D4;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::{Str, StrReader};
use algo_lib::str_scan;
use std::collections::VecDeque;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let mut rooms = FxHashMap::default();

    while !input.is_exhausted() {
        let s = input.read_line();
        str_scan!(&s, "Room \"@\":", id: u8);
        input.read_line();
        let mut recursive = Vec::new();
        loop {
            let s = input.read_line();
            if s.is_empty() {
                break;
            }
            recursive.push(s);
        }
        let mut mundane = Vec::new();
        loop {
            let s = input.read_line();
            if s.is_empty() {
                break;
            }
            mundane.push(s);
        }
        rooms.insert(id, (recursive, mundane));
        input.read_line();
    }

    let n = rooms.iter().next().unwrap().1.0.len();

    #[derive(Ord, PartialOrd, Eq, PartialEq, Hash, Copy, Clone)]
    enum Direction {
        Up,
        Right,
        Down,
        Left,
    }

    impl Direction {
        fn id(self) -> usize {
            match self {
                Direction::Up => 0,
                Direction::Right => 1,
                Direction::Down => 2,
                Direction::Left => 3,
            }
        }

        fn all() -> [Direction; 4] {
            [
                Direction::Up,
                Direction::Right,
                Direction::Down,
                Direction::Left,
            ]
        }
    }

    struct Level {
        dist: Arr2d<Option<usize>>,
    }

    let mut seen = Arr2d::new(n, n, 0);
    let mut dirs = |s: &Vec<Str>, fr: usize, fc: usize| -> Vec<Option<usize>> {
        seen.fill(usize::MAX);
        seen[(fr, fc)] = 0;
        let mut queue = VecDeque::from(vec![(fr, fc)]);
        let mut res = vec![None; 4];
        while let Some((r, c)) = queue.pop_front() {
            for (nr, nc) in D4::iter(r, c, n, n) {
                if s[nr][nc] == b'.' && seen[(nr, nc)] == usize::MAX {
                    queue.push_back((nr, nc));
                    seen[(nr, nc)] = seen[(r, c)] + 1;
                    if nr == 0 {
                        res[Direction::Up.id()] = Some(seen[(nr, nc)]);
                    } else if nr == n - 1 {
                        res[Direction::Down.id()] = Some(seen[(nr, nc)]);
                    } else if nc == n - 1 {
                        res[Direction::Right.id()] = Some(seen[(nr, nc)]);
                    } else if nc == 0 {
                        res[Direction::Left.id()] = Some(seen[(nr, nc)]);
                    }
                }
            }
        }
        res
    };
    let mut cur_level = FxHashMap::default();
    for (&id, (_, mundane)) in &rooms {
        let left = dirs(mundane, n / 2, 0);
        let top = dirs(mundane, 0, n / 2);
        let bottom = dirs(mundane, n - 1, n / 2);
        let right = dirs(mundane, n / 2, n - 1);
        cur_level.insert(
            id,
            Level {
                dist: Arr2d::with_gen(4, 4, |i, j| {
                    if i == Direction::Left.id() {
                        left[j]
                    } else if i == Direction::Right.id() {
                        right[j]
                    } else if i == Direction::Up.id() {
                        top[j]
                    } else {
                        bottom[j]
                    }
                }),
            },
        );
    }
    for st in 0..9 {
        eprintln!("step: {}", st);
        let mut next_level = FxHashMap::default();
        for (&id, (recursive, _)) in &rooms {
            let mut graph = Graph::new_2d(4 * n * n);
            for i in 0..n {
                for j in 0..n {
                    let vert = (i * n + j) * 4;
                    for k in 0..4 {
                        for l in 0..4 {
                            if let Some(len) = cur_level[&recursive[i][j]].dist[(k, l)] {
                                graph.add_edge(WeightedEdge::new(vert + k, vert + l, len));
                            }
                        }
                    }
                    if i + 1 < n {
                        graph.add_edge(WeightedEdge::new(
                            vert + Direction::Down.id(),
                            ((i + 1) * n + j) * 4 + Direction::Up.id(),
                            1,
                        ));
                    }
                    if j + 1 < n {
                        graph.add_edge(WeightedEdge::new(
                            vert + Direction::Right.id(),
                            ((i * n) + j + 1) * 4 + Direction::Left.id(),
                            1,
                        ));
                    }
                    if i > 0 {
                        graph.add_edge(WeightedEdge::new(
                            vert + Direction::Up.id(),
                            ((i - 1) * n + j) * 4 + Direction::Down.id(),
                            1,
                        ));
                    }
                    if j > 0 {
                        graph.add_edge(WeightedEdge::new(
                            vert + Direction::Left.id(),
                            ((i * n) + j - 1) * 4 + Direction::Right.id(),
                            1,
                        ));
                    }
                }
            }
            let mut cur = Arr2d::new(4, 4, None);
            for i in 0..4 {
                let dir = Direction::all()[i];
                let (row, col) = match dir {
                    Direction::Up => (0, n / 2),
                    Direction::Right => (n / 2, n - 1),
                    Direction::Down => (n - 1, n / 2),
                    Direction::Left => (n / 2, 0),
                };
                let d = graph.distances_from((row * n + col) * 4 + dir.id());
                for j in 0..4 {
                    let dir2 = Direction::all()[j];
                    let (row2, col2) = match dir2 {
                        Direction::Up => (0, n / 2),
                        Direction::Right => (n / 2, n - 1),
                        Direction::Down => (n - 1, n / 2),
                        Direction::Left => (n / 2, 0),
                    };
                    cur[(i, j)] = d[(row2 * n + col2) * 4 + dir2.id()].map(|x| x.0);
                }
            }
            next_level.insert(id, Level { dist: cur });
        }
        cur_level = next_level;
    }

    out.print_line(cur_level[&b'T'].dist[(Direction::Left.id(), Direction::Right.id())]);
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

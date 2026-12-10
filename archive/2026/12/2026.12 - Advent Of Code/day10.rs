use algo_lib::collections::fx_hash_map::FxHashMap;
use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::md_arr::arr2d::Arr2d;
use algo_lib::collections::slice_ext::indices::Indices;
use algo_lib::collections::vec_ext::gen_vec::VecGen;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::dirs::D4;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::str::StrReader;
use std::collections::VecDeque;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let mut s = Vec::new();
    while !input.is_exhausted() {
        let mut cur = Vec::new();
        loop {
            let s = input.read_line();
            if s.is_empty() {
                break;
            }
            cur.push(s);
        }
        s.push(cur);
    }

    let mut ans = 1;
    for s in &s {
        let n = s.len();
        let m = s[0].len();
        let mut dist = Arr2d::new(n, m, i64::MAX);
        let mut queue = VecDeque::new();
        for i in 0..n {
            for j in 0..m {
                if s[i][j] == b'S' {
                    dist[(i, j)] = 0;
                    queue.push_back((i, j));
                }
            }
        }
        while let Some((r, c)) = queue.pop_front() {
            for (nr, nc) in D4::iter(r, c, n, m) {
                if s[nr][nc] != b'#' && dist[(nr, nc)] == i64::MAX {
                    let cand = dist[(r, c)] + 1;
                    dist[(nr, nc)] = cand;
                    queue.push_back((nr, nc));
                }
            }
        }
        let mut cur = 0;
        for i in 0..n {
            for j in 0..m {
                if s[i][j] == b'@' {
                    cur += dist[(i, j)];
                }
            }
        }
        ans *= cur;
    }
    out.print_line(ans);

    let mut ans = 1;
    for s in &s {
        eprintln!("Starting");
        let n = s.len();
        let m = s[0].len();

        let mut start = Vec::new();
        for i in 0..n {
            for j in 0..m {
                if s[i][j] == b'@' {
                    start.push((i, j));
                }
            }
        }
        let mut states = Vec::with_capacity(start.len());
        let mut seen = Arr2d::new(n, m, false);
        let mut id = Arr2d::new(n, m, usize::MAX);
        for (r, c) in start.copy_iter() {
            let mut queue = vec![(r, c)];
            seen[(r, c)] = true;
            let mut at = 0;
            let mut target = None;
            while at < queue.len() {
                let (r, c) = queue[at];
                if s[r][c] == b'S' {
                    target = Some(at);
                }
                at += 1;
                for (nr, nc) in D4::iter(r, c, n, m) {
                    if seen[(nr, nc)] {
                        continue;
                    }
                    if s[nr][nc] == b'#' {
                        continue;
                    }
                    seen[(nr, nc)] = true;
                    queue.push((nr, nc));
                }
            }
            let target = target.unwrap();
            let last = queue.len() - 1;
            queue.swap(last, target);
            for i in queue.indices() {
                id[queue[i]] = i;
            }
            states.push(queue);
        }

        let to = Vec::with_gen(states.len(), |i| {
            Arr2d::with_gen(states[i].len(), 4, |j, k| {
                let (r, c) = states[i][j];
                let (nr, nc) = D4::iter(r, c, n, m).nth(k).unwrap();
                if s[nr][nc] == b'#' {
                    id[(r, c)]
                } else {
                    id[(nr, nc)]
                }
            })
        });

        let mut target = 1;
        for v in &states {
            target *= v.len();
        }
        target -= 1;

        let mut dist = FxHashMap::default();
        let mut queue = VecDeque::new();
        dist.insert(0usize, 0i64);
        queue.push_back(0usize);
        'outer: while let Some(cur) = queue.pop_front() {
            let res = dist[&cur];
            for i in 0usize..4 {
                let mut next = 0;
                let mut mult = 1;
                let mut c = cur;
                for j in states.indices() {
                    let cur = c % states[j].len();
                    next += to[j][(cur, i)] * mult;
                    mult *= states[j].len();
                    c /= states[j].len();
                }
                if next == target {
                    ans *= res + 1;
                    break 'outer;
                }
                if !dist.contains_key(&next) {
                    dist.insert(next, res + 1);
                    queue.push_back(next);
                }
            }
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
    let mut tester = tester::Task::new("day10", run, &TEST_TYPE, &TASK_TYPE);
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

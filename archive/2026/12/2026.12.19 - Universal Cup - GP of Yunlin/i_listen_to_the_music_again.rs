use algo_lib::collections::iter_ext::iter_copied::ItersCopied;
use algo_lib::collections::slice_ext::backward::Back;
use algo_lib::collections::vec_ext::sorted::Sorted;
use algo_lib::graph::Graph;
use algo_lib::graph::edges::edge::Edge;
use algo_lib::graph::topological_sort::TopologicalSort;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::memo::memoization_vec::Memoization1d;
use algo_lib::misc::recursive_function::Callable;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::string::hash::{SimpleHash, StringHash};
use algo_lib::string::str::StrReader;
use algo_lib::string::string_algorithms::z_algorithm::ZAlgorithm;
use algo_lib::string::suffix_automaton::{SuffixAutomaton, SuffixAutomatonTree};
use std::ops::Deref;

type PreCalc = ();

struct SA {
    // suffix_automaton: SuffixAutomaton<ArrayMap<u8, Option<usize>>>,
    suffix_automaton: SuffixAutomatonTree<u8>,
    order: Vec<usize>,
}

impl SA {
    fn new(s: &[u8]) -> Self {
        let mut sa = SuffixAutomaton::new(s);
        let mut graph = Graph::new_2d(sa.state_count());
        for i in 0..sa.state_count() {
            for (_, j) in sa.state_edges(i) {
                graph.add_edge(Edge::new(i, j));
            }
        }
        let order = graph.topological_sort().unwrap().reversed();
        SA {
            suffix_automaton: sa,
            order,
        }
    }
}

impl Deref for SA {
    // type Target = SuffixAutomaton<ArrayMap<u8, Option<usize>>>;
    type Target = SuffixAutomatonTree<u8>;

    fn deref(&self) -> &Self::Target {
        &self.suffix_automaton
    }
}

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let mut s = input.read_str();
    let mut t = input.read_str();

    for i in 0..n {
        s[i] -= b'a' - 6;
        t[i] -= b'a' - 6;
    }

    if s == t {
        let mut s = s.clone();
        s.push(0);
        let sa = SA::new(&s);
        let mut mem = Memoization1d::new(sa.state_count(), |mem, i| -> usize {
            let mut res = 0;
            for (x, j) in sa.state_edges(i) {
                if x == 0 {
                    res += 1;
                } else {
                    res += mem.call(j);
                }
            }
            res
        });
        let mut ans = n * (n + 1) / 2;
        for i in sa.order.copy_iter() {
            if i == 0 {
                continue;
            }

            let cur = mem.call(i);
            let w = sa.state_len(i) - sa.state_len(sa.state_link(i).unwrap());
            ans += cur * cur.saturating_sub(1) * w as usize;
        }
        out.print_line(ans);
        return;
    }
    let mut prefix = 0;
    loop {
        if s[prefix] != t[prefix] {
            break;
        }
        prefix += 1;
    }
    let mut suffix = 0;
    loop {
        if s[Back(suffix)] != t[Back(suffix)] {
            break;
        }
        suffix += 1;
    }
    let mut ans = (suffix + 1) * (prefix + 1);
    let mut u = Vec::new();
    u.extend_from_slice(&s[..prefix]);
    u.push(0);
    u.extend_from_slice(&s[n - suffix..]);
    u.push(1);
    let sa = SA::new(&u);
    let mut mem = Memoization1d::new(sa.state_count(), |mem, i| -> (usize, usize) {
        let mut f = 0;
        let mut t = 0;
        for (x, j) in sa.state_edges(i) {
            if x == 0 {
                f += 1;
            } else if x == 1 {
                t += 1;
            } else {
                let (fc, tc) = mem.call(j);
                f += fc;
                t += tc;
            }
        }
        (f, t)
    });
    for i in sa.order.copy_iter() {
        if i == 0 {
            continue;
        }
        let (f, t) = mem.call(i);
        let w = sa.state_len(i) - sa.state_len(sa.state_link(i).unwrap());
        ans += f * t * w as usize * 2;
    }
    for (s, t) in [(&s, &t), (&t, &s)] {
        let mut front = 0;
        while front < prefix && s[prefix - front - 1] == t[n - suffix - front - 1] {
            front += 1;
        }
        let mut back = 0;
        while back < suffix && s[prefix + back] == t[n - suffix + back] {
            back += 1;
        }
        ans += (front + 1) * (back + 1) - 1;
        let sh = SimpleHash::new(s);
        let st = SimpleHash::new(t);
        let mut u = Vec::new();
        for i in (0..prefix).rev() {
            u.push(s[i]);
        }
        for i in (0..n - suffix).rev() {
            u.push(t[i]);
        }
        let mut zu = u.z_algorithm();
        zu.push(0);
        let mut v = Vec::new();
        v.extend_from_slice(&t[n - suffix..]);
        v.extend_from_slice(&s[prefix..]);
        let mut zv = v.z_algorithm();
        zv.push(0);
        for i in 1..=(n - prefix).min(n - suffix) {
            if sh.hash(prefix..prefix + i) == st.hash(n - suffix - i..n - suffix) {
                let left = zu[prefix + i].min(prefix);
                let right = zv[suffix + i].min(suffix);
                ans += (left + 1) * (right + 1);
            }
        }
        let mut u = Vec::new();
        for i in (0..n - suffix).rev() {
            u.push(t[i]);
        }
        for i in (0..prefix).rev() {
            u.push(s[i]);
        }
        let mut zu = u.z_algorithm();
        zu.push(0);
        let mut v = Vec::new();
        v.extend_from_slice(&s[prefix..]);
        v.extend_from_slice(&t[n - suffix..]);
        let mut zv = v.z_algorithm();
        zv.push(0);
        for i in 1..=prefix.min(suffix) {
            if sh.hash(prefix - i..prefix) == st.hash(n - suffix..n - suffix + i) {
                let left = zu[n - suffix + i];
                let right = zv[n - prefix + i];
                ans += (left + 1) * (right + 1) - 1;
            }
        }
        if prefix != 0 {
            let mut u = Vec::new();
            u.extend_from_slice(&s[..prefix - 1]);
            u.push(0);
            u.extend_from_slice(&t);
            u.push(1);
            u.extend_from_slice(&t[..n - suffix - 1]);
            u.push(2);
            u.extend_from_slice(&t[n - suffix..]);
            u.push(3);
            let sa = SA::new(&u);
            let mut mem = Memoization1d::new(sa.state_count(), |mem, i| -> [usize; 4] {
                let mut res = [0; 4];
                for (x, j) in sa.state_edges(i) {
                    if x < 4 {
                        res[x as usize] += 1;
                    } else {
                        let call = mem.call(j);
                        for k in 0..4 {
                            res[k] += call[k];
                        }
                    }
                }
                res
            });
            for i in sa.order.copy_iter() {
                if i == 0 {
                    continue;
                }
                let [a, b, c, d] = mem.call(i);
                if a != 0 && b != 0 && b != c + d {
                    let w = sa.state_len(i) - sa.state_len(sa.state_link(i).unwrap());
                    ans += a * (b - c - d) * w as usize;
                }
            }
        }
        if suffix != 0 {
            let mut u = Vec::new();
            u.extend_from_slice(&s[n - suffix + 1..]);
            u.push(0);
            u.extend_from_slice(&t);
            u.push(1);
            u.extend_from_slice(&t[..prefix]);
            u.push(2);
            u.extend_from_slice(&t[prefix + 1..]);
            u.push(3);
            let sa = SA::new(&u);
            let mut mem = Memoization1d::new(sa.state_count(), |mem, i| -> [usize; 4] {
                let mut res = [0; 4];
                for (x, j) in sa.state_edges(i) {
                    if x < 4 {
                        res[x as usize] += 1;
                    } else {
                        let call = mem.call(j);
                        for k in 0..4 {
                            res[k] += call[k];
                        }
                    }
                }
                res
            });
            for i in sa.order.copy_iter() {
                if i == 0 {
                    continue;
                }

                let [a, b, c, d] = mem.call(i);
                if b != 0 && a != 0 && b != c + d {
                    let w = sa.state_len(i) - sa.state_len(sa.state_link(i).unwrap());
                    ans += a * (b - c - d) * w as usize;
                }
            }
        }
    }
    if prefix != 0 && suffix != 0 {
        let mut u = Vec::new();
        u.extend_from_slice(&s);
        u.push(0);
        u.extend_from_slice(&s[..n - suffix - 1]);
        u.push(1);
        u.extend_from_slice(&s[prefix + 1..]);
        u.push(4);
        u.extend_from_slice(&t);
        u.push(2);
        u.extend_from_slice(&t[..n - suffix - 1]);
        u.push(3);
        u.extend_from_slice(&t[prefix + 1..]);
        u.push(5);
        let sa = SA::new(&u);
        let mut mem = Memoization1d::new(sa.state_count(), |mem, i| -> [usize; 6] {
            let mut ret = [0; 6];
            for (x, j) in sa.state_edges(i) {
                if x < 6 {
                    ret[x as usize] += 1;
                } else {
                    let call = mem.call(j);
                    for k in 0..6 {
                        ret[k] += call[k];
                    }
                }
            }
            ret
        });
        for i in sa.order.copy_iter() {
            if i == 0 {
                continue;
            }

            let [a, b, c, d, e, f] = mem.call(i);
            let w = sa.state_len(i) - sa.state_len(sa.state_link(i).unwrap());
            ans -= (a.saturating_sub(b + e)) * (c.saturating_sub(d + f)) * w as usize;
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

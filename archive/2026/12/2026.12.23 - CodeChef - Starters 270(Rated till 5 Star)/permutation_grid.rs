use algo_lib::collections::segment_tree::{SegmentTree, SegmentTreeNode};
use algo_lib::collections::slice_ext::bounds::Bounds;
use algo_lib::collections::slice_ext::permutation::Permutation;
use algo_lib::collections::vec_ext::inc_dec::IncDec;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let q = input.read_size();
    let p = input.read_size_vec(n).dec();

    let mut d = Vec::new();
    d.push(0);
    for i in 1..n {
        if p[i] + 1 != p[i - 1] {
            d.push(i);
        }
    }
    d.push(n);

    #[derive(Clone)]
    struct Node {
        min: usize,
        max: usize,
        good: bool,
    }
    impl Default for Node {
        fn default() -> Self {
            Self {
                min: usize::MAX,
                max: 0,
                good: true,
            }
        }
    }
    impl SegmentTreeNode for Node {
        fn update(&mut self, left_val: &Self, right_val: &Self) {
            self.min = left_val.min.min(right_val.min);
            self.max = left_val.max.max(right_val.max);
            self.good = left_val.good && right_val.good;
        }
    }
    let mut rows = SegmentTree::with_gen(n, |i| Node {
        min: p[i],
        max: p[i],
        good: if i + 1 < n {
            p[i] <= p[i + 1] + 1
        } else {
            false
        },
    });
    let qq = p.inv();
    let mut cols = SegmentTree::with_gen(n, |i| Node {
        min: qq[i],
        max: qq[i],
        good: if i + 1 < n {
            qq[i] <= qq[i + 1] + 1
        } else {
            false
        },
    });

    for _ in 0..q {
        let x = input.read_size() - 1;
        let y = input.read_size() - 1;
        let z = input.read_size() - 1;
        let w = input.read_size() - 1;

        let mut ans = 0;
        let pos = d.upper_bound(&x) - 1;
        let x_from = d[pos];
        let y_to = p[x_from];
        let len = d[pos + 1] - d[pos] - 1;
        let x_to = x_from + len;
        let y_from = y_to - len;
        if x >= x_from && y >= y_from && x + y <= x_to + y_from && z + w >= x_to + y_from {
            ans += 1;
        }
        let pos2 = d.upper_bound(&z) - 1;
        if pos != pos2 || ans == 0 {
            let x_from = d[pos2];
            let y_to = p[x_from];
            let len = d[pos2 + 1] - d[pos2] - 1;
            let x_to = x_from + len;
            let y_from = y_to - len;
            if z <= x_to && w <= y_to && z + w >= x_to + y_from && x + y <= x_to + y_from {
                ans += 1;
            }
        }
        if ans == 0 {
            if z - x <= w - y {
                let node = rows.query(x..=z);
                if node.min >= y && node.max <= w && rows.query(x..z).good {
                    ans += 1;
                }
            } else {
                let node = cols.query(y..=w);
                if node.min >= x && node.max <= z && cols.query(y..w).good {
                    ans += 1;
                }
            }
        }
        out.print_line(ans);
    }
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

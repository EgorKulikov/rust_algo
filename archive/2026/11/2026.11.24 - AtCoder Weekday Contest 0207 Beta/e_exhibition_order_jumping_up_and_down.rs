use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::collections::payload::{OrdPayload, Payload};
use algo_lib::collections::treap::treap::Tree;
use algo_lib::io::input::Input;
use algo_lib::io::output::BoolOutput;
use algo_lib::io::output::Output;
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let l = input.read_int();
    let r = input.read_int();
    let ab = input.read_vec::<(i32, i64)>(n);

    struct Node {
        key: i32,
        val: i64,
        max_val: i64,
    }

    impl Payload for Node {
        const NEED_UPDATE: bool = true;

        fn update(&mut self, left: Option<&Self>, right: Option<&Self>) {
            self.max_val = self.val;
            if let Some(left) = left {
                self.max_val.maxim(left.max_val);
            }
            if let Some(right) = right {
                self.max_val.maxim(right.max_val);
            }
        }
    }

    impl OrdPayload for Node {
        type Key = i32;

        fn key(&self) -> &Self::Key {
            &self.key
        }

        fn union(a: Self, b: Self) -> Self {
            Node {
                key: a.key,
                val: a.val.max(b.val),
                max_val: a.max_val.max(b.max_val),
            }
        }
    }

    let mut up = Tree::<Node>::new();
    let mut down = Tree::<Node>::new();
    for i in 0..n {
        let (a, b) = ab[i];

        let n_down = (up
            .range(&(a - r)..=&(a - l))
            .payload()
            .map_or(0, |x| x.max_val)
            + b)
            .max(0);
        let n_up = (down
            .range(&(a + l)..=&(a + r))
            .payload()
            .map_or(0, |x| x.max_val)
            + b)
            .max(0);
        up = Tree::union(
            up,
            Tree::single(Node {
                key: a,
                val: n_up,
                max_val: n_up,
            }),
        );
        down = Tree::union(
            down,
            Tree::single(Node {
                key: a,
                val: n_down,
                max_val: n_down,
            }),
        );
    }
    out.print_line(
        up.payload()
            .unwrap()
            .max_val
            .max(down.payload().unwrap().max_val),
    );
}

pub static TEST_TYPE: TestType = TestType::Single;
pub static TASK_TYPE: TaskType = TaskType::Classic;

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    eprint!("\x1B[33m\x1B[03m");
    let mut pre_calc = ();
    output.set_bool_output(BoolOutput::YesNo);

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

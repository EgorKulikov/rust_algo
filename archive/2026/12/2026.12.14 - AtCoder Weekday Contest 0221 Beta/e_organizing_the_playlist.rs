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
    let d = input.read_int();
    let w = input.read_int_vec(n);

    struct Node {
        val: i32,
        qty: usize,
        max_qty: usize,
    }
    impl Payload for Node {
        const NEED_UPDATE: bool = true;
        fn update(&mut self, left: Option<&Self>, right: Option<&Self>) {
            self.max_qty = self.qty;
            if let Some(left) = left {
                self.max_qty.maxim(left.max_qty);
            }
            if let Some(right) = right {
                self.max_qty.maxim(right.max_qty);
            }
        }
    }
    impl OrdPayload for Node {
        type Key = i32;

        fn key(&self) -> &Self::Key {
            &self.val
        }

        fn union(a: Self, b: Self) -> Self {
            Node {
                val: a.val,
                qty: a.qty.max(b.qty),
                max_qty: a.max_qty.max(b.max_qty),
            }
        }
    }

    let mut set = Tree::<Node>::new();
    for i in 0..n {
        let val = set
            .range(&(w[i] - d)..=&(w[i] + d))
            .payload()
            .map_or(0, |node| node.max_qty);
        set = Tree::union(
            set,
            Tree::single(Node {
                val: w[i],
                qty: 1 + val,
                max_qty: 1 + val,
            }),
        );
    }
    out.print_line(n - set.payload().unwrap().max_qty);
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

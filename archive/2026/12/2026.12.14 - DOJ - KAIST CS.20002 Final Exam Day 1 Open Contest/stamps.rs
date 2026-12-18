use algo_lib::geometry::point::Point;
use algo_lib::io::input::Input;
use algo_lib::io::output::{BoolOutput, Output};
use algo_lib::misc::test_type::TaskType;
use algo_lib::misc::test_type::TestType;
use algo_lib::numbers::gcd::gcd;
use algo_lib::string::slicelike::chain;
use algo_lib::string::string_algorithms::z_algorithm::ZAlgorithm;

type PreCalc = ();

fn solve(input: &mut Input, out: &mut Output, _test_case: usize, _data: &mut PreCalc) {
    let n = input.read_size();
    let xy = input.read_vec::<Point<i128>>(n);
    let uv = input.read_vec::<Point<i128>>(n);

    #[derive(Eq, PartialEq, Debug)]
    enum Element {
        Dist(i128),
        Angle((i128, i128)),
    }
    fn encode(p: &[Point<i128>]) -> Vec<Element> {
        let n = p.len();
        let mut res = Vec::with_capacity(2 * n);
        for i in 0..n {
            let next = (i + 1) % n;
            res.push(Element::Dist(p[i].square_dist_point(p[next])));
            let (a, b) = (p[next].y - p[i].y, p[next].x - p[i].x);
            let p1 = (next + 1) % n;
            let (c, d) = (p[p1].y - p[next].y, p[p1].x - p[next].x);
            let mut p = a * d - b * c;
            let mut q = a * c + b * d;
            let g = gcd(p.abs(), q.abs());
            p /= g;
            q /= g;
            res.push(Element::Angle((p, q)));
        }
        res
    }
    let p1 = encode(&xy);
    let p2 = encode(&uv);
    let z1 = chain(&p1, &p2).z_algorithm();
    let z2 = chain(&p2, &p1).z_algorithm();
    if z1[n * 2] == n * 2 {
        out.print_line(true);
        return;
    }
    for i in 1..n {
        if z1[n * 2 + i * 2] == n * 2 - 2 * i && z2[n * 4 - 2 * i] == 2 * i {
            out.print_line(true);
            return;
        }
    }
    out.print_line(false);
}

pub static TEST_TYPE: TestType = TestType::MultiNumber;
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

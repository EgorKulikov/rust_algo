// The stress set of j_jingjiang_s_currents: prints a test. Stress Test starts it with the number of the test, 1, 2,
// 3, ..., and runs the solution on what it printed until a test fails; that test is then kept with
// the tests of the task. The answers come from j_jingjiang_s_currents_brute.rs, if the task has one; without it a
// test fails if the solution crashes, runs out of time, or its checker says so.
#![allow(unused_variables, unused_mut, unused_imports)]

use algo_lib::collections::dsu::DSU;
use algo_lib::io::output::Output;
use algo_lib::misc::random::Random;
use algo_lib::misc::random::RandomTrait;

fn main() {
    let number: u64 = std::env::args()
        .nth(1)
        .map_or(1, |number| number.parse().unwrap());
    let mut r = Random::new_with_seed(number);
    let mut out = Output::stdout();
    // let n = random.gen_range(1..=10);
    // out.print_line(n);
    loop {
        let n = r.gen_range(1..=5);
        let mut edges = Vec::new();
        let mut dsu = DSU::new(n);
        for i in 0..n {
            for j in 0..i {
                if r.gen_range(0..3) > 0 {
                    continue;
                }
                dsu.union(i, j);
                edges.push((i + 1, j + 1, r.gen_range(0..2), r.gen_range(0..2)));
            }
        }
        if dsu.set_count() == 1 {
            out.print_line((n, edges.len()));
            out.print_per_line(&edges);
            break;
        }
    }
    out.flush();
}

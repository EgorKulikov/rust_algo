#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_imports)]

use algo_lib::collections::min_max::MinimMaxim;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::random::{Random, RandomTrait};
use algo_lib::numbers::num_traits::bit_ops::BitOps;
use tester::test_set::GeneratedTestSet;

/// The stress set of the task: tests are generated one after another until the solution fails on
/// one, and that one is kept with the tests of the task.
pub(crate) struct StressTest;

impl GeneratedTestSet for StressTest {
    type TestId = usize;

    fn tests(&self) -> impl Iterator<Item = Self::TestId> {
        1..
    }

    /// Prints the test.
    fn input(&self, test: &Self::TestId, out: &mut Output) {
        let mut r = Random::new();

        let n = r.gen_range(1..=5);
        out.print_line(n);
        for _ in 0..n {
            out.print_line((r.gen_range(1..=10), r.gen_range(1..=10)));
        }
    }

    /// Prints the answer to the test and returns true; returns false when there is no answer to
    /// compare with, and only crashes and the checker count.
    fn output(&self, test: &Self::TestId, input: &mut Input, out: &mut Output) -> bool {
        let n = input.read_size();
        let ab = input.read_long_pair_vec(n);

        let mut ans = None;
        for i in usize::iter_all(n) {
            let mut a = 0;
            let mut b = 0;
            for j in 0..n {
                if i.is_set(j) {
                    b += ab[j].1;
                } else {
                    a += ab[j].0;
                }
            }
            ans.minim(a.max(b));
        }
        out.print_line(ans);
        true
    }
}

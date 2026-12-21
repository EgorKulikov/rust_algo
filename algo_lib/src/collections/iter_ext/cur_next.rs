use crate::zip;
use std::iter::once;

pub fn cur_next(n: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..n).zip((1..n).chain(once(0)))
}

pub fn prev_cur_next(n: usize) -> impl Iterator<Item = (usize, usize, usize)> {
    let last = n.saturating_sub(1);
    zip!(once(last).chain(0..last), 0..n, (1..n).chain(once(0)))
}

#[macro_export]
macro_rules! zip {
    (@closure $p:pat => $tup:expr) => {
        |$p| $tup
    };

    (@closure $p:pat => ( $($tup:tt)* ) , $_iter:expr $( , $tail:expr )*) => {
        zip!(@closure ($p, b) => ( $($tup)*, b ) $( , $tail )*)
    };

    ($first:expr $(,)*) => {
        std::iter::IntoIterator::into_iter($first)
    };

    // binary
    ($first:expr, $second:expr $(,)*) => {
        zip!($first).zip($second)
    };

    // n-ary where n > 2
    ( $first:expr $( , $rest:expr )* $(,)* ) => {
        zip!($first)
            $(
                .zip($rest)
            )*
            .map(
                zip!(@closure a => (a) $( , $rest )*)
            )
    };
}

#[cfg(test)]
mod test {
    use super::prev_cur_next;

    #[test]
    fn prev_cur_next_empty() {
        assert_eq!(prev_cur_next(0).next(), None);
    }

    #[test]
    fn prev_cur_next_singleton() {
        assert_eq!(prev_cur_next(1).collect::<Vec<_>>(), [(0, 0, 0)]);
    }

    #[test]
    fn prev_cur_next_wraps() {
        assert_eq!(
            prev_cur_next(3).collect::<Vec<_>>(),
            [(2, 0, 1), (0, 1, 2), (1, 2, 0)]
        );
    }
}

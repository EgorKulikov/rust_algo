use algo_lib::collections::array_map::ArrayMap;
use algo_lib::collections::fenwick::FenwickTree;
use algo_lib::collections::iter_ext::cur_next::{cur_next, prev_cur_next};
use algo_lib::collections::iter_ext::interleave::interleave;
use algo_lib::collections::multi_set::MultiTreeSet;
use algo_lib::collections::treap::multi_treap_set::MultiTreapSet;
use algo_lib::collections::wavelet_matrix::WaveletMatrix;

#[test]
fn array_map_over_full_signed_span() {
    let arr = ArrayMap::with_gen(-100i8..=100, |i| i);
    assert_eq!(arr.len(), 201);
    assert_eq!((arr[-100], arr[0], arr[100]), (-100, 0, 100));
}

#[test]
fn multi_treap_set_inserting_zero_copies() {
    let mut reference = MultiTreeSet::new();
    reference.insert_few(7, 0);
    let mut set = MultiTreapSet::new();
    set.insert_few(7, 0);
    assert_eq!(
        (
            set.len(),
            set.distinct(),
            set.is_empty(),
            set.contains(&7),
            set.first().copied(),
        ),
        (
            reference.len(),
            reference.distinct(),
            reference.is_empty(),
            reference.contains(&7),
            reference.first().copied(),
        )
    );
}

#[test]
fn prev_cur_next_of_an_empty_cycle() {
    assert_eq!(prev_cur_next(0).count(), cur_next(0).count());
}

#[test]
#[ignore = "contract decision: keep the longer iterator's remainder"]
fn interleave_keeps_remainder() {
    assert_eq!(
        interleave([1, 3, 5].into_iter(), [2].into_iter()).collect::<Vec<_>>(),
        [1, 2, 3, 5],
    );
}

#[test]
#[ignore = "contract decision: clip oversized inclusive end bounds"]
fn wavelet_matrix_clips_inclusive_max_end() {
    let values = [6, 2, 6];
    let expected = values.iter().filter(|&&value| value == 6).count();
    let matrix = WaveletMatrix::new(&values);
    assert_eq!(matrix.frequency(..=20, 6), expected);
    assert_eq!(matrix.frequency(..=usize::MAX, 6), expected);
}

#[test]
#[ignore = "contract decision: clip oversized inclusive end bounds"]
fn fenwick_tree_clips_inclusive_max_end() {
    let values = [6i32, 2, 6];
    let expected = values.iter().sum::<i32>();
    let tree = FenwickTree::from(&values[..]);
    assert_eq!(tree.get(..=20), expected);
    assert_eq!(tree.get(..=usize::MAX), expected);
}

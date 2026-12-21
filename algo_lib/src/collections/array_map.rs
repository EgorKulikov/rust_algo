use crate::collections::vec_ext::gen_vec::VecGen;
use crate::numbers::num_traits::algebra::{AdditionMonoidWithSub, One};
use std::fmt::Debug;
use std::ops::{Deref, Index, IndexMut, RangeBounds};

/// A vector indexed by a contiguous range of keys.
///
/// Both range bounds must be specified. The first key `first` is the start
/// bound if included and `start + 1` if excluded. That addition must fit in
/// `I`. The difference `end - first` must be nonnegative and fit in `I` even
/// when the end is excluded. The range length must fit in `usize`.
///
/// Indexing requires a key in the range. The offset `key - first` must fit in
/// `I` for both reads and writes.
///
/// For `-100..=100`, use a key type such as `i16` because the offset `200`
/// exceeds `i8::MAX`.
#[derive(Clone)]
pub struct ArrayMap<I, T> {
    data: Vec<T>,
    base: I,
}

/// Start of `range` and the number of indices it covers. Both ends must be
/// bounded; an inclusive end `a..=b` and an exclusive one `a..b` are accepted.
fn decode_range<I: Copy + AdditionMonoidWithSub + One>(range: impl RangeBounds<I>) -> (I, usize)
where
    usize: TryFrom<I>,
{
    let from = match range.start_bound() {
        std::ops::Bound::Included(&x) => x,
        std::ops::Bound::Excluded(&x) => x + I::one(),
        std::ops::Bound::Unbounded => panic!("ArrayMap needs a bounded start"),
    };
    let (to, add) = match range.end_bound() {
        std::ops::Bound::Included(&x) => (x, 1),
        std::ops::Bound::Excluded(&x) => (x, 0),
        std::ops::Bound::Unbounded => panic!("ArrayMap needs a bounded end"),
    };
    let size = usize::try_from(to - from)
        .ok()
        .expect("ArrayMap range is empty or too large")
        + add;
    (from, size)
}

impl<T: Default, I: Copy + AdditionMonoidWithSub + One + TryFrom<usize> + Debug> ArrayMap<I, T>
where
    usize: TryFrom<I>,
{
    pub fn new(range: impl RangeBounds<I>) -> Self {
        Self::with_gen(range, |_| T::default())
    }
}

impl<T, I: Copy + AdditionMonoidWithSub + One + TryFrom<usize>> ArrayMap<I, T>
where
    usize: TryFrom<I>,
{
    pub fn with_gen(range: impl RangeBounds<I>, mut f: impl FnMut(I) -> T) -> Self {
        let (from, size) = decode_range(range);
        Self {
            data: Vec::with_gen(size, |i| f(from + I::try_from(i).ok().unwrap())),
            base: from,
        }
    }
}

impl<T, I> AsRef<[T]> for ArrayMap<I, T> {
    fn as_ref(&self) -> &[T] {
        &self.data
    }
}

impl<T, I> Deref for ArrayMap<I, T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T, I: Copy + AdditionMonoidWithSub + One + TryFrom<usize>> Index<I> for ArrayMap<I, T>
where
    usize: TryFrom<I>,
{
    type Output = T;

    fn index(&self, index: I) -> &Self::Output {
        let i = usize::try_from(index - self.base)
            .ok()
            .expect("Index out of bounds");
        &self.data[i]
    }
}

impl<T, I: Copy + AdditionMonoidWithSub + One + TryFrom<usize>> IndexMut<I> for ArrayMap<I, T>
where
    usize: TryFrom<I>,
{
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        let i = usize::try_from(index - self.base)
            .ok()
            .expect("Index out of bounds");
        &mut self.data[i]
    }
}

pub trait IntoArrayMap {
    type T;

    /// Converts to an [`ArrayMap`] with the given key range.
    ///
    /// For a vector, the range length must match the vector length.
    fn into_array_map<I: Copy + AdditionMonoidWithSub + One + TryFrom<usize>>(
        self,
        range: impl RangeBounds<I>,
    ) -> ArrayMap<I, Self::T>
    where
        usize: TryFrom<I>;
}

impl<T> IntoArrayMap for Vec<T> {
    type T = T;

    fn into_array_map<I: Copy + AdditionMonoidWithSub + One + TryFrom<usize>>(
        self,
        range: impl RangeBounds<I>,
    ) -> ArrayMap<I, Self::T>
    where
        usize: TryFrom<I>,
    {
        let (from, size) = decode_range(range);
        assert_eq!(
            size,
            self.len(),
            "range covers {} elements but the vector has {}",
            size,
            self.len()
        );
        ArrayMap {
            base: from,
            data: self,
        }
    }
}

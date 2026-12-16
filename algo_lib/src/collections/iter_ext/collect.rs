/// `iter.collect_vec()` for `iter.collect::<Vec<_>>()`: shorter, and the type is in the name,
/// which matters when there is no completion to show it.
pub trait IterCollect<T>: Iterator<Item = T> + Sized {
    fn collect_vec(self) -> Vec<T> {
        self.collect()
    }
}

impl<T, I: Iterator<Item = T> + Sized> IterCollect<T> for I {}

#[cfg(test)]
mod test {
    use super::IterCollect;

    #[test]
    fn collects_into_a_vec() {
        assert_eq!((1..4).collect_vec(), vec![1, 2, 3]);
        assert_eq!([3, 1, 2].iter().map(|x| x * 2).collect_vec(), vec![6, 2, 4]);
        let empty: Vec<u8> = std::iter::empty().collect_vec();
        assert!(empty.is_empty());
    }
}

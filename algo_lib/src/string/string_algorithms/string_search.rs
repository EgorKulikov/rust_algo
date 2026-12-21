use crate::string::slicelike::chain;
use crate::string::string_algorithms::z_algorithm::ZAlgorithm;

pub trait StringSearch {
    /// Returns the first match's zero-based index in slice elements, or `None`.
    /// An empty pattern always matches at index 0.
    fn index_of(&self, pattern: &Self) -> Option<usize>;
    /// Returns whether the pattern occurs in the slice. An empty pattern always matches.
    fn str_contains(&self, pattern: &Self) -> bool {
        self.index_of(pattern).is_some()
    }
    /// Returns the zero-based start indices of all matches in slice elements, including overlaps.
    /// An empty pattern matches every boundary, including the end of the slice.
    fn all_matches(&self, pattern: &Self) -> Vec<usize>;
}

impl<T: PartialEq + Sized> StringSearch for [T] {
    fn index_of(&self, pattern: &Self) -> Option<usize> {
        if pattern.is_empty() {
            return Some(0);
        }
        chain(pattern, self)
            .z_algorithm()
            .into_iter()
            .skip(pattern.len())
            .position(|x| x >= pattern.len())
    }

    fn all_matches(&self, pattern: &Self) -> Vec<usize> {
        if pattern.is_empty() {
            return (0..=self.len()).collect();
        }
        chain(pattern, self)
            .z_algorithm()
            .into_iter()
            .skip(pattern.len())
            .enumerate()
            .filter(|&(_, x)| x >= pattern.len())
            .map(|(i, _)| i)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::StringSearch;

    #[test]
    fn empty_pattern_in_empty_text() {
        assert_eq!(b"".index_of(b""), Some(0));
        assert!(b"".str_contains(b""));
        assert_eq!(b"".all_matches(b""), vec![0]);
    }

    #[test]
    fn empty_pattern_in_nonempty_text() {
        assert_eq!(b"abc".index_of(b""), Some(0));
        assert!(b"abc".str_contains(b""));
        assert_eq!(b"abc".all_matches(b""), vec![0, 1, 2, 3]);

        let text = [1000u16, 2000];
        assert_eq!(text.index_of(&[]), Some(0));
        assert!(text.str_contains(&[]));
        assert_eq!(text.all_matches(&[]), vec![0, 1, 2]);
    }

    #[test]
    fn nonempty_pattern_search() {
        for (text, pattern, expected) in [
            (b"baaa".as_slice(), b"aa".as_slice(), vec![1, 2]),
            (b"a".as_slice(), b"baa".as_slice(), vec![]),
            (b"".as_slice(), b"a".as_slice(), vec![]),
            (b"aaa".as_slice(), b"b".as_slice(), vec![]),
        ] {
            assert_eq!(text.index_of(pattern), expected.first().copied());
            assert_eq!(text.str_contains(pattern), !expected.is_empty());
            assert_eq!(text.all_matches(pattern), expected);
        }
    }
}

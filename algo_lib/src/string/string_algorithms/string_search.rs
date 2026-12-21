use crate::string::slicelike::chain;
use crate::string::string_algorithms::prefix_function::PrefixFunction;
use crate::string::string_algorithms::z_algorithm::ZAlgorithm;

pub trait StringSearch {
    /// Returns the first match's zero-based index in slice elements, or `None`.
    /// An empty pattern always matches at index 0.
    /// Takes O(n + m) time and O(m) extra space for text length n and pattern
    /// length m, stopping the search as soon as the first match is found.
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
        if pattern.len() > self.len() {
            return None;
        }
        let prefix = pattern.prefix_function();
        let mut matched = 0;
        for (i, element) in self.iter().enumerate() {
            while matched > 0 && element != &pattern[matched] {
                matched = prefix[matched - 1];
            }
            if element == &pattern[matched] {
                matched += 1;
                if matched == pattern.len() {
                    return Some(i + 1 - matched);
                }
            }
        }
        None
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
    use std::cell::Cell;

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

    #[test]
    fn repeated_prefix_search() {
        for (text, pattern, expected) in [
            (
                b"abababacababac".as_slice(),
                b"ababac".as_slice(),
                vec![2, 8],
            ),
            (b"aaaaabaaaaaac".as_slice(), b"aaaaac".as_slice(), vec![7]),
            (b"abababababa".as_slice(), b"ababac".as_slice(), vec![]),
        ] {
            assert_eq!(text.index_of(pattern), expected.first().copied());
            assert_eq!(text.str_contains(pattern), !expected.is_empty());
            assert_eq!(text.all_matches(pattern), expected);
        }
    }

    #[test]
    fn first_match_against_naive_search() {
        let words: Vec<Vec<u8>> = (0..=6)
            .flat_map(|len| {
                (0..1 << len).map(move |mask| (0..len).map(|i| (mask >> i & 1) as u8).collect())
            })
            .collect();
        for text in &words {
            for pattern in &words {
                let expected = if pattern.is_empty() {
                    Some(0)
                } else {
                    text.windows(pattern.len())
                        .position(|window| window == pattern)
                };
                assert_eq!(
                    text.index_of(pattern),
                    expected,
                    "text={text:?}, pattern={pattern:?}"
                );
                assert_eq!(text.str_contains(pattern), expected.is_some());
            }
        }
    }

    #[test]
    fn first_match_stops_early_for_non_copy_elements() {
        struct Counted<'a> {
            value: u8,
            comparisons: &'a Cell<usize>,
        }

        impl PartialEq for Counted<'_> {
            fn eq(&self, other: &Self) -> bool {
                self.comparisons.set(self.comparisons.get() + 1);
                self.value == other.value
            }
        }

        let comparisons = Cell::new(0);
        let counted = |value| Counted {
            value,
            comparisons: &comparisons,
        };
        let pattern: Vec<_> = b"ababac".iter().copied().map(counted).collect();
        let text: Vec<_> = b"ababac"
            .iter()
            .copied()
            .chain((0..10_000).map(|_| b'a'))
            .map(counted)
            .collect();

        assert_eq!(text.index_of(&pattern), Some(0));
        assert!(comparisons.get() <= 8 * pattern.len());

        comparisons.set(0);
        assert_eq!(pattern.index_of(&text), None);
        assert_eq!(comparisons.get(), 0);
    }
}

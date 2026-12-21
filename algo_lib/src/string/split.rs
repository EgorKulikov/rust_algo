use crate::string::string_algorithms::prefix_function::PrefixFunction;
use std::iter::once;

pub trait StrSplit {
    /// Splits at non-overlapping occurrences of `pattern` from left to right,
    /// preserving empty fields. An empty pattern yields a leading empty slice
    /// followed by one slice per byte.
    ///
    /// Takes O(n + m) time and O(m) extra space beyond the returned vector for
    /// input length n and pattern length m. A one-byte pattern uses O(1) extra space.
    fn str_split(&self, pattern: &[u8]) -> Vec<&[u8]>;
}

impl StrSplit for [u8] {
    fn str_split(&self, pattern: &[u8]) -> Vec<&[u8]> {
        if pattern.is_empty() {
            return once(&self[..0]).chain(self.chunks(1)).collect();
        }
        if pattern.len() > self.len() {
            return vec![self];
        }
        if let [delimiter] = pattern {
            return self.split(|byte| byte == delimiter).collect();
        }

        let prefix = pattern.prefix_function();
        let mut parts = Vec::new();
        let mut start = 0;
        let mut matched = 0;
        for (i, &byte) in self.iter().enumerate() {
            while matched > 0 && byte != pattern[matched] {
                matched = prefix[matched - 1];
            }
            if byte == pattern[matched] {
                matched += 1;
                if matched == pattern.len() {
                    let end = i + 1;
                    parts.push(&self[start..end - matched]);
                    start = end;
                    matched = 0;
                }
            }
        }
        parts.push(&self[start..]);
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::StrSplit;

    fn reference(s: &str, pattern: &str) -> Vec<Vec<u8>> {
        s.split(pattern).map(|x| x.as_bytes().to_vec()).collect()
    }

    #[test]
    fn overlapping_occurrences() {
        let s: &[u8] = b"aaa";
        assert_eq!(s.str_split(b"aa"), vec![&b""[..], &b"a"[..]]);
    }

    #[test]
    fn empty_delimiter() {
        assert_eq!(b"abc".str_split(b""), [b"".as_slice(), b"a", b"b", b"c"]);
        assert_eq!(b"".str_split(b""), [b"".as_slice()]);
    }

    #[test]
    fn repeated_prefixes() {
        assert_eq!(
            b"abababacababacaba".str_split(b"ababac"),
            [b"ab".as_slice(), b"", b"aba"]
        );
    }

    #[test]
    fn empty_fields() {
        assert_eq!(
            b"::a::::b::".str_split(b"::"),
            [b"".as_slice(), b"a", b"", b"b", b""]
        );
    }

    #[test]
    fn arbitrary_bytes() {
        let text = b"\xff\0\x80\0\xff";
        assert_eq!(
            text.str_split(b"\0"),
            [b"\xff".as_slice(), b"\x80", b"\xff"]
        );
        assert_eq!(text.str_split(b"\0\xff"), [b"\xff\0\x80".as_slice(), b""]);
    }

    #[test]
    fn matches_std_split() {
        for s in ["", "a", "abab", "aaaa", "xaaxaaax", "abcabca", "aabaabaa"] {
            for pattern in ["a", "aa", "ab", "aba", "abc", "x"] {
                let got: Vec<Vec<u8>> = s
                    .as_bytes()
                    .str_split(pattern.as_bytes())
                    .into_iter()
                    .map(|x| x.to_vec())
                    .collect();
                assert_eq!(got, reference(s, pattern), "{:?} by {:?}", s, pattern);
            }
        }
    }
}

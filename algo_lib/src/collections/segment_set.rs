//! Set of points of an ordered type stored as sorted, disjoint, non-touching
//! half-open segments `(a, b)` meaning `a..b`. Union merges overlapping and
//! adjacent segments, so `(a, b)` and `(b, c)` become `(a, c)`.

use std::iter::FromIterator;
use std::iter::Sum;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Deref, Sub};

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct SegmentSet<T> {
    segments: Vec<(T, T)>,
}

impl<T> Default for SegmentSet<T> {
    fn default() -> Self {
        Self {
            segments: Vec::new(),
        }
    }
}

impl<T: Ord + Clone> SegmentSet<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds the set from arbitrary segments: empty ones (`a >= b`) are
    /// dropped, overlapping and adjacent ones merged.
    pub fn from_segments(mut segments: Vec<(T, T)>) -> Self {
        segments.retain(|(a, b)| a < b);
        segments.sort_unstable();
        Self {
            segments: Self::merge_sorted(segments),
        }
    }

    /// Merges a list of non-empty segments sorted by start into disjoint,
    /// non-touching ones.
    fn merge_sorted(sorted: Vec<(T, T)>) -> Vec<(T, T)> {
        let mut res: Vec<(T, T)> = Vec::with_capacity(sorted.len());
        for (a, b) in sorted {
            match res.last_mut() {
                Some(last) if a <= last.1 => {
                    if b > last.1 {
                        last.1 = b;
                    }
                }
                _ => res.push((a, b)),
            }
        }
        res
    }

    /// Number of segments.
    pub fn len(&self) -> usize {
        self.segments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Sum of the segment lengths `b - a`.
    pub fn total_len(&self) -> T
    where
        T: Sub<Output = T> + Sum,
    {
        self.segments
            .iter()
            .map(|(a, b)| b.clone() - a.clone())
            .sum()
    }

    pub fn contains(&self, x: &T) -> bool {
        let idx = self.segments.partition_point(|(a, _)| a <= x);
        idx > 0 && self.segments[idx - 1].1 > *x
    }

    pub fn into_vec(self) -> Vec<(T, T)> {
        self.segments
    }

    /// Adds one segment, merging it with everything it overlaps or touches.
    /// Linear in the number of segments after the insertion point.
    pub fn insert(&mut self, (a, b): (T, T)) {
        if a >= b {
            return;
        }
        // segments entirely before `a` that do not touch it
        let lo = self.segments.partition_point(|(_, end)| *end < a);
        // first segment entirely after `b` that does not touch it
        let hi = lo + self.segments[lo..].partition_point(|(start, _)| *start <= b);
        let mut merged = (a, b);
        if lo < hi {
            if self.segments[lo].0 < merged.0 {
                merged.0 = self.segments[lo].0.clone();
            }
            if self.segments[hi - 1].1 > merged.1 {
                merged.1 = self.segments[hi - 1].1.clone();
            }
        }
        self.segments.splice(lo..hi, Some(merged));
    }

    /// Union of the two sets; adjacent segments are merged.
    pub fn union(&self, other: &Self) -> Self {
        let (a, b) = (&self.segments, &other.segments);
        let mut all = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            if j == b.len() || (i < a.len() && a[i] <= b[j]) {
                all.push(a[i].clone());
                i += 1;
            } else {
                all.push(b[j].clone());
                j += 1;
            }
        }
        Self {
            segments: Self::merge_sorted(all),
        }
    }

    pub fn intersection(&self, other: &Self) -> Self {
        let (a, b) = (&self.segments, &other.segments);
        let mut res = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            let start = (&a[i].0).max(&b[j].0);
            let end = (&a[i].1).min(&b[j].1);
            if start < end {
                res.push((start.clone(), end.clone()));
            }
            if a[i].1 < b[j].1 {
                i += 1;
            } else {
                j += 1;
            }
        }
        Self { segments: res }
    }
}

impl<T> Deref for SegmentSet<T> {
    type Target = [(T, T)];

    fn deref(&self) -> &Self::Target {
        &self.segments
    }
}

impl<T: Ord + Clone> From<Vec<(T, T)>> for SegmentSet<T> {
    fn from(segments: Vec<(T, T)>) -> Self {
        Self::from_segments(segments)
    }
}

impl<T: Ord + Clone> FromIterator<(T, T)> for SegmentSet<T> {
    fn from_iter<I: IntoIterator<Item = (T, T)>>(iter: I) -> Self {
        Self::from_segments(iter.into_iter().collect())
    }
}

impl<T: Ord + Clone> Extend<(T, T)> for SegmentSet<T> {
    fn extend<I: IntoIterator<Item = (T, T)>>(&mut self, iter: I) {
        *self = self.union(&iter.into_iter().collect());
    }
}

impl<T> IntoIterator for SegmentSet<T> {
    type Item = (T, T);
    type IntoIter = std::vec::IntoIter<(T, T)>;

    fn into_iter(self) -> Self::IntoIter {
        self.segments.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a SegmentSet<T> {
    type Item = &'a (T, T);
    type IntoIter = std::slice::Iter<'a, (T, T)>;

    fn into_iter(self) -> Self::IntoIter {
        self.segments.iter()
    }
}

impl<T: Ord + Clone> BitOr<&SegmentSet<T>> for &SegmentSet<T> {
    type Output = SegmentSet<T>;

    fn bitor(self, rhs: &SegmentSet<T>) -> SegmentSet<T> {
        self.union(rhs)
    }
}

impl<T: Ord + Clone> BitOr for SegmentSet<T> {
    type Output = SegmentSet<T>;

    fn bitor(self, rhs: SegmentSet<T>) -> SegmentSet<T> {
        self.union(&rhs)
    }
}

impl<T: Ord + Clone> BitOrAssign<&SegmentSet<T>> for SegmentSet<T> {
    fn bitor_assign(&mut self, rhs: &SegmentSet<T>) {
        *self = self.union(rhs);
    }
}

impl<T: Ord + Clone> BitAnd<&SegmentSet<T>> for &SegmentSet<T> {
    type Output = SegmentSet<T>;

    fn bitand(self, rhs: &SegmentSet<T>) -> SegmentSet<T> {
        self.intersection(rhs)
    }
}

impl<T: Ord + Clone> BitAnd for SegmentSet<T> {
    type Output = SegmentSet<T>;

    fn bitand(self, rhs: SegmentSet<T>) -> SegmentSet<T> {
        self.intersection(&rhs)
    }
}

impl<T: Ord + Clone> BitAndAssign<&SegmentSet<T>> for SegmentSet<T> {
    fn bitand_assign(&mut self, rhs: &SegmentSet<T>) {
        *self = self.intersection(rhs);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn set(v: &[(i64, i64)]) -> SegmentSet<i64> {
        SegmentSet::from_segments(v.to_vec())
    }

    #[test]
    fn from_segments_normalizes() {
        let s = set(&[(5, 8), (1, 3), (3, 5), (10, 9), (9, 9), (12, 16), (14, 21)]);
        assert_eq!(&*s, &[(1, 8), (12, 21)]);
        assert_eq!(s.len(), 2);
        assert_eq!(s.total_len(), 16);
        assert!(set(&[]).is_empty());
        assert!(SegmentSet::<i64>::new().is_empty());
    }

    #[test]
    fn union_merges_adjacent_and_overlapping() {
        let a = set(&[(1, 4), (10, 13), (20, 26)]);
        let b = set(&[(4, 7), (8, 12), (13, 14), (30, 32)]);
        assert_eq!(&*a.union(&b), &[(1, 7), (8, 14), (20, 26), (30, 32)]);
        assert_eq!(&*b.union(&a), &*a.union(&b));
        assert_eq!(&*(&a | &b), &*a.union(&b));
        assert_eq!(&*a.union(&set(&[])), &*a);
        let mut c = a.clone();
        c |= &b;
        assert_eq!(c, a.union(&b));
    }

    #[test]
    fn intersection() {
        let a = set(&[(1, 11), (20, 31), (40, 41)]);
        let b = set(&[(0, 3), (5, 6), (9, 23), (29, 46)]);
        assert_eq!(
            &*a.intersection(&b),
            &[(1, 3), (5, 6), (9, 11), (20, 23), (29, 31), (40, 41)]
        );
        assert_eq!(&*(b.clone() & a.clone()), &*a.intersection(&b));
        assert!(a.intersection(&set(&[(11, 20)])).is_empty());
        let mut c = a.clone();
        c &= &b;
        assert_eq!(c, a.intersection(&b));
    }

    #[test]
    fn contains_and_insert() {
        let mut s = set(&[(1, 4), (7, 10)]);
        assert!(s.contains(&1) && s.contains(&3) && s.contains(&8));
        assert!(!s.contains(&0) && !s.contains(&4) && !s.contains(&10));
        s.insert((5, 6));
        assert_eq!(&*s, &[(1, 4), (5, 6), (7, 10)]);
        s.insert((4, 5));
        assert_eq!(&*s, &[(1, 6), (7, 10)]);
        s.insert((6, 21));
        assert_eq!(&*s, &[(1, 21)]);
        s.insert((30, 30));
        assert_eq!(&*s, &[(1, 21)]);
        s.insert((-5, -4));
        assert_eq!(&*s, &[(-5, -4), (1, 21)]);
    }

    #[test]
    fn extremes_and_other_types() {
        let s = set(&[(i64::MIN, 0), (0, i64::MAX)]);
        assert_eq!(&*s, &[(i64::MIN, i64::MAX)]);
        let words: SegmentSet<&str> = vec![("b", "d"), ("d", "f"), ("x", "z"), ("a", "a")]
            .into_iter()
            .collect();
        assert_eq!(&*words, &[("b", "f"), ("x", "z")]);
        assert!(words.contains(&"c") && !words.contains(&"f"));
    }

    #[test]
    fn matches_brute_force() {
        const LO: i64 = -8;
        const HI: i64 = 8;
        let mut state = 12345u64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as i64
        };
        let random_set = |next: &mut dyn FnMut() -> i64| {
            let n = (next() % 5) as usize;
            let segs: Vec<(i64, i64)> = (0..n)
                .map(|_| {
                    let a = LO + next() % (HI - LO + 1);
                    let b = a + next() % 5 - 1;
                    (a, b)
                })
                .collect();
            let mut covered = vec![false; (HI - LO + 6) as usize];
            for &(a, b) in &segs {
                for x in a..b {
                    covered[(x - LO + 1) as usize] = true;
                }
            }
            (SegmentSet::from_segments(segs), covered)
        };
        let to_bits = |s: &SegmentSet<i64>| {
            (LO - 1..=HI + 4)
                .map(|x| s.contains(&x))
                .collect::<Vec<_>>()
        };
        for _ in 0..2000 {
            let (a, ca) = random_set(&mut next);
            let (b, cb) = random_set(&mut next);
            assert_eq!(to_bits(&a), ca);
            let u = a.union(&b);
            let i = a.intersection(&b);
            let cu: Vec<bool> = ca.iter().zip(&cb).map(|(&x, &y)| x || y).collect();
            let ci: Vec<bool> = ca.iter().zip(&cb).map(|(&x, &y)| x && y).collect();
            assert_eq!(to_bits(&u), cu);
            assert_eq!(to_bits(&i), ci);
            // normalized: non-empty, sorted, disjoint, not touching
            for s in [&u, &i].iter() {
                for &(x, y) in s.iter() {
                    assert!(x < y);
                }
                for w in s.windows(2) {
                    assert!(w[0].1 < w[1].0);
                }
            }
            let mut v = a.clone();
            for &seg in b.iter() {
                v.insert(seg);
            }
            assert_eq!(v, u);
            assert_eq!(u.total_len(), cu.iter().filter(|&&x| x).count() as i64);
        }
    }
}

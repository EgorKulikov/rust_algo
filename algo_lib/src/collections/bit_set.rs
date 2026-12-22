use crate::numbers::num_traits::bit_ops::BitOps;
use std::ops::{BitAndAssign, BitOrAssign, BitXorAssign, Index, ShlAssign, ShrAssign};
use std::slice::Iter;

const TRUE: bool = true;
const FALSE: bool = false;

#[derive(Clone, Eq, PartialEq, Hash)]
pub struct BitSet {
    data: Vec<u64>,
    len: usize,
}

impl BitSet {
    pub fn new(len: usize) -> Self {
        let data_len = if len == 0 {
            0
        } else {
            Self::index(len - 1) + 1
        };
        Self {
            data: vec![0; data_len],
            len,
        }
    }

    pub(crate) fn from_words(len: usize, data: Vec<u64>) -> Self {
        assert_eq!(data.len(), len.div_ceil(64));
        let mut res = Self { data, len };
        res.fix_last();
        res
    }

    pub fn from_slice(len: usize, set: &[usize]) -> Self {
        let mut res = Self::new(len);
        for &i in set {
            res.set(i);
        }
        res
    }

    pub fn set(&mut self, at: usize) {
        assert!(at < self.len);
        self.data[Self::index(at)].set_bit(at & 63);
    }

    pub fn unset(&mut self, at: usize) {
        assert!(at < self.len);
        self.data[Self::index(at)].unset_bit(at & 63);
    }

    pub fn get_and_set(&mut self, at: usize) -> bool {
        assert!(at < self.len);
        let res = self.data[Self::index(at)].is_set(at & 63);
        self.data[Self::index(at)].set_bit(at & 63);
        res
    }

    pub fn get_and_unset(&mut self, at: usize) -> bool {
        assert!(at < self.len);
        let res = self.data[Self::index(at)].is_set(at & 63);
        self.data[Self::index(at)].unset_bit(at & 63);
        res
    }

    pub fn change(&mut self, at: usize, value: bool) {
        if value {
            self.set(at);
        } else {
            self.unset(at);
        }
    }

    pub fn flip(&mut self, at: usize) {
        assert!(at < self.len);
        self.data[Self::index(at)].flip_bit(at & 63);
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn fill(&mut self, value: bool) {
        self.data.fill(if value { u64::MAX } else { 0 });
        if value {
            self.fix_last();
        }
    }

    pub fn is_superset(&self, other: &Self) -> bool {
        assert_eq!(self.len, other.len);
        for (we, them) in self.data.iter().copied().zip(other.data.iter().copied()) {
            if (we & them) != them {
                return false;
            }
        }
        true
    }

    pub fn copy_to(&self, s: &mut Self) {
        assert_eq!(self.len(), s.len());
        s.data.copy_from_slice(&self.data);
    }

    pub fn is_subset(&self, other: &Self) -> bool {
        other.is_superset(self)
    }

    pub fn iter(&self) -> BitSetIter<'_> {
        self.into_iter()
    }

    pub fn raw_iter(&self) -> Iter<'_, u64> {
        self.data.iter()
    }

    fn index(at: usize) -> usize {
        at >> 6
    }

    pub fn count_ones(&self) -> usize {
        self.data.iter().map(|x| x.count_ones() as usize).sum()
    }

    pub fn and_count_ones(&self, other: &Self) -> usize {
        assert_eq!(self.len(), other.len());
        self.data
            .iter()
            .zip(other.data.iter())
            .map(|(x, y)| x & y)
            .map(|x| x.count_ones() as usize)
            .sum()
    }

    pub fn or_count_ones(&self, other: &Self) -> usize {
        assert_eq!(self.len(), other.len());
        self.data
            .iter()
            .zip(other.data.iter())
            .map(|(x, y)| x | y)
            .map(|x| x.count_ones() as usize)
            .sum()
    }

    /// The `len` bits starting at `from`, bit `from` lowest; `len` is at most 64.
    pub fn slice(&self, from: usize, len: usize) -> u64 {
        assert!(from + len <= self.len);
        assert!(len <= 64);
        if len == 0 {
            return 0;
        }
        let index = Self::index(from);
        let mut res = self.data[index];
        let id = from & 63;
        res >>= id;
        if id + len > 64 {
            res |= self.data[index + 1] << (64 - id);
        }
        if len < 64 {
            res &= (1 << len) - 1;
        }
        res
    }

    pub fn shift_left_or(&mut self, rhs: usize) {
        if rhs == 0 || rhs >= self.len {
            return;
        }
        let small_shift = rhs & 63;
        let big_shift = rhs >> 6;
        for i in (0..self.data.len() - big_shift).rev() {
            if small_shift != 0 && i + 1 + big_shift < self.data.len() {
                let big = self.data[i] >> (64 - small_shift);
                self.data[i + 1 + big_shift] |= big;
            }
            let small = self.data[i] << small_shift;
            self.data[i + big_shift] |= small;
        }
        self.fix_last();
    }

    pub fn shift_right_or(&mut self, rhs: usize) {
        if rhs == 0 || rhs >= self.len {
            return;
        }
        let small_shift = rhs & 63;
        let big_shift = rhs >> 6;
        for i in big_shift..self.data.len() {
            if small_shift != 0 && i > big_shift {
                let big = self.data[i] << (64 - small_shift);
                self.data[i - 1 - big_shift] |= big;
            }
            let small = self.data[i] >> small_shift;
            self.data[i - big_shift] |= small;
        }
    }

    pub fn not(&self) -> Self {
        let mut res = self.clone();
        for data in res.data.iter_mut() {
            *data = !*data;
        }
        res.fix_last();
        res
    }

    pub fn raw(&self, i: usize) -> u64 {
        self.data[i]
    }

    fn fix_last(&mut self) {
        if self.len & 63 != 0 {
            let mask = (1 << (self.len & 63)) - 1;
            *self.data.last_mut().unwrap() &= mask;
        }
    }
}

pub struct BitSetIter<'s> {
    at: usize,
    inside: usize,
    set: &'s BitSet,
}

impl Iterator for BitSetIter<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        while self.at < self.set.data.len()
            && (self.inside == 64 || (self.set.data[self.at] >> self.inside) == 0)
        {
            self.at += 1;
            self.inside = 0;
        }
        if self.at == self.set.data.len() {
            None
        } else {
            self.inside += (self.set.data[self.at] >> self.inside).trailing_zeros() as usize;
            let res = self.at * 64 + self.inside;
            self.inside += 1;
            Some(res)
        }
    }
}

impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = BitSetIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        BitSetIter {
            at: 0,
            inside: 0,
            set: self,
        }
    }
}

macro_rules! bit_assign_impl {
    ($trait: ident, $method: ident, $op: tt) => {
        impl $trait<&BitSet> for BitSet {
            fn $method(&mut self, rhs: &BitSet) {
                assert_eq!(self.len, rhs.len);
                for (i, &j) in self.data.iter_mut().zip(rhs.data.iter()) {
                    *i $op j;
                }
            }
        }
    };
}

bit_assign_impl!(BitOrAssign, bitor_assign, |=);
bit_assign_impl!(BitAndAssign, bitand_assign, &=);
bit_assign_impl!(BitXorAssign, bitxor_assign, ^=);

impl ShlAssign<usize> for BitSet {
    fn shl_assign(&mut self, rhs: usize) {
        if rhs == 0 {
            return;
        }
        if rhs >= self.len {
            self.fill(false);
            return;
        }
        let small_shift = rhs & 63;
        if small_shift != 0 {
            let mut carry = 0;
            for data in self.data.iter_mut() {
                let new_carry = (*data) >> (64 - small_shift);
                *data <<= small_shift;
                *data |= carry;
                carry = new_carry;
            }
        }
        let big_shift = rhs >> 6;
        if big_shift != 0 {
            self.data.rotate_right(big_shift);
            self.data[..big_shift].fill(0);
        }
        self.fix_last();
    }
}

impl ShrAssign<usize> for BitSet {
    fn shr_assign(&mut self, rhs: usize) {
        if rhs == 0 {
            return;
        }
        if rhs >= self.len {
            self.fill(false);
            return;
        }
        let small_shift = rhs & 63;
        if small_shift != 0 {
            let mut carry = 0;
            for data in self.data.iter_mut().rev() {
                let new_carry = (*data) << (64 - small_shift);
                *data >>= small_shift;
                *data |= carry;
                carry = new_carry;
            }
        }
        let big_shift = rhs >> 6;
        if big_shift != 0 {
            self.data.rotate_left(big_shift);
            let from = self.data.len() - big_shift;
            self.data[from..].fill(0);
        }
    }
}

impl Index<usize> for BitSet {
    type Output = bool;

    fn index(&self, at: usize) -> &Self::Output {
        assert!(at < self.len);
        if self.data[Self::index(at)].is_set(at & 63) {
            &TRUE
        } else {
            &FALSE
        }
    }
}

impl From<Vec<bool>> for BitSet {
    fn from(data: Vec<bool>) -> Self {
        let mut res = Self::new(data.len());
        for (i, &value) in data.iter().enumerate() {
            res.change(i, value);
        }
        res
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn iter_chunk_boundary() {
        // Bits at positions 63 and 64 (boundary between chunk 0 and chunk 1)
        let mut bs = BitSet::new(128);
        bs.set(63);
        bs.set(64);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits, vec![63, 64]);
    }

    #[test]
    fn iter_non_multiple_of_64() {
        // len=65, set bits at 0, 63, 64
        let mut bs = BitSet::new(65);
        bs.set(0);
        bs.set(63);
        bs.set(64);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits, vec![0, 63, 64]);
    }

    #[test]
    fn iter_all_set_non_multiple() {
        // len=100, all bits set
        let mut bs = BitSet::new(100);
        bs.fill(true);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits.len(), 100);
        for (i, &b) in bits.iter().enumerate() {
            assert_eq!(b, i, "expected bit {} but got {}", i, b);
        }
    }

    #[test]
    fn iter_last_bit_of_partial_chunk() {
        // len=65, only bit 64 set (first bit of second chunk, last valid bit)
        let mut bs = BitSet::new(65);
        bs.set(64);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits, vec![64]);
    }

    #[test]
    fn iter_empty_chunks_between() {
        // Set bits in chunk 0 and chunk 2, chunk 1 empty
        let mut bs = BitSet::new(200);
        bs.set(5);
        bs.set(130);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits, vec![5, 130]);
    }

    #[test]
    fn iter_single_bit_each_chunk() {
        // One bit per chunk for 4 chunks
        let mut bs = BitSet::new(256);
        bs.set(0);
        bs.set(64);
        bs.set(128);
        bs.set(192);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits, vec![0, 64, 128, 192]);
    }

    #[test]
    fn iter_len_1() {
        let mut bs = BitSet::new(1);
        bs.set(0);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits, vec![0]);
    }

    #[test]
    fn iter_len_64_all_set() {
        let mut bs = BitSet::new(64);
        bs.fill(true);
        let bits: Vec<usize> = bs.iter().collect();
        assert_eq!(bits.len(), 64);
        for (i, &b) in bits.iter().enumerate() {
            assert_eq!(b, i);
        }
    }

    #[test]
    fn iter_empty() {
        let bs = BitSet::new(100);
        let bits: Vec<usize> = bs.iter().collect();
        assert!(bits.is_empty());
    }

    #[test]
    fn count_ones_matches_iter() {
        let mut bs = BitSet::new(200);
        for i in (0..200).step_by(3) {
            bs.set(i);
        }
        let iter_count = bs.iter().count();
        assert_eq!(iter_count, bs.count_ones());
    }

    #[test]
    fn flip_toggles_one_bit() {
        let mut bs = BitSet::new(130);
        for i in [0, 63, 64, 129] {
            bs.flip(i);
        }
        assert_eq!(bs.iter().collect::<Vec<_>>(), vec![0, 63, 64, 129]);
        bs.flip(63);
        assert!(!bs[63] && bs[0] && bs[64] && bs[129]);
        assert_eq!(bs.count_ones(), 3);
        bs.flip(63);
        bs.flip(63);
        assert_eq!(bs.count_ones(), 3);
    }

    #[test]
    fn slice_matches_bits() {
        let n = 200;
        let mut bs = BitSet::new(n);
        let mut bits = vec![false; n];
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        for (i, bit) in bits.iter_mut().enumerate() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            if state & 1 == 1 {
                bs.set(i);
                *bit = true;
            }
        }
        for from in 0..=n {
            for len in 0..=64.min(n - from) {
                let mut expected = 0u64;
                for (j, &bit) in bits[from..from + len].iter().enumerate() {
                    if bit {
                        expected |= 1 << j;
                    }
                }
                assert_eq!(bs.slice(from, len), expected, "from {} len {}", from, len);
            }
        }
    }

    #[test]
    fn slice_edges() {
        let mut bs = BitSet::new(64);
        bs.fill(true);
        assert_eq!(bs.slice(0, 64), u64::MAX);
        assert_eq!(bs.slice(1, 63), u64::MAX >> 1);
        assert_eq!(bs.slice(64, 0), 0);
        assert_eq!(bs.slice(10, 0), 0);
        let mut bs = BitSet::new(128);
        bs.set(63);
        bs.set(64);
        assert_eq!(bs.slice(63, 2), 0b11);
        assert_eq!(bs.slice(63, 64), 0b11);
        assert_eq!(bs.slice(1, 64), (1u64 << 62) | (1u64 << 63));
        assert_eq!(bs.slice(64, 64), 1);
    }

    #[test]
    fn and_or_count_ones() {
        let n = 150;
        let mut a = BitSet::new(n);
        let mut b = BitSet::new(n);
        for i in (0..n).step_by(3) {
            a.set(i);
        }
        for i in (0..n).step_by(5) {
            b.set(i);
        }
        let both = (0..n).filter(|i| i % 3 == 0 && i % 5 == 0).count();
        let either = (0..n).filter(|i| i % 3 == 0 || i % 5 == 0).count();
        assert_eq!(a.and_count_ones(&b), both);
        assert_eq!(b.and_count_ones(&a), both);
        assert_eq!(a.or_count_ones(&b), either);
        assert_eq!(a.and_count_ones(&a), a.count_ones());
        assert_eq!(a.or_count_ones(&a), a.count_ones());
        // bits past the length of a filled set must not be counted
        let mut full = BitSet::new(n);
        full.fill(true);
        assert_eq!(full.and_count_ones(&full), n);
        assert_eq!(full.or_count_ones(&a), n);
        assert_eq!(BitSet::new(0).or_count_ones(&BitSet::new(0)), 0);
    }
}

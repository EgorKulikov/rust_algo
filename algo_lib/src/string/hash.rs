//! Polynomial string hashes modulo the Mersenne prime `2^61 - 1` with a base chosen at random
//! once per process. The prefix hashes are `h[i + 1] = h[i] * base + (c_i + 1)`, so the hash of
//! a range is `h[to] - h[from] * base^(to - from)`: one multiplication, no inverses. Hashes of
//! ranges of equal length are equal exactly when the ranges hold the same values (up to the
//! usual collision probability, about `len / 2^61` per comparison); the `+ 1` keeps leading
//! zero values from colliding with their absence when lengths differ.
//!
//! The base is shared by all threads, so hashes made on different threads are comparable; the
//! table of powers of the base is per thread and grows on demand.

use crate::misc::random::{RandomTrait, StaticRandom};
use crate::numbers::num_traits::primitive::Primitive;
use crate::when;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::Bound;
use std::ops::RangeBounds;
use std::sync::atomic::{AtomicU64, Ordering as Memory};

/// The modulus, `2^61 - 1`.
pub const MOD: u64 = (1 << 61) - 1;

/// `a * b mod MOD` for `a, b < MOD`.
#[inline]
pub fn mul(a: u64, b: u64) -> u64 {
    let p = a as u128 * b as u128;
    let r = (p as u64 & MOD) + (p >> 61) as u64;
    if r >= MOD {
        r - MOD
    } else {
        r
    }
}

#[inline]
fn add(a: u64, b: u64) -> u64 {
    let r = a + b;
    if r >= MOD {
        r - MOD
    } else {
        r
    }
}

#[inline]
fn sub(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        a + MOD - b
    }
}

/// A value of the string as a residue: shifted by one so that a zero value counts.
#[inline]
fn value(c: impl Primitive<u64>) -> u64 {
    let v = c.to();
    if v < MOD - 1 {
        v + 1
    } else {
        v % (MOD - 1) + 1
    }
}

static BASE: AtomicU64 = AtomicU64::new(0);

fn base() -> u64 {
    let base = BASE.load(Memory::Relaxed);
    if base != 0 {
        return base;
    }
    let candidate = StaticRandom.gen_range((1u64 << 40)..MOD - 1);
    match BASE.compare_exchange(0, candidate, Memory::Relaxed, Memory::Relaxed) {
        Ok(_) => candidate,
        Err(chosen_elsewhere) => chosen_elsewhere,
    }
}

thread_local! {
    static POWERS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Makes sure `power(n)` is tabulated.
fn ensure_powers(n: usize) {
    POWERS.with(|powers| {
        let mut powers = powers.borrow_mut();
        if powers.len() <= n {
            let base = base();
            if powers.is_empty() {
                powers.push(1);
            }
            let missing = n + 1 - powers.len();
            powers.reserve(missing);
            while powers.len() <= n {
                let next = mul(*powers.last().unwrap(), base);
                powers.push(next);
            }
        }
    });
}

/// `base^n`.
#[inline]
fn power(n: usize) -> u64 {
    POWERS.with(|powers| {
        if let Ok(powers) = powers.try_borrow() {
            if let Some(&p) = powers.get(n) {
                return p;
            }
        }
        ensure_powers(n);
        powers.borrow()[n]
    })
}

/// Kept for solutions written against the earlier interface: the base is now chosen on first
/// use and the powers grow as needed, so neither call is required.
pub struct HashBase;

impl HashBase {
    pub fn init() {
        base();
    }

    pub fn ensure_capacity(n: usize) {
        ensure_powers(n);
    }
}

#[allow(clippy::len_without_is_empty)]
pub trait StringHash {
    fn len(&self) -> usize;
    fn hash<R: RangeBounds<usize>>(&self, r: R) -> u64;
    fn sub_hash<R: RangeBounds<usize>>(&self, r: R) -> SubstrigHash<'_, Self> {
        SubstrigHash::new(self, r)
    }
}

#[derive(Clone)]
pub struct SimpleHash {
    hash: Vec<u64>,
}

impl SimpleHash {
    pub fn new(str: &[impl Primitive<u64>]) -> Self {
        ensure_powers(str.len());
        let base = base();
        let base2 = mul(base, base);
        let mut hash = Vec::with_capacity(str.len() + 1);
        let mut cur = 0;
        hash.push(cur);
        // two characters per step: `h[i + 2]` is computed from `h[i]` directly, so the two new
        // prefix hashes do not wait for each other
        let mut pairs = str.chunks_exact(2);
        for pair in &mut pairs {
            let (v1, v2) = (value(pair[0]), value(pair[1]));
            let next1 = add(mul(cur, base), v1);
            let next2 = add(add(mul(cur, base2), mul(v1, base)), v2);
            hash.push(next1);
            hash.push(next2);
            cur = next2;
        }
        for &c in pairs.remainder() {
            cur = add(mul(cur, base), value(c));
            hash.push(cur);
        }
        Self { hash }
    }

    pub fn push(&mut self, c: impl Primitive<u64>) {
        let cur = add(mul(*self.hash.last().unwrap(), base()), value(c));
        self.hash.push(cur);
    }

    pub fn pop(&mut self) {
        if self.hash.len() > 1 {
            self.hash.pop();
        }
    }
}

impl StringHash for SimpleHash {
    fn len(&self) -> usize {
        self.hash.len() - 1
    }

    #[inline]
    fn hash<R: RangeBounds<usize>>(&self, r: R) -> u64 {
        let (from, to) = convert_bounds(r, self.len());
        sub(self.hash[to], mul(self.hash[from], power(to - from)))
    }
}

impl StringHash for &SimpleHash {
    fn len(&self) -> usize {
        (**self).len()
    }

    fn hash<R: RangeBounds<usize>>(&self, r: R) -> u64 {
        (**self).hash(r)
    }
}

#[derive(Clone)]
pub struct SubstrigHash<'s, BaseHash: StringHash + ?Sized> {
    base: &'s BaseHash,
    from: usize,
    to: usize,
}

impl<'s, BaseHash: StringHash + ?Sized> SubstrigHash<'s, BaseHash> {
    pub fn new<R: RangeBounds<usize>>(base: &'s BaseHash, r: R) -> Self {
        let (from, to) = convert_bounds(r, base.len());
        Self { base, from, to }
    }
}

impl<BaseHash: StringHash + ?Sized> StringHash for SubstrigHash<'_, BaseHash> {
    fn len(&self) -> usize {
        self.to - self.from
    }

    fn hash<R: RangeBounds<usize>>(&self, r: R) -> u64 {
        let (from, to) = convert_bounds(r, self.len());
        self.base.hash(from + self.from..to + self.from)
    }
}

fn convert_bounds<R: RangeBounds<usize>>(r: R, len: usize) -> (usize, usize) {
    let from = match r.start_bound() {
        Bound::Included(f) => *f,
        Bound::Excluded(f) => *f + 1,
        Bound::Unbounded => 0,
    };
    let to = match r.end_bound() {
        Bound::Included(t) => *t + 1,
        Bound::Excluded(t) => *t,
        Bound::Unbounded => len,
    };
    assert!(from <= to);
    assert!(to <= len);
    (from, to)
}

/// The hash of two strings one after the other, without copying them.
#[derive(Clone)]
pub struct CompositeHash<'s, Hash1: StringHash + ?Sized, Hash2: StringHash + ?Sized> {
    base1: &'s Hash1,
    base2: &'s Hash2,
}

impl<'s, Hash1: StringHash + ?Sized, Hash2: StringHash + ?Sized> CompositeHash<'s, Hash1, Hash2> {
    pub fn new(base1: &'s Hash1, base2: &'s Hash2) -> Self {
        Self { base1, base2 }
    }
}

impl<Hash1: StringHash + ?Sized, Hash2: StringHash + ?Sized> StringHash
    for CompositeHash<'_, Hash1, Hash2>
{
    fn len(&self) -> usize {
        self.base1.len() + self.base2.len()
    }

    fn hash<R: RangeBounds<usize>>(&self, r: R) -> u64 {
        let (from, to) = convert_bounds(r, self.len());
        let len1 = self.base1.len();
        when! {
            to <= len1 => self.base1.hash(from..to),
            from >= len1 => self.base2.hash(from - len1..to - len1),
            else => {
                let h1 = self.base1.hash(from..);
                let h2 = self.base2.hash(..to - len1);
                add(mul(h1, power(to - len1)), h2)
            },
        }
    }
}

pub trait Hashable {
    fn str_hash(&self) -> u64;
}

impl<T: Primitive<u64>> Hashable for [T] {
    fn str_hash(&self) -> u64 {
        let base = base();
        let base2 = mul(base, base);
        let mut res = 0;
        let mut pairs = self.chunks_exact(2);
        for pair in &mut pairs {
            res = add(
                add(mul(res, base2), mul(value(pair[0]), base)),
                value(pair[1]),
            );
        }
        for &c in pairs.remainder() {
            res = add(mul(res, base), value(c));
        }
        res
    }
}

/// Lexicographic order of two strings by their hashes: the longest common prefix is found by
/// binary search, then one value decides.
pub fn compare(h1: &impl StringHash, h2: &impl StringHash) -> Ordering {
    let mut left = 0;
    let mut right = h1.len().min(h2.len());

    while left < right {
        let mid = (left + right).div_ceil(2);
        if h1.hash(..mid) == h2.hash(..mid) {
            left = mid;
        } else {
            right = mid - 1;
        }
    }

    if left == h1.len().min(h2.len()) {
        h1.len().cmp(&h2.len())
    } else {
        h1.hash(left..=left).cmp(&h2.hash(left..=left))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn random_string(len: usize, alphabet: u8, state: &mut u64) -> Vec<u8> {
        (0..len)
            .map(|_| {
                *state ^= *state << 13;
                *state ^= *state >> 7;
                *state ^= *state << 17;
                b'a' + (*state % alphabet as u64) as u8
            })
            .collect()
    }

    #[test]
    fn mul_is_modular_multiplication() {
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        for _ in 0..10_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let a = state % MOD;
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let b = state % MOD;
            assert_eq!(mul(a, b) as u128, (a as u128 * b as u128) % MOD as u128);
        }
        for &a in &[0, 1, MOD - 1, MOD - 2, 1 << 60] {
            for &b in &[0, 1, MOD - 1, MOD - 2, 1 << 60] {
                assert_eq!(mul(a, b) as u128, (a as u128 * b as u128) % MOD as u128);
            }
        }
    }

    #[test]
    fn equal_ranges_hash_equal_and_different_ones_do_not() {
        let mut state = 7;
        let s = random_string(300, 2, &mut state);
        let h = SimpleHash::new(&s);
        let n = s.len();
        for len in 1..=12 {
            for i in 0..=n - len {
                for j in i..=n - len {
                    assert_eq!(
                        h.hash(i..i + len) == h.hash(j..j + len),
                        s[i..i + len] == s[j..j + len],
                        "{} {} {}",
                        i,
                        j,
                        len
                    );
                }
            }
        }
        assert_eq!(h.hash(..), s.str_hash());
        assert_eq!(h.hash(10..10), 0);
        assert_eq!(h.hash(0..=5), h.hash(..6));
    }

    #[test]
    fn leading_zero_values_count() {
        let a: Vec<u32> = vec![0, 5, 7];
        let b: Vec<u32> = vec![5, 7];
        assert_ne!(a.str_hash(), b.str_hash());
        assert_eq!(SimpleHash::new(&a).hash(1..), b.str_hash());
        assert_ne!(
            SimpleHash::new(&[0u8]).hash(..),
            SimpleHash::new(&[0u8; 2]).hash(..)
        );
    }

    #[test]
    fn push_and_pop_match_new() {
        let mut state = 11;
        let s = random_string(500, 3, &mut state);
        let mut h = SimpleHash::new(&[] as &[u8]);
        for (i, &c) in s.iter().enumerate() {
            h.push(c);
            assert_eq!(h.len(), i + 1);
        }
        let whole = SimpleHash::new(&s);
        for i in 0..=s.len() {
            assert_eq!(h.hash(i..), whole.hash(i..));
        }
        for _ in 0..100 {
            h.pop();
        }
        assert_eq!(h.len(), 400);
        assert_eq!(h.hash(..), SimpleHash::new(&s[..400]).hash(..));
        h.pop();
        h.push(s[399]);
        assert_eq!(h.hash(..), whole.hash(..400));
        let mut empty = SimpleHash::new(&[] as &[u8]);
        empty.pop();
        assert_eq!(empty.len(), 0);
    }

    #[test]
    fn composite_and_sub_hash_match_concatenation() {
        let mut state = 13;
        let a = random_string(40, 3, &mut state);
        let b = random_string(30, 3, &mut state);
        let ha = SimpleHash::new(&a);
        let hb = SimpleHash::new(&b);
        let ab: Vec<u8> = a.iter().chain(&b).copied().collect();
        let hab = SimpleHash::new(&ab);
        let composite = CompositeHash::new(&ha, &hb);
        assert_eq!(composite.len(), 70);
        for i in 0..=70 {
            for j in i..=70 {
                assert_eq!(composite.hash(i..j), hab.hash(i..j), "{} {}", i, j);
            }
        }
        let sub = hab.sub_hash(10..50);
        assert_eq!(sub.len(), 40);
        for i in 0..=40 {
            for j in i..=40 {
                assert_eq!(sub.hash(i..j), hab.hash(10 + i..10 + j));
            }
        }
        let tail = hab.sub_hash(25..);
        let head = hab.sub_hash(..25);
        let rotated = CompositeHash::new(&tail, &head);
        let rotation: Vec<u8> = ab[25..].iter().chain(&ab[..25]).copied().collect();
        assert_eq!(rotated.hash(..), rotation.str_hash());
    }

    #[test]
    fn compare_orders_like_the_strings() {
        let mut state = 17;
        let strings: Vec<Vec<u8>> = (0..60)
            .map(|i| random_string(1 + i % 7, 2, &mut state))
            .collect();
        let hashes: Vec<SimpleHash> = strings.iter().map(|s| SimpleHash::new(s)).collect();
        for (s1, h1) in strings.iter().zip(&hashes) {
            for (s2, h2) in strings.iter().zip(&hashes) {
                assert_eq!(compare(h1, h2), s1.cmp(s2), "{:?} {:?}", s1, s2);
            }
        }
    }

    #[test]
    fn hashes_agree_across_threads() {
        let s = b"the base is a process-wide choice".to_vec();
        let here = SimpleHash::new(&s);
        let there = std::thread::spawn({
            let s = s.clone();
            move || {
                let h = SimpleHash::new(&s);
                (h.hash(..), h.hash(4..8), s[4..8].str_hash())
            }
        })
        .join()
        .unwrap();
        assert_eq!(there, (here.hash(..), here.hash(4..8), here.hash(4..8)));
    }

    #[test]
    fn powers_grow_for_longer_strings_and_old_entry_points_exist() {
        HashBase::init();
        HashBase::ensure_capacity(10);
        let s = vec![1u16; 5000];
        let h = SimpleHash::new(&s);
        assert_eq!(h.hash(1000..4000), h.hash(2000..5000));
        assert_ne!(h.hash(..4000), h.hash(..3999));
    }
}

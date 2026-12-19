use crate::collections::md_arr::arr2d::Arr2d;
use crate::numbers::mod_int::{BaseModInt, ModIntF};
use crate::numbers::num_traits::algebra::IntegerSemiRing;
use crate::numbers::num_utils::{factorial, factorials};
use std::marker::PhantomData;

pub fn inverses<T: IntegerSemiRing + Copy, M: BaseModInt<T>>(len: usize) -> Vec<M> {
    let mut res = Vec::new();
    if len > 0 {
        res.push(M::zero());
    }
    if len > 1 {
        res.push(M::one());
    }
    let mut res_len = T::one() + T::one();
    while res.len() < len {
        res.push(res[M::from(M::module() % res_len).into()] * (-M::from(M::module() / res_len)));
        res_len += T::one();
    }
    res
}

pub fn inverse_factorials<T: IntegerSemiRing + Copy, M: BaseModInt<T>>(len: usize) -> Vec<M> {
    let mut res = inverses(len);
    if len > 0 {
        res[0] = M::one();
    }
    for i in 1..len {
        let last = res[i - 1];
        res[i] *= last;
    }
    res
}

pub struct Combinations<M: BaseModInt<T> + From<usize> = ModIntF, T = u32> {
    fact: Vec<M>,
    inv_fact: Vec<M>,
    phantom_data: PhantomData<T>,
}

impl<T: IntegerSemiRing + Copy, M: BaseModInt<T> + From<usize>> Combinations<M, T> {
    pub fn new(len: usize) -> Self {
        Self {
            fact: factorials(len + 1),
            inv_fact: inverse_factorials(len + 1),
            phantom_data: PhantomData,
        }
    }

    pub fn c(&self, n: usize, k: usize) -> M {
        if n < k {
            M::zero()
        } else {
            self.fact[n] * self.inv_fact[k] * self.inv_fact[n - k]
        }
    }

    // n - slots, k - items
    pub fn comb_with_rep(&self, n: usize, k: usize) -> M {
        if n == 0 && k == 0 {
            M::one()
        } else if n == 0 {
            M::zero()
        } else {
            self.c(n + k - 1, n - 1)
        }
    }

    pub fn c_inv(&self, n: usize, k: usize) -> M {
        self.inv_fact[n] * self.fact[k] * self.fact[n - k]
    }

    pub fn fact(&self, n: usize) -> M {
        self.fact[n]
    }

    pub fn inv_fact(&self, n: usize) -> M {
        self.inv_fact[n]
    }
}

pub fn combinations<T, M: BaseModInt<T>>(n: usize, mut k: usize) -> M {
    if k > n {
        return M::zero();
    }
    if k > n - k {
        k = n - k;
    }
    let mut res = M::one();
    for i in n - k + 1..=n {
        res *= M::from(i);
    }
    res /= factorial(k);
    res
}

pub fn combinations_arr<T, M: BaseModInt<T>>(n: usize) -> Arr2d<M> {
    let mut res = Arr2d::new(n, n, M::zero());
    for i in 0..n {
        res[(i, 0)] = M::one();
        for j in 1..=i {
            res[(i, j)] = res[(i - 1, j - 1)] + res[(i - 1, j)];
        }
    }
    res
}

/// Square root modulo a prime by Tonelli-Shanks; `None` if `a` is a
/// non-residue. Either root may be returned.
pub fn mod_sqrt<T: Into<u64> + Copy, M: BaseModInt<T>>(a: M) -> Option<M> {
    use crate::numbers::number_ext::Power;
    let p: u64 = M::module().into();
    if a == M::zero() || p == 2 {
        return Some(a);
    }
    let minus_one = -M::one();
    if a.power((p - 1) / 2) != M::one() {
        return None;
    }
    let s = (p - 1).trailing_zeros();
    let q = (p - 1) >> s;
    if s == 1 {
        return Some(a.power((p + 1) / 4));
    }
    let mut z = M::one() + M::one();
    while z.power((p - 1) / 2) != minus_one {
        z += M::one();
    }
    let mut m = s;
    let mut c = z.power(q);
    let mut t = a.power(q);
    let mut r = a.power(q.div_ceil(2));
    while t != M::one() {
        let mut i = 0;
        let mut t2 = t;
        while t2 != M::one() {
            t2 *= t2;
            i += 1;
        }
        let mut b = c;
        for _ in 0..m - i - 1 {
            b *= b;
        }
        m = i;
        c = b * b;
        t *= c;
        r *= b;
    }
    Some(r)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::numbers::mod_int::ModInt7;
    use crate::numbers::num_traits::algebra::{One, Zero};

    #[test]
    fn combinations_table_covers_its_len() {
        let n = 20;
        let comb = Combinations::<ModInt7>::new(n);
        let mut fact = ModInt7::one();
        for i in 0..=n {
            if i > 0 {
                fact *= ModInt7::from(i);
            }
            assert_eq!(comb.fact(i), fact);
            assert_eq!(comb.fact(i) * comb.inv_fact(i), ModInt7::one());
            for k in 0..=i {
                assert_eq!(
                    comb.c(i, k),
                    combinations::<u32, ModInt7>(i, k),
                    "C({}, {})",
                    i,
                    k
                );
                assert_eq!(comb.c(i, k) * comb.c_inv(i, k), ModInt7::one());
            }
            assert_eq!(comb.c(i, i + 1), ModInt7::zero());
        }
        assert_eq!(comb.comb_with_rep(3, 2), ModInt7::from(6));
        assert_eq!(comb.comb_with_rep(0, 0), ModInt7::one());
        assert_eq!(comb.comb_with_rep(0, 1), ModInt7::zero());
        let empty = Combinations::<ModInt7>::new(0);
        assert_eq!(empty.c(0, 0), ModInt7::one());
    }
}

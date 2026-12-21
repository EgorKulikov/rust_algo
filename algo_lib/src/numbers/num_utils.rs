use crate::numbers::num_traits::algebra::{
    AdditionMonoid, IntegerSemiRingWithSub, MultiplicationMonoid,
};

pub fn factorials<T: MultiplicationMonoid + Copy + TryFrom<usize>>(len: usize) -> Vec<T> {
    let mut res = Vec::new();
    if len > 0 {
        res.push(T::one());
    }
    while res.len() < len {
        res.push(
            (*res.last().unwrap())
                * T::try_from(res.len())
                    .unwrap_or_else(|_| panic!("Cannot convert {} to target type", res.len())),
        );
    }
    res
}

pub fn powers<T: MultiplicationMonoid + Copy>(base: T, len: usize) -> Vec<T> {
    let mut res = Vec::new();
    if len > 0 {
        res.push(T::one());
    }
    while res.len() < len {
        res.push((*res.last().unwrap()) * base);
    }
    res
}

pub struct Powers<T: MultiplicationMonoid + Copy> {
    small: Vec<T>,
    big: Vec<T>,
}

impl<T: MultiplicationMonoid + Copy> Powers<T> {
    pub fn new(base: T, len: usize) -> Self {
        let small = powers(base, len);
        let big = powers(small[len - 1] * base, len);
        Self { small, big }
    }

    pub fn power(&self, exp: usize) -> T {
        debug_assert!(exp < self.small.len() * self.small.len());
        self.big[exp / self.small.len()] * self.small[exp % self.small.len()]
    }
}

pub fn factorial<T: MultiplicationMonoid + TryFrom<usize>>(n: usize) -> T {
    let mut res = T::one();
    for i in 1..=n {
        res *= T::try_from(i).unwrap_or_else(|_| panic!("Cannot convert {} to target type", i));
    }
    res
}

pub trait PartialSums<T> {
    fn partial_sums(&self) -> Vec<T>;
}

impl<T: AdditionMonoid + Copy> PartialSums<T> for [T] {
    fn partial_sums(&self) -> Vec<T> {
        let mut res = Vec::with_capacity(self.len() + 1);
        res.push(T::zero());
        for i in self.iter() {
            res.push(*res.last().unwrap() + *i);
        }
        res
    }
}

pub trait UpperDiv {
    /// Divides `self` by the positive divisor `other`, rounding toward positive infinity.
    fn upper_div(self, other: Self) -> Self;
}

impl<T: IntegerSemiRingWithSub + Copy + PartialOrd> UpperDiv for T {
    fn upper_div(self, other: Self) -> Self {
        let quotient = self / other;
        if self % other > Self::zero() {
            quotient + Self::one()
        } else {
            quotient
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UpperDiv;

    #[test]
    fn upper_div_rounds_up() {
        assert_eq!(0u32.upper_div(3), 0);
        assert_eq!(6u32.upper_div(3), 2);
        assert_eq!(7u32.upper_div(3), 3);
    }

    #[test]
    fn upper_div_handles_large_unsigned_operands() {
        assert_eq!(4_000_000_000u32.upper_div(1_000_000_000), 4);
        assert_eq!(u32::MAX.upper_div(1), u32::MAX);
        assert_eq!(u32::MAX.upper_div(2), 1 << 31);
    }

    #[test]
    fn upper_div_handles_large_signed_operands() {
        assert_eq!(i32::MAX.upper_div(1), i32::MAX);
        assert_eq!(i32::MAX.upper_div(2), 1 << 30);
    }

    #[test]
    fn upper_div_rounds_up_negative_dividends() {
        assert_eq!((-1i64).upper_div(2), 0);
        assert_eq!((-8i64).upper_div(4), -2);
        assert_eq!((-9i64).upper_div(4), -2);
        assert_eq!(i64::MIN.upper_div(3), -3_074_457_345_618_258_602);
    }
}

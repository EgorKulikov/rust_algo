use crate::numbers::matrix::Matrix;
use crate::numbers::num_traits::algebra::SemiRing;
use crate::numbers::num_traits::bit_ops::BitOps;
use std::mem::swap;

pub struct MatrixPowers<T> {
    powers: Vec<Matrix<T>>,
}

impl<T: Copy + SemiRing> MatrixPowers<T> {
    pub fn new(base: Matrix<T>, max_power_log: usize) -> Self {
        let mut powers = Vec::with_capacity(max_power_log);
        if max_power_log != 0 {
            powers.push(base);
            for i in 1..max_power_log {
                let prev = &powers[i - 1];
                powers.push(prev.mult(prev));
            }
        }
        Self { powers }
    }

    pub fn calculate(&self, mut matrix: Matrix<T>, power: usize) -> Matrix<T> {
        let mut temp = Matrix::zero(matrix.d1(), matrix.d2());
        for i in 0..self.powers.len() {
            if power.is_set(i) {
                Matrix::do_mult(&mut temp, &matrix, &self.powers[i]);
                swap(&mut matrix, &mut temp);
            }
        }
        matrix
    }
}

#[cfg(test)]
mod tests {
    use super::{Matrix, MatrixPowers};

    #[test]
    fn one_level_uses_the_base_without_squaring() {
        let base = Matrix::new(&[&[100_000i32]]);
        let powers = MatrixPowers::new(base, 1);
        let actual = powers.calculate(Matrix::ident(1), 1);
        assert_eq!(actual[(0, 0)], 100_000);
    }

    #[test]
    fn zero_levels_stores_no_powers() {
        let base = Matrix::new(&[&[100_000i32]]);
        let powers = MatrixPowers::new(base, 0);
        assert!(powers.powers.is_empty());
    }

    #[test]
    fn multiple_levels_combine_selected_powers() {
        let base = Matrix::new(&[&[2i32]]);
        let powers = MatrixPowers::new(base, 3);
        let actual = powers.calculate(Matrix::ident(1), 5);
        assert_eq!(actual[(0, 0)], 32);
    }
}

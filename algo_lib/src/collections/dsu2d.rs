use crate::collections::dsu::DSU;
use std::ops::{Deref, DerefMut};

#[derive(Clone)]
pub struct DSU2d {
    inner: DSU,
    cols: usize,
}

impl Deref for DSU2d {
    type Target = DSU;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for DSU2d {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl DSU2d {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            inner: DSU::new(rows * cols),
            cols,
        }
    }

    pub fn size(&self, row: usize, col: usize) -> usize {
        self.inner.size(row * self.cols + col)
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let cols = self.cols;
        self.inner.iter().map(move |i| (i / cols, i % cols))
    }

    pub fn union(&mut self, r1: usize, c1: usize, r2: usize, c2: usize) -> bool {
        self.inner.union(r1 * self.cols + c1, r2 * self.cols + c2)
    }

    pub fn find(&self, row: usize, col: usize) -> (usize, usize) {
        let res = self.inner.find(row * self.cols + col);
        (res / self.cols, res % self.cols)
    }

    pub fn parts(&self) -> Vec<Vec<(usize, usize)>> {
        self.inner
            .parts()
            .into_iter()
            .map(|v| {
                v.into_iter()
                    .map(|i| (i / self.cols, i % self.cols))
                    .collect()
            })
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parts_preserve_coordinate_order() {
        for (rows, cols) in [(0, 0), (0, 5), (5, 0)] {
            assert!(DSU2d::new(rows, cols).parts().is_empty());
        }
        assert_eq!(DSU2d::new(1, 1).parts(), vec![vec![(0, 0)]]);

        let mut dsu = DSU2d::new(2, 3);
        dsu.union(1, 2, 0, 0);
        dsu.union(1, 0, 0, 1);
        dsu.union(1, 0, 1, 1);
        assert_eq!(
            dsu.parts(),
            vec![
                vec![(0, 2)],
                vec![(0, 1), (1, 0), (1, 1)],
                vec![(0, 0), (1, 2)]
            ]
        );

        dsu.union(1, 2, 0, 2);
        dsu.union(1, 2, 1, 0);
        assert_eq!(
            dsu.parts(),
            vec![vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]]
        );
    }
}

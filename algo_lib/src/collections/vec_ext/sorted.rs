pub trait Sorted<T> {
    fn sorted(self) -> Self
    where
        T: Ord;
    fn reversed(self) -> Self;
    fn sorted_by_key<R: Ord>(self, f: impl FnMut(&T) -> R) -> Self;
}

impl<T> Sorted<T> for Vec<T> {
    fn sorted(mut self) -> Self
    where
        T: Ord,
    {
        self.sort();
        self
    }
    fn reversed(mut self) -> Self {
        self.reverse();
        self
    }
    fn sorted_by_key<R: Ord>(mut self, f: impl FnMut(&T) -> R) -> Self {
        self.sort_by_key(f);
        self
    }
}

pub fn order_by<F, T: Ord>(n: usize, mut f: F) -> Vec<usize>
where
    F: FnMut(usize) -> T,
{
    (0..n).collect::<Vec<_>>().sorted_by_key(|&i| f(i))
}

pub trait Order {
    fn order(&self) -> Vec<usize>;
}

impl<T: Ord> Order for [T] {
    fn order(&self) -> Vec<usize> {
        order_by(self.len(), |i| &self[i])
    }
}

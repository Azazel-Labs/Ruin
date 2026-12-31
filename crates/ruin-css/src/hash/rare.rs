//! A list that's empty nearly every time, and then takes a pointer's room and nothing else.

use std::fmt;
use std::ops::{Deref, DerefMut};

/// A list of `T` for where most of them are empty. It reads as a slice.
#[derive(Clone, PartialEq, Eq)]
#[expect(clippy::box_collection, reason = "a pointer is a third of a `Vec`")]
pub struct Rare<T>(Option<Box<Vec<T>>>);

impl<T> Rare<T> {
    pub fn push(&mut self, item: T) {
        // Room for one: more are rarer still.
        let items = self.0.get_or_insert_default();
        items.reserve_exact(1);
        items.push(item);
    }

    #[cfg(test)]
    pub fn capacity(&self) -> usize {
        self.0.as_ref().map_or(0, |v| v.capacity())
    }
}

impl<T> Default for Rare<T> {
    fn default() -> Self {
        Rare(None)
    }
}

impl<T> Deref for Rare<T> {
    type Target = [T];

    #[inline]
    fn deref(&self) -> &[T] {
        self.0.as_ref().map_or(&[], |v| v)
    }
}

impl<T> DerefMut for Rare<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.0.as_mut().map_or(&mut [], |v| v)
    }
}

impl<T: fmt::Debug> fmt::Debug for Rare<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<'a, T> IntoIterator for &'a Rare<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Rare<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T> From<Vec<T>> for Rare<T> {
    fn from(v: Vec<T>) -> Self {
        Rare((!v.is_empty()).then(|| Box::new(v)))
    }
}

#[cfg(test)]
mod tests {
    use super::Rare;

    #[test]
    fn reads_as_a_list_and_is_a_pointer() {
        assert_eq!(size_of::<Rare<[u64; 9]>>(), size_of::<usize>());
        let mut r = Rare::default();
        assert!(r.is_empty());
        r.push(1);
        r.push(2);
        r[0] = 3;
        assert_eq!(&*r, &[3, 2]);
        assert_eq!(r, vec![3, 2].into());
        assert_eq!(Rare::<i32>::from(Vec::new()), Rare::default());
        assert_eq!(format!("{r:?}"), "[3, 2]");
    }
}

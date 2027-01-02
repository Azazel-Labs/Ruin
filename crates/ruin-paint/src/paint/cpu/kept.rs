//! What paths are drawn from, their masks and programs, kept from drawing to drawing within a budget: past it, what the
//! last drawing didn't use goes. A page that stands still finds all of its own; one that's zoomed or animated, whose
//! paths are new ones in each drawing, holds no more than it draws.

use std::hash::Hash;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// How much is kept for paths' masks, and as much for their programs, in bytes.
const MOST: usize = 8 << 20;

/// What's kept by key.
#[derive(Clone)]
pub(crate) struct Kept<K, V> {
    made: SlimMap<K, One<V>>,
    /// What they all take.
    bytes: usize,
    /// Which drawing this is, counted.
    drawing: u32,
}

struct One<V> {
    value: V,
    bytes: usize,
    /// The last drawing that used it: a band's raster, which shares what's kept, says so too.
    used: AtomicU32,
}

impl<V: Clone> Clone for One<V> {
    fn clone(&self) -> One<V> {
        One {
            value: self.value.clone(),
            bytes: self.bytes,
            used: AtomicU32::new(self.used.load(Ordering::Relaxed)),
        }
    }
}

impl<K, V> Default for Kept<K, V> {
    fn default() -> Kept<K, V> {
        Kept {
            made: SlimMap::default(),
            bytes: 0,
            drawing: 0,
        }
    }
}

/// What's kept of a path, by how much memory it holds besides itself.
pub(crate) trait Holds {
    fn holds(&self) -> usize;
}

impl<K: Eq + Hash, V: Holds> Kept<K, V> {
    /// Lets go of what the last drawing didn't use, when there's more than the budget, before the next.
    pub(crate) fn trim(&mut self) {
        let last = self.drawing;
        self.drawing = last.wrapping_add(1);
        if self.bytes > MOST {
            let bytes = &mut self.bytes;
            self.made.retain(|_, one| {
                let keep = *one.used.get_mut() == last;
                if !keep {
                    *bytes -= one.bytes;
                }
                keep
            });
        }
    }

    /// What `key` keeps, for this drawing to use.
    pub(crate) fn get(&self, key: &K) -> Option<&V> {
        let one = self.made.get(key)?;
        // Written once, as the threads that draw all read it.
        if one.used.load(Ordering::Relaxed) != self.drawing {
            one.used.store(self.drawing, Ordering::Relaxed);
        }
        Some(&one.value)
    }

    pub(crate) fn insert(&mut self, key: K, value: V) {
        let bytes = size_of::<(K, One<V>)>() + value.holds();
        let one = One {
            value,
            bytes,
            used: AtomicU32::new(self.drawing),
        };
        self.bytes += bytes;
        if let Some(old) = self.made.insert(key, one) {
            self.bytes -= old.bytes;
        }
    }

    pub(crate) fn remove(&mut self, key: &K) -> Option<V> {
        let one = self.made.remove(key)?;
        self.bytes -= one.bytes;
        Some(one.value)
    }
}

#[cfg(test)]
mod tests;

//! A hash map that takes little code. The standard library's is written out again for each kind of key and value it
//! holds, three kilobytes or so at a time, and Ruin has over a hundred kinds. Here the items are in a list, in the
//! order they came, and the table that finds them holds only numbers, so there's one of it for all of them. A map of
//! a few items has no table: they're looked at one by one.
//!
//! Taking an item out puts the last one in its place.

use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, BuildHasherDefault, Hash};
use std::ops::Index;
use std::vec::Vec;

use super::FastHasher;

/// Up to this many items are looked at one by one.
const FEW: usize = 8;
const FREE: u32 = u32::MAX;

/// Where the items of a map are, by their hashes: open addressing, at most three quarters full.
#[derive(Clone, Default)]
struct Table {
    /// An item's hash and its place in the list. A power of two of them, or none while there are few items.
    slots: Vec<(u32, u32)>,
}

impl Table {
    /// The next place of an item with `hash` from slot `at` on, which goes past it.
    fn next(&self, hash: u32, at: &mut u32) -> Option<usize> {
        let mask = self.slots.len() - 1;
        loop {
            let (h, place) = self.slots[*at as usize & mask];
            *at = at.wrapping_add(1);
            if place == FREE {
                return None;
            }
            if h == hash {
                return Some(place as usize);
            }
        }
    }

    fn put(&mut self, hash: u32, place: u32) {
        let mask = self.slots.len() - 1;
        let mut at = hash as usize & mask;
        while self.slots[at].1 != FREE {
            at = (at + 1) & mask;
        }
        self.slots[at] = (hash, place);
    }

    /// Makes room for `items`, those in it put where they go in a larger table.
    fn grow(&mut self, items: usize) {
        let slots = (items * 4 / 3 + 1).next_power_of_two();
        if slots > self.slots.len() {
            let old = std::mem::replace(&mut self.slots, vec![(0, FREE); slots]);
            for (hash, place) in old {
                if place != FREE {
                    self.put(hash, place);
                }
            }
        }
    }

    fn slot_of(&self, hash: u32, place: u32) -> usize {
        let mask = self.slots.len() - 1;
        let mut at = hash as usize & mask;
        while self.slots[at].1 != place {
            at = (at + 1) & mask;
        }
        at
    }

    /// Takes out the item at `place`, and says that the one with hash `moved` at `last` is there now.
    fn take(&mut self, hash: u32, place: u32, moved: u32, last: u32) {
        let mask = self.slots.len() - 1;
        let mut hole = self.slot_of(hash, place);
        if last != place {
            let at = self.slot_of(moved, last);
            self.slots[at].1 = place;
        }
        // Those after it that would be found no more, past a free slot, move up.
        let mut at = hole;
        loop {
            at = (at + 1) & mask;
            let (h, p) = self.slots[at];
            if p == FREE {
                break;
            }
            if at.wrapping_sub(h as usize & mask) & mask >= at.wrapping_sub(hole) & mask {
                self.slots[hole] = (h, p);
                hole = at;
            }
        }
        self.slots[hole].1 = FREE;
    }

    fn clear(&mut self) {
        self.slots.fill((0, FREE));
    }
}

/// See the [module](self).
#[derive(Clone)]
pub struct Map<K, V> {
    items: Vec<(K, V)>,
    table: Table,
}

fn hash_of<Q: Hash + ?Sized>(key: &Q) -> u32 {
    BuildHasherDefault::<FastHasher>::default().hash_one(key) as u32
}

impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Map {
            items: Vec::new(),
            table: Table::default(),
        }
    }
}

impl<K, V> Map<K, V> {
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.items.capacity()
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.table.clear();
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter(self.items.iter())
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut(self.items.iter_mut())
    }

    pub fn keys(&self) -> impl ExactSizeIterator<Item = &K> + DoubleEndedIterator + Clone {
        self.items.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl ExactSizeIterator<Item = &V> + DoubleEndedIterator + Clone {
        self.items.iter().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl ExactSizeIterator<Item = &mut V> {
        self.items.iter_mut().map(|(_, v)| v)
    }

    pub fn into_keys(self) -> impl ExactSizeIterator<Item = K> {
        self.items.into_iter().map(|(k, _)| k)
    }

    pub fn into_values(self) -> impl ExactSizeIterator<Item = V> {
        self.items.into_iter().map(|(_, v)| v)
    }

    pub fn drain(&mut self) -> std::vec::Drain<'_, (K, V)> {
        self.table.clear();
        self.items.drain(..)
    }
}

impl<K: Eq + Hash, V> Map<K, V> {
    pub fn with_capacity(items: usize) -> Self {
        let mut map = Self::default();
        map.reserve(items);
        map
    }

    pub fn with_capacity_and_hasher(items: usize, _: BuildHasherDefault<FastHasher>) -> Self {
        Self::with_capacity(items)
    }

    pub fn reserve(&mut self, more: usize) {
        self.items.reserve(more);
        let items = self.items.len() + more;
        if items > FEW {
            self.index(items);
        }
    }

    /// Makes room in the table for `items`, putting those there are in it when it's new.
    fn index(&mut self, items: usize) {
        let new = self.table.slots.is_empty();
        self.table.grow(items);
        if new {
            for (place, (k, _)) in self.items.iter().enumerate() {
                self.table.put(hash_of(k), place as u32);
            }
        }
    }

    #[inline]
    fn place<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        if self.items.is_empty() {
            return None;
        }
        self.find(key)
    }

    fn find<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        if self.table.slots.is_empty() {
            return self.items.iter().position(|(k, _)| k.borrow() == key);
        }
        let hash = hash_of(key);
        let mut at = hash;
        while let Some(place) = self.table.next(hash, &mut at) {
            if self.items[place].0.borrow() == key {
                return Some(place);
            }
        }
        None
    }

    /// Puts in an item whose key isn't there, and gives its place.
    fn push(&mut self, key: K, value: V) -> usize {
        let place = self.items.len();
        if place >= FEW {
            self.index(place + 1);
        }
        if !self.table.slots.is_empty() {
            self.table.put(hash_of(&key), place as u32);
        }
        self.items.push((key, value));
        place
    }

    fn take(&mut self, place: usize) -> (K, V) {
        if !self.table.slots.is_empty() {
            let last = self.items.len() - 1;
            let [hash, moved] = [place, last].map(|i| hash_of(&self.items[i].0));
            self.table.take(hash, place as u32, moved, last as u32);
        }
        self.items.swap_remove(place)
    }

    #[inline]
    pub fn get<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.place(key).map(|i| &self.items[i].1)
    }

    #[inline]
    pub fn get_mut<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        self.place(key).map(|i| &mut self.items[i].1)
    }

    pub fn get_key_value<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
    {
        self.place(key).map(|i| (&self.items[i].0, &self.items[i].1))
    }

    #[inline]
    pub fn contains_key<Q: Eq + Hash + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.place(key).is_some()
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(i) = self.place(&key) {
            return Some(std::mem::replace(&mut self.items[i].1, value));
        }
        self.push(key, value);
        None
    }

    pub fn remove<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.remove_entry(key).map(|(_, v)| v)
    }

    pub fn remove_entry<Q: Eq + Hash + ?Sized>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
    {
        let i = self.place(key)?;
        Some(self.take(i))
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        let mut i = 0;
        while let Some((k, v)) = self.items.get_mut(i) {
            if keep(k, v) {
                i += 1;
            } else {
                self.take(i);
            }
        }
    }

    pub fn shrink_to_fit(&mut self) {
        self.items.shrink_to_fit();
    }

    pub fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        match self.place(&key) {
            Some(place) => Entry::Occupied(OccupiedEntry { map: self, place }),
            None => Entry::Vacant(VacantEntry { map: self, key }),
        }
    }
}

pub enum Entry<'a, K, V> {
    Occupied(OccupiedEntry<'a, K, V>),
    Vacant(VacantEntry<'a, K, V>),
}

pub struct OccupiedEntry<'a, K, V> {
    map: &'a mut Map<K, V>,
    place: usize,
}

pub struct VacantEntry<'a, K, V> {
    map: &'a mut Map<K, V>,
    key: K,
}

impl<'a, K: Eq + Hash, V> Entry<'a, K, V> {
    pub fn or_insert(self, value: V) -> &'a mut V {
        self.or_insert_with(|| value)
    }

    pub fn or_insert_with(self, value: impl FnOnce() -> V) -> &'a mut V {
        match self {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(value()),
        }
    }

    pub fn or_insert_with_key(self, value: impl FnOnce(&K) -> V) -> &'a mut V {
        match self {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let value = value(&e.key);
                e.insert(value)
            }
        }
    }

    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }

    #[must_use]
    pub fn and_modify(mut self, change: impl FnOnce(&mut V)) -> Self {
        if let Entry::Occupied(e) = &mut self {
            change(e.get_mut());
        }
        self
    }

    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(e) => e.key(),
            Entry::Vacant(e) => &e.key,
        }
    }
}

impl<'a, K: Eq + Hash, V> OccupiedEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        &self.map.items[self.place].0
    }

    pub fn get(&self) -> &V {
        &self.map.items[self.place].1
    }

    pub fn get_mut(&mut self) -> &mut V {
        &mut self.map.items[self.place].1
    }

    pub fn into_mut(self) -> &'a mut V {
        &mut self.map.items[self.place].1
    }

    pub fn insert(&mut self, value: V) -> V {
        std::mem::replace(self.get_mut(), value)
    }

    pub fn remove(self) -> V {
        self.map.take(self.place).1
    }
}

impl<'a, K: Eq + Hash, V> VacantEntry<'a, K, V> {
    pub fn key(&self) -> &K {
        &self.key
    }

    pub fn insert(self, value: V) -> &'a mut V {
        let place = self.map.push(self.key, value);
        &mut self.map.items[place].1
    }
}

impl<K: Eq + Hash + Borrow<Q>, V, Q: Eq + Hash + ?Sized> Index<&Q> for Map<K, V> {
    type Output = V;

    fn index(&self, key: &Q) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

impl<K: Eq + Hash, V> Extend<(K, V)> for Map<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, items: I) {
        for (k, v) in items {
            self.insert(k, v);
        }
    }
}

impl<'a, K: Eq + Hash + Copy, V: Copy> Extend<(&'a K, &'a V)> for Map<K, V> {
    fn extend<I: IntoIterator<Item = (&'a K, &'a V)>>(&mut self, items: I) {
        for (&k, &v) in items {
            self.insert(k, v);
        }
    }
}

impl<K: Eq + Hash, V> FromIterator<(K, V)> for Map<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(items: I) -> Self {
        let mut map = Self::default();
        map.extend(items);
        map
    }
}

impl<K: Eq + Hash, V, const N: usize> From<[(K, V); N]> for Map<K, V> {
    fn from(items: [(K, V); N]) -> Self {
        items.into_iter().collect()
    }
}

impl<K, V> IntoIterator for Map<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

pub struct Iter<'a, K, V>(std::slice::Iter<'a, (K, V)>);

impl<K, V> Clone for Iter<'_, K, V> {
    fn clone(&self) -> Self {
        Iter(self.0.clone())
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(k, v)| (k, v))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}

impl<'a, K, V> IntoIterator for &'a Map<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct IterMut<'a, K, V>(std::slice::IterMut<'a, (K, V)>);

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(k, v)| (&*k, v))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<K, V> ExactSizeIterator for IterMut<'_, K, V> {}

impl<'a, K, V> IntoIterator for &'a mut Map<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<K: Eq + Hash, V: PartialEq> PartialEq for Map<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

impl<K: Eq + Hash, V: Eq> Eq for Map<K, V> {}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for Map<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::super::FastMap;
    use super::*;
    use std::collections::HashMap;

    /// Everything done to one is done to a standard one, and they stay the same.
    #[test]
    fn it_does_as_the_standard_librarys() {
        let mut state = 7u32;
        let mut random = move |below: u32| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) % below
        };
        for keys in [6, 40, 3000] {
            let (mut mine, mut theirs) = (Map::<u32, u32>::default(), HashMap::new());
            for step in 0..20_000 {
                let (k, v) = (random(keys), random(100));
                match random(12) {
                    0..5 => assert_eq!(mine.insert(k, v), theirs.insert(k, v)),
                    5..8 => assert_eq!(mine.remove(&k), theirs.remove(&k)),
                    8 | 9 => {
                        *mine.entry(k).or_insert(v) = {
                            let e = theirs.entry(k).or_insert(v);
                            *e += 1;
                            *e
                        }
                    }
                    10 if step % 97 == 0 => {
                        mine.retain(|k, _| k % 3 != 0);
                        theirs.retain(|k, _| k % 3 != 0);
                    }
                    11 if step % 501 == 0 => {
                        mine.clear();
                        theirs.clear();
                    }
                    _ => assert_eq!(mine.get(&k), theirs.get(&k)),
                }
                assert_eq!(mine.len(), theirs.len());
            }
            let mut all: Vec<_> = mine.iter().map(|(&k, &v)| (k, v)).collect();
            let mut same: Vec<_> = theirs.into_iter().collect();
            all.sort_unstable();
            same.sort_unstable();
            assert_eq!(all, same);
        }
    }

    #[test]
    fn it_keeps_the_order_items_came_in() {
        let map: Map<&str, usize> = ["d", "a", "c", "b"].into_iter().zip(0..).collect();
        assert_eq!(map.keys().copied().collect::<Vec<_>>(), ["d", "a", "c", "b"]);
    }

    #[test]
    fn strings_are_found_by_what_they_say() {
        let mut map: FastMap<String, u32> = FastMap::default();
        for i in 0..100 {
            map.insert(i.to_string(), i);
        }
        assert_eq!((map["42"], map.get("100")), (42, None));
    }
}

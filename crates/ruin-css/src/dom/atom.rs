//! Interned names: tags, classes, ids and attribute names compare as integers.

use std::num::NonZeroU32;
use std::sync::Arc;

use crate::hash::FastMap;

/// An interned string; compare atoms from the same [`Atoms`] only.
///
/// Its index plus one, never zero, so that an `Option<Atom>` (an element's id) takes no more room than an atom.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Atom(NonZeroU32);

impl Atom {
    fn at(index: usize) -> Atom {
        Atom(NonZeroU32::new(index as u32 + 1).expect("fewer than u32::MAX names"))
    }

    /// Its place in its [`Atoms`], counting from 0 in the order names were first interned.
    #[inline]
    #[doc(hidden)]
    pub fn index(self) -> usize {
        (self.0.get() - 1) as usize
    }
}

/// As the index it is, `Atom(0)` for the first name.
impl std::fmt::Debug for Atom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Atom").field(&self.index()).finish()
    }
}

/// The intern table a document's tree and style sheets share. A name is kept once, shared by the table and
/// the list: one allocation for each new name.
#[derive(Clone, Debug, Default)]
pub struct Atoms {
    map: FastMap<Arc<str>, Atom>,
    names: Vec<Arc<str>>,
    /// `svg`'s atom once interned, asked for with every text that changes (is it in a drawing?).
    svg: Option<Atom>,
}

impl Atoms {
    pub fn intern(&mut self, s: &str) -> Atom {
        if let Some(&a) = self.map.get(s) {
            return a;
        }
        self.add(Arc::from(s))
    }

    /// Interns a name that isn't in the table yet.
    fn add(&mut self, name: Arc<str>) -> Atom {
        let a = Atom::at(self.names.len());
        let s = &*name;
        if s == "svg" {
            self.svg = Some(a);
        }
        self.names.push(name.clone());
        self.map.insert(name, a);
        a
    }

    /// Interns every name of `other`, in `other`'s order, and says where each of its atoms is here. This table
    /// ends up as interning those names one by one would leave it; the names themselves are shared, not copied.
    pub fn adopt(&mut self, other: &Atoms) -> AtomMap {
        // Room for at least as many new names as `other` has more than this table, to grow once, not a step at a time.
        let more = other.names.len().saturating_sub(self.names.len());
        self.map.reserve(more);
        self.names.reserve(more);
        AtomMap(
            other
                .names
                .iter()
                .map(|name| match self.map.get(&**name) {
                    Some(&a) => a,
                    None => self.add(name.clone()),
                })
                .collect(),
        )
    }

    /// The names in the order they were interned: `Atom(0)`'s first.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(|n| &**n)
    }

    /// [`Atoms::get`] of `svg`, without looking it up.
    pub fn svg(&self) -> Option<Atom> {
        self.svg
    }

    /// An atom that no name has yet, so nothing in the tree does either: what to compare with for a name that was
    /// never interned. The next name interned takes it, so it's good only until then.
    pub(crate) fn unused(&self) -> Atom {
        Atom::at(self.names.len())
    }

    /// The atom for `s` if it was ever interned: a selector naming a class no element has can't match.
    pub fn get(&self, s: &str) -> Option<Atom> {
        self.map.get(s).copied()
    }

    /// How many names are interned: every atom's index is below it.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn name(&self, a: Atom) -> &str {
        &self.names[a.index()]
    }
}

/// Where one table's atoms are in another, from [`Atoms::adopt`].
#[derive(Clone, Debug)]
pub struct AtomMap(Vec<Atom>);

impl AtomMap {
    /// The atom here for `a`, an atom of the table adopted.
    pub fn get(&self, a: Atom) -> Atom {
        self.0[a.index()]
    }

    /// Whether every atom is the same in both tables, so nothing needs translating.
    pub fn is_identity(&self) -> bool {
        self.0.iter().enumerate().all(|(i, a)| a.index() == i)
    }
}

//! State for lists, trees and editable grids. An item's key belongs to the model. Its place in a
//! sorted view, and the widget showing it, can both change without changing what is selected or edited.
//!
//! Use an [`Axis`] for each dimension that scrolls. [`Tree`] gives an axis the open branches in display
//! order. [`Selection`] and [`Edits`] live outside the view so a hidden item keeps its state.
//! With the `widgets` feature, `widgets::Grid` and `widgets::draft_field` do the drawing and input.
//!
//! ```
//! use ruin::collections::{Edits, EditError};
//! let mut edits = Edits::default();
//! edits.begin(52_341, "untitled");
//! edits.update(&52_341, "map").unwrap();
//! // A server update arrived before Save. Keep the unsaved name for the user to review.
//! assert_eq!(edits.commit(&52_341, Some(&"castle")), Err(EditError::Conflict));
//! assert_eq!(edits.get(&52_341).unwrap().after, "map");
//! edits.rebase(&52_341, "castle").unwrap();
//! let rename = edits.commit(&52_341, Some(&"castle")).unwrap();
//! assert_eq!((rename.before, rename.after), ("castle", "map"));
//! ```

mod axis;
mod edits;
#[cfg(test)]
mod tests;

pub use axis::{Axis, AxisError};
pub use edits::{Edit, EditError, Edits};

use std::collections::HashSet;
use std::hash::Hash;

/// A multiple selection with an anchor for Shift presses. Filtering a key out of the displayed
/// order doesn't remove it from the selection. Use [`Self::retain`] when an item is deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection<K: Eq + Hash> {
    chosen: HashSet<K>,
    anchor: Option<K>,
    current: Option<K>,
}

impl<K: Eq + Hash> Default for Selection<K> {
    fn default() -> Self {
        Self {
            chosen: HashSet::new(),
            anchor: None,
            current: None,
        }
    }
}

impl<K: Eq + Hash> Selection<K> {
    /// Last key acted on, including one toggled off.
    pub fn current(&self) -> Option<&K> {
        self.current.as_ref()
    }

    /// Where a range begins.
    pub fn anchor(&self) -> Option<&K> {
        self.anchor.as_ref()
    }

    /// The selected keys, in unspecified order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &K> {
        self.chosen.iter()
    }

    /// Whether a row is selected, even when it's out of view.
    pub fn contains(&self, key: &K) -> bool {
        self.chosen.contains(key)
    }

    /// Forget the selection and the range anchor.
    pub fn clear(&mut self) {
        self.chosen.clear();
        self.anchor = None;
        self.current = None;
    }

    /// Forget keys absent from the model, including an absent range anchor.
    pub fn retain(&mut self, keep: impl Fn(&K) -> bool) {
        self.chosen.retain(&keep);
        self.anchor = self.anchor.take().filter(&keep);
        self.current = self.current.take().filter(keep);
    }
}

impl<K: Clone + Eq + Hash> Selection<K> {
    /// Choose just this key and start a new range.
    pub fn select(&mut self, key: K) {
        self.clear();
        self.toggle(key);
    }

    /// Add or remove a key and start a new range from it.
    pub fn toggle(&mut self, key: K) {
        self.current = Some(key.clone());
        self.anchor = Some(key.clone());
        if !self.chosen.remove(&key) {
            self.chosen.insert(key);
        }
    }

    /// Select the inclusive range between the anchor and `key` in the current order. An absent anchor
    /// starts a new selection at `key`. An absent target leaves the selection unchanged and returns false.
    pub fn extend(&mut self, order: &[K], key: K) -> bool {
        let Some(end) = order.iter().position(|k| k == &key) else {
            return false;
        };
        let start = self.anchor().and_then(|a| order.iter().position(|k| k == a));
        self.range(order, start, end, key);
        true
    }

    /// As [`Self::extend`], with an indexed lookup at each end of the range.
    pub fn extend_in(&mut self, axis: &Axis<K>, key: K) -> bool {
        let Some(end) = axis.index(&key) else { return false };
        self.range(axis.keys(), self.anchor().and_then(|a| axis.index(a)), end, key);
        true
    }

    fn range(&mut self, order: &[K], start: Option<usize>, end: usize, key: K) {
        let Some(start) = start else {
            self.select(key);
            return;
        };
        self.chosen.clear();
        self.chosen
            .extend(order[start.min(end)..=start.max(end)].iter().cloned());
        self.current = Some(key);
    }
}

/// Tree expansion by key. Collapsing a parent preserves which branches under it were open.
#[derive(Debug, Clone)]
pub struct Tree<K> {
    open: HashSet<K>,
}

impl<K> Default for Tree<K> {
    fn default() -> Self {
        Self { open: HashSet::new() }
    }
}

/// One row in [`Tree::rows`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRow<K> {
    /// The model identity, unique across branches.
    pub key: K,
    /// Zero for a root, one for its children, and so on.
    pub depth: usize,
}

impl<K: Eq + Hash> Tree<K> {
    /// Whether this branch is expanded.
    pub fn is_open(&self, key: &K) -> bool {
        self.open.contains(key)
    }

    /// Expand a branch, or collapse one that is already expanded. Returns its new state.
    pub fn toggle(&mut self, key: K) -> bool {
        !self.open.remove(&key) && self.open.insert(key)
    }

    /// Walk the displayed branches in order, without recursing or asking for children of closed nodes.
    /// A repeated key, including a cycle, stops the walk and returns that key as an error.
    pub fn rows<I, J>(&self, roots: I, mut children: impl FnMut(&K) -> J) -> Result<Vec<TreeRow<K>>, K>
    where
        K: Clone,
        I: IntoIterator<Item = K>,
        J: IntoIterator<Item = K>,
        J::IntoIter: DoubleEndedIterator,
    {
        let mut stack: Vec<_> = roots.into_iter().map(|key| TreeRow { key, depth: 0 }).collect();
        stack.reverse();
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        while let Some(row) = stack.pop() {
            if !seen.insert(row.key.clone()) {
                return Err(row.key);
            }
            if self.is_open(&row.key) {
                let depth = row.depth + 1;
                stack.extend(children(&row.key).into_iter().rev().map(|key| TreeRow { key, depth }));
            }
            rows.push(row);
        }
        Ok(rows)
    }
}

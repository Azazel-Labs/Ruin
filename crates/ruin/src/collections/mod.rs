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

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::ops::Range;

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
    pub fn rows<I, J>(&self, roots: I, children: impl FnMut(&K) -> J) -> Result<Vec<TreeRow<K>>, K>
    where
        K: Clone,
        I: IntoIterator<Item = K>,
        J: IntoIterator<Item = K>,
    {
        self.window(roots, 0..usize::MAX, children)
    }

    /// Return a slice of a tree as it is discovered. Stops before requesting children of the
    /// last row in the window and consumes sibling iterators lazily. Checks the keys preceding
    /// the window too. Use [`Self::index`] for repeated scrolling over the same snapshot.
    ///
    /// A key may be any enum, for instance `File(id)`, `Loading(parent)` or `Retry(parent)`.
    /// Return a placeholder child while a branch is loading and replace it when data arrives.
    pub fn window<I, J>(
        &self,
        roots: I,
        range: Range<usize>,
        children: impl FnMut(&K) -> J,
    ) -> Result<Vec<TreeRow<K>>, K>
    where
        K: Clone,
        I: IntoIterator<Item = K>,
        J: IntoIterator<Item = K>,
    {
        self.walk(roots, range, children).map(|index| index.rows)
    }

    /// Index a snapshot of all displayed rows once for fast jumps by key or range.
    /// Rebuild when expansion or child lists change. A closed branch's children are never read.
    pub fn index<I, J>(&self, roots: I, children: impl FnMut(&K) -> J) -> Result<TreeIndex<K>, K>
    where
        K: Clone,
        I: IntoIterator<Item = K>,
        J: IntoIterator<Item = K>,
    {
        self.walk(roots, 0..usize::MAX, children)
    }

    fn walk<I, J>(&self, roots: I, range: Range<usize>, mut children: impl FnMut(&K) -> J) -> Result<TreeIndex<K>, K>
    where
        K: Clone,
        I: IntoIterator<Item = K>,
        J: IntoIterator<Item = K>,
    {
        let mut roots = roots.into_iter();
        let mut stack: Vec<J::IntoIter> = Vec::new();
        let mut positions = HashMap::new();
        let mut rows = Vec::new();
        while !range.is_empty() && positions.len() < range.end {
            let key = if let Some(siblings) = stack.last_mut() {
                let Some(k) = siblings.next() else {
                    stack.pop();
                    continue;
                };
                k
            } else if let Some(k) = roots.next() {
                k
            } else {
                break;
            };
            let at = positions.len();
            if positions.insert(key.clone(), at).is_some() {
                return Err(key);
            }
            let depth = stack.len();
            if positions.len() < range.end && self.is_open(&key) {
                stack.push(children(&key).into_iter());
            }
            if at >= range.start {
                rows.push(TreeRow { key, depth });
            }
        }
        Ok(TreeIndex { positions, rows })
    }
}

/// A flat snapshot of expanded branches. Both range lookup and key lookup take expected constant
/// time. No model callbacks run when scrolling or jumping to a different subtree.
#[derive(Clone, Debug)]
pub struct TreeIndex<K> {
    positions: HashMap<K, usize>,
    rows: Vec<TreeRow<K>>,
}

impl<K: Eq + Hash> TreeIndex<K> {
    /// The display order, for building a row [`Axis`] once per snapshot.
    pub fn rows(&self) -> &[TreeRow<K>] {
        &self.rows
    }

    /// Scroll to this item's display position, if it's still shown.
    pub fn position(&self, key: &K) -> Option<usize> {
        self.positions.get(key).copied()
    }

    /// Borrow only the rows in a viewport. A range beyond the end is clipped.
    pub fn window(&self, range: Range<usize>) -> &[TreeRow<K>] {
        self.rows
            .get(range.start..range.end.min(self.rows.len()))
            .unwrap_or_default()
    }
}

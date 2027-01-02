//! Undo and redo for an application's own data. Keep one [`History`] per independent
//! document. An edit can be as small as a changed coordinate, or a whole deleted object.
//! Record it **after** applying it. When moving through the history, apply edits directly
//! without recording them again.
//!
//! Here a level editor moves two lights as one step. The same light can move more than
//! once in a step, so undo visits its edits in reverse order.
//!
//! ```
//! use ruin::history::History;
//!
//! struct Move { light: usize, from: i32, to: i32 }
//! let mut lights = [10, 30];
//! let mut history = History::new(50);
//! history.begin("Align lights");
//! for (light, to) in [(0, 15), (1, 20), (0, 20)] {
//!     let from = std::mem::replace(&mut lights[light], to);
//!     history.record("Move", Move { light, from, to });
//! }
//! history.commit();
//! assert_eq!(history.undo_label(), Some("Align lights"));
//! history.undo(|m| lights[m.light] = m.from);
//! assert_eq!(lights, [10, 30]);
//! assert!(history.is_saved());
//! history.redo(|m| lights[m.light] = m.to);
//! assert_eq!(lights, [20, 20]);
//! history.mark_saved();
//! ```
//!
//! Ruin's text fields have their own histories. A host can use
//! [`Document::undo_text`](crate::Document::undo_text) for the active editor.

use std::collections::VecDeque;

#[derive(Debug, Clone)]
struct Step<T> {
    label: String,
    edits: Vec<T>,
}

/// A bounded sequence of undoable steps. Every step has a label for menus and
/// contains one or more edits. Edits need no trait implementations.
///
/// The initial position counts as saved. After saving the model, call
/// [`mark_saved`](Self::mark_saved). Undo and redo can return to that position.
/// A new edit after undo discards the redo steps, including a save point in them.
#[derive(Debug, Clone)]
pub struct History<T> {
    steps: VecDeque<Step<T>>,
    limit: usize,
    // Number of applied steps. The next one, if present, would be redone.
    cursor: usize,
    saved: Option<usize>,
    pending: Vec<T>,
    groups: Vec<(String, usize)>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(100)
    }
}

impl<T> History<T> {
    /// Keeps up to `limit` completed steps (100 by default). Zero disables storage
    /// while allowing a transaction to roll back before it is committed.
    pub fn new(limit: usize) -> Self {
        Self {
            steps: VecDeque::new(),
            limit,
            cursor: 0,
            saved: Some(0),
            pending: Vec::new(),
            groups: Vec::new(),
        }
    }

    /// Forgets all edits, including open transactions, without changing the model.
    /// Its current state becomes the saved state. Use this when loading another file.
    pub fn clear(&mut self) {
        *self = Self::new(self.limit);
    }

    /// Records one change already made to the model. In a transaction the outer
    /// label describes the step. Omit changes that had no effect.
    pub fn record(&mut self, label: impl Into<String>, edit: T) {
        if self.in_transaction() {
            self.pending.push(edit);
        } else {
            self.push(label.into(), vec![edit]);
        }
    }

    /// Records an edit, combining it with the previous single edit when `merge`
    /// returns their replacement. Return `None` to start a new step. For example,
    /// combine adjacent positions of the same object during one drag, retaining
    /// its original position and the latest destination. The first label wins.
    ///
    /// A transaction, a saved position and an undo with redo available each prevent
    /// merging. Include the gesture ID in the edit to separate consecutive drags.
    pub fn record_or_merge(&mut self, label: impl Into<String>, edit: T, merge: impl FnOnce(&T, &T) -> Option<T>) {
        if let Some(last) = self.merge_target()
            && let Some(replacement) = merge(last, &edit)
        {
            *last = replacement;
        } else {
            self.record(label, edit);
        }
    }

    pub(crate) fn merge_target(&mut self) -> Option<&mut T> {
        if self.in_transaction() || self.saved == Some(self.cursor) || self.cursor != self.steps.len() {
            return None;
        }
        let [last] = self.steps.back_mut()?.edits.as_mut_slice() else {
            return None;
        };
        Some(last)
    }

    /// Starts a transaction. Transactions can nest. Undo and redo are unavailable
    /// until the outermost one ends. An empty transaction leaves redo intact.
    pub fn begin(&mut self, label: impl Into<String>) {
        self.groups.push((label.into(), self.pending.len()));
    }

    /// Whether a [`begin`](Self::begin) is still waiting for a commit or rollback.
    pub fn in_transaction(&self) -> bool {
        !self.groups.is_empty()
    }

    /// Ends the innermost transaction, keeping its edits. Returns false if none
    /// was open. Only the outermost commit creates a step.
    pub fn commit(&mut self) -> bool {
        let Some((label, _)) = self.groups.pop() else {
            return false;
        };
        if !self.in_transaction() && !self.pending.is_empty() {
            let edits = std::mem::take(&mut self.pending);
            self.push(label, edits);
        }
        true
    }

    /// Reverses and discards the innermost transaction. Returns false when none
    /// was open. Steps available for redo before the transaction are preserved.
    pub fn rollback(&mut self, mut revert: impl FnMut(&T)) -> bool {
        let Some((_, start)) = self.groups.pop() else {
            return false;
        };
        for edit in self.pending.drain(start..).rev() {
            revert(&edit);
        }
        true
    }

    fn push(&mut self, label: String, edits: Vec<T>) {
        self.steps.truncate(self.cursor);
        self.saved = self.saved.filter(|&s| s <= self.cursor);
        self.steps.push_back(Step { label, edits });
        self.cursor += 1;
        if self.cursor > self.limit {
            self.forget_oldest();
        }
    }

    /// An additional budget for retained payloads, checked after recording a change.
    pub(crate) fn bound_bytes(&mut self, limit: usize, size: impl Fn(&T) -> usize) -> usize {
        debug_assert!(self.cursor == self.steps.len() && !self.in_transaction());
        let mut bytes = 0;
        let mut keep = 0;
        for step in self.steps.iter().rev() {
            let cost = step.edits.iter().map(&size).sum::<usize>();
            if cost > limit - bytes {
                break;
            }
            bytes += cost;
            keep += 1;
        }
        while self.cursor > keep {
            self.forget_oldest();
        }
        bytes
    }

    fn forget_oldest(&mut self) {
        self.steps.pop_front();
        self.cursor -= 1;
        self.saved = self.saved.and_then(|s| s.checked_sub(1));
    }

    /// Marks the current position as saved. Returns false during a transaction.
    pub fn mark_saved(&mut self) -> bool {
        if self.in_transaction() {
            return false;
        }
        self.saved = Some(self.cursor);
        true
    }

    /// Whether the model is back at its saved position. This checks the history
    /// position, without comparing the contents of the model.
    pub fn is_saved(&self) -> bool {
        self.pending.is_empty() && self.saved == Some(self.cursor)
    }

    /// Whether [`undo`](Self::undo) can take a step back.
    pub fn can_undo(&self) -> bool {
        !self.in_transaction() && self.cursor > 0
    }

    /// Whether [`redo`](Self::redo) can take a step forward.
    pub fn can_redo(&self) -> bool {
        !self.in_transaction() && self.cursor < self.steps.len()
    }

    /// The label of the next step back, if available.
    pub fn undo_label(&self) -> Option<&str> {
        self.can_undo().then(|| self.steps[self.cursor - 1].label.as_str())
    }

    /// The label of the next step forward, if available.
    pub fn redo_label(&self) -> Option<&str> {
        self.can_redo().then(|| self.steps[self.cursor].label.as_str())
    }

    /// Reverses one step, visiting its edits last to first. Returns false if
    /// unavailable. The callback must be able to reverse every edit in the step.
    pub fn undo(&mut self, mut revert: impl FnMut(&T)) -> bool {
        if !self.can_undo() {
            return false;
        }
        for edit in self.steps[self.cursor - 1].edits.iter().rev() {
            revert(edit);
        }
        self.cursor -= 1;
        true
    }

    /// Reapplies one step, visiting its edits first to last. Returns false if
    /// unavailable. The callback must be able to apply every edit in the step.
    pub fn redo(&mut self, mut apply: impl FnMut(&T)) -> bool {
        if !self.can_redo() {
            return false;
        }
        for edit in &self.steps[self.cursor].edits {
            apply(edit);
        }
        self.cursor += 1;
        true
    }
}

#[cfg(test)]
mod tests;

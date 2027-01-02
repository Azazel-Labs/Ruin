//! A field keeps the bytes that changed and the selection that preceded each edit.
//! Direct edits and replays share the code that moves the other users' carets.

use super::{Document, Field, KeyOutcome, Selection, User};
use crate::history::History;
use std::ops::Range;

// Bound retained text independently of the step count. Reversing a very large paste
// would need the whole paste for redo, so that edit establishes a new baseline.
const LIMIT: usize = 1024 * 1024;
// Repeated backspace prepends characters to the inverse. Bound how far they move.
const RUN_LIMIT: usize = 4096;

#[derive(Debug, Default)]
pub(super) struct TextHistory {
    steps: History<Edit>,
    run: Option<(User, Origin, f64)>,
    // Conservative until the next trim. Eviction and branching only lower actual usage.
    bytes: usize,
}

#[derive(Debug)]
struct Edit {
    at: usize,
    removed: String,
    inserted: String,
    before: (usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    Typing,
    Delete,
    Backspace,
    Preedit,
    Commit,
    Single,
}

impl Edit {
    fn size(&self) -> usize {
        self.inserted.len() + self.removed.len()
    }

    fn extend(&mut self, origin: Origin, at: Range<usize>, removed: &str, inserted: &str) -> bool {
        if origin != Origin::Commit && self.size() >= RUN_LIMIT {
            return false;
        }
        match origin {
            Origin::Typing | Origin::Commit if self.at + self.inserted.len() == at.start => {
                self.inserted.push_str(inserted);
            }
            Origin::Delete if self.at == at.start => self.removed.push_str(removed),
            Origin::Backspace if self.at == at.end => {
                self.at = at.start;
                self.removed.insert_str(0, removed);
            }
            _ => return false,
        }
        true
    }
}

impl Field {
    pub(super) fn break_run(&mut self) {
        if let Some(history) = &mut self.history {
            history.run = None;
        }
    }

    pub(super) fn remember(
        &mut self,
        (user, origin, time): (User, Origin, f64),
        before: Selection,
        at: Range<usize>,
        inserted: &str,
    ) {
        if self.password {
            return;
        }
        let removed = &self.value[at.clone()];
        if removed == inserted {
            self.break_run();
            return;
        }
        let bytes = removed.len() + inserted.len();
        if bytes > LIMIT {
            self.history = None;
            return;
        }
        let h = self.history.get_or_insert_with(Box::default);
        // winit clears the preedit immediately before delivering the committed text.
        // Its deletion still belongs to that replacement.
        let replacing = matches!(h.run, Some((who, Origin::Preedit, _)) if who == user);
        let origin = match origin {
            Origin::Preedit => origin,
            _ if before.anchor != before.caret => Origin::Single,
            Origin::Typing if replacing || self.preedit.user == Some(user) => Origin::Commit,
            Origin::Typing if inserted.chars().nth(1).is_some() || inserted.contains(['\n', '\t']) => Origin::Single,
            _ => origin,
        };
        let continues = h.run.is_some_and(|(who, previous, last)| {
            who == user
                && match origin {
                    // Starting composition may already have removed a selection. One undo
                    // reverses both halves of the replacement, however long it took.
                    Origin::Commit => previous == Origin::Preedit,
                    Origin::Typing | Origin::Backspace | Origin::Delete => {
                        previous == origin && (0.0..=1.0).contains(&(time - last))
                    }
                    _ => false,
                }
        });
        if !(continues
            && h.steps
                .merge_target()
                .is_some_and(|edit| edit.size() <= LIMIT - bytes && edit.extend(origin, at.clone(), removed, inserted)))
        {
            h.steps.record(
                "",
                Edit {
                    at: at.start,
                    removed: removed.to_owned(),
                    inserted: inserted.to_owned(),
                    before: (before.anchor, before.caret),
                },
            );
        }
        h.run = Some((user, origin, time));
        h.bytes += bytes;
        if h.bytes > LIMIT {
            h.bytes = h.steps.bound_bytes(LIMIT, Edit::size);
        }
    }
}

impl Document {
    fn history_field(&self, user: User) -> Option<usize> {
        let field = self.editing(user)?;
        if self.attr(field, "readonly").is_some() || self.attr(field, "disabled").is_some() {
            return None;
        }
        self.field_index(field)
    }

    fn text_history(&self, user: User) -> Option<&TextHistory> {
        self.fields.list[self.history_field(user)?].history.as_deref()
    }

    /// Whether the field `user` is editing has a change to undo.
    pub fn can_undo_text(&self, user: User) -> bool {
        #[cfg(feature = "code-editor")]
        if self.can_replay_code(user, false) {
            return true;
        }
        self.text_history(user).is_some_and(|h| h.steps.can_undo())
    }

    /// Whether the field `user` is editing has a change to redo.
    pub fn can_redo_text(&self, user: User) -> bool {
        #[cfg(feature = "code-editor")]
        if self.can_replay_code(user, true) {
            return true;
        }
        self.text_history(user).is_some_and(|h| h.steps.can_redo())
    }

    /// Undoes the latest edit in the active text field, restoring the previous selection.
    /// Users editing the same value share its history. A password keeps no history.
    /// Returns [`KeyOutcome::Edited`] and logs the edit like a keystroke, [`KeyOutcome::Caret`]
    /// with no change available, or [`KeyOutcome::Ignored`] outside a text field.
    pub fn undo_text(&mut self, user: User) -> KeyOutcome {
        self.as_typed(user, |doc| doc.replay_text(user, false))
    }

    /// Redoes an edit reversed by [`Document::undo_text`], with the same outcomes.
    /// A new user edit discards redo. Changing the value by script clears both directions.
    pub fn redo_text(&mut self, user: User) -> KeyOutcome {
        self.as_typed(user, |doc| doc.replay_text(user, true))
    }

    /// The key path already logs its outcome. Menu actions use as_typed for the same event.
    pub(in crate::document) fn replay_text(&mut self, user: User, redo: bool) -> KeyOutcome {
        #[cfg(feature = "code-editor")]
        if let Some(out) = self.replay_code(user, redo) {
            return out;
        }
        let Some(field) = self.editing(user) else {
            return KeyOutcome::Ignored;
        };
        let Some(i) = self.history_field(user) else {
            return KeyOutcome::Caret(field);
        };
        let Some(mut h) = self.fields.list[i].history.take() else {
            return KeyOutcome::Caret(field);
        };
        h.run = None;
        let changed = if redo {
            h.steps.redo(|e| {
                let end = e.at + e.inserted.len();
                self.apply_field_edit(i, user, e.at..e.at + e.removed.len(), &e.inserted, (end, end));
            })
        } else {
            h.steps.undo(|e| {
                self.apply_field_edit(i, user, e.at..e.at + e.inserted.len(), &e.removed, e.before);
            })
        };
        self.fields.list[i].history = Some(h);
        if changed {
            self.refresh(i);
            KeyOutcome::Edited(field)
        } else {
            KeyOutcome::Caret(field)
        }
    }
}

#[cfg(test)]
mod tests;

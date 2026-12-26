//! Committed text searches option labels, independently for each user. No label cache: edits and
//! disabled groups take effect at the next input, even before a paint update.

use crate::document::{Document, KeyOutcome, User};

pub(super) use crate::document::TypeAhead as Search;

impl Document {
    pub(crate) fn reset_select_search(&mut self, user: User) {
        self.selects.searches[user.index()] = Search::default();
    }

    pub(crate) fn select_takes_text(&self, user: User) -> bool {
        self.focused(user)
            .is_some_and(|n| self.select_index(n).is_some() && self.attr(n, "disabled").is_none())
    }

    pub(crate) fn select_search_pending(&self, user: User) -> bool {
        self.select_takes_text(user)
            && self
                .focused(user)
                .is_some_and(|n| self.selects.searches[user.index()].pending(n, self.time()))
    }

    /// Search by display label, not submitted value. A closed select and a list box choose the
    /// match; an open picker only highlights it until Enter/Space commits it. Text from an IME or
    /// a paste can contain several characters. Composition preedit never gets here.
    pub(crate) fn select_text(&mut self, user: User, text: &str) -> Option<KeyOutcome> {
        let node = self.focused(user)?;
        let i = self.select_index(node)?;
        if self.attr(node, "disabled").is_some() || text.is_empty() || text.chars().any(char::is_control) {
            return None;
        }
        let time = self.time();
        if !self.selects.searches[user.index()].accepts(node, time, text) {
            return None;
        }
        let options: Vec<_> = self
            .options_of(node)
            .into_iter()
            .filter(|&o| !self.option_disabled(o))
            .collect();
        let labels: Vec<_> = options
            .iter()
            .map(|&o| {
                self.option_label(o)
                    .trim_start()
                    .chars()
                    .flat_map(char::to_lowercase)
                    .collect::<String>()
            })
            .collect();
        let s = &self.selects.list[i];
        let from = if s.list || s.picker.is_some() {
            s.active.or(s.chosen())
        } else {
            s.chosen()
        };
        let current = from.and_then(|n| options.iter().position(|&o| o == n));
        let to = self.selects.searches[user.index()]
            .find(node, time, text, &labels, current)
            .map(|at| options[at]);
        let Some(to) = to else { return Some(KeyOutcome::Pressed) };
        if s.picker.is_some() {
            self.set_active(i, Some(to));
            return Some(KeyOutcome::Pressed);
        }
        let list = s.list;
        let changed = self.choose(i, to);
        if list {
            self.selects.list[i].anchor[user.index()] = Some(to);
            self.set_active(i, Some(to));
        }
        Some(if changed {
            KeyOutcome::Edited(node)
        } else {
            KeyOutcome::Pressed
        })
    }
}

#[cfg(test)]
mod tests;

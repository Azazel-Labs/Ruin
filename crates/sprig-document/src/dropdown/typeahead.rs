//! Committed text searches option labels, independently for each user. No label cache: edits and
//! disabled groups take effect at the next input, even before a paint update.

use crate::{Document, KeyOutcome, NodeId, User};

const TIMEOUT: f64 = 1.0;

#[derive(Debug, Default)]
pub(super) struct Search {
    node: Option<NodeId>,
    prefix: String,
    time: f64,
    /// A prefix longer than every label cannot match. Bound storage by the current labels instead
    /// of retaining arbitrary pasted strings or growing forever while a host's clock is stopped.
    overflow: bool,
}

impl Search {
    fn pending(&self, node: NodeId, time: f64) -> bool {
        self.node == Some(node) && (0.0..TIMEOUT).contains(&(time - self.time))
    }
}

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
        let pending = self.selects.searches[user.index()].pending(node, time);
        // Space used to open/choose a picker also arrives as text on several hosts.
        if !pending && text.chars().all(char::is_whitespace) {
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
        let limit = labels.iter().map(String::len).max().unwrap_or(0);
        let search = &mut self.selects.searches[user.index()];
        if !pending {
            *search = Search::default();
        }
        search.node = Some(node);
        search.time = time;
        let mut chars = text.chars();
        let single = chars.next().filter(|_| chars.next().is_none());
        // Repeating a single character cycles, rather than searching for "aaa".
        let cycle = !search.overflow && single.is_some_and(|c| search.prefix.chars().eq(c.to_lowercase()));
        if !cycle && !search.overflow {
            for c in text.chars().flat_map(char::to_lowercase) {
                if c.len_utf8() > limit.saturating_sub(search.prefix.len()) {
                    search.prefix.clear();
                    search.overflow = true;
                    break;
                }
                search.prefix.push(c);
            }
        }
        if search.overflow {
            return Some(KeyOutcome::Pressed);
        }
        let s = &self.selects.list[i];
        let from = if s.list || s.picker.is_some() {
            s.active.or(s.chosen())
        } else {
            s.chosen()
        };
        let start = from.and_then(|n| options.iter().position(|&o| o == n)).map_or(0, |at| {
            // Extending a prefix keeps the current match; a new search starts after it.
            at + usize::from(!pending || cycle)
        });
        let to = (0..options.len())
            .map(|offset| (start + offset) % options.len())
            .find(|&at| labels[at].starts_with(&search.prefix))
            .map(|at| options[at]);
        let Some(to) = to else { return Some(KeyOutcome::Pressed) };
        if s.picker.is_some() {
            self.set_active(i, Some(to));
            return Some(KeyOutcome::Pressed);
        }
        let list = s.list;
        let changed = self.choose(i, to);
        if list {
            self.selects.list[i].anchor = Some(to);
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

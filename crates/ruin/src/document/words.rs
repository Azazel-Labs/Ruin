//! The words Ruin puts on a page itself, such as the "Close" of a tab, and what a game says in place of them.

use std::borrow::Cow;
use std::fmt::Display;
use std::sync::Arc;

use super::Document;
use super::access::NARRATED;
use crate::dom::{NodeId, NodeKind};
use crate::hash::FastMap;
use crate::{Change, SetError};

/// Every one that a page can show, or a screen reader read on it. Each is what it's called by, too. The narrator has more:
/// [`NARRATED`].
pub(crate) const WORDS: &[&str] = &[
    // The menu over selected text.
    "Cut",
    "Copy",
    "Paste",
    "Select all",
    // The on-screen keyboard's keys.
    "Back",
    "Done",
    "Go",
    "Next",
    "Prev",
    "Search",
    "Send",
    // Buttons that say nothing themselves.
    "Submit",
    "Reset",
    // Docks and toasts.
    "Auto-hide",
    "Close",
    "Close all",
    "Close all but this",
    "Close all to the left",
    "Close all to the right",
    "Dock",
    "Float",
    "Pin",
    // Property grids and color pickers.
    "Add one",
    "Collapse all",
    "Duplicate",
    "Expand all",
    "Hex",
    "Insert above",
    "Move down",
    "Move up",
    "No properties match",
    "Only what's changed from its default",
    "Remove",
    "Remove all",
    "Reset to default",
    "Search properties",
    "{1} item",
    "{1} items",
    // What pictures of keys, mice and gamepads are called.
    "Alt",
    "Arrow keys",
    "Backspace",
    "Control",
    "Delete",
    "Down arrow",
    "End",
    "Enter",
    "Escape",
    "Home",
    "Insert",
    "Left arrow",
    "Page Down",
    "Page Up",
    "Right arrow",
    "Shift",
    "Space",
    "Tab",
    "Up arrow",
    "W, A, S and D keys",
    "{1} key",
    "{1} keys",
    "Left mouse button",
    "Middle mouse button",
    "Button",
    "Key",
    "Left bumper",
    "Left trigger",
    "Right bumper",
    "Right trigger",
    "Mouse",
    "Mouse button {1}",
    "Mouse click",
    "Mouse wheel",
    "Right mouse button",
    "Bottom",
    "Circle",
    "Cross",
    "D-pad",
    "D-pad down",
    "D-pad left",
    "D-pad right",
    "D-pad up",
    "Left",
    "Left stick",
    "Left stick, pressed",
    "Right",
    "Right stick",
    "Right stick, pressed",
    "Square",
    "Top",
    "Triangle",
    "{1} button",
    "Create button",
    "Home button",
    "Menu button",
    "Minus button",
    "Options button",
    "Plus button",
    "Select button",
    "Start button",
    "View button",
];

/// What's said in place of the words, by word.
#[derive(Clone, Debug, Default)]
pub(crate) struct Words(FastMap<&'static str, Arc<str>>);

impl Words {
    /// Says `to` for `word`, one of `lists`.
    pub(crate) fn set(&mut self, lists: &[&[&'static str]], word: &str, to: &str) -> Change {
        let Some(&word) = lists.iter().copied().flatten().find(|w| **w == word) else {
            return Change::Failed(SetError::Invalid);
        };
        if self.said(word).unwrap_or(word) == to {
            return Change::Unchanged;
        }
        self.0.insert(word, to.into());
        Change::Changed
    }

    /// What's said for `word`, if that was given.
    pub(crate) fn said(&self, word: &str) -> Option<&str> {
        self.0.get(word).map(|w| &**w)
    }

    /// What's said for `word`: itself unless something else was given.
    pub(crate) fn get(&self, word: &'static str) -> Cow<'static, str> {
        debug_assert!(
            WORDS.contains(&word) || NARRATED.contains(&word),
            "{word} isn't in the list"
        );
        self.said(word)
            .map_or(Cow::Borrowed(word), |w| Cow::Owned(w.to_owned()))
    }

    /// `word` with `values` in it, where it has `{1}`, `{2}` and so on.
    pub(crate) fn with<T: Display, const N: usize>(&self, word: &'static str, values: [T; N]) -> String {
        filled(&self.get(word), values)
    }
}

/// `text` with `values` in place of its `{1}`, `{2}` and so on.
pub(crate) fn filled<T: Display, const N: usize>(text: &str, values: [T; N]) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let hole = rest[1..].split_once('}');
        let value = hole.and_then(|(n, after)| Some((values.get(n.parse::<usize>().ok()?.checked_sub(1)?)?, after)));
        if let Some((value, after)) = value {
            out.push_str(&value.to_string());
            rest = after;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Where a word is on the page.
// Only the components put words on the page as attributes and texts.
#[cfg_attr(not(feature = "components"), expect(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    /// An element's attribute.
    Attr(&'static str),
    /// A text.
    Text,
}

/// The words that are on the page, to say them again when they change.
#[derive(Debug, Default)]
pub(super) struct WordsShown {
    list: Vec<(NodeId, On, &'static str)>,
    /// How long the list gets before those that are gone from the page are taken out.
    #[cfg(feature = "components")]
    sweep: usize,
}

impl Document {
    /// Says `to` in place of `word`, one of [`Document::words`], wherever Ruin puts it on this page by itself: the "Close"
    /// of a dock's tab, the "Paste" of the menu over selected text, the "Done" of the on-screen keyboard, and what a screen
    /// reader or a [`Narrator`](crate::Narrator) says of a control. What's on the page already changes with it. `{1}` and
    /// `{2}` in a word are where a number or a name goes. A word that isn't one of them is
    /// [`SetError::Invalid`](crate::SetError::Invalid).
    ///
    /// Give every word when the language changes, from wherever the page's other text comes:
    ///
    /// ```
    /// use ruin::Document;
    ///
    /// # fn translated(word: &str) -> Option<String> { (word == "Close").then(|| "Schließen".into()) }
    /// let mut doc = Document::from_html("page.html", "<p>Hallo</p>");
    /// for word in Document::words() {
    ///     doc.set_word(word, translated(word).as_deref().unwrap_or(word));
    /// }
    /// assert!(Document::words().any(|w| w == "Close"));
    /// ```
    ///
    /// A page can still give the menu over selected text words of its own, with `--ruin-edit-copy` and the rest.
    pub fn set_word(&mut self, word: &str, to: &str) -> Change {
        let was = self.words.said(word).unwrap_or(word).to_owned();
        let change = Arc::make_mut(&mut self.words).set(&[WORDS, NARRATED], word, to);
        if change != Change::Changed {
            return change;
        }
        let shown = std::mem::take(&mut self.words_shown);
        for (i, &(node, on, _)) in shown.list.iter().enumerate().filter(|(_, s)| s.2 == word) {
            // Another word may have come there since.
            if shown.list[i + 1..]
                .iter()
                .any(|s| (s.0, s.1) == (node, on) && s.2 != word)
            {
                continue;
            }
            // One the page has changed since is the page's own.
            match on {
                On::Attr(attr) if self.attr(node, attr) == Some(&was) => _ = self.set_attr(node, attr, Some(to)),
                On::Text if self.word_text(node) == Some(&was) => _ = self.set_text(node, to),
                _ => {}
            }
        }
        self.words_shown = shown;
        self.keyboard_words_changed();
        self.edit_words_changed();
        self.access_edits += 1;
        change
    }

    /// Every word that Ruin says itself, in English, which is also what [`Document::set_word`] calls it by. Those of
    /// [`Narrator::words`](crate::Narrator::words) are among them.
    pub fn words() -> impl Iterator<Item = &'static str> {
        WORDS.iter().chain(NARRATED).copied()
    }

    /// What's said for `word` on this page.
    pub(crate) fn word(&self, word: &'static str) -> Cow<'static, str> {
        self.words.get(word)
    }

    /// [`Document::word`], with `values` in it.
    #[cfg(feature = "im")]
    pub(crate) fn word_with<T: Display, const N: usize>(&self, word: &'static str, values: [T; N]) -> String {
        self.words.with(word, values)
    }

    /// Puts `word` in `node`'s attribute `attr`, and keeps it in the page's language.
    #[cfg(feature = "components")]
    pub(crate) fn set_attr_word(&mut self, node: NodeId, attr: &'static str, word: &'static str) {
        let said = self.word(word);
        self.set_attr(node, attr, Some(&said));
        self.shows_word(node, On::Attr(attr), word);
    }

    /// Puts `word` in the text `node`, and keeps it in the page's language.
    #[cfg(feature = "components")]
    pub(crate) fn set_text_word(&mut self, node: NodeId, word: &'static str) {
        let said = self.word(word);
        self.set_text(node, &said);
        let node = self.text_in(node).unwrap_or(node);
        self.shows_word(node, On::Text, word);
    }

    #[cfg(feature = "components")]
    fn shows_word(&mut self, node: NodeId, on: On, word: &'static str) {
        let shown = &mut self.words_shown;
        if shown.list.len() >= shown.sweep.max(64) {
            shown.list.retain(|s| self.tree.get(s.0).is_some());
            shown.sweep = shown.list.len() * 2;
        }
        shown.list.push((node, on, word));
    }

    fn word_text(&self, node: NodeId) -> Option<&str> {
        match &self.tree.get(node)?.kind {
            NodeKind::Text(t) => Some(t),
            _ => None,
        }
    }
}

#[cfg(all(test, feature = "components"))]
mod tests;

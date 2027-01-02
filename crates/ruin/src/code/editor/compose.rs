//! What an input method is composing, such as pinyin that turns into hanzi. It's in the text while it's composed, as in
//! VS Code, and each time it changes it's put in the place of what was there.

use std::ops::Range;

use super::Editor;
use super::operation::{Deed, Doing, Stops};
use super::text::{Edit, Place, Selection, plain};

/// Where it is, which holds as long as nothing else changed the text or went somewhere with a cursor.
pub(super) struct Composing {
    /// How many bytes of it are before each cursor, and after it.
    before: usize,
    after: usize,
    version: u64,
    at: Vec<Selection>,
}

impl Editor {
    /// Shows what an input method is composing at every cursor, with the cursor `caret` bytes into it. An empty text takes
    /// it back. What comes of it is typed once it's known ([`type_text`](Self::type_text)), which takes it back by itself.
    pub fn compose(&mut self, text: &str, caret: usize) {
        let text = plain(text).replace('\n', " ");
        let before = text.floor_char_boundary(caret);
        let held = self.held();
        if held.is_none() && text.is_empty() {
            return;
        }
        // What was done before it is undone by itself.
        let stops = Stops::before_if(held.is_none() && self.doing.ends_before(Doing::Typing));
        let deeds = self.each(|_, selection| {
            let range = match held {
                Some(held) => around(selection.caret, held),
                None => selection.range(),
            };
            Deed::new(vec![Edit::new(range, text.clone())], move |landed| {
                let start = landed.made[0].start;
                Selection::at(Place::new(start.line, start.at + before))
            })
        });
        self.perform(deeds, Doing::Typing, stops);
        self.composing = (!text.is_empty()).then(|| Composing {
            before,
            after: text.len() - before,
            version: self.version,
            at: self.selections(),
        });
    }

    /// Where what's being composed is, for each cursor.
    pub fn composing(&self) -> Vec<Range<Place>> {
        let Some(held) = self.held() else { return Vec::new() };
        self.cursors
            .iter()
            .map(|cursor| around(cursor.selection().caret, held))
            .collect()
    }

    /// How many bytes of what's being composed are before each cursor and after it.
    fn held(&self) -> Option<(usize, usize)> {
        let held = self.composing.as_ref()?;
        (held.version == self.version && held.at == self.selections()).then_some((held.before, held.after))
    }
}

fn around(caret: Place, (before, after): (usize, usize)) -> Range<Place> {
    Place::new(caret.line, caret.at - before)..Place::new(caret.line, caret.at + after)
}

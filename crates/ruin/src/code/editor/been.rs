//! Where the cursors have been: going back there and on again, without changing the text.

use super::Editor;
use super::cursor::Cursor;
use super::text::Selection;

/// How many places can be gone back to.
const PLACES: usize = 50;

/// Where the cursors were since the text changed.
#[derive(Default)]
pub(super) struct Been {
    /// The text that it's about.
    version: u64,
    before: Vec<Vec<Selection>>,
    after: Vec<Vec<Selection>>,
    /// Goes up each time that the cursors move.
    pub(super) moves: u64,
}

impl Been {
    /// Begins again with another text.
    pub(super) fn start_over(&mut self, version: u64) {
        self.version = version;
        self.before.clear();
        self.after.clear();
    }

    /// Notes where the cursors were as they're put somewhere. After a change to the text that's nowhere to go back to.
    pub(super) fn put(&mut self, from: Vec<Selection>, version: u64, moved: bool) {
        self.moves += u64::from(moved);
        if self.version != version {
            return self.start_over(version);
        }
        if !moved {
            return;
        }
        self.after.clear();
        if self.before.last() != Some(&from) {
            self.before.push(from);
            if self.before.len() > PLACES {
                self.before.remove(0);
            }
        }
    }
}

impl Editor {
    /// Puts the cursors back where they were or, going on, where they were before that.
    pub(super) fn go_back_or_on(&mut self, back: bool) {
        let now = self.selections();
        let mut been = std::mem::take(&mut self.been);
        if been.version == self.version {
            let (from, to) = if back {
                (&mut been.before, &mut been.after)
            } else {
                (&mut been.after, &mut been.before)
            };
            if let Some(places) = from.pop() {
                to.push(now);
                self.move_cursors(places.into_iter().map(Cursor::new).collect());
                been.moves += 1;
            }
        }
        self.been = been;
    }
}

#[cfg(test)]
mod tests {
    use super::super::reorder::tests::{marked, marks};
    use super::PLACES;
    use crate::code::Command as C;

    #[test]
    fn cursors_go_back_to_where_they_were() {
        let mut editor = marked("|abc\ndef");
        for command in [C::CursorRight, C::CursorDown, C::CursorRightSelect] {
            editor.run(command);
        }
        for expected in ["abc\nd|ef", "a|bc\ndef", "|abc\ndef", "|abc\ndef"] {
            editor.run(C::CursorUndo);
            assert_eq!(marks(&editor), expected);
        }
        editor.run(C::CursorRedo);
        editor.run(C::CursorRedo);
        assert_eq!(marks(&editor), "abc\nd|ef");
        // Another move is where it goes on from.
        editor.run(C::CursorLeft);
        editor.run(C::CursorRedo);
        assert_eq!(marks(&editor), "abc\n|def");
        // Typing isn't taken back, nor what was before it.
        editor.type_text("x");
        editor.run(C::CursorUndo);
        assert_eq!(marks(&editor), "abc\nx|def");
    }

    #[test]
    fn only_so_many_places_are_kept() {
        let mut editor = marked(&format!("|{}", "a".repeat(PLACES * 2)));
        for _ in 0..PLACES + 10 {
            editor.run(C::CursorRight);
        }
        for _ in 0..PLACES + 10 {
            editor.run(C::CursorUndo);
        }
        assert_eq!(editor.selections()[0].caret.at, 10);
    }
}

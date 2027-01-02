//! Giving something another name everywhere: which text is the name, the field for the new one, and what the app says to change.
//! Ported from VS Code's `rename.ts` and `renameWidget.ts` (see LICENSE).

use std::ops::Range;

use ruin_css::{Change, SetError};

use super::ask::Ask;
use super::cursor::Cursor;
use super::text::{Edit, Place, Selection};
use super::{Editor, problems::holds};

/// An app's answer to [`Ask::RenamePlace`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenamePlace {
    /// The word that's there is the name.
    Word,
    /// This is.
    Text {
        range: Range<Place>,
        /// What the field for the new name begins with, when that isn't the same.
        text: Option<String>,
    },
    /// It can't have another name, and why.
    No(String),
}

/// A name that someone is typing in the place of another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Renaming {
    /// The name it has.
    pub(crate) range: Range<Place>,
    /// What the field had at first, and what it has now.
    was: String,
    pub(crate) text: String,
    /// What's selected in the field at first.
    pub(crate) selected: Range<usize>,
}

impl Editor {
    pub(super) fn start_rename(&mut self) {
        let answers = self.asking.answers;
        if !answers.renames {
            return;
        }
        self.stop_renaming();
        let caret = self.cursors[0].caret;
        if answers.rename_places {
            self.asking.rename_place = Some(self.asking.ask(caret, Ask::RenamePlace));
        } else {
            self.rename_at(caret, RenamePlace::Word);
        }
    }

    /// Answers [`Ask::RenamePlace`]: a field for the new name shows there, or why there can't be one.
    pub fn answer_rename_place(&mut self, id: u64, place: RenamePlace) -> Change {
        let Some(asked) = self.asking.rename_place.take_if(|asked| asked.is(id)) else {
            return Change::Unchanged;
        };
        if self.cursors[0].caret != asked.question.place {
            return Change::Unchanged;
        }
        self.rename_at(asked.question.place, place);
        Change::Changed
    }

    fn rename_at(&mut self, caret: Place, place: RenamePlace) {
        let found = match place {
            RenamePlace::Word => self
                .word_at(caret)
                .map(|word| (word, None))
                .ok_or("No result.".to_owned()),
            RenamePlace::Text { range, text } => Ok((self.text.nearest_range(range), text)),
            RenamePlace::No(why) => Err(why),
        };
        let (range, text) = match found {
            Ok(found) => found,
            Err(why) => return self.show_notice(caret, why),
        };
        self.close_notice();
        let was = text.unwrap_or_else(|| self.text.slice(range.clone()));
        // A part of the name that's selected is selected in the field too.
        let selected = self.cursors[0].selection().range();
        let within = !selected.is_empty()
            && selected.start.line == range.start.line
            && holds(&range, selected.start)
            && holds(&range, selected.end)
            && was == self.text.slice(range.clone());
        let selected = match within {
            true => selected.start.at - range.start.at..selected.end.at - range.start.at,
            false => 0..was.len(),
        };
        self.renaming = Some(Renaming {
            range,
            text: was.clone(),
            was,
            selected,
        });
    }

    /// The name that's being typed.
    pub(crate) fn renaming(&self) -> Option<&Renaming> {
        self.renaming.as_ref()
    }

    pub(crate) fn set_new_name(&mut self, text: &str) {
        if let Some(renaming) = &mut self.renaming {
            text.clone_into(&mut renaming.text);
        }
    }

    pub(crate) fn stop_renaming(&mut self) {
        self.renaming = None;
        (self.asking.rename_place, self.asking.rename) = (None, None);
    }

    /// Asks the app what to change for the name that was typed. The same name or none is as good as Escape.
    pub(super) fn accept_rename(&mut self) {
        let Some(Renaming { was, text, .. }) = self.renaming.take() else {
            return;
        };
        if text.trim().is_empty() || text == was {
            return;
        }
        let caret = self.cursors[0].caret;
        self.asking.rename = Some(self.asking.ask(caret, Ask::Rename { to: text }));
    }

    /// Answers [`Ask::Rename`] with what changes in this text, or with why it can't be done, which is said at the cursor. One undo
    /// takes all of it back. What changes in other files is the app's to do.
    ///
    /// It fails when the edits are over each other.
    pub fn answer_rename(&mut self, id: u64, edits: Result<Vec<Edit>, String>) -> Change {
        let Some(asked) = self.asking.rename.take_if(|asked| asked.is(id)) else {
            return Change::Unchanged;
        };
        let caret = self.cursors[0].caret;
        if caret != asked.question.place {
            return Change::Unchanged;
        }
        let edits = match edits {
            Ok(edits) => self.ordered(edits),
            Err(why) => {
                self.show_notice(caret, why);
                return Change::Changed;
            }
        };
        let Some(edits) = edits else {
            return Change::Failed(SetError::Invalid);
        };
        self.move_cursors(vec![Cursor::new(Selection::at(caret))]);
        self.edit(edits)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Answers, Command};
    use super::*;

    fn at(line: usize, at: usize) -> Place {
        Place::new(line, at)
    }

    fn editor(rename_places: bool) -> Editor {
        let mut editor = Editor::new("let count = 1;\nprint(count);");
        editor.set_answers(Answers {
            renames: true,
            rename_places,
            ..Answers::default()
        });
        editor.set_selections([Selection::at(at(0, 6))]);
        editor
    }

    /// The name in the field, and what's selected of it.
    fn field(editor: &Editor) -> Option<(&str, Range<usize>)> {
        editor.renaming().map(|r| (&*r.text, r.selected.clone()))
    }

    #[test]
    fn a_rename_changes_what_the_app_says_in_one_step() {
        let mut editor = editor(false);
        editor.run(Command::Rename);
        assert_eq!(field(&editor), Some(("count", 0..5)));
        editor.set_new_name("total");
        editor.run(Command::AcceptRename);
        assert_eq!(field(&editor), None);
        let asked = editor.take_question().unwrap();
        assert_eq!((asked.place, asked.ask), (at(0, 6), Ask::Rename { to: "total".into() }));
        let edits = [at(0, 4)..at(0, 9), at(1, 6)..at(1, 11)].map(|range| Edit::new(range, "total"));
        assert!(editor.answer_rename(asked.id, Ok(edits.to_vec())).changed());
        assert_eq!(editor.text().to_string(), "let total = 1;\nprint(total);");
        editor.run(Command::Undo);
        assert_eq!(editor.text().to_string(), "let count = 1;\nprint(count);");
        assert_eq!(editor.selections(), [Selection::at(at(0, 6))]);
    }

    #[test]
    fn the_same_name_or_none_asks_nothing() {
        for name in ["count", " ", ""] {
            let mut editor = editor(false);
            editor.run(Command::Rename);
            editor.set_new_name(name);
            editor.run(Command::AcceptRename);
            assert_eq!((editor.take_question(), field(&editor)), (None, None));
        }
        let mut editor = editor(false);
        editor.run(Command::Rename);
        editor.run(Command::CancelRename);
        assert_eq!(field(&editor), None);
        editor.run(Command::Rename);
        editor.edit([Edit::new(at(0, 0)..at(0, 0), "a")]);
        assert_eq!(field(&editor), None);
    }

    #[test]
    fn whats_selected_of_the_name_is_selected_in_the_field() {
        let mut editor = editor(false);
        editor.set_selections([Selection::new(at(0, 7), at(0, 9))]);
        editor.run(Command::Rename);
        assert_eq!(field(&editor), Some(("count", 3..5)));
        editor.set_selections([Selection::new(at(0, 7), at(0, 11))]);
        editor.run(Command::Rename);
        assert_eq!(editor.notice().map(|n| &*n.text), Some("No result."));
        editor.set_selections([Selection::new(at(0, 11), at(0, 7))]);
        editor.run(Command::Rename);
        assert_eq!(field(&editor), Some(("count", 0..5)));
    }

    #[test]
    fn the_app_says_which_text_is_the_name_or_why_not() {
        let mut editor = editor(true);
        editor.run(Command::Rename);
        assert_eq!(field(&editor), None);
        let asked = editor.take_question().unwrap();
        assert_eq!(asked.ask, Ask::RenamePlace);
        let text = Some("the count".to_owned());
        let range = at(0, 0)..at(0, 9);
        assert!(
            editor
                .answer_rename_place(asked.id, RenamePlace::Text { range, text })
                .changed()
        );
        assert_eq!(field(&editor), Some(("the count", 0..9)));
        editor.run(Command::Rename);
        let asked = editor.take_question().unwrap();
        editor.answer_rename_place(asked.id, RenamePlace::No("You cannot rename this.".into()));
        assert_eq!(field(&editor), None);
        assert_eq!(editor.notice().map(|n| &*n.text), Some("You cannot rename this."));
    }

    #[test]
    fn a_rename_that_cant_be_done_says_why() {
        let mut editor = editor(false);
        editor.run(Command::Rename);
        editor.set_new_name("1");
        editor.run(Command::AcceptRename);
        let id = editor.take_question().unwrap().id;
        assert!(editor.answer_rename(id, Err("Not a name".into())).changed());
        assert_eq!(editor.notice().map(|n| &*n.text), Some("Not a name"));
        assert_eq!(editor.answer_rename(id, Ok(Vec::new())), Change::Unchanged);
    }
}

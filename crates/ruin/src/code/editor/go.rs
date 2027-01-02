//! Going to where something is defined, and the message that says at the cursor why something wasn't done. Both are ported from
//! VS Code's `goToCommands.ts` and `messageController.ts` (see LICENSE).

use std::ops::Range;

use ruin_css::Change;

use super::ask::{Ask, Target};
use super::cursor::Cursor;
use super::text::{Place, Selection};
use super::{Editor, problems::holds};

/// What's said in a small box at a place in the text until the cursor moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    pub(crate) place: Place,
    pub(crate) text: String,
}

/// What was said and gone to last.
#[derive(Default)]
pub(super) struct Going {
    /// The cursors when it was said are with it.
    notice: Option<(Notice, Vec<Selection>)>,
    arrived: Option<Range<Place>>,
    arrivals: u64,
    /// That there's no definition isn't said to someone who clicked.
    clicked: bool,
}

impl Editor {
    /// Goes to where what's at the cursor is defined, once the app has said where that is.
    pub(super) fn go_to_definition(&mut self) {
        self.start_going(false);
    }

    /// The same for someone who clicked on it.
    pub(crate) fn follow_link(&mut self) {
        self.start_going(true);
    }

    fn start_going(&mut self, clicked: bool) {
        if !self.asking.answers.definitions {
            return;
        }
        self.going.clicked = clicked;
        let caret = self.cursors[0].caret;
        // The mouse was on it for a while, so that the app has said it already.
        let known = self.asking.link.as_ref().filter(|link| {
            let about = self.word_or_place(link.question.place);
            holds(&about, caret)
        });
        if let Some(targets) = known.and_then(|link| link.answer.clone()) {
            self.go_to(caret, targets);
        } else {
            self.asking.going = Some(self.asking.ask(caret, Ask::Definition));
        }
    }

    /// Answers [`Ask::Definition`] with each place that defines it. With several, someone who goes there goes to the first.
    pub fn answer_definition(&mut self, id: u64, targets: impl IntoIterator<Item = Target>) -> Change {
        if let Some(link) = self.asking.link.as_mut().filter(|link| link.is(id)) {
            return Change::set(&mut link.answer, Some(targets.into_iter().collect()));
        }
        let Some(asked) = self.asking.going.take_if(|asked| asked.is(id)) else {
            return Change::Unchanged;
        };
        // Someone who has moved on since isn't taken away from there.
        if self.cursors[0].caret != asked.question.place {
            return Change::Unchanged;
        }
        self.go_to(asked.question.place, targets.into_iter().collect());
        Change::Changed
    }

    fn go_to(&mut self, from: Place, targets: Vec<Target>) {
        let only = targets.len() == 1;
        // DEBT(until the editor can show other lines under one, as VS Code's peek view does): which of several is for someone
        // to choose there.
        let Some(target) = targets.into_iter().next() else {
            if self.going.clicked {
                return;
            }
            let what = self.word_at(from).map(|word| self.text.slice(word));
            let text = match what {
                Some(word) => format!("No definition found for '{word}'"),
                None => "No definition found".to_owned(),
            };
            self.show_notice(from, text);
            return;
        };
        if target.file.is_some() {
            self.asking.open(from, target);
            return;
        }
        let range = self.text.nearest_range(target.range);
        if only && holds(&range, from) {
            return;
        }
        self.show_place(range);
    }

    /// Puts the cursor at the start of something, which comes into view and is marked for a moment: where someone has gone, such
    /// as by [`Ask::Open`] from another file.
    pub fn show_place(&mut self, range: Range<Place>) {
        let range = self.text.nearest_range(range);
        self.move_cursors(vec![Cursor::new(Selection::at(range.start))]);
        self.going.arrived = Some(range);
        self.going.arrivals += 1;
    }

    /// What was gone to last, as long as the text is the same, and how often something was.
    pub(crate) fn arrived(&self) -> (Option<&Range<Place>>, u64) {
        (self.going.arrived.as_ref(), self.going.arrivals)
    }

    /// Asks the app where what's at a place is defined, for someone who may click on it.
    pub(crate) fn ask_link(&mut self, place: Place) {
        let asks = self.asking.answers.definitions;
        self.asking.link = asks.then(|| self.asking.ask(place, Ask::Definition));
    }

    pub(crate) fn stop_asking_link(&mut self) {
        self.asking.link = None;
    }

    /// What's named at the place of the last [`Self::ask_link`], once the app has said that it's defined somewhere.
    pub(crate) fn link(&self) -> Option<Range<Place>> {
        let link = self.asking.link.as_ref()?;
        let leads = link.answer.as_ref().is_some_and(|targets| !targets.is_empty());
        leads.then(|| self.word_or_place(link.question.place))
    }

    /// Says something in a small box at a place, such as why what someone asked for can't be done. It goes when the cursor
    /// moves, when the text changes, and with Escape.
    pub fn show_notice(&mut self, place: Place, text: impl Into<String>) {
        let notice = Notice {
            place: self.text.nearest(place),
            text: text.into(),
        };
        self.going.notice = Some((notice, self.selections()));
    }

    pub(crate) fn notice(&self) -> Option<&Notice> {
        self.going.notice.as_ref().map(|(notice, _)| notice)
    }

    pub(crate) fn close_notice(&mut self) {
        self.going.notice = None;
    }

    /// Takes the message away once the cursor is elsewhere.
    pub(super) fn check_notice(&mut self) {
        let was = self.going.notice.as_ref().map(|(_, was)| was);
        if was.is_some_and(|was| *was != self.selections()) {
            self.close_notice();
        }
    }

    /// The text is another, so what was asked and said about it is over.
    pub(super) fn forget_answers(&mut self) {
        self.asking.start_over();
        self.stop_renaming();
        self.close_notice();
        self.going.arrived = None;
    }

    /// The word at a place, or the place alone without one.
    fn word_or_place(&self, place: Place) -> Range<Place> {
        self.word_at(place).unwrap_or(place..place)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Answers, Command};
    use super::*;

    fn at(line: usize, at: usize) -> Place {
        Place::new(line, at)
    }

    /// An editor of some code, and its cursor in a call.
    fn calling() -> Editor {
        let mut editor = Editor::new("fn go() {}\n\nfn main() {\n    go();\n}\n");
        editor.set_answers(Answers {
            definitions: true,
            ..Answers::default()
        });
        editor.set_selections([Selection::at(at(3, 5))]);
        editor
    }

    /// What's asked when someone goes to what's at the cursor.
    fn asked(editor: &mut Editor) -> u64 {
        editor.run(Command::RevealDefinition);
        let asked = editor.take_question().unwrap();
        assert_eq!((asked.place, asked.ask), (at(3, 5), Ask::Definition));
        asked.id
    }

    #[test]
    fn going_to_a_definition_moves_the_cursor_once_its_known() {
        let mut editor = calling();
        let id = asked(&mut editor);
        let name = at(0, 3)..at(0, 5);
        assert_eq!(editor.answer_definition(id + 1, []), Change::Unchanged);
        assert!(editor.answer_definition(id, [Target::here(name.clone())]).changed());
        assert_eq!(editor.selections(), [Selection::at(at(0, 3))]);
        assert_eq!(editor.arrived(), (Some(&name), 1));
        // It's there already.
        editor.run(Command::RevealDefinition);
        let id = editor.take_question().unwrap().id;
        editor.answer_definition(id, [Target::here(name)]);
        assert_eq!((editor.arrived().1, editor.notice()), (1, None));
        editor.set_answers(Answers::default());
        editor.run(Command::RevealDefinition);
        assert_eq!(editor.take_question(), None);
    }

    #[test]
    fn someone_who_moved_on_stays_where_they_are() {
        let mut editor = calling();
        let id = asked(&mut editor);
        editor.run(Command::CursorUp);
        let caret = editor.selections();
        assert_eq!(
            editor.answer_definition(id, [Target::here(at(0, 3)..at(0, 5))]),
            Change::Unchanged
        );
        assert_eq!(editor.selections(), caret);
    }

    #[test]
    fn a_definition_in_another_file_is_for_the_app_to_open() {
        let mut editor = calling();
        let id = asked(&mut editor);
        let there = Target::in_file("lib.rs", at(7, 3)..at(7, 5));
        editor.answer_definition(id, [there.clone()]);
        assert_eq!(editor.selections(), [Selection::at(at(3, 5))]);
        let open = editor.take_question().unwrap();
        assert_eq!(open.ask, Ask::Open(there));
        assert_eq!(editor.take_question(), None);
    }

    #[test]
    fn without_a_definition_a_message_says_so_until_the_cursor_moves() {
        let mut editor = calling();
        let id = asked(&mut editor);
        editor.answer_definition(id, []);
        let notice = editor.notice().unwrap();
        assert_eq!(
            (notice.place, &*notice.text),
            (at(3, 5), "No definition found for 'go'")
        );
        editor.run(Command::CursorRight);
        assert_eq!(editor.notice(), None);
        editor.run(Command::CursorLeft);
        assert_eq!(editor.notice(), None);
        editor.show_notice(at(0, 0), "no");
        editor.run(Command::LeaveMessage);
        assert_eq!(editor.notice(), None);
        editor.show_notice(at(0, 0), "no");
        editor.type_text("a");
        assert_eq!(editor.notice(), None);
    }

    #[test]
    fn a_link_is_known_before_its_clicked() {
        let mut editor = calling();
        editor.ask_link(at(3, 4));
        let question = editor.take_question().unwrap();
        assert_eq!((&question.ask, editor.link()), (&Ask::Definition, None));
        editor.answer_definition(question.id, [Target::here(at(0, 3)..at(0, 5))]);
        assert_eq!(editor.link(), Some(at(3, 4)..at(3, 6)));
        assert_eq!(editor.arrived().1, 0);
        editor.run(Command::RevealDefinition);
        assert_eq!((editor.take_question(), editor.arrived().1), (None, 1));
        editor.ask_link(at(3, 4));
        let question = editor.take_question().unwrap();
        editor.answer_definition(question.id, []);
        assert_eq!(editor.link(), None);
    }
}

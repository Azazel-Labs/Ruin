//! What an app knows about the text that an editor doesn't, such as what a name stands for: what it's asked, and its answers.

use std::ops::Range;

use ruin_css::Change;

use super::{Editor, Place};

/// What an app answers when it's asked about the text, which is nothing unless it's said here: see [`Editor::take_question`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Answers {
    /// What there's to say about what the mouse is on, with [`Editor::answer_hover`].
    pub hovers: bool,
    /// Where what's named somewhere is defined, with [`Editor::answer_definition`]. F12 and a click with Ctrl go there, or with
    /// Command on a Mac.
    pub definitions: bool,
    /// What to change for something to have another name everywhere, with [`Editor::answer_rename`]. F2 asks for the name.
    pub renames: bool,
    /// Which text is the name, and whether it can be another, with [`Editor::answer_rename_place`]. Without this it's the word at
    /// the cursor.
    pub rename_places: bool,
    /// More about the suggestion that's chosen, with [`Editor::answer_suggestion`]: for an app that gives a long list at once, and
    /// what it knows of each when someone looks at it.
    pub suggestion_details: bool,
}

/// Something that an editor asks the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// Which question it is, for the answer.
    pub id: u64,
    /// The text that it's about is here.
    pub place: Place,
    pub ask: Ask,
}

/// What's asked.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ask {
    /// What there's to say about it, for the box that shows when the mouse rests on it.
    Hover,
    /// Where it's defined.
    Definition,
    /// Which text is renamed there.
    RenamePlace,
    /// What to change, here and in other files, for what's there to have this name.
    Rename { to: String },
    /// To show a place in another file, where someone is going. There's no answer to it.
    Open(Target),
    /// The rest of a suggestion, which has this [`id`](crate::code::Suggestion::id): someone has chosen it in the list, or taken it.
    Suggestion(u64),
}

/// A place to go to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// The file it's in, by whatever name the app has for it. `None` is the one that the editor has.
    pub file: Option<String>,
    /// What's there, such as the name of a function. The cursor goes to its start.
    pub range: Range<Place>,
}

impl Target {
    /// A place in the editor's own text.
    pub fn here(range: Range<Place>) -> Target {
        Target { file: None, range }
    }

    pub fn in_file(file: impl Into<String>, range: Range<Place>) -> Target {
        Target {
            file: Some(file.into()),
            range,
        }
    }
}

/// What there's to say about a part of the text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hover {
    /// What it's about. Without it, that's the word which was asked about.
    pub range: Option<Range<Place>>,
    /// What's said, each part under the one before.
    pub parts: Vec<HoverPart>,
}

impl Hover {
    pub fn new(parts: impl IntoIterator<Item = HoverPart>) -> Hover {
        Hover {
            range: None,
            parts: parts.into_iter().collect(),
        }
    }
}

/// A part of what's said about something.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HoverPart {
    Text(String),
    /// Code in a language that [`Extensions`](crate::code::Extensions) has, by its id. It's colored as the editor's own text is.
    Code {
        language: String,
        text: String,
    },
    /// Text written in Markdown, with GitHub's tables, lists of tasks and struck out text, as language servers send it. Code in
    /// it has its colors when it says what language it's in. HTML in it is left out, and a picture is its description. A link
    /// is pressed as any other on the page is, for the app to open.
    Markdown(String),
}

/// What an editor asks, and what it was told.
#[derive(Default)]
pub(super) struct Asking {
    pub(super) answers: Answers,
    /// How many questions there were so far.
    count: u64,
    hover: Option<Asked<Hover>>,
    /// Where someone who has asked for it goes.
    pub(super) going: Option<Asked<()>>,
    /// Where someone would go who clicks on what the mouse is on.
    pub(super) link: Option<Asked<Vec<Target>>>,
    pub(super) rename_place: Option<Asked<()>>,
    pub(super) rename: Option<Asked<()>>,
    /// What the app is to open.
    open: Option<Asked<()>>,
}

pub(super) struct Asked<T> {
    pub(super) question: Question,
    /// The app has it.
    taken: bool,
    pub(super) answer: Option<T>,
}

impl<T> Asked<T> {
    fn take(&mut self) -> Option<Question> {
        let first = !std::mem::replace(&mut self.taken, true);
        first.then(|| self.question.clone())
    }

    pub(super) fn is(&self, id: u64) -> bool {
        self.question.id == id
    }
}

impl Asking {
    /// What was asked was about other text.
    pub(super) fn start_over(&mut self) {
        *self = Asking {
            answers: self.answers,
            count: self.count,
            // It's about a place in another.
            open: self.open.take(),
            ..Asking::default()
        };
    }

    /// A question that none was before.
    pub(super) fn question(&mut self, place: Place, ask: Ask) -> Question {
        self.count += 1;
        Question {
            id: self.count,
            place,
            ask,
        }
    }

    pub(super) fn ask<T>(&mut self, place: Place, ask: Ask) -> Asked<T> {
        Asked {
            question: self.question(place, ask),
            taken: false,
            answer: None,
        }
    }

    /// Asks the app to open something.
    pub(super) fn open(&mut self, from: Place, target: Target) {
        self.open = Some(self.ask(from, Ask::Open(target)));
    }
}

impl Editor {
    /// What the app answers about the text, which is nothing until this says so.
    pub fn answers(&self) -> Answers {
        self.asking.answers
    }

    pub fn set_answers(&mut self, answers: Answers) -> Change {
        let change = Change::set(&mut self.asking.answers, answers);
        let asking = &mut self.asking;
        if !answers.hovers {
            asking.hover = None;
        }
        if !answers.definitions {
            (asking.going, asking.link) = (None, None);
        }
        if !answers.renames {
            (asking.rename_place, asking.rename) = (None, None);
            self.stop_renaming();
        }
        if !answers.suggestion_details {
            self.forget_taken();
        }
        change
    }

    /// Takes something that the editor asks the app, each question once. It asks only what [`Editor::set_answers`] says is
    /// answered. Answer now or later: an answer to a question that's no longer asked does nothing. Any edit ends them all but those
    /// about suggestions.
    ///
    /// [`Document::take_code_question`](crate::document::Document::take_code_question) has those of a page's editors.
    pub fn take_question(&mut self) -> Option<Question> {
        let asking = &mut self.asking;
        let of_keys = [
            &mut asking.open,
            &mut asking.rename_place,
            &mut asking.rename,
            &mut asking.going,
        ];
        let asked = (of_keys.into_iter().flatten().find_map(Asked::take))
            .or_else(|| asking.link.as_mut()?.take())
            .or_else(|| asking.hover.as_mut()?.take());
        asked.or_else(|| self.ask_about_suggestion())
    }

    /// Answers [`Ask::Hover`]. With no parts there's nothing to say.
    pub fn answer_hover(&mut self, id: u64, hover: Hover) -> Change {
        let Some(asked) = (self.asking.hover.as_mut()).filter(|asked| asked.is(id)) else {
            return Change::Unchanged;
        };
        let range = match hover.range {
            Some(range) => self.text.nearest_range(range),
            None => {
                let place = asked.question.place;
                let word = self.rules.words.at(self.text.line(place.line), place.at);
                let word = word.unwrap_or(place.at..place.at);
                Place::new(place.line, word.start)..Place::new(place.line, word.end)
            }
        };
        let answer = Hover {
            range: Some(range),
            parts: hover.parts,
        };
        Change::set(&mut asked.answer, Some(answer))
    }

    /// Asks the app what there's to say about a place, when it answers that.
    pub(crate) fn ask_hover(&mut self, place: Place) {
        let asks = self.asking.answers.hovers;
        self.asking.hover = asks.then(|| self.asking.ask(place, Ask::Hover));
    }

    pub(crate) fn stop_asking_hover(&mut self) {
        self.asking.hover = None;
    }

    /// What the app said to the last [`Self::ask_hover`]. `None` while it's still to come, and without one there's nothing.
    pub(crate) fn hover_answer(&self) -> Option<Option<&Hover>> {
        match &self.asking.hover {
            Some(asked) => asked.answer.as_ref().map(Some),
            None => Some(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_taken_once_and_an_edit_ends_it() {
        let mut editor = Editor::new("let count = 1;");
        let place = Place::new(0, 6);
        editor.ask_hover(place);
        assert_eq!((editor.take_question(), editor.hover_answer()), (None, Some(None)));
        let answers = Answers {
            hovers: true,
            ..Answers::default()
        };
        assert!(editor.set_answers(answers).changed());
        editor.ask_hover(place);
        let asked = editor.take_question().unwrap();
        assert_eq!(
            (asked.place, asked.ask, editor.hover_answer()),
            (place, Ask::Hover, None)
        );
        assert_eq!(editor.take_question(), None);
        let said = || Hover::new([HoverPart::Text("a number".into())]);
        assert_eq!(editor.answer_hover(asked.id + 1, said()), Change::Unchanged);
        assert!(editor.answer_hover(asked.id, said()).changed());
        let range = editor.hover_answer().unwrap().unwrap().range.clone();
        assert_eq!(range, Some(Place::new(0, 4)..Place::new(0, 9)));
        editor.ask_hover(place);
        let asked = editor.take_question().unwrap();
        editor.type_text("a");
        assert_eq!(editor.answer_hover(asked.id, said()), Change::Unchanged);
    }
}

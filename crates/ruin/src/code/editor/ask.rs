//! What an app knows about the text that an editor doesn't, such as what a name stands for: what it's asked, and its answers.

use std::ops::Range;

use ruin_css::Change;

use super::{Editor, Place};

/// What an app answers when it's asked about the text: see [`Editor::take_question`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Answers {
    /// What there's to say about what the mouse is on, with [`Editor::answer_hover`].
    pub hovers: bool,
}

/// Something that an editor asks the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    /// Which question it is, for the answer.
    pub id: u64,
    /// The text that it's about is here.
    pub place: Place,
    pub ask: Ask,
}

/// What's asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Ask {
    /// What there's to say about it, for the box that shows when the mouse rests on it.
    Hover,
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
}

/// What an editor asks, and what it was told.
#[derive(Default)]
pub(super) struct Asking {
    answers: Answers,
    /// How many questions there were so far.
    count: u64,
    hover: Option<Asked<Hover>>,
}

struct Asked<T> {
    question: Question,
    /// The app has it.
    taken: bool,
    answer: Option<T>,
}

impl Asking {
    /// What was asked was about other text.
    pub(super) fn start_over(&mut self) {
        self.hover = None;
    }
}

impl Editor {
    /// What the app answers about the text, which is nothing until this says so.
    pub fn answers(&self) -> Answers {
        self.asking.answers
    }

    pub fn set_answers(&mut self, answers: Answers) -> Change {
        let change = Change::set(&mut self.asking.answers, answers);
        if !answers.hovers {
            self.asking.hover = None;
        }
        change
    }

    /// Takes something that the editor asks the app, each question once. It asks only what [`Editor::set_answers`] says is
    /// answered. Answer now or later: an answer to a question that's no longer asked does nothing, and any edit ends them all.
    ///
    /// [`Document::take_code_question`](crate::document::Document::take_code_question) has those of a page's editors.
    pub fn take_question(&mut self) -> Option<Question> {
        let asked = self.asking.hover.as_mut().filter(|asked| !asked.taken)?;
        asked.taken = true;
        Some(asked.question)
    }

    /// Answers [`Ask::Hover`]. With no parts there's nothing to say.
    pub fn answer_hover(&mut self, id: u64, hover: Hover) -> Change {
        let Some(asked) = (self.asking.hover.as_mut()).filter(|asked| asked.question.id == id) else {
            return Change::Unchanged;
        };
        let range = match hover.range {
            Some(range) => {
                let start = self.text.nearest(range.start);
                start..self.text.nearest(range.end).max(start)
            }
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
        self.asking.hover = self.asking.answers.hovers.then(|| {
            self.asking.count += 1;
            let question = Question {
                id: self.asking.count,
                place,
                ask: Ask::Hover,
            };
            Asked {
                question,
                taken: false,
                answer: None,
            }
        });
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
        assert!(editor.set_answers(Answers { hovers: true }).changed());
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

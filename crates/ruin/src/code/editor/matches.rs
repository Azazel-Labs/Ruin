//! Selecting the other places that have the same text, one by one or all at once.

use std::ops::Range;

use super::Editor;
use super::cursor::Cursor;
use super::find::Find;
use super::search::Search;
use super::text::{Place, Selection, Text};
use super::words;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Next,
    Previous,
}

/// What's looked for, for as long as nothing else moves the cursors.
pub(super) struct Finding {
    search: Search,
    /// It was found from a word that wasn't selected yet, so only whole words in the same case count.
    word: bool,
    /// That word, until it's selected.
    first: Option<Selection>,
    /// The cursors and the version of the text that it goes on from.
    from: (Vec<Selection>, u64),
}

impl Finding {
    fn goes_on(&self, editor: &Editor) -> bool {
        self.from.1 == editor.version && self.from.0 == editor.selections()
    }
}

impl Editor {
    /// Selects the nearest place that has the text too. `adds`: what was selected stays so.
    pub(super) fn select_match(&mut self, way: Way, adds: bool) {
        self.stop();
        let mut selections = self.selections();
        let goes_on = self.goes_on_finding();
        if way == Way::Next && adds && !goes_on && !self.select_the_same(&selections) {
            return self.select_their_words(selections);
        }
        let Some(mut finding) = self.start_finding() else {
            return;
        };
        let last = selections[selections.len() - 1];
        let found = finding.first.take().or_else(|| {
            let found = match way {
                Way::Next => next(&self.text, &finding.search, last.end()),
                Way::Previous => previous(&self.text, &finding.search, last.start()),
            }?;
            Some(Selection::new(found.start, found.end))
        });
        if let Some(found) = found {
            if !adds {
                selections.pop();
            }
            selections.push(found);
            self.move_cursors(selections.into_iter().map(Cursor::new).collect());
        }
        finding.from = (self.selections(), self.version);
        self.finding = Some(finding);
    }

    /// Selects every place that has the text, and the cursor that was the main one stays that.
    pub(super) fn select_matches(&mut self) {
        self.stop();
        // With a pattern in an open find box, it's what that looks for.
        let finding = if self.is_finding() && self.find().regex && !self.find().text.is_empty() {
            None
        } else if let Some(finding) = self.start_finding() {
            Some(finding)
        } else {
            return;
        };
        let mut all = match &finding {
            Some(finding) => every(&self.text, &finding.search, &self.parts()),
            None => self.all_matches(),
        };
        let main = self.cursors[0].selection();
        let holds = |range: &Range<Place>| range.start <= main.end() && main.start() <= range.end;
        if let Some(here) = all.iter().position(holds) {
            all.swap(0, here);
        }
        if !all.is_empty() {
            self.move_cursors(
                all.into_iter()
                    .map(|r| Cursor::new(Selection::new(r.start, r.end)))
                    .collect(),
            );
        }
        if let Some(mut finding) = finding {
            finding.from = (self.selections(), self.version);
            self.finding = Some(finding);
        }
    }

    fn goes_on_finding(&self) -> bool {
        self.finding.as_ref().is_some_and(|f| f.goes_on(self))
    }

    /// Whether what's looked for is a word that the cursor was in, for now.
    pub(super) fn is_finding_word(&self) -> bool {
        self.finding.as_ref().is_some_and(|f| f.word && f.goes_on(self))
    }

    fn start_finding(&mut self) -> Option<Finding> {
        if self.goes_on_finding() {
            return self.finding.take();
        }
        let main = self.cursors[0].selection();
        let first = if main.is_empty() {
            let word = words::at(&self.text, main.caret)?;
            Some(Selection::new(word.start, word.end))
        } else {
            None
        };
        let word = self.cursors.len() == 1 && main.is_empty();
        let find = Find {
            text: self.text.slice(first.unwrap_or(main).range()),
            match_case: word || self.find().match_case,
            whole_words: word || self.find().whole_words,
            ..Find::default()
        };
        // The find box goes on with it.
        self.find_same(&find.text, word);
        Some(Finding {
            search: Search::new(&find).ok()??,
            word,
            first,
            from: Default::default(),
        })
    }

    /// Whether every cursor has the same text selected, or there's only one.
    fn select_the_same(&self, selections: &[Selection]) -> bool {
        let text = |s: &Selection| {
            let text = self.text.slice(s.range());
            if self.find().match_case {
                text
            } else {
                text.to_lowercase()
            }
        };
        let first = text(&selections[0]);
        selections[1..].iter().all(|s| !s.is_empty() && text(s) == first)
    }

    fn select_their_words(&mut self, selections: Vec<Selection>) {
        let word = |s: Selection| match words::at(&self.text, s.caret) {
            Some(word) if s.is_empty() => Selection::new(word.start, word.end),
            _ => s,
        };
        self.move_cursors(selections.into_iter().map(|s| Cursor::new(word(s))).collect());
    }
}

/// The first from a place on or, when there's none, from the text's start.
fn next(text: &Text, search: &Search, from: Place) -> Option<Range<Place>> {
    let mut first = None;
    _ = search.first_from(text, from, &mut |range, _| {
        first = Some(range);
        false
    });
    first
}

/// The last before a place or, when there's none, before the text's end.
fn previous(text: &Text, search: &Search, until: Place) -> Option<Range<Place>> {
    let all = every(text, search, &[Place::default()..text.end()]);
    let before = all.iter().rfind(|range| range.end <= until);
    before.or(all.last()).cloned()
}

fn every(text: &Text, search: &Search, parts: &[Range<Place>]) -> Vec<Range<Place>> {
    let mut all = Vec::new();
    _ = search.each(text, parts, &mut |range, _| {
        all.push(range);
        true
    });
    all
}

#[cfg(test)]
mod tests {
    use super::super::{Command, Editor, Place, Selection};

    fn selected(editor: &Editor) -> Vec<(usize, usize, usize)> {
        editor
            .selections()
            .iter()
            .map(|s| (s.caret.line, s.anchor.at, s.caret.at))
            .collect()
    }

    #[test]
    fn selects_the_places_with_the_same_text() {
        let mut editor = Editor::new("one Ones\nall one\none");
        editor.set_selections([Selection::at(Place::new(1, 5))]);
        editor.run(Command::AddSelectionToNextFindMatch);
        assert_eq!(selected(&editor), [(1, 4, 7)]);
        // From a word, only whole ones count, and after the last comes the first.
        editor.run(Command::AddSelectionToNextFindMatch);
        editor.run(Command::AddSelectionToNextFindMatch);
        assert_eq!(selected(&editor), [(1, 4, 7), (2, 0, 3), (0, 0, 3)]);
        // From what's selected, all of them.
        editor.set_selections([Selection::new(Place::new(1, 4), Place::new(1, 7))]);
        editor.run(Command::SelectHighlights);
        assert_eq!(selected(&editor), [(1, 4, 7), (0, 4, 7), (0, 0, 3), (2, 0, 3)]);
        editor.set_selections([Selection::new(Place::new(1, 4), Place::new(1, 7))]);
        editor.run(Command::MoveSelectionToPreviousFindMatch);
        assert_eq!(selected(&editor), [(0, 4, 7)]);
    }
}

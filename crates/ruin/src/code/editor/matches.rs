//! Selecting the other places that have the same text, one by one or all at once.

use std::ops::Range;

use super::Editor;
use super::cursor::Cursor;
use super::text::{Place, Selection, Text};
use super::words;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Next,
    Previous,
}

/// What's looked for, for as long as nothing else moves the cursors.
pub(super) struct Finding {
    text: String,
    /// It was found from a word that wasn't selected yet, so only whole words in the same case count.
    word: bool,
    /// That word, until it's selected.
    first: Option<Selection>,
    /// The cursors and the version of the text that it goes on from.
    from: (Vec<Selection>, u64),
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
                Way::Next => next(&self.text, &finding, last.end()),
                Way::Previous => previous(&self.text, &finding, last.start()),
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
        let Some(mut finding) = self.start_finding() else {
            return;
        };
        let mut all = every(&self.text, &finding, Place::default());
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
        finding.from = (self.selections(), self.version);
        self.finding = Some(finding);
    }

    fn goes_on_finding(&self) -> bool {
        self.finding
            .as_ref()
            .is_some_and(|f| f.from.1 == self.version && f.from.0 == self.selections())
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
        Some(Finding {
            text: self.text.slice(first.unwrap_or(main).range()),
            word: self.cursors.len() == 1 && main.is_empty(),
            first,
            from: Default::default(),
        })
    }

    /// Whether every cursor has the same text selected, or there's only one.
    fn select_the_same(&self, selections: &[Selection]) -> bool {
        let text = |s: &Selection| self.text.slice(s.range()).to_lowercase();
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
fn next(text: &Text, finding: &Finding, from: Place) -> Option<Range<Place>> {
    let first =
        |from: Place| (from.line..text.line_count()).find_map(|line| Matches::new(text, finding, line, from).next());
    first(from).or_else(|| first(Place::default()))
}

/// The last before a place or, when there's none, before the text's end.
fn previous(text: &Text, finding: &Finding, until: Place) -> Option<Range<Place>> {
    let all = every(text, finding, Place::default());
    let before = all.iter().rfind(|range| range.end <= until);
    before.or(all.last()).cloned()
}

fn every(text: &Text, finding: &Finding, from: Place) -> Vec<Range<Place>> {
    let mut all: Vec<Range<Place>> = Vec::new();
    for line in from.line..text.line_count() {
        let from = all.last().map_or(from, |last| last.end);
        if from.line <= line {
            all.extend(Matches::new(text, finding, line, from));
        }
    }
    all
}

/// The places on a line where the text begins, none over another.
struct Matches<'a> {
    text: &'a Text,
    finding: &'a Finding,
    /// Where to look on from, until one has gone past the line's end.
    at: Option<Place>,
}

impl<'a> Matches<'a> {
    fn new(text: &'a Text, finding: &'a Finding, line: usize, from: Place) -> Matches<'a> {
        let at = if from.line == line { from } else { Place::new(line, 0) };
        Matches {
            text,
            finding,
            at: Some(at),
        }
    }

    /// Where it ends when it begins here.
    fn end(&self, start: Place) -> Option<Place> {
        let (mut line, mut at) = (start.line, start.at);
        for (i, wanted) in self.finding.text.split('\n').enumerate() {
            if i > 0 {
                if at < self.text.line(line).len() || line + 1 == self.text.line_count() {
                    return None;
                }
                (line, at) = (line + 1, 0);
            }
            let here = &self.text.line(line)[at..];
            at += if self.finding.word {
                here.starts_with(wanted).then_some(wanted.len())
            } else {
                begins(here, wanted)
            }?;
        }
        let end = Place::new(line, at);
        (!self.finding.word || self.is_word(start..end)).then_some(end)
    }

    fn is_word(&self, range: Range<Place>) -> bool {
        let before = self.text.line(range.start.line)[..range.start.at].chars().next_back();
        let after = self.text.line(range.end.line)[range.end.at..].chars().next();
        !before.is_some_and(words::is_letter) && !after.is_some_and(words::is_letter)
    }
}

impl Iterator for Matches<'_> {
    type Item = Range<Place>;

    fn next(&mut self) -> Option<Range<Place>> {
        let from = self.at.take()?;
        let line = self.text.line(from.line);
        let starts = line[from.at..]
            .char_indices()
            .map(|(i, _)| from.at + i)
            .chain([line.len()]);
        for start in starts.map(|at| Place::new(from.line, at)) {
            if let Some(end) = self.end(start) {
                self.at = (end.line == start.line).then_some(end);
                return Some(start..end);
            }
        }
        None
    }
}

/// How much of the text is what's wanted in any case, when it begins with that.
fn begins(text: &str, wanted: &str) -> Option<usize> {
    let mut rest = text.chars();
    for c in wanted.chars() {
        let here = rest.next()?;
        if here != c && !here.to_lowercase().eq(c.to_lowercase()) {
            return None;
        }
    }
    Some(text.len() - rest.as_str().len())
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

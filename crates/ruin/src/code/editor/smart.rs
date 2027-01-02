//! Growing what's selected to what's around it, from a part of a word to the whole text, and shrinking it again.

use std::collections::HashMap;
use std::ops::Range;

use super::Editor;
use super::brackets::{Matched, Matcher};
use super::cursor::Cursor;
use super::indent::is_blank;
use super::motion::{first_text, indentation};
use super::text::{Place, Selection, Text};

/// What each cursor's selection grew through, until the cursors move another way.
pub(super) struct Grown {
    moves: u64,
    /// The one it has now, and all of them from the smallest.
    cursors: Vec<(usize, Vec<Range<Place>>)>,
}

/// A bracket with one that it's matched with or may be.
struct Bracket {
    range: Range<Place>,
    /// The opening one of its kind.
    kind: u16,
    opens: bool,
}

fn is_around(range: &Range<Place>, other: &Range<Place>) -> bool {
    range.start <= other.start && other.end <= range.end
}

impl Editor {
    /// Selects what's next around each cursor or, back again, what was selected before.
    pub(super) fn grow_selection(&mut self, back: bool) {
        let goes_on = |grown: &Grown| grown.moves == self.been.moves;
        let mut grown = match self.grown.take().filter(goes_on) {
            Some(grown) => grown.cursors,
            None => {
                let brackets = self.all_brackets();
                let around = |selection: Selection| {
                    let mut all = self.around(selection.caret, &brackets);
                    all.retain(|range| is_around(range, &selection.range()));
                    all.insert(0, selection.range());
                    (0, all)
                };
                self.selections().into_iter().map(around).collect()
            }
        };
        for (at, all) in &mut grown {
            let other = |i: &usize| all[*i] != all[*at];
            let next = if back {
                (0..*at).rev().find(other)
            } else {
                (*at + 1..all.len()).find(other)
            };
            *at = next.unwrap_or(*at);
        }
        let selected = grown.iter().map(|(at, all)| {
            let near = |place| self.text.nearest(place);
            Cursor::new(Selection::new(near(all[*at].start), near(all[*at].end)))
        });
        self.move_cursors(selected.collect());
        self.grown = Some(Grown {
            moves: self.been.moves,
            cursors: grown,
        });
    }

    /// The text's brackets, without those that close nothing.
    fn all_brackets(&mut self) -> Vec<Bracket> {
        self.colors.color(&self.text, self.text.line_count(), usize::MAX);
        let mut matcher = Matcher::new(&self.rules.matched);
        let mut all = Vec::new();
        for line in 0..self.text.line_count() {
            for found in self.colors.brackets(line) {
                let matched = matcher.add((), found.which);
                if matched != Matched::Alone {
                    all.push(Bracket {
                        range: Place::new(line, found.start)..Place::new(line, found.end),
                        kind: self.rules.matched.opening_of(found.which),
                        opens: matched == Matched::Opens,
                    });
                }
            }
        }
        all
    }

    /// What's around a place, from the smallest: words, what's in brackets, lines and the whole text.
    fn around(&self, place: Place, brackets: &[Bracket]) -> Vec<Range<Place>> {
        let text = &self.text;
        let mut all = in_brackets(text, place, brackets);
        if let Some(word) = self.word_at(place) {
            all.extend(part_of_word(text, place, &word));
            all.push(word);
        }
        let line = text.line(place.line);
        if !line.is_empty() && is_blank(line) {
            all.push(Place::new(place.line, 0)..text.end_of(place.line));
        }
        all.push(Place::default()..text.end());
        all.retain(|range| range.start <= place && place <= range.end);
        all.sort_by(|a, b| b.start.cmp(&a.start).then(a.end.cmp(&b.end)));
        // Each has the one before it in it.
        let mut nested: Vec<Range<Place>> = Vec::with_capacity(all.len());
        for range in all {
            if nested
                .last()
                .is_none_or(|last| is_around(&range, last) && range != *last)
            {
                nested.push(range);
            }
        }
        with_lines(text, nested)
    }
}

/// The same with the lines that each is on before one that's on more of them.
fn with_lines(text: &Text, nested: Vec<Range<Place>>) -> Vec<Range<Place>> {
    let mut all: Vec<Range<Place>> = Vec::with_capacity(nested.len() * 2);
    let mut before: Option<Range<Place>> = None;
    for range in nested {
        if let Some(last) = before.filter(|last| [last.start.line, last.end.line] != [range.start.line, range.end.line])
        {
            let (first, end) = (last.start.line, last.end.line);
            let trimmed = Place::new(first, first_text(text.line(first)).unwrap_or(0))
                ..Place::new(end, text.line(end).trim_end_matches([' ', '\t']).len());
            let whole = Place::new(first, 0)..text.end_of(end);
            for lines in [trimmed, whole] {
                let is_new = lines != last && lines != range && all.last() != Some(&lines);
                if is_new && is_around(&lines, &last) && is_around(&range, &lines) {
                    all.push(lines);
                }
            }
        }
        before = Some(range.clone());
        all.push(range);
    }
    all
}

/// What's inside each pair of brackets around a place, and the same with them and with what they belong to.
fn in_brackets(text: &Text, place: Place, brackets: &[Bracket]) -> Vec<Range<Place>> {
    let mut all = Vec::new();
    // Those that close what's open at the place, and those that wait for the other one.
    let mut closing: HashMap<u16, Vec<Range<Place>>> = HashMap::new();
    let mut waiting: HashMap<u16, usize> = HashMap::new();
    for bracket in brackets.iter().filter(|b| b.range.end > place) {
        let waits = waiting.entry(bracket.kind).or_default();
        if bracket.opens {
            *waits += 1;
        } else if *waits > 0 {
            *waits -= 1;
        } else {
            closing.entry(bracket.kind).or_default().push(bracket.range.clone());
        }
    }
    for closing in closing.values_mut() {
        closing.reverse();
    }
    waiting.clear();
    for bracket in brackets.iter().rev().filter(|b| b.range.start < place) {
        let waits = waiting.entry(bracket.kind).or_default();
        if !bracket.opens {
            *waits += 1;
        } else if *waits > 0 {
            *waits -= 1;
        } else if let Some(close) = closing.get_mut(&bracket.kind).and_then(Vec::pop) {
            let open = &bracket.range;
            all.push(open.end..close.start);
            all.push(open.start..close.end);
            if open.start.line != close.end.line {
                with_what_opens(text, open.start, close.end, &mut all);
            }
        }
    }
    all
}

/// The same from the start of the line that the brackets open on, and from the line above when they're on one of their own.
fn with_what_opens(text: &Text, open: Place, end: Place, all: &mut Vec<Range<Place>>) {
    let mut from = |line: usize, start: usize| {
        all.push(Place::new(line, start)..end);
        all.push(Place::new(line, 0)..end);
    };
    let before = indentation(text.line(open.line)).len();
    if before != open.at {
        from(open.line, before);
    }
    if let Some(above) = open.line.checked_sub(1)
        && first_text(text.line(above)) == Some(open.at)
    {
        from(above, open.at);
    }
}

/// The part of a word that a place is at, such as one of fooBar or foo_bar.
fn part_of_word(text: &Text, place: Place, word: &Range<Place>) -> Option<Range<Place>> {
    let line = &text.line(place.line)[word.start.at..word.end.at];
    let letters: Vec<(usize, char)> = line.char_indices().collect();
    let at = letters.iter().position(|&(at, _)| word.start.at + at >= place.at);
    let at = at.unwrap_or(letters.len());
    let letter = |i: usize| letters.get(i).map(|&(_, c)| c);
    let is = |c: Option<char>, kind: fn(&char) -> bool| c.is_some_and(|c| kind(&c));
    let between = |c: Option<char>| matches!(c, Some('_' | '-'));
    let (mut start, mut last) = (at, letter(at));
    while start > 0 {
        let before = letter(start - 1);
        if between(before) || (is(before, char::is_ascii_lowercase) && is(last, char::is_ascii_uppercase)) {
            break;
        }
        (start, last) = (start - 1, before);
    }
    let mut end = at;
    while end < letters.len() {
        let c = letter(end);
        if between(c) || (is(c, char::is_ascii_uppercase) && is(last, char::is_ascii_lowercase)) {
            break;
        }
        (end, last) = (end + 1, c);
    }
    let place_of = |i: usize| {
        let at = letters.get(i).map_or(line.len(), |&(at, _)| at);
        Place::new(place.line, word.start.at + at)
    };
    (start < end).then(|| place_of(start)..place_of(end))
}

#[cfg(test)]
mod tests {
    use super::super::reorder::tests::{marked, marks};
    use crate::code::Command as C;

    #[test]
    fn a_selection_grows_and_goes_back() {
        let mut editor = marked("a {\n    b(fooB|ar, 1)\n}");
        let steps = [
            "a {\n    b(foo^Bar|, 1)\n}",
            "a {\n    b(^fooBar|, 1)\n}",
            "a {\n    b(^fooBar, 1|)\n}",
            "a {\n    b^(fooBar, 1)|\n}",
            "a {\n    ^b(fooBar, 1)|\n}",
            "a {\n^    b(fooBar, 1)|\n}",
        ];
        for step in steps {
            editor.run(C::ExpandSelection);
            assert_eq!(marks(&editor), step);
        }
        for step in steps.iter().rev().skip(1) {
            editor.run(C::ShrinkSelection);
            assert_eq!(marks(&editor), *step);
        }
        editor.run(C::ShrinkSelection);
        assert_eq!(marks(&editor), "a {\n    b(fooB|ar, 1)\n}");
        for _ in 0..20 {
            editor.run(C::ExpandSelection);
        }
        assert_eq!(marks(&editor), "^a {\n    b(fooBar, 1)\n}|");
    }

    #[test]
    fn each_cursor_grows_by_itself_until_they_move() {
        let mut editor = marked("(a|a) (b|b)");
        editor.run(C::ExpandSelection);
        assert_eq!(marks(&editor), "(^aa|) (^bb|)");
        editor.run(C::CursorRight);
        editor.run(C::ShrinkSelection);
        assert_eq!(marks(&editor), "(aa|) (bb|)");
    }
}

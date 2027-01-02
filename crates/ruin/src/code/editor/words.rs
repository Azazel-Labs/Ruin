//! Words: where a cursor goes by them, and what's deleted or selected with them. Runs of letters are words, and so are runs
//! of punctuation, which some of the ways skip.

use std::ops::Range;

use super::cursor::{Cursor, SelectBy};
use super::text::{Place, Text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Letters,
    Punctuation,
    Space,
}

fn class(c: char) -> Class {
    match c {
        ' ' | '\t' => Class::Space,
        '_' => Class::Letters,
        c if c.is_ascii_punctuation() => Class::Punctuation,
        _ => Class::Letters,
    }
}

/// Whether a character is part of a word, and not punctuation or space.
pub(super) fn is_letter(c: char) -> bool {
    class(c) == Class::Letters
}

/// A run of one class of characters, which isn't space.
#[derive(Clone, Copy, Debug)]
struct Word {
    start: usize,
    end: usize,
    class: Class,
    /// What's past it, on the side away from where it was looked for.
    beyond: Class,
}

impl Word {
    fn is_letters(&self) -> bool {
        self.class == Class::Letters
    }

    /// A single dot or the like with letters past it.
    fn is_joint(&self) -> bool {
        self.class == Class::Punctuation && self.end - self.start == 1 && self.beyond == Class::Letters
    }

    fn touches(&self, at: usize) -> bool {
        self.start <= at && at <= self.end
    }
}

/// How far on from `from` a line's characters are of one class.
fn run_end(line: &str, from: usize, of: Class) -> usize {
    line[from..].find(|c| class(c) != of).map_or(line.len(), |n| from + n)
}

fn run_start(line: &str, from: usize, of: Class) -> usize {
    line[..from]
        .rfind(|c| class(c) != of)
        .map_or(0, |n| n + line[n..].chars().next().map_or(0, char::len_utf8))
}

/// The word that ends at or before a place, or that it's in.
fn previous(line: &str, at: usize) -> Option<Word> {
    let last = line[..at].trim_end_matches([' ', '\t']);
    let of = class(last.chars().next_back()?);
    let start = run_start(line, last.len(), of);
    Some(Word {
        start,
        end: run_end(line, start, of),
        class: of,
        beyond: line[..start].chars().next_back().map_or(Class::Space, class),
    })
}

/// The word that begins at or after a place, or that it's in.
fn next(line: &str, at: usize) -> Option<Word> {
    let from = line.len() - line[at..].trim_start_matches([' ', '\t']).len();
    let of = class(line[from..].chars().next()?);
    let end = run_end(line, from, of);
    Some(Word {
        start: run_start(line, end, of),
        end,
        class: of,
        beyond: line[end..].chars().next().map_or(Class::Space, class),
    })
}

/// Where a move by words stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Start,
    /// At a word's start, going over a single dot between two words.
    StartFast,
    End,
    /// At words of letters alone, as a screen reader says them.
    Spoken,
}

/// To the left by a word. `several`: there's more than one cursor, when a dot isn't gone over.
pub(super) fn left(text: &Text, mut from: Place, stop: Stop, several: bool) -> Place {
    if from.at == 0 && from.line > 0 {
        from = text.end_of(from.line - 1);
    }
    let line = text.line(from.line);
    let mut word = previous(line, from.at);
    match stop {
        Stop::Start => {}
        Stop::StartFast => {
            if let Some(joint) = word.filter(|w| !several && w.is_joint()) {
                word = previous(line, joint.start);
            }
        }
        Stop::End => {
            if let Some(inside) = word.filter(|w| from.at <= w.end) {
                word = previous(line, inside.start);
            }
            return Place::new(from.line, word.map_or(0, |w| w.end));
        }
        Stop::Spoken => {
            while let Some(punctuation) = word.filter(|w| !w.is_letters()) {
                word = previous(line, punctuation.start);
            }
        }
    }
    Place::new(from.line, word.map_or(0, |w| w.start))
}

/// To the right by a word.
pub(super) fn right(text: &Text, mut from: Place, stop: Stop) -> Place {
    let mut below = false;
    if from.at == text.line(from.line).len() && from.line + 1 < text.line_count() {
        from = Place::new(from.line + 1, 0);
        below = true;
    }
    let line = text.line(from.line);
    let mut word = next(line, from.at);
    match stop {
        Stop::End => {
            if let Some(joint) = word.filter(Word::is_joint) {
                word = next(line, joint.end);
            }
            return Place::new(from.line, word.map_or(line.len(), |w| w.end));
        }
        Stop::Spoken => {
            while let Some(passed) = word.filter(|w| !w.is_letters() || (!below && w.start <= from.at)) {
                word = next(line, passed.end);
            }
        }
        Stop::Start | Stop::StartFast => {
            if let Some(inside) = word.filter(|w| !below && from.at >= w.start) {
                word = next(line, inside.end);
            }
        }
    }
    Place::new(from.line, word.map_or(line.len(), |w| w.start))
}

/// To the left by a part of a word, as names are put together: `camelCase`, `snake_case`, `kebab-case`.
pub(super) fn part_left(text: &Text, from: Place, several: bool) -> Place {
    let words = left(text, from, Stop::Start, several).max(left(text, from, Stop::End, several));
    words.max(seam_left(text, from))
}

pub(super) fn part_right(text: &Text, from: Place) -> Place {
    let words = right(text, from, Stop::Start).min(right(text, from, Stop::End));
    words.min(seam_right(text, from))
}

/// The nearest place to the left where one part of a name ends, or the end of the line above.
fn seam_left(text: &Text, from: Place) -> Place {
    if from.at == 0 {
        return if from.line > 0 {
            text.end_of(from.line - 1)
        } else {
            from
        };
    }
    let line = text.line(from.line).as_bytes();
    let at = (1..from.at).rev().find(|&at| {
        let (before, after) = (line[at - 1], line[at]);
        matches!((before, after), (b'_', b) | (b'-', b) if b != before) || is_hump(line, at)
    });
    Place::new(from.line, at.unwrap_or(0))
}

fn seam_right(text: &Text, from: Place) -> Place {
    let line = text.line(from.line).as_bytes();
    if from.at == line.len() {
        return if from.line + 1 < text.line_count() {
            Place::new(from.line + 1, 0)
        } else {
            from
        };
    }
    let at = (from.at + 1..line.len()).find(|&at| {
        let (before, after) = (line[at - 1], line[at]);
        matches!((before, after), (b, b'_') | (b, b'-') if b != after) || is_hump(line, at)
    });
    Place::new(from.line, at.unwrap_or(line.len()))
}

/// Whether a capital at `at` begins a part: after a small letter, or the last of several with small ones after it.
fn is_hump(line: &[u8], at: usize) -> bool {
    let small = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    line[at].is_ascii_uppercase()
        && (small(line[at - 1]) || (line[at - 1].is_ascii_uppercase() && line.get(at + 1).is_some_and(|&b| small(b))))
}

/// Whether several spaces in a row are deleted by themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spaces {
    Alone,
    WithWord,
}

/// What deleting a word to the left takes.
pub(super) fn to_delete_left(text: &Text, from: Place, stop: Stop, spaces: Spaces) -> Option<Range<Place>> {
    if from == Place::default() {
        return None;
    }
    let line = text.line(from.line);
    if spaces == Spaces::Alone {
        let rest = line[..from.at].trim_end_matches([' ', '\t']).len();
        if rest + 1 < from.at {
            return Some(Place::new(from.line, rest)..from);
        }
    }
    let mut word = previous(line, from.at);
    if stop == Stop::End
        && let Some(inside) = word.filter(|w| from.at <= w.end)
    {
        word = previous(line, inside.start);
    }
    let to = match word {
        Some(word) => Place::new(from.line, if stop == Stop::End { word.end } else { word.start }),
        None if from.at > 0 => Place::new(from.line, 0),
        None => text.end_of(from.line - 1),
    };
    Some(to..from)
}

/// What deleting a word to the right takes.
pub(super) fn to_delete_right(text: &Text, from: Place, stop: Stop, spaces: Spaces) -> Option<Range<Place>> {
    if from == text.end() {
        return None;
    }
    let line = text.line(from.line);
    if spaces == Spaces::Alone {
        let after = line.len() - line[from.at..].trim_start_matches([' ', '\t']).len();
        if after > from.at {
            return Some(from..Place::new(from.line, after));
        }
    }
    let mut word = next(line, from.at);
    if stop == Stop::Start
        && let Some(inside) = word.filter(|w| from.at >= w.start)
    {
        word = next(line, inside.end);
    }
    let to = match word {
        Some(word) => Place::new(from.line, if stop == Stop::End { word.end } else { word.start }),
        None if from.at < line.len() => text.end_of(from.line),
        None => {
            let below = text.line(from.line + 1);
            Place::new(from.line + 1, next(below, 0).map_or(below.len(), |w| w.start))
        }
    };
    Some(from..to)
}

/// What deleting a part of a word to the left takes.
pub(super) fn part_to_delete_left(text: &Text, from: Place) -> Range<Place> {
    let words = [Stop::Start, Stop::End].map(|stop| to_delete_left(text, from, stop, Spaces::WithWord));
    let start = words
        .into_iter()
        .flatten()
        .map(|range| range.start)
        .fold(seam_left(text, from), Place::max);
    start..from
}

pub(super) fn part_to_delete_right(text: &Text, from: Place) -> Range<Place> {
    let words = [Stop::Start, Stop::End].map(|stop| to_delete_right(text, from, stop, Spaces::WithWord));
    let end = words
        .into_iter()
        .flatten()
        .map(|range| range.end)
        .fold(seam_right(text, from), Place::min);
    from..end
}

/// What deleting the word a cursor is in takes: the word with the space beside it, the spaces it's in, or an empty line.
pub(super) fn to_delete_inside(text: &Text, from: Place) -> Range<Place> {
    let line = text.line(from.line);
    if line.is_empty() {
        return if from.line > 0 {
            text.end_of(from.line - 1)..from
        } else if text.line_count() > 1 {
            from..Place::new(1, 0)
        } else {
            from..from
        };
    }
    let on_line = |range: Range<usize>| {
        Place::new(from.line, range.start.min(from.at))..Place::new(from.line, range.end.max(from.at))
    };
    let is_space = |c: Option<char>| c.is_some_and(|c| class(c) == Class::Space);
    let before = line[..from.at].chars().next_back().or_else(|| line.chars().next());
    let after = line[from.at..].chars().next().or_else(|| line.chars().next_back());
    if is_space(before) && is_space(after) {
        return on_line(run_start(line, from.at, Class::Space)..run_end(line, from.at, Class::Space));
    }
    let with_space = |word: Word| {
        let end = run_end(line, word.end, Class::Space);
        let start = if end > word.end {
            word.start
        } else {
            run_start(line, word.start, Class::Space)
        };
        on_line(start..end)
    };
    let (previous, next) = (previous(line, from.at), next(line, from.at));
    match (previous, next) {
        (Some(word), _) if word.touches(from.at) => with_space(word),
        (_, Some(word)) if word.touches(from.at) => with_space(word),
        (Some(a), Some(b)) => on_line(a.end..b.start),
        (Some(word), None) | (None, Some(word)) => on_line(word.start..word.end),
        (None, None) => on_line(0..line.len()),
    }
}

/// The word of letters at a place.
pub(super) fn at(text: &Text, place: Place) -> Option<Range<Place>> {
    let line = text.line(place.line);
    [previous(line, place.at), next(line, place.at)]
        .into_iter()
        .flatten()
        .find(|word| word.is_letters() && word.touches(place.at))
        .map(|word| Place::new(place.line, word.start)..Place::new(place.line, word.end))
}

/// Selects the word at a place, as a double click does, or grows a selection by words.
pub(super) fn select(text: &Text, cursor: &Cursor, selecting: bool, place: Place) -> Cursor {
    let line = text.line(place.line);
    let around = [previous(line, place.at), next(line, place.at)];
    let on_line = |at: usize| Place::new(place.line, at);
    if !selecting {
        let word = around
            .into_iter()
            .flatten()
            .find(|word| word.touches(place.at) && (word.is_letters() || place.at < word.end));
        let [previous, next] = around;
        let (start, end) = match word {
            Some(word) => (word.start, word.end),
            None => (previous.map_or(0, |w| w.end), next.map_or(line.len(), |w| w.start)),
        };
        return Cursor {
            from: on_line(start)..on_line(end),
            unit: SelectBy::Word,
            from_extra: 0,
            caret: on_line(end),
            extra: 0,
        };
    }
    let inside = around
        .into_iter()
        .flatten()
        .find(|w| w.is_letters() && w.start < place.at && place.at < w.end);
    let (start, end) = inside.map_or((place.at, place.at), |w| (w.start, w.end));
    let from = &cursor.from;
    let holds = |place: Place| from.start <= place && place <= from.end;
    let at = if holds(place) {
        from.end.at
    } else if place <= from.start {
        if holds(on_line(start)) { from.end.at } else { start }
    } else if holds(on_line(end)) {
        from.start.at
    } else {
        end
    };
    cursor.moved(true, on_line(at), 0)
}

#[cfg(test)]
mod tests {
    use super::super::text::Selection;
    use super::*;

    /// The places a move goes through from one end of a line to the other, marked with `|`.
    fn stops(line: &str, go: impl Fn(&Text, Place) -> Place) -> String {
        let text = Text::new(line);
        let places = [Place::default(), text.end()].map(|from| {
            let mut all = vec![];
            let mut at = go(&text, from);
            while all.last() != Some(&at.at) {
                all.push(at.at);
                at = go(&text, at);
            }
            all
        });
        let mut places = places.concat();
        places.sort_unstable();
        places.dedup();
        let mut out = line.to_owned();
        places.iter().rev().for_each(|&at| out.insert(at, '|'));
        out
    }

    #[test]
    fn moves_by_words() {
        let line = "let café = a.b->c(); ";
        assert_eq!(
            stops(line, |t, p| left(t, p, Stop::Start, false)),
            "|let |café |= |a|.|b|->|c|(); "
        );
        assert_eq!(
            stops(line, |t, p| left(t, p, Stop::StartFast, false)),
            "|let |café |= |a.|b|->|c|(); "
        );
        assert_eq!(
            stops(line, |t, p| right(t, p, Stop::End)),
            "let| café| =| a|.b|->|c|();| |"
        );
        assert_eq!(
            stops(line, |t, p| right(t, p, Stop::Start)),
            "let |café |= |a|.|b|->|c|(); |"
        );
        assert_eq!(
            stops(line, |t, p| right(t, p, Stop::Spoken)),
            "let |café = |a.|b->|c(); |"
        );
        let names = "aCamelHTTPCase some_snake-kebab";
        assert_eq!(
            stops(names, |t, p| part_left(t, p, false)),
            "|a|Camel|HTTP|Case| |some_|snake|-|kebab"
        );
        assert_eq!(stops(names, part_right), "a|Camel|HTTP|Case| |some|_snake|-|kebab|");
    }

    #[test]
    fn deletes_words() {
        let gone = |line: &str, range: Option<Range<Place>>| {
            let text = Text::new(line);
            range.map(|range| text.slice(range))
        };
        let left = |line: &str, spaces| {
            let text = Text::new(line);
            gone(line, to_delete_left(&text, text.end(), Stop::Start, spaces))
        };
        assert_eq!(left("one two", Spaces::Alone).as_deref(), Some("two"));
        assert_eq!(left("one   ", Spaces::Alone).as_deref(), Some("   "));
        assert_eq!(left("one ", Spaces::Alone).as_deref(), Some("one "));
        assert_eq!(left("one   ", Spaces::WithWord).as_deref(), Some("one   "));
        assert_eq!(left("one\n", Spaces::Alone).as_deref(), Some("\n"));
        assert_eq!(left("", Spaces::Alone), None);
        let inside = |line: &str, at| gone(line, Some(to_delete_inside(&Text::new(line), Place::new(0, at)))).unwrap();
        assert_eq!(inside("one two three", 5), "two ");
        assert_eq!(inside("one two", 5), " two");
        assert_eq!(inside("one   two", 4), "   ");
    }

    #[test]
    fn a_double_click_selects_a_word_and_a_drag_more_of_them() {
        let text = Text::new("one two.three");
        let cursor = select(&text, &Cursor::new(Selection::default()), false, Place::new(0, 5));
        let on = |a, b| Selection::new(Place::new(0, a), Place::new(0, b));
        assert_eq!(cursor.selection(), on(4, 7));
        assert_eq!(select(&text, &cursor, true, Place::new(0, 10)).selection(), on(4, 13));
        assert_eq!(select(&text, &cursor, true, Place::new(0, 1)).selection(), on(7, 0));
    }
}

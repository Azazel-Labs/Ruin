//! A document's text as lines, and edits to several places in it at once.

use std::ops::Range;

use ruin_css::Change;

/// A place in a text, between two characters: a line, counted from zero, and how many bytes of the line are before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    pub line: usize,
    pub at: usize,
}

impl Place {
    pub const fn new(line: usize, at: usize) -> Place {
        Place { line, at }
    }

    /// Where `text` ends when it begins here.
    pub(super) fn after(self, text: &str) -> Place {
        match text.rfind('\n') {
            None => Place::new(self.line, self.at + text.len()),
            Some(last) => Place::new(
                self.line + text.bytes().filter(|&b| b == b'\n').count(),
                text.len() - last - 1,
            ),
        }
    }
}

/// What a cursor has selected, which is nothing when both its ends are the same place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Selection {
    /// Where it began: the end that stays as it grows.
    pub anchor: Place,
    /// Where the cursor is.
    pub caret: Place,
}

impl Selection {
    pub const fn new(anchor: Place, caret: Place) -> Selection {
        Selection { anchor, caret }
    }

    /// A cursor with nothing selected.
    pub const fn at(caret: Place) -> Selection {
        Selection { anchor: caret, caret }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.caret
    }

    pub fn start(&self) -> Place {
        self.anchor.min(self.caret)
    }

    pub fn end(&self) -> Place {
        self.anchor.max(self.caret)
    }

    pub fn range(&self) -> Range<Place> {
        self.start()..self.end()
    }

    /// The same way around, over another range.
    pub(super) fn over(&self, range: Range<Place>) -> Selection {
        if self.caret < self.anchor {
            Selection::new(range.end, range.start)
        } else {
            Selection::new(range.start, range.end)
        }
    }
}

/// Text put in the place of other text. Its lines end with `\n`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub range: Range<Place>,
    pub text: String,
}

impl Edit {
    pub fn new(range: Range<Place>, text: impl Into<String>) -> Edit {
        Edit {
            range,
            text: text.into(),
        }
    }

    pub fn insert(place: Place, text: impl Into<String>) -> Edit {
        Edit::new(place..place, text)
    }

    pub fn delete(range: Range<Place>) -> Edit {
        Edit::new(range, "")
    }
}

/// What a file's lines end with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineEnd {
    #[default]
    Lf,
    /// Windows' own.
    CrLf,
}

impl LineEnd {
    pub fn text(self) -> &'static str {
        match self {
            LineEnd::Lf => "\n",
            LineEnd::CrLf => "\r\n",
        }
    }

    /// What most of `all` lines end with, of which so many have Windows' end.
    fn most(windows: usize, all: usize) -> LineEnd {
        if windows * 2 > all { LineEnd::CrLf } else { LineEnd::Lf }
    }
}

/// A document's text. It always has a line, which may be empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    lines: Vec<String>,
    end: LineEnd,
}

impl Default for Text {
    fn default() -> Text {
        Text::new("")
    }
}

impl Text {
    /// Reads a file's text. All its lines are written with the end that most of them have.
    pub fn new(text: &str) -> Text {
        let windows = text.matches("\r\n").count();
        let all = text.bytes().filter(|&b| b == b'\n').count();
        let end = LineEnd::most(windows, all);
        let lines = plain(text).split('\n').map(str::to_owned).collect();
        Text { lines, end }
    }

    /// Whether it's what [`Text::new`] reads from `text`, which this doesn't make.
    pub(super) fn reads_as(&self, text: &str) -> bool {
        let mut lines = self.lines.iter();
        let (mut rest, mut all, mut windows) = (text, 0, 0);
        loop {
            let end = rest.find(['\n', '\r']);
            if lines.next().map(String::as_str) != Some(&rest[..end.unwrap_or(rest.len())]) {
                return false;
            }
            let Some(end) = end else { break };
            let pair = rest[end..].starts_with("\r\n");
            windows += usize::from(pair);
            all += usize::from(pair || rest[end..].starts_with('\n'));
            rest = &rest[end + if pair { 2 } else { 1 }..];
        }
        lines.next().is_none() && self.end == LineEnd::most(windows, all)
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// A line, without its end. Empty when there's no such line.
    pub fn line(&self, line: usize) -> &str {
        self.lines.get(line).map_or("", String::as_str)
    }

    pub fn line_end(&self) -> LineEnd {
        self.end
    }

    pub fn set_line_end(&mut self, end: LineEnd) -> Change {
        Change::set(&mut self.end, end)
    }

    /// Where a line ends.
    pub fn end_of(&self, line: usize) -> Place {
        Place::new(line, self.line(line).len())
    }

    /// Where the text ends.
    pub fn end(&self) -> Place {
        self.end_of(self.lines.len() - 1)
    }

    /// The nearest place there is that's not inside a character, at or before this one.
    pub fn nearest(&self, place: Place) -> Place {
        if place.line >= self.lines.len() {
            return self.end();
        }
        let line = &self.lines[place.line];
        Place::new(place.line, line.floor_char_boundary(place.at))
    }

    /// The same for both ends. One that ends before it starts is empty.
    pub(super) fn nearest_range(&self, range: Range<Place>) -> Range<Place> {
        let start = self.nearest(range.start);
        start..self.nearest(range.end).max(start)
    }

    /// How far into its line a place is in UTF-16, which VS Code counts in.
    pub(super) fn units(&self, place: Place) -> usize {
        self.line(place.line)[..place.at].encode_utf16().count()
    }

    /// The place that's so far into a line in UTF-16, or its end.
    pub(super) fn at_units(&self, line: usize, units: usize) -> Place {
        Place::new(line, at_units(self.line(line), units))
    }

    /// The text in a range, its lines ending with `\n`.
    pub fn slice(&self, range: Range<Place>) -> String {
        let Range { start, end } = range;
        if start.line == end.line {
            return self.line(start.line)[start.at..end.at].to_owned();
        }
        let mut out = self.line(start.line)[start.at..].to_owned();
        for line in &self.lines[start.line + 1..end.line] {
            out.push('\n');
            out.push_str(line);
        }
        out.push('\n');
        out.push_str(&self.line(end.line)[..end.at]);
        out
    }

    /// Makes edits at once, and gives those that put it back as it was. Every range is a place in the text before any of
    /// them. They're in order, and none is over another.
    pub(super) fn apply(&mut self, edits: &[Edit]) -> Vec<Edit> {
        debug_assert!(
            edits.windows(2).all(|two| two[0].range.end <= two[1].range.start),
            "{edits:?}"
        );
        let mut back: Vec<Edit> = Vec::with_capacity(edits.len());
        let mut moved = Moved::default();
        for edit in edits {
            let start = moved.place(edit.range.start);
            let end = start.after(&edit.text);
            back.push(Edit::new(start..end, self.slice(edit.range.clone())));
            moved.pass(edit.range.end, end);
        }
        if edits
            .iter()
            .any(|e| e.text.contains('\n') || e.range.start.line != e.range.end.line)
        {
            self.apply_over_lines(edits);
        } else {
            for edit in edits.iter().rev() {
                let Range { start, end } = edit.range.clone();
                self.lines[start.line].replace_range(start.at..end.at, &edit.text);
            }
        }
        back
    }

    /// Makes edits that change how many lines there are, in one pass over the lines from the first changed.
    fn apply_over_lines(&mut self, edits: &[Edit]) {
        let (Some(first), Some(last)) = (edits.first(), edits.last()) else {
            return;
        };
        let (first, last) = (first.range.start.line, last.range.end.line);
        let mut new: Vec<String> = Vec::new();
        let mut now = String::new();
        let mut from = Place::new(first, 0);
        for edit in edits {
            self.keep(from..edit.range.start, &mut now, &mut new);
            push(&edit.text, &mut now, &mut new);
            from = edit.range.end;
        }
        self.keep(from..self.end_of(last), &mut now, &mut new);
        new.push(now);
        self.lines.splice(first..=last, new);
    }

    /// Adds what's in a range to lines being built.
    fn keep(&mut self, range: Range<Place>, now: &mut String, done: &mut Vec<String>) {
        let Range { start, end } = range;
        if start.line == end.line {
            now.push_str(&self.lines[start.line][start.at..end.at]);
            return;
        }
        now.push_str(&self.lines[start.line][start.at..]);
        done.push(std::mem::take(now));
        done.extend(self.lines[start.line + 1..end.line].iter_mut().map(std::mem::take));
        now.push_str(&self.lines[end.line][..end.at]);
    }
}

/// Adds a text that may have several lines to lines being built.
fn push(text: &str, now: &mut String, done: &mut Vec<String>) {
    for (i, piece) in text.split('\n').enumerate() {
        if i > 0 {
            done.push(std::mem::take(now));
        }
        now.push_str(piece);
    }
}

/// The whole text, as a file has it.
impl std::fmt::Display for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                f.write_str(self.end.text())?;
            }
            f.write_str(line)?;
        }
        Ok(())
    }
}

/// A text with `\n` for each of its line ends.
pub(super) fn plain(text: &str) -> std::borrow::Cow<'_, str> {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n").into()
    } else {
        text.into()
    }
}

/// Follows places in a text through edits to it, which it's told of in order.
#[derive(Default)]
pub(super) struct Moved {
    /// The end of the last edit, before and after.
    from: Place,
    to: Place,
}

impl Moved {
    pub(super) fn pass(&mut self, from: Place, to: Place) {
        (self.from, self.to) = (from, to);
    }

    /// Where a place at or after the last edit's end is now.
    pub(super) fn place(&self, place: Place) -> Place {
        if place.line == self.from.line {
            Place::new(self.to.line, place.at - self.from.at + self.to.at)
        } else {
            Place::new(place.line - self.from.line + self.to.line, place.at)
        }
    }
}

/// The byte that's so far into a text in UTF-16, or its end.
pub(super) fn at_units(text: &str, units: usize) -> usize {
    let mut left = units;
    let found = text.char_indices().find(|(_, c)| {
        let fits = c.len_utf16() <= left;
        left -= if fits { c.len_utf16() } else { 0 };
        !fits
    });
    found.map_or(text.len(), |(at, _)| at)
}

/// Which side of text a place goes to, when the text is put in right there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Before,
    After,
}

/// Where places are after edits. `back` is what [`Text::apply`] gave for them. What was in text that's gone is as far
/// into the text that's there instead, as it is in VS Code.
pub(super) fn follow(places: &mut [(&mut Place, Side)], edits: &[Edit], back: &[Edit]) {
    places.sort_by_key(|(place, side)| (**place, *side == Side::After));
    let mut moved = Moved::default();
    let mut next = 0;
    for (place, side) in places {
        // The edits that are all before it.
        while let Some(Edit { range, .. }) = edits.get(next)
            && (range.end < **place || (range.end == **place && *side == Side::After))
        {
            moved.pass(range.end, back[next].range.end);
            next += 1;
        }
        let Some(edit) = edits.get(next).filter(|edit| edit.range.start < **place) else {
            **place = moved.place(**place);
            continue;
        };
        let far = far_into(edit, **place, &back[next].text);
        let mut to = back[next].range.start.after(far);
        // One that's at the start of what's there now is before what another edit puts in there.
        if far.is_empty() && *side == Side::Before {
            let touching = (0..next)
                .rev()
                .take_while(|&i| edits[i].range.end == edits[i + 1].range.start);
            for i in touching {
                let far = far_into(&edits[i], edits[i].range.end, &back[i].text);
                to = back[i].range.start.after(far);
                if !far.is_empty() {
                    break;
                }
            }
        }
        **place = to;
    }
}

/// The part of an edit's text that's as long as what was before `place`, in `gone`, the text it took the place of.
fn far_into<'a>(edit: &'a Edit, place: Place, gone: &str) -> &'a str {
    let Range { start, .. } = edit.range;
    let line: usize = gone
        .split_inclusive('\n')
        .take(place.line - start.line)
        .map(str::len)
        .sum();
    let at = if place.line == start.line {
        place.at - start.at
    } else {
        place.at
    };
    let mut units = gone[..line + at].encode_utf16().count();
    let fits = |c: &char| {
        let enough = units >= c.len_utf16();
        units = units.saturating_sub(c.len_utf16());
        enough
    };
    &edit.text[..edit.text.chars().take_while(fits).map(char::len_utf8).sum()]
}

#[cfg(test)]
mod tests {
    use super::{Edit, LineEnd, Place, Side, Text, follow};

    fn p(line: usize, at: usize) -> Place {
        Place::new(line, at)
    }

    #[test]
    fn it_knows_what_its_read_from() {
        let files = [
            "",
            "a",
            "a\n",
            "a\r\n",
            "a\r",
            "a\nb\r\n",
            "a\r\nb\r\n",
            "a\nb\r",
            "a\nb\n",
            "a\nb\nc",
            "b\nb\n",
            "\n",
            "\r\n\n\r\n",
            "\n\n\n",
            "é\r\r\n\n",
        ];
        for one in files {
            for other in files {
                let same = Text::new(one) == Text::new(other);
                assert_eq!(Text::new(one).reads_as(other), same, "{one:?} {other:?}");
            }
        }
    }

    #[test]
    fn a_file_is_written_as_it_was_read() {
        for file in ["", "a", "a\nb\n", "a\r\nb\r\n\r\n", "é\n\t日本\n"] {
            assert_eq!(Text::new(file).to_string(), file);
        }
        let mixed = Text::new("a\r\nb\rc\nd\r\n");
        assert_eq!((mixed.line_count(), mixed.line_end()), (5, LineEnd::CrLf));
        assert_eq!(mixed.to_string(), "a\r\nb\r\nc\r\nd\r\n");
    }

    #[test]
    fn edits_at_several_places_are_made_at_once_and_go_back() {
        let texts = ["", "x", "\n", "one\ntwo\n\nfour", "a\nb\nc\nd\ne"];
        let puts = ["", "-", "\n", "1\n2", "\n\n"];
        let mut tried = 0;
        for text in texts {
            let before = Text::new(text);
            let places: Vec<Place> = (0..before.line_count())
                .flat_map(|l| (0..=before.line(l).len()).map(move |at| p(l, at)))
                .collect();
            let bytes = |place: Place| (0..place.line).map(|l| before.line(l).len() + 1).sum::<usize>() + place.at;
            for (i, &a) in places.iter().enumerate() {
                for (j, &b) in places.iter().enumerate().skip(i) {
                    for (k, &c) in places.iter().enumerate().skip(j) {
                        let d = places[(k + i + 1).min(places.len() - 1)];
                        let edits = [
                            Edit::new(a..b, puts[(i + j) % puts.len()]),
                            Edit::new(c..d.max(c), puts[(j + k) % puts.len()]),
                        ];
                        let mut expected = text.to_owned();
                        for e in edits.iter().rev() {
                            expected.replace_range(bytes(e.range.start)..bytes(e.range.end), &e.text);
                        }
                        let mut now = before.clone();
                        let back = now.apply(&edits);
                        assert_eq!(now.to_string(), expected, "{text:?} {edits:?}");
                        let again = now.apply(&back);
                        assert_eq!(now, before, "{text:?} {edits:?}");
                        assert_eq!(
                            again.iter().map(|e| &e.text).collect::<Vec<_>>(),
                            [&edits[0].text, &edits[1].text]
                        );
                        tried += 1;
                    }
                }
            }
        }
        assert!(tried > 500);
    }

    #[test]
    fn places_follow_the_text_they_were_in() {
        // `one two` and `three`, where `ne t` is replaced by two lines and `X` goes before `three`.
        let edits = [Edit::new(p(0, 1)..p(0, 5), "-\n--"), Edit::insert(p(1, 0), "X")];
        let back = Text::new("one two\nthree\nfour\nfive").apply(&edits);
        let moved = |place: Place, side| {
            let mut place = place;
            follow(&mut [(&mut place, side)], &edits, &back);
            place
        };
        for side in [Side::Before, Side::After] {
            assert_eq!(moved(p(0, 0), side), p(0, 0));
            assert_eq!(moved(p(0, 3), side), p(1, 0));
            assert_eq!(moved(p(0, 6), side), p(1, 3));
            assert_eq!(moved(p(1, 2), side), p(2, 3));
            assert_eq!(moved(p(3, 2), side), p(4, 2));
        }
        assert_eq!(
            (moved(p(1, 0), Side::Before), moved(p(1, 0), Side::After)),
            (p(2, 0), p(2, 1))
        );
    }
}

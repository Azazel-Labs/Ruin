//! What each piece of a document is, kept as the document is edited: only the lines an edit changed are looked at again,
//! and those after them that it changes the meaning of.

use std::ops::Range;
use std::sync::Arc;

use super::brackets::Found;
use super::rules::Rules;
use super::text::{Edit, Place, Text};
use crate::code::grammar::{Highlighter, Kind, Piece, State, Token};

#[derive(Default)]
struct Line {
    tokens: Vec<Token>,
    /// Where pieces that are the same to brackets and quotes end.
    parts: Vec<(usize, Piece)>,
    brackets: Vec<Found>,
    /// What it leaves for the line after it.
    leaves: Option<State>,
    /// It was colored as it is, after what the line before it leaves.
    known: bool,
}

/// The colors of a document's lines. A line that's known was colored after what the line before it leaves, or that line
/// isn't known.
#[derive(Default)]
pub(super) struct Colors {
    highlighter: Option<Highlighter>,
    rules: Arc<Rules>,
    lines: Vec<Line>,
    /// How many lines there are that aren't known, and that are before the first of them.
    unknown: usize,
    good: usize,
}

impl Colors {
    /// Starts over with a language, or with none.
    pub(super) fn set_language(&mut self, highlighter: Option<Highlighter>, rules: Arc<Rules>, lines: usize) {
        *self = Colors {
            highlighter,
            rules,
            lines: std::iter::repeat_with(Line::default).take(lines).collect(),
            unknown: lines,
            good: 0,
        };
    }

    /// Starts over with another text.
    pub(super) fn start_over(&mut self, lines: usize) {
        let Colors { highlighter, rules, .. } = std::mem::take(self);
        self.set_language(highlighter, rules, lines);
    }

    pub(super) fn highlighter(&self) -> Option<&Highlighter> {
        self.highlighter.as_ref()
    }

    /// Follows edits to the text, which are in order and made at once.
    pub(super) fn edited(&mut self, edits: &[Edit]) {
        let (Some(first), Some(last)) = (edits.first(), edits.last()) else {
            return;
        };
        let touched = first.range.start.line..last.range.end.line + 1;
        let unknown = |lines: &[Line]| lines.iter().filter(|line| !line.known).count();
        self.unknown -= unknown(&self.lines[touched.clone()]);
        let mut new: Vec<Line> = Vec::new();
        let mut from = touched.start;
        for Edit { range, text } in edits {
            let Range { start, end } = range;
            if start.line >= from {
                new.extend(self.lines[from..=start.line].iter_mut().map(std::mem::take));
            }
            let Some(line) = new.last_mut() else { continue };
            line.known = false;
            // What comes after is right still if the last of these leaves what the last of those did.
            let leaves = match end.line == start.line {
                true => line.leaves.take(),
                false => self.lines[end.line].leaves.take(),
            };
            new.extend(text.bytes().filter(|&b| b == b'\n').map(|_| Line::default()));
            new.last_mut().expect("there's one").leaves = leaves;
            from = end.line + 1;
        }
        self.unknown += unknown(&new);
        self.good = self.good.min(touched.start);
        self.lines.splice(touched, new);
    }

    /// Colors the lines before `end`, no more than `most` of them, and says whether they're all colored now.
    pub(super) fn color(&mut self, text: &Text, end: usize, most: usize) -> bool {
        let end = end.min(self.lines.len());
        for _ in 0..most {
            self.find_unknown();
            if self.good >= end {
                break;
            }
            self.color_line(text, self.good);
        }
        self.find_unknown();
        self.good >= end
    }

    /// Whether a line is colored.
    pub(super) fn is_known(&self, line: usize) -> bool {
        line < self.good || self.unknown == 0
    }

    /// Goes on to the first line that isn't known.
    fn find_unknown(&mut self) {
        if self.unknown == 0 {
            self.good = self.lines.len();
        }
        while self.lines.get(self.good).is_some_and(|line| line.known) {
            self.good += 1;
        }
    }

    fn color_line(&mut self, text: &Text, at: usize) {
        let (before, from) = self.lines.split_at_mut(at);
        let (line, after) = from.split_first_mut().expect("there's such a line");
        let content = text.line(at);
        let mut leaves = None;
        line.parts.clear();
        match &mut self.highlighter {
            Some(highlighter) => {
                let (tokens, state) = highlighter.line(content, before.last().and_then(|l| l.leaves.as_ref()));
                line.parts.extend(parts(highlighter, &tokens));
                line.tokens = tokens;
                leaves = Some(state);
            }
            None => line.parts.push((content.len(), Piece::CODE)),
        }
        line.brackets.clear();
        let mut start = 0;
        for &(end, piece) in &line.parts {
            if piece == Piece::CODE {
                let mut from = start;
                while let Some(found) = self.rules.matched.find(content, start..end, from) {
                    from = found.end;
                    line.brackets.push(found);
                }
            }
            start = end;
        }
        line.known = true;
        self.unknown -= 1;
        if leaves != line.leaves
            && let Some(next) = after.first_mut()
            && next.known
        {
            next.known = false;
            self.unknown += 1;
        }
        line.leaves = leaves;
    }

    /// The pieces of a line, as they were when it was last colored.
    pub(super) fn tokens(&self, line: usize) -> &[Token] {
        self.lines.get(line).map_or(&[], |line| &line.tokens)
    }

    /// A line's brackets that are in code. All the lines up to it are colored.
    pub(super) fn brackets(&self, line: usize) -> &[Found] {
        &self.lines[line].brackets
    }

    /// The parts of a line that are the same to brackets and quotes.
    pub(super) fn parts(&mut self, text: &Text, line: usize) -> &[(usize, Piece)] {
        self.color(text, line + 1, usize::MAX);
        &self.lines[line].parts
    }

    /// What the character at a place is part of, or the line's last at its end.
    pub(super) fn kind(&mut self, text: &Text, place: Place) -> Kind {
        kind_at(self.parts(text, place.line), place.at)
    }

    /// What `c` would be part of, were it put in at a place.
    pub(super) fn kind_with(&mut self, text: &Text, place: Place, c: char) -> Kind {
        self.color(text, place.line, usize::MAX);
        let Some(highlighter) = &mut self.highlighter else {
            return Kind::Code;
        };
        let mut line = text.line(place.line).to_owned();
        line.insert(place.at, c);
        let before = place.line.checked_sub(1).and_then(|i| self.lines[i].leaves.as_ref());
        let (tokens, _) = highlighter.line(&line, before);
        kind_at(&parts(highlighter, &tokens), place.at)
    }

    /// A part of a line, without the brackets in its comments and strings: what the patterns for indentation look at.
    pub(super) fn without_brackets(&mut self, text: &Text, line: usize, part: Range<usize>) -> String {
        let rules = self.rules.clone();
        let content = text.line(line);
        let mut out = String::with_capacity(part.len());
        let mut start = 0;
        for &(end, piece) in self.parts(text, line) {
            let here = start.max(part.start)..end.min(part.end);
            start = end;
            if here.start >= here.end {
                continue;
            }
            let mut from = here.start;
            if piece.kind != Kind::Code {
                while let Some(found) = rules.matched.find(content, here.clone(), from) {
                    out.push_str(&content[from..found.start]);
                    from = found.end;
                }
            }
            out.push_str(&content[from..here.end]);
        }
        out
    }
}

/// A line's tokens, with those that are the same to brackets and quotes as one.
fn parts(highlighter: &mut Highlighter, tokens: &[Token]) -> Vec<(usize, Piece)> {
    let mut parts: Vec<(usize, Piece)> = Vec::new();
    for token in tokens {
        let piece = highlighter.piece(token.scopes);
        match parts.last_mut() {
            Some((end, last)) if *last == piece => *end = token.end,
            _ => parts.push((token.end, piece)),
        }
    }
    parts
}

fn kind_at(parts: &[(usize, Piece)], at: usize) -> Kind {
    let part = parts.iter().find(|(end, _)| at < *end).or(parts.last());
    part.map_or(Kind::Code, |(_, piece)| piece.kind)
}

#[cfg(test)]
pub(super) mod tests {
    use super::{Colors, Kind};
    use crate::code::Extensions;
    use crate::code::editor::text::{Edit, Place, Text};

    /// A language with strings and comments, as `tests/code/monaco` tells Monaco of it.
    pub(in crate::code::editor) fn plain_language() -> Extensions {
        let mut all = Extensions::new();
        let grammar = r#"{"scopeName": "source.plain", "patterns": [
            {"begin": "/\\*", "end": "\\*/", "name": "comment.block"},
            {"match": "//.*", "name": "comment.line"},
            {"match": "\"(?:[^\"\\\\]|\\\\.)*\"?", "name": "string.quoted"},
            {"match": "'(?:[^'\\\\]|\\\\.)*'?", "name": "string.quoted"}]}"#;
        all.add_grammar("plain", grammar).unwrap();
        let rules = r#"{"comments": {"lineComment": "//", "blockComment": ["/*", "*/"]},
            "brackets": [["{", "}"], ["[", "]"], ["(", ")"]]}"#;
        all.add_rules("plain", rules).unwrap();
        all
    }

    fn fresh(text: &Text) -> Colors {
        let all = plain_language();
        let mut colors = Colors::default();
        colors.set_language(all.highlighter("plain"), all.rules("plain").unwrap(), text.line_count());
        colors.color(text, usize::MAX, usize::MAX);
        colors
    }

    #[test]
    fn edited_lines_are_as_a_fresh_look_has_them() {
        let pieces = ["/*", "*/", "//", "\"", "(", ")", "\n", "\n\n", "a", " ", ""];
        let mut text = Text::new("one (two)\n/* three\n(four) */ five\n\"six\" {\n}\n// seven\n");
        let mut colors = fresh(&text);
        let mut seed = 7usize;
        let mut next = |below: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % below
        };
        let mut looked = 0;
        for round in 0..3000 {
            let mut places: Vec<Place> = (0..2 * (1 + next(3)))
                .map(|_| {
                    let line = next(text.line_count());
                    Place::new(line, next(text.line(line).len() + 1))
                })
                .collect();
            places.sort();
            let long = text.line_count() > 30;
            let edits: Vec<Edit> = places
                .chunks(2)
                .map(|two| {
                    let end = if long || two[0].line == two[1].line {
                        two[1]
                    } else {
                        two[0]
                    };
                    Edit::new(two[0]..end, pieces[next(pieces.len())])
                })
                .collect();
            text.apply(&edits);
            colors.edited(&edits);
            // Now and then only some of it is looked at before the next.
            if round % 3 == 0 {
                colors.color(&text, usize::MAX, next(4));
                continue;
            }
            assert!(colors.color(&text, usize::MAX, usize::MAX));
            let right = fresh(&text);
            assert_eq!(colors.lines.len(), text.line_count());
            for line in 0..text.line_count() {
                let (a, b) = (&colors.lines[line], &right.lines[line]);
                assert_eq!((&a.parts, &a.brackets), (&b.parts, &b.brackets), "{line} of {text}");
            }
            looked += 1;
        }
        assert_eq!((looked, colors.unknown), (2000, 0));
    }

    #[test]
    fn says_what_a_place_is_in() {
        let text = Text::new("a (\"(\") // (\n");
        let mut colors = fresh(&text);
        let mut at = |at| colors.kind(&text, Place::new(0, at));
        assert_eq!(
            [at(0), at(4), at(8), at(12)],
            [Kind::Code, Kind::Text, Kind::Comment, Kind::Comment]
        );
        assert_eq!(colors.without_brackets(&text, 0, 1..12), " (\"\") // ");
        assert_eq!(colors.kind_with(&text, Place::new(0, 4), 'x'), Kind::Text);
        assert_eq!(colors.kind_with(&text, Place::new(1, 0), 'x'), Kind::Code);
    }
}

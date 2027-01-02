//! The pair of brackets that a cursor is at, and the commands for it, as in VS Code.

use std::ops::Range;

use super::Editor;
use super::brackets::{Matched, Matcher};
use super::text::{Edit, Place, Selection};

/// An opening bracket and the one that closes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BracketPair {
    pub open: Range<Place>,
    pub close: Range<Place>,
}

/// The pairs at a place, of which each is the innermost.
#[derive(Default)]
struct Near {
    /// The one with a bracket that the place touches.
    at: Option<BracketPair>,
    /// The one that the place is in.
    around: Option<BracketPair>,
}

/// Whether a cursor there touches what's in `range`.
fn touches(range: &Range<Place>, place: Place) -> bool {
    range.start <= place && place <= range.end
}

impl Editor {
    /// The brackets to mark for a cursor: those it touches one of, or else those it's in. No more than `most` lines are
    /// colored to find them, and it's an error when that wasn't enough: ask again, and it goes on.
    pub fn brackets_at(&mut self, place: Place, most: usize) -> Result<Option<BracketPair>, NotYet> {
        let near = self.near(self.text.nearest(place), most)?;
        Ok(near.at.or(near.around))
    }

    fn near(&mut self, place: Place, mut most: usize) -> Result<Near, NotYet> {
        if !self.colors.color(&self.text, place.line + 1, most) {
            return Err(NotYet);
        }
        let rules = self.rules.clone();
        let mut matcher: Matcher<'_, (Place, usize)> = Matcher::new(&rules.matched);
        let mut near = Near::default();
        for line in 0..self.text.line_count() {
            if line > place.line && !self.colors.is_known(line) {
                if most == 0 {
                    return Err(NotYet);
                }
                most -= 1;
                self.colors.color(&self.text, line + 1, 1);
            }
            for found in self.colors.brackets(line) {
                let start = Place::new(line, found.start);
                // Nothing further on can close one that's before the place, or at it.
                if start > place && matcher.open.first().is_none_or(|((at, _), _)| *at > place) {
                    return Ok(near);
                }
                let Matched::Closes((at, end)) = matcher.add((start, found.end), found.which) else {
                    continue;
                };
                let pair = BracketPair {
                    open: at..Place::new(at.line, end),
                    close: start..Place::new(line, found.end),
                };
                let of = |pair: &BracketPair| match touches(&pair.open, place) {
                    true => pair.open.start,
                    false => pair.close.start,
                };
                if (touches(&pair.open, place) || touches(&pair.close, place))
                    && near.at.as_ref().is_none_or(|other| of(other) <= of(&pair))
                {
                    near.at = Some(pair.clone());
                }
                if pair.open.start < place && place < pair.close.end && near.around.is_none() {
                    near.around = Some(pair);
                }
                // Only one that the place touches can still be closer.
                let touched =
                    |((at, end), _): &((Place, usize), u16)| touches(&(*at..Place::new(at.line, *end)), place);
                if near.around.is_some() && start > place && !matcher.open.iter().any(touched) {
                    return Ok(near);
                }
            }
        }
        Ok(near)
    }

    /// The same with everything colored that it takes.
    fn near_now(&mut self, place: Place) -> Near {
        self.near(place, usize::MAX).unwrap_or_default()
    }

    /// The first bracket that ends after a place. One that closes nothing isn't one.
    fn bracket_after(&mut self, place: Place) -> Option<Range<Place>> {
        let rules = self.rules.clone();
        let mut matcher = Matcher::new(&rules.matched);
        for line in 0..self.text.line_count() {
            self.colors.color(&self.text, line + 1, usize::MAX);
            for found in self.colors.brackets(line) {
                let (start, end) = (Place::new(line, found.start), Place::new(line, found.end));
                if matcher.add((), found.which) != Matched::Alone && end > place {
                    return Some(start..end);
                }
            }
        }
        None
    }

    /// Goes to the other bracket of the pair a cursor is at, to the end of the pair it's in, or to the next bracket.
    pub(super) fn jump_to_bracket(&mut self) {
        let selections = self.selections().into_iter().map(|s| s.start()).collect::<Vec<_>>();
        let to = selections.into_iter().map(|place| {
            let near = self.near_now(place);
            let to = match (near.at, near.around) {
                (Some(pair), _) if touches(&pair.close, place) => Some(pair.open.start),
                (Some(pair), _) | (None, Some(pair)) => Some(pair.close.start),
                (None, None) => self.bracket_after(place).map(|next| next.start),
            };
            Selection::at(to.unwrap_or(place))
        });
        let to = to.collect::<Vec<_>>();
        self.go_to_bracket(to);
    }

    /// Selects what's in the brackets of the pair a cursor is at or in, or of the next one, and the brackets too. From the
    /// closing bracket it's selected backwards.
    pub(super) fn select_to_bracket(&mut self) {
        let places = self.selections().into_iter().map(|s| s.start()).collect::<Vec<_>>();
        let selected = places.into_iter().filter_map(|place| {
            let near = self.near_now(place);
            let pair = near.at.or(near.around).or_else(|| {
                let next = self.bracket_after(place)?;
                self.near_now(next.start).at
            })?;
            let (from, to) = (pair.open.start, pair.close.end);
            Some(match touches(&pair.close, place) {
                true => Selection::new(to, from),
                false => Selection::new(from, to),
            })
        });
        let selected = selected.collect::<Vec<_>>();
        if !selected.is_empty() {
            self.go_to_bracket(selected);
        }
    }

    /// Unlike other moves, this doesn't end what typing undoes at once, as in VS Code.
    fn go_to_bracket(&mut self, to: Vec<Selection>) {
        let apart = self.apart;
        self.set_selections(to);
        self.apart = apart;
    }

    /// Takes away the brackets of the pair that each cursor is at or in, and leaves what's between them.
    pub(super) fn remove_brackets(&mut self) {
        let places = self.selections().into_iter().map(|s| s.caret).collect::<Vec<_>>();
        let mut ranges: Vec<Range<Place>> = Vec::new();
        for place in places {
            let near = self.near_now(place);
            if let Some(pair) = near.at.or(near.around) {
                ranges.extend([pair.open, pair.close]);
            }
        }
        ranges.sort_by_key(|range| range.start);
        ranges.dedup();
        if !ranges.is_empty() {
            self.edit(ranges.into_iter().map(|range| Edit::new(range, "")));
        }
    }
}

/// Something isn't known before more of the text is colored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotYet;

#[cfg(test)]
mod tests {
    use super::NotYet;
    use crate::code::{Command, Editor, Extensions, Place, Selection};

    /// An editor with a text that has `|` at its cursor.
    fn editor(text: &str) -> Editor {
        let mut extensions = Extensions::new();
        let rules = r#"{"brackets": [["{", "}"], ["(", ")"], ["[", "]"]]}"#;
        extensions.add_rules("c", rules).unwrap();
        let (before, after) = text.split_once('|').unwrap();
        let mut editor = Editor::new(&format!("{before}{after}"));
        editor.set_language(&extensions, "c");
        let line = before.matches('\n').count();
        let at = before.len() - before.rfind('\n').map_or(0, |i| i + 1);
        editor.set_selections([Selection::at(Place::new(line, at))]);
        editor
    }

    fn shown(editor: &Editor) -> String {
        let s = editor.selections()[0];
        let mut text = editor.text().line(s.caret.line).to_owned();
        if s.is_empty() {
            text.insert(s.caret.at, '|');
        } else {
            text = format!(
                "{}{}",
                editor.text().slice(s.range()),
                if s.caret < s.anchor { "<" } else { ">" }
            );
        }
        text
    }

    #[test]
    fn finds_the_pair_that_a_cursor_is_at_or_in() {
        for (text, expected) in [
            ("a|(b)", Some((1, 3))),
            ("a(|b)", Some((1, 3))),
            ("a(b)|", Some((1, 3))),
            ("(|(b))", Some((1, 3))),
            ("((b)|)", Some((0, 4))),
            ("(a|)(b)", Some((0, 2))),
            ("(a)|(b)", Some((3, 5))),
            ("(a [x| b) c]", Some((0, 7))),
            ("[a (x| b] c)", Some((0, 7))),
            ("(a [x| b", None),
            ("a| (b)", None),
            (") |a (b)", None),
            ("(a (b) |c (d) )", Some((0, 13))),
        ] {
            let mut editor = editor(text);
            let caret = editor.selections()[0].caret;
            let pair = editor.brackets_at(caret, usize::MAX).unwrap();
            assert_eq!(pair.map(|p| (p.open.start.at, p.close.start.at)), expected, "{text}");
        }
    }

    #[test]
    fn goes_to_the_other_bracket_and_selects_and_removes_them() {
        for (text, jumped, selected, removed) in [
            ("a |(b) c", "a (b|) c", "(b)>", "a |b c"),
            ("a (b)| c", "a |(b) c", "(b)<", "a b| c"),
            ("a (|b) c", "a (b|) c", "(b)>", "a |b c"),
            ("|a ] (b) c", "a ] |(b) c", "(b)>", "|a ] (b) c"),
            ("(a) b|", "(a) b|", "(a) b|", "(a) b|"),
        ] {
            for (command, expected) in [
                (Command::JumpToBracket, jumped),
                (Command::SelectToBracket, selected),
                (Command::RemoveBrackets, removed),
            ] {
                let mut editor = editor(text);
                editor.run(command);
                assert_eq!(shown(&editor), expected, "{command:?} in {text}");
            }
        }
    }

    /// Finding a pair in a long text goes on where it was, and nothing is said before it's sure.
    #[test]
    fn looks_further_each_time() {
        let mut editor = editor(&format!("{{|\n{}}}", "a\n".repeat(50)));
        let caret = editor.selections()[0].caret;
        let mut asked = 1;
        while editor.brackets_at(caret, 10) == Err(NotYet) {
            asked += 1;
        }
        assert_eq!(asked, 6);
        let pair = editor.brackets_at(caret, 0).unwrap().unwrap();
        assert_eq!(pair.close.start, Place::new(51, 0));
    }
}

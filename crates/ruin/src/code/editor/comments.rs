//! Making comments of lines and of what's selected, and of those code again.

use std::ops::Range;

use super::Editor;
use super::indent::text_start;
use super::lines::{Block, same_line_end};
use super::motion::{first_text, next_stop};
use super::operation::{Deed, Doing, Stops};
use super::rules::Comments;
use super::text::{Edit, Place, Selection};

/// What's done to lines: the one or the other, or whichever they aren't.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Commenting {
    Toggle,
    Add,
    Remove,
}

impl Editor {
    /// Makes comments of the lines that the cursors are on, or of those code again.
    pub(super) fn comment_lines(&mut self, how: Commenting) {
        let comments = self.rules.comments.clone();
        let mut repeated = self.repeated().into_iter();
        let deeds = self.each_in_order(|editor, selection| {
            let repeated = repeated.next().unwrap_or_default();
            if repeated && selection.start().line == selection.end().line {
                return Deed::around(selection, vec![same_line_end(&editor.text, selection.end().line)]);
            }
            let block = Block::of(&editor.text, selection);
            let (edits, forward) = match (&comments.line, &comments.block) {
                (Some(mark), _) => editor.line_comments(how, mark, comments.at_start, block, repeated),
                (None, Some((open, close))) => editor.comment_around(open, close, block),
                (None, None) => return Deed::nothing(selection),
            };
            Deed::new(edits, move |landed| {
                let Selection { mut anchor, mut caret } = block.whole(landed.kept);
                anchor.at += forward;
                caret.at += forward;
                Selection::new(anchor, caret)
            })
            .keep(block.selection, None)
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// The edits for lines in a language with a mark for those, such as `//`, and how far the cursor goes after.
    fn line_comments(
        &self,
        how: Commenting,
        mark: &str,
        at_start: bool,
        block: Block,
        repeated: bool,
    ) -> (Vec<Edit>, usize) {
        let lines = block.first + usize::from(repeated)..block.last + 1;
        let is_at = |line: &str, at: usize| {
            line.as_bytes()
                .get(at..at + mark.len())
                .is_some_and(|there| there.eq_ignore_ascii_case(mark.as_bytes()))
        };
        // The lines with something on them, and where that is.
        let mut full: Vec<(usize, usize)> = Vec::new();
        for line in lines.clone() {
            full.extend(first_text(self.text.line(line)).map(|first| (line, if at_start { 0 } else { first })));
        }
        let space = if mark.ends_with(' ') { "" } else { " " };
        let all = full.iter().all(|&(line, at)| is_at(self.text.line(line), at));
        if how == Commenting::Remove || (how == Commenting::Toggle && all && !full.is_empty()) {
            full.retain(|&(line, at)| is_at(self.text.line(line), at));
            let edits = full.into_iter().map(|(line, at)| {
                let text = self.text.line(line);
                let after = text.as_bytes().get(text_start(text) + mark.len());
                let end = at + mark.len() + usize::from(!space.is_empty() && after == Some(&b' '));
                Edit::delete(Place::new(line, at)..Place::new(line, end))
            });
            return (edits.collect(), 0);
        }
        if how == Commenting::Toggle && full.is_empty() {
            // Nothing but empty lines: those, then.
            let skipped = |line| repeated && line == block.first;
            let end = |line| {
                if at_start || skipped(line) {
                    0
                } else {
                    self.text.line(line).len()
                }
            };
            full.extend((block.first..block.last + 1).map(|line| (line, end(line))));
        }
        self.line_up(&mut full);
        let caret = block.selection.caret;
        let mut forward = 0;
        let edits = full.into_iter().map(|(line, at)| {
            let place = Place::new(line, at);
            if place == caret && place == self.text.end_of(line) {
                forward = mark.len() + space.len();
            }
            Edit::insert(place, format!("{mark}{space}"))
        });
        (edits.collect(), forward)
    }

    /// Puts the marks of comments under each other, where the line that's indented least begins.
    fn line_up(&self, places: &mut [(usize, usize)]) {
        let size = self.tabs.indent;
        let next = |column: usize, c: char| if c == '\t' { next_stop(column, size) } else { column + 1 };
        let columns = places
            .iter()
            .map(|&(line, at)| self.text.line(line)[..at].chars().fold(0, next));
        let least = columns.min().unwrap_or(0) / size * size;
        for (line, at) in places {
            let (mut column, mut before) = (0, 0);
            let end = *at;
            for (i, c) in self.text.line(*line)[..end].char_indices() {
                if column >= least {
                    break;
                }
                (column, before, *at) = (next(column, c), i, i + c.len_utf8());
            }
            if least == 0 || column > least {
                *at = before;
            }
        }
    }

    /// The edits for lines in a language whose comments have an end, and how far the cursor goes after.
    fn comment_around(&self, open: &str, close: &str, block: Block) -> (Vec<Edit>, usize) {
        if let Some(edits) = self.uncomment_around(open, close, block) {
            return (edits, 0);
        }
        let Block {
            first, last, selection, ..
        } = block;
        let line = self.text.line(first);
        let start = first_text(line).unwrap_or(if selection.is_empty() { line.len() } else { 0 });
        let edits = put_around(Place::new(first, start)..self.text.end_of(last), open, close);
        let forward = if edits.len() == 1 { open.len() + 1 } else { 0 };
        (edits, forward)
    }

    fn uncomment_around(&self, open: &str, close: &str, block: Block) -> Option<Vec<Edit>> {
        let Range { start, end } = block.selection.range();
        let (mut first, mut last) = (start.line, end.line);
        let from = Place::new(first, first_text(self.text.line(first)).unwrap_or(0).max(start.at));
        let mut opens = last_from(
            self.text.line(first),
            open,
            self.stepped(from, close.len().cast_signed()),
        );
        let mut closes = first_from(
            self.text.line(last),
            close,
            self.stepped(end, -open.len().cast_signed()),
        );
        if let (Some(at), None) = (opens, closes) {
            closes = first_from(self.text.line(first), close, at + open.len());
            last = first;
        }
        if let (None, Some(at)) = (opens, closes) {
            opens = last_from(self.text.line(last), open, at);
            first = last;
        }
        if start == end && (opens.is_none() || closes.is_none()) {
            opens = self.text.line(first).find(open);
            closes = opens.and_then(|at| first_from(self.text.line(first), close, at + open.len()));
        }
        let (opens, closes) = (Place::new(first, opens?), Place::new(last, closes?));
        Some(self.take_around(opens, closes, open, close))
    }

    /// Takes away the two ends of a comment, each with the space that's inside it.
    fn take_around(&self, opens: Place, closes: Place, open: &str, close: &str) -> Vec<Edit> {
        let inside = opens.at + open.len();
        let opened = self.text.line(opens.line)[inside..].starts_with(' ');
        let inside = Place::new(opens.line, inside + usize::from(opened));
        let closed = self.text.line(closes.line)[..closes.at].ends_with(' ');
        let inside_end = Place::new(closes.line, closes.at - usize::from(closed));
        let end = Place::new(closes.line, closes.at + close.len());
        if inside >= inside_end {
            return vec![Edit::delete(opens..end)];
        }
        vec![Edit::delete(opens..inside), Edit::delete(inside_end..end)]
    }

    /// Makes a comment of what's selected, or of that code again.
    pub(super) fn comment_selections(&mut self) {
        let Comments {
            block: Some((open, close)),
            ..
        } = self.rules.comments.clone()
        else {
            return;
        };
        let deeds = self.each(|editor, selection| {
            let Range { start, end } = selection.range();
            let (edits, back) = match editor.comment_ends(start, end, &open, &close) {
                Some((opens, closes)) => (editor.take_around(opens, closes, &open, &close), 0),
                None => (put_around(start..end, &open, &close), close.len() + 1),
            };
            Deed::new(edits, move |landed| match landed.made.as_slice() {
                [open, close] => Selection::new(open.end, close.start),
                made => Selection::at(Place::new(made[0].end.line, made[0].end.at - back)),
            })
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// The two ends of the comment that a range is, when it's one.
    fn comment_ends(&self, start: Place, end: Place, open: &str, close: &str) -> Option<(Place, Place)> {
        let (first, last) = (self.text.line(start.line), self.text.line(end.line));
        let opens = last_from(first, open, self.stepped(start, open.len().cast_signed()))?;
        let closes = first_from(last, close, self.stepped(end, -close.len().cast_signed()))?;
        let inside = opens + open.len();
        let two = if start.line == end.line {
            // The ends can overlap, as in `/*/`.
            first[inside.min(closes)..inside.max(closes)].contains(close)
        } else {
            first[inside..].contains(close) || last[..closes].contains(close)
        };
        (!two).then_some((Place::new(start.line, opens), Place::new(end.line, closes)))
    }

    /// Where in its line a place is after so many more characters, counted in UTF-16 as VS Code does.
    fn stepped(&self, place: Place, by: isize) -> usize {
        self.text
            .at_units(place.line, self.text.units(place).saturating_add_signed(by))
            .at
    }
}

/// Puts the two ends of a comment around a range, or a comment with nothing in it when it's empty.
fn put_around(range: Range<Place>, open: &str, close: &str) -> Vec<Edit> {
    if range.is_empty() {
        return vec![Edit::insert(range.start, format!("{open}  {close}"))];
    }
    vec![
        Edit::insert(range.start, format!("{open} ")),
        Edit::insert(range.end, format!(" {close}")),
    ]
}

/// Where the last `mark` that begins at or before a place is.
fn last_from(line: &str, mark: &str, from: usize) -> Option<usize> {
    line[..line.floor_char_boundary(from + mark.len())].rfind(mark)
}

/// Where the first `mark` at or after a place is.
fn first_from(line: &str, mark: &str, from: usize) -> Option<usize> {
    let from = line.ceil_char_boundary(from);
    line[from..].find(mark).map(|at| from + at)
}

//! Where a cursor goes: by characters, lines and columns.

use ruin_css::grapheme;

use super::cursor::{Cursor, SelectBy};
use super::text::{Place, Selection, Text};

/// How wide tabs are, and what the Tab key and indenting put in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tabs {
    /// The columns between two tab stops.
    pub width: usize,
    /// The columns of one level of indentation.
    pub indent: usize,
    /// Indents with spaces, not tabs.
    pub spaces: bool,
}

impl Default for Tabs {
    fn default() -> Tabs {
        Tabs {
            width: 4,
            indent: 4,
            spaces: true,
        }
    }
}

/// The next tab stop after a column.
pub(super) fn next_stop(column: usize, size: usize) -> usize {
    column + size - column % size
}

/// The tab stop before a column.
pub(super) fn previous_stop(column: usize, size: usize) -> usize {
    column.saturating_sub(1) / size * size
}

/// The column after a character that begins at `column`. What's twice as wide as a letter takes two, by VS Code's ranges,
/// so that a selection of columns is the same there.
fn past(column: usize, character: &str, tab: usize) -> usize {
    match character.chars().next() {
        Some('\t') => next_stop(column, tab),
        Some(c) if is_wide(c) => column + 2,
        _ => column + 1,
    }
}

fn is_wide(c: char) -> bool {
    matches!(u32::from(c),
        // East Asian letters and the full-width forms of others.
        0x2e80..=0xd7af | 0xf900..=0xfaff | 0xff01..=0xff5e
        // Emoji.
        | 0x1f1e6..=0x1f1ff | 8986 | 8987 | 9200 | 9203 | 9728..=10175 | 11088 | 11093 | 127744..=128591
        | 128640..=128764 | 128992..=129008 | 129280..=129535 | 129648..=129782)
}

/// The column that byte `at` of a line is at, with its tabs spread out.
pub(super) fn column(line: &str, at: usize, tab: usize) -> usize {
    grapheme::all(&line[..at]).fold(0, |column, c| past(column, c, tab))
}

/// The byte of a line that's nearest to a column.
pub(super) fn at_column(line: &str, wanted: usize, tab: usize) -> usize {
    let (mut at, mut before) = (0, 0);
    if wanted == 0 {
        return 0;
    }
    for c in grapheme::all(line) {
        let after = past(before, c, tab);
        if after >= wanted {
            return if after - wanted < wanted - before {
                at + c.len()
            } else {
                at
            };
        }
        (at, before) = (at + c.len(), after);
    }
    line.len()
}

/// Where a line's text begins, after the spaces and tabs before it. None when there's nothing else on it.
pub(super) fn first_text(line: &str) -> Option<usize> {
    line.find(|c| c != ' ' && c != '\t')
}

/// The spaces and tabs that a line begins with.
pub(super) fn indentation(line: &str) -> &str {
    &line[..first_text(line).unwrap_or(line.len())]
}

/// One character to the left, from a line's start to the end of the one above.
pub(super) fn left(text: &Text, from: Place) -> Place {
    match from {
        Place { line: 0, at: 0 } => from,
        Place { line, at: 0 } => text.end_of(line - 1),
        Place { line, at } => Place::new(line, grapheme::prev(text.line(line), at)),
    }
}

/// One character to the right, from a line's end to the start of the one below.
pub(super) fn right(text: &Text, from: Place) -> Place {
    let line = text.line(from.line);
    if from.at < line.len() {
        Place::new(from.line, grapheme::next(line, from.at))
    } else if from.line + 1 < text.line_count() {
        Place::new(from.line + 1, 0)
    } else {
        from
    }
}

/// Whether going past the first or last line goes to the text's very start or end, or stays at the column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    Goes,
    Stays,
}

/// Up or down by lines, staying at the column as far as the lines are long enough. Gives how many columns were missing.
pub(super) fn vertical(
    text: &Text,
    tab: usize,
    (from, extra): (Place, isize),
    lines: isize,
    edge: Edge,
) -> (Place, isize) {
    let wanted = column(text.line(from.line), from.at, tab).saturating_add_signed(extra);
    let was_at_edge = from == if lines < 0 { Place::default() } else { text.end() };
    let to = match from.line.checked_add_signed(lines) {
        None if edge == Edge::Goes => Place::default(),
        None => Place::new(0, from.at.min(text.line(0).len())),
        Some(line) if line < text.line_count() => Place::new(line, at_column(text.line(line), wanted, tab)),
        Some(_) if edge == Edge::Goes => text.end(),
        Some(_) => {
            let end = text.end();
            Place::new(end.line, from.at.min(end.at))
        }
    };
    let extra = if was_at_edge {
        0
    } else {
        wanted.cast_signed() - column(text.line(to.line), to.at, tab).cast_signed()
    };
    (to, extra)
}

/// Up or down by lines, from what's selected when it's let go of.
pub(super) fn up_or_down(text: &Text, tab: usize, cursor: &Cursor, selecting: bool, lines: isize) -> Cursor {
    let selection = cursor.selection();
    let from = match () {
        () if selecting || selection.is_empty() => cursor.caret,
        () if lines < 0 => selection.start(),
        () => selection.end(),
    };
    let (to, extra) = vertical(text, tab, (from, cursor.extra), lines, Edge::Goes);
    cursor.moved(selecting, to, extra)
}

/// A cursor's copy, a line above or below it.
pub(super) fn copied(text: &Text, tab: usize, cursor: &Cursor, lines: isize) -> Cursor {
    let anchor = cursor.selection().anchor;
    let (from, from_extra) = vertical(text, tab, (anchor, cursor.from_extra), lines, Edge::Stays);
    let (caret, extra) = vertical(text, tab, (cursor.caret, cursor.extra), lines, Edge::Stays);
    Cursor {
        from_extra,
        extra,
        ..Cursor::new(Selection::new(from, caret))
    }
}

/// The start of a line's text or, from there, of the line.
pub(super) fn home(text: &Text, from: Place) -> Place {
    let first = first_text(text.line(from.line)).unwrap_or(0);
    Place::new(from.line, if from.at == first { 0 } else { first })
}

/// Selects the whole line, or grows a selection by lines.
pub(super) fn whole_line(text: &Text, cursor: &Cursor, selecting: bool, place: Place) -> Cursor {
    let after = |line: usize| {
        if line + 1 < text.line_count() {
            Place::new(line + 1, 0)
        } else {
            text.end_of(line)
        }
    };
    if !selecting {
        let end = after(place.line);
        return Cursor {
            from: Place::new(place.line, 0)..end,
            unit: SelectBy::Line,
            from_extra: 0,
            caret: end,
            extra: 0,
        };
    }
    let first = cursor.from.start.line;
    let to = match place.line.cmp(&first) {
        std::cmp::Ordering::Less => Place::new(place.line, 0),
        std::cmp::Ordering::Equal => cursor.from.end,
        std::cmp::Ordering::Greater => after(place.line),
    };
    cursor.moved(true, to, 0)
}

/// Grows a selection to all of its lines, and by one more when it has them.
pub(super) fn expanded_to_lines(text: &Text, cursor: &Cursor) -> Cursor {
    let range = cursor.selection().range();
    let end = if range.end.line + 1 < text.line_count() {
        Place::new(range.end.line + 1, 0)
    } else {
        text.end_of(range.end.line)
    };
    Cursor::new(Selection::new(Place::new(range.start.line, 0), end))
}

/// A box of columns over several lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Columns {
    pub(super) from_line: usize,
    pub(super) from: usize,
    pub(super) line: usize,
    pub(super) to: usize,
}

impl Columns {
    /// The box that a cursor's selection has for its corners.
    pub(super) fn of(text: &Text, tab: usize, cursor: &Cursor) -> Columns {
        let from = cursor.from.start;
        Columns {
            from_line: from.line,
            from: column(text.line(from.line), from.at, tab),
            line: cursor.caret.line,
            to: column(text.line(cursor.caret.line), cursor.caret.at, tab),
        }
    }

    /// A cursor for every line that reaches into the box or, when none does, at every line's end.
    pub(super) fn cursors(&self, text: &Text, tab: usize) -> Vec<Cursor> {
        let lines: Vec<usize> = if self.from_line <= self.line {
            (self.from_line..=self.line).collect()
        } else {
            (self.line..=self.from_line).rev().collect()
        };
        let all: Vec<Cursor> = lines
            .iter()
            .filter_map(|&line| {
                let content = text.line(line);
                let (start, end) = (at_column(content, self.from, tab), at_column(content, self.to, tab));
                let (from, to) = (column(content, start, tab), column(content, end, tab));
                let outside = match self.from.cmp(&self.to) {
                    std::cmp::Ordering::Less => from > self.to || to < self.from,
                    std::cmp::Ordering::Greater => to > self.from || from < self.to,
                    std::cmp::Ordering::Equal => false,
                };
                (!outside).then(|| Cursor::new(Selection::new(Place::new(line, start), Place::new(line, end))))
            })
            .collect();
        if all.is_empty() {
            lines
                .iter()
                .map(|&line| Cursor::new(Selection::at(text.end_of(line))))
                .collect()
        } else {
            all
        }
    }

    /// The widest of its lines' last column.
    pub(super) fn widest(&self, text: &Text, tab: usize) -> usize {
        let lines = self.from_line.min(self.line)..=self.from_line.max(self.line);
        lines
            .map(|line| column(text.line(line), text.line(line).len(), tab))
            .max()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_count_tabs_and_wide_letters() {
        assert_eq!(column("\tab", 1, 4), 4);
        assert_eq!(column("ab\tc", 3, 4), 4);
        assert_eq!(column("漢字", 3, 4), 2);
        assert_eq!(at_column("\tab", 1, 4), 0);
        assert_eq!(at_column("\tab", 3, 4), 1);
        assert_eq!(at_column("ab", 9, 4), 2);
        assert_eq!(
            (
                next_stop(4, 4),
                previous_stop(4, 4),
                previous_stop(5, 4),
                previous_stop(0, 4)
            ),
            (8, 0, 4, 0)
        );
    }

    #[test]
    fn going_down_keeps_the_column_through_short_lines() {
        let text = Text::new("a long line\nb\nanother long line");
        let start = Cursor::new(Selection::at(Place::new(0, 7)));
        let one = up_or_down(&text, 4, &start, false, 1);
        assert_eq!((one.caret, one.extra), (Place::new(1, 1), 6));
        let two = up_or_down(&text, 4, &one, true, 1);
        assert_eq!(two.selection(), Selection::new(Place::new(1, 1), Place::new(2, 7)));
        // Past the last line is its end, and from what's selected it's the selection's start that goes up.
        assert_eq!(up_or_down(&text, 4, &two, false, 5).caret, text.end());
        assert_eq!(up_or_down(&text, 4, &two, false, -1).caret, Place::new(0, 1));
    }

    #[test]
    fn a_box_leaves_out_lines_that_dont_reach_it() {
        let text = Text::new("0123456\n01\n012345");
        let all = Columns {
            from_line: 0,
            from: 4,
            line: 2,
            to: 6,
        }
        .cursors(&text, 4);
        let all: Vec<Selection> = all.iter().map(Cursor::selection).collect();
        let on = |line, from, to| Selection::new(Place::new(line, from), Place::new(line, to));
        assert_eq!(all, [on(0, 4, 6), on(2, 4, 6)]);
        let none = Columns {
            from_line: 1,
            from: 4,
            line: 1,
            to: 6,
        }
        .cursors(&text, 4);
        assert_eq!(none[0].selection(), on(1, 2, 2));
    }
}

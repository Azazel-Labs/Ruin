//! Cursors: where each is, what it has selected, and which of them become one when they meet.

use std::ops::Range;

use super::folds::Seen;
use super::text::{Place, Selection};

/// What a selection grows by, which is what it was begun with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectBy {
    /// A click.
    #[default]
    Character,
    /// A double click.
    Word,
    /// A triple click, or one on a line's number.
    Line,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Cursor {
    /// What's selected whichever way the cursor goes: a word or lines, or the place where it began.
    pub(super) from: Range<Place>,
    pub(super) unit: SelectBy,
    /// How many columns further right the beginning would be, were its line long enough. Past the text's last line, which
    /// goes to its end, it can be further left.
    pub(super) from_extra: isize,
    pub(super) caret: Place,
    /// The same for the cursor: going up and down through short lines keeps its column.
    pub(super) extra: isize,
}

impl Cursor {
    pub(super) fn new(selection: Selection) -> Cursor {
        Cursor {
            from: selection.anchor..selection.anchor,
            unit: SelectBy::Character,
            from_extra: 0,
            caret: selection.caret,
            extra: 0,
        }
    }

    pub(super) fn selection(&self) -> Selection {
        let back = self.from.start != self.from.end && self.caret <= self.from.start;
        Selection::new(if back { self.from.end } else { self.from.start }, self.caret)
    }

    /// The cursor as the page shows it, where what's in a folded line is at the end of it.
    pub(super) fn in_sight(&self, seen: Seen<'_>) -> Cursor {
        Cursor {
            from: seen.nearest(self.from.start)..seen.nearest(self.from.end),
            caret: seen.nearest(self.caret),
            ..self.clone()
        }
    }

    /// The cursor somewhere else, with what's between selected or not.
    pub(super) fn moved(&self, selecting: bool, to: Place, extra: isize) -> Cursor {
        if selecting {
            Cursor {
                caret: to,
                extra,
                ..self.clone()
            }
        } else {
            Cursor {
                from_extra: extra,
                extra,
                ..Cursor::new(Selection::at(to))
            }
        }
    }
}

/// Makes one of the cursors that are over each other. The first is the main one, and of two the earlier one stays. `last`
/// is the one added last, whose direction counts.
pub(super) fn join(cursors: &mut Vec<Cursor>, last: &mut usize) {
    let mut order: Vec<usize> = (0..cursors.len()).collect();
    let mut selections: Vec<Selection> = cursors.iter().map(Cursor::selection).collect();
    order.sort_by_key(|&i| (selections[i].start(), selections[i].end()));
    let mut gone = vec![false; cursors.len()];
    let mut at = 0;
    while at + 1 < order.len() {
        let (a, b) = (order[at], order[at + 1]);
        let (one, two) = (selections[a], selections[b]);
        let meet = if one.is_empty() || two.is_empty() {
            two.start() <= one.end()
        } else {
            two.start() < one.end()
        };
        if !meet {
            at += 1;
            continue;
        }
        let (stays, goes) = (a.min(b), a.max(b));
        if one != two {
            let way = if goes == *last { goes } else { stays };
            let both = one.start()..one.end().max(two.end());
            selections[stays] = selections[way].over(both);
            cursors[stays] = Cursor::new(selections[stays]);
        }
        gone[goes] = true;
        if goes == *last {
            // Of two that are the same, the one before it is the last now, as in VS Code.
            let before = (0..goes).rev().find(|&i| !gone[i]).unwrap_or(0);
            *last = if one == two { before } else { stays };
        }
        order.remove(if goes == a { at } else { at + 1 });
    }
    *last -= gone[..*last].iter().filter(|g| **g).count();
    let mut i = 0;
    cursors.retain(|_| {
        i += 1;
        !gone[i - 1]
    });
}

#[cfg(test)]
mod tests {
    use super::{Cursor, Place, Selection, join};

    fn s(anchor: usize, caret: usize) -> Selection {
        Selection::new(Place::new(0, anchor), Place::new(0, caret))
    }

    #[test]
    fn cursors_that_meet_become_one() {
        let joined = |all: &[Selection], mut last: usize| {
            let mut cursors: Vec<Cursor> = all.iter().map(|&s| Cursor::new(s)).collect();
            join(&mut cursors, &mut last);
            (cursors.iter().map(Cursor::selection).collect::<Vec<_>>(), last)
        };
        // Selections that touch stay apart, and a cursor at a selection's end is part of it.
        assert_eq!(joined(&[s(4, 6), s(2, 4)], 1), (vec![s(4, 6), s(2, 4)], 1));
        assert_eq!(joined(&[s(4, 4), s(2, 4), s(9, 9)], 2), (vec![s(2, 4), s(9, 9)], 1));
        // The one added last says which way they go.
        assert_eq!(joined(&[s(0, 5), s(7, 3)], 1), (vec![s(7, 0)], 0));
        assert_eq!(joined(&[s(0, 5), s(7, 3)], 0), (vec![s(0, 7)], 0));
        assert_eq!(
            joined(&[s(8, 9), s(0, 5), s(3, 6), s(6, 8)], 2),
            (vec![s(8, 9), s(0, 6), s(6, 8)], 1)
        );
    }
}

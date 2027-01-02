//! Taking text out: by characters, words, parts of words and to a line's ends.

use std::ops::Range;

use super::Editor;
use super::folds::Seen;
use super::motion::{at_column, column, previous_stop, right};
use super::operation::{Deed, Doing, Stops};
use super::text::{Edit, Place, Selection};
use super::words::{self, Spaces, Stop};
use crate::document::characters::backspace;

impl Editor {
    /// Backspace: what's selected, the character before the cursor, a level of indentation, or a pair of brackets that the
    /// editor closed itself.
    pub(super) fn delete_left(&mut self) {
        let pairs = self.is_before_closed() && self.selections().iter().all(|s| self.is_in_pair(s.caret));
        let deeds = self.each(|editor, selection| {
            let caret = selection.caret;
            Deed::replace(
                match selection.is_empty() {
                    true if pairs => Place::new(caret.line, caret.at - 1)..Place::new(caret.line, caret.at + 1),
                    true => editor.left_of(caret)..caret,
                    false => selection.range(),
                },
                "",
            )
        });
        self.delete(deeds, Doing::DeletingLeft, pairs);
    }

    /// The Delete key: what's selected, or the character after the cursor.
    pub(super) fn delete_right(&mut self) {
        let deeds = self.each(|editor, selection| {
            Deed::replace(
                if selection.is_empty() {
                    selection.caret..right(Seen::all(&editor.text), selection.caret)
                } else {
                    selection.range()
                },
                "",
            )
        });
        self.delete(deeds, Doing::DeletingRight, false);
    }

    fn delete(&mut self, deeds: Vec<Deed>, doing: Doing, apart: bool) {
        // Lines that are joined are undone by themselves.
        let lines = deeds.iter().any(Deed::is_over_lines);
        self.perform(deeds, doing, Stops::before_if(apart || lines || self.doing != doing));
        self.doing = doing;
    }

    /// Where Backspace deletes from.
    fn left_of(&self, caret: Place) -> Place {
        let line = self.text.line(caret.line);
        if caret.at == 0 {
            return if caret.line > 0 {
                self.text.end_of(caret.line - 1)
            } else {
                caret
            };
        }
        if line[..caret.at].bytes().all(|b| matches!(b, b' ' | b'\t')) {
            let to = previous_stop(column(line, caret.at, self.tabs.width), self.tabs.indent);
            return Place::new(caret.line, at_column(line, to, self.tabs.width));
        }
        Place::new(caret.line, backspace(line, caret.at))
    }

    /// Whether a place is between an opening bracket and its closing one, or between two quotes, with nothing in them.
    fn is_in_pair(&self, place: Place) -> bool {
        let line = self.text.line(place.line);
        let (before, after) = line.split_at(place.at);
        self.rules.closing.iter().any(|pair| {
            pair.open.len() == 1
                && pair.close.len() == 1
                && before.ends_with(&pair.open)
                && after.starts_with(&pair.close)
        })
    }

    /// Deletes a word, or what's selected.
    pub(super) fn delete_word_left(&mut self, stop: Stop, spaces: Spaces) {
        self.delete_words(true, |editor, from| {
            words::to_delete_left(&editor.text, from, stop, spaces)
        });
    }

    pub(super) fn delete_word_right(&mut self, stop: Stop, spaces: Spaces) {
        self.delete_words(false, |editor, from| {
            words::to_delete_right(&editor.text, from, stop, spaces)
        });
    }

    /// Deletes a part of a word, as names are put together.
    pub(super) fn delete_part_left(&mut self) {
        self.delete_words(true, |editor, from| {
            Some(words::part_to_delete_left(&editor.text, from))
        });
    }

    pub(super) fn delete_part_right(&mut self) {
        self.delete_words(false, |editor, from| {
            Some(words::part_to_delete_right(&editor.text, from))
        });
    }

    /// Deletes the word that the cursor is in.
    pub(super) fn delete_word(&mut self) {
        self.delete_words(false, |editor, from| Some(words::to_delete_inside(&editor.text, from)));
    }

    /// With `pairs`, a pair of brackets that the editor closed goes at once.
    fn delete_words(&mut self, pairs: bool, range: impl Fn(&Editor, Place) -> Option<Range<Place>>) {
        let deeds = self.each(|editor, selection| {
            let Selection { caret, .. } = selection;
            if !selection.is_empty() {
                return Deed::replace(selection.range(), "");
            }
            let is_closed = || {
                editor
                    .closed
                    .iter()
                    .any(|all| all.closers.iter().any(|closer| closer.start == caret))
            };
            if pairs && is_closed() && editor.is_in_pair(caret) {
                return Deed::replace(
                    Place::new(caret.line, caret.at - 1)..Place::new(caret.line, caret.at + 1),
                    "",
                );
            }
            range(editor, caret).map_or_else(|| Deed::nothing(selection), |range| Deed::replace(range, ""))
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// Deletes from the start of the cursor's line to it or, from there, joins the line with the one above.
    pub(super) fn delete_to_start(&mut self) {
        self.delete_to(|editor, selection| {
            let (start, end) = (selection.start(), selection.end());
            if selection.is_empty() && start.at == 0 && start.line > 0 {
                return editor.text.end_of(start.line - 1)..end;
            }
            Place::new(start.line, 0)..end
        });
    }

    /// Deletes from the cursor to the end of its line or, from there, joins the line below to it.
    pub(super) fn delete_to_end(&mut self) {
        self.delete_to(|editor, selection| {
            let (start, end) = (selection.start(), selection.end());
            if !selection.is_empty() {
                return start..end;
            }
            let line_end = editor.text.end_of(start.line);
            start..if start == line_end {
                right(Seen::all(&editor.text), start)
            } else {
                line_end
            }
        });
    }

    /// Deletes each selection's range, those that meet as one.
    fn delete_to(&mut self, range: impl Fn(&Editor, Selection) -> Range<Place>) {
        let mut ranges: Vec<Range<Place>> = self.in_order().into_iter().map(|s| range(self, s)).collect();
        ranges.sort_by_key(|range| range.start);
        ranges.dedup_by(|next, range| {
            let meet = next.start <= range.end;
            if meet {
                range.end = range.end.max(next.end);
            }
            meet
        });
        // The main cursor stays that.
        let main = self.cursors[0].selection();
        if let Some(at) = ranges
            .iter()
            .rposition(|range| range.start <= main.end() && main.start() <= range.end)
        {
            ranges[..=at].rotate_right(1);
        }
        let deeds = ranges.into_iter().map(|range| {
            let start = Selection::at(range.start);
            Deed::new(vec![Edit::delete(range)], |landed| Selection::at(landed.made[0].start)).keep(start, None)
        });
        let deeds = deeds.collect();
        if !self.perform(deeds, Doing::Other, Stops::Both) {
            self.trim_apart();
        }
    }
}

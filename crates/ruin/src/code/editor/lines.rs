//! Whole lines: indenting them, and moving, copying, deleting and joining them.

use std::ops::Range;

use super::Editor;
use super::indent::{self, Instead, Lines, good, inherited, is_blank, text_start};
use super::motion::{column, indentation};
use super::operation::{Deed, Doing, Stops};
use super::rules::Act;
use super::text::{Edit, Place, Selection, Text, at_units};

/// The lines that a selection is on, which the last isn't when the selection ends at its start.
#[derive(Clone, Copy)]
pub(super) struct Block {
    pub(super) first: usize,
    pub(super) last: usize,
    /// What's selected of them.
    pub(super) selection: Selection,
    /// The selection ends at the start of the line after them.
    below: bool,
}

impl Block {
    pub(super) fn of(text: &Text, selection: Selection) -> Block {
        let Range { start, end } = selection.range();
        let below = start.line < end.line && end.at == 0;
        let last = end.line - usize::from(below);
        Block {
            first: start.line,
            last,
            selection: if below {
                selection.over(start..text.end_of(last))
            } else {
                selection
            },
            below,
        }
    }

    /// The selection as it was, once what's selected of the lines is somewhere else.
    pub(super) fn whole(&self, selection: Selection) -> Selection {
        if !self.below {
            return selection;
        }
        selection.over(selection.start()..Place::new(selection.end().line + 1, 0))
    }
}

impl Editor {
    /// The Tab key: indents the lines that are selected, or puts in what's missing to the next tab stop.
    pub(super) fn tab(&mut self) {
        let deeds = self.each(|editor, selection| {
            let Range { start, end } = selection.range();
            let line = editor.text.line(start.line);
            if !selection.is_empty() {
                let whole = start.line != end.line || (start.at == 0 && end.at == line.len());
                return if whole {
                    editor.shift(selection, false)
                } else {
                    editor.tab_at(selection)
                };
            }
            if is_blank(line) {
                let good = editor.good_start(start.line).unwrap_or_else(|| "\t".to_owned());
                let good = editor.tabs.normalized(&good);
                if !editor.text.line(start.line).starts_with(&good) {
                    let whole = Place::new(start.line, 0)..editor.text.end_of(start.line);
                    return Deed::replace(whole, good).indents(true);
                }
            }
            editor.tab_at(selection).indents(true)
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    fn tab_at(&self, selection: Selection) -> Deed {
        let Place { line, at } = selection.start();
        let text = if self.tabs.spaces {
            let size = self.tabs.indent;
            " ".repeat(size - column(self.text.line(line), at, self.tabs.width) % size)
        } else {
            "\t".to_owned()
        };
        Deed::replace(selection.range(), text)
    }

    /// The indentation that an empty line begins with, by the lines above it.
    fn good_start(&mut self, line: usize) -> Option<String> {
        let (rules, tabs) = (self.rules.clone(), self.tabs);
        let mut lines = Lines::new(&self.text, &mut self.colors);
        let found = if let Some(found) = inherited(&mut lines, &rules, line, false) {
            if found.more {
                tabs.normalized(&tabs.shifted(&found.indentation))
            } else {
                found.indentation
            }
        } else {
            let above = (0..line).rev().find(|&above| !is_blank(self.text.line(above)))?;
            let end = self.text.end_of(above);
            let enter = indent::enter(&mut lines, &rules, end, end)?;
            enter.indentation + &enter.append
        };
        (!found.is_empty()).then_some(found)
    }

    /// Indents the lines that the cursors are on by a level more or, going back, one less.
    pub(super) fn indent(&mut self, back: bool) {
        let deeds = self.each(|editor, selection| editor.shift(selection, back));
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    fn shift(&mut self, selection: Selection, back: bool) -> Deed {
        let Block { first, last, .. } = Block::of(&self.text, selection);
        let (rules, tabs) = (self.rules.clone(), self.tabs);
        let mut edits = Vec::new();
        // Spaces that line up something in a comment or a list, and aren't indentation: so many on the line above.
        let mut extra_above = 0;
        let mut stays = false;
        for line in first..=last {
            let extra_before = std::mem::take(&mut extra_above);
            let text = self.text.line(line);
            let mut end = text_start(text);
            if if back {
                end == 0
            } else {
                text.is_empty() && first != last
            } {
                continue;
            }
            if line > 0 && !column(text, end, tabs.width).is_multiple_of(tabs.indent) {
                let above = self.text.end_of(line - 1);
                let mut lines = Lines::new(&self.text, &mut self.colors);
                if let Some(enter) = indent::enter(&mut lines, &rules, above, above) {
                    let more = enter.append.bytes().take_while(|b| *b == b' ').count();
                    let extra = if extra_before < tabs.indent {
                        (extra_before + more).min(tabs.indent)
                    } else {
                        extra_before
                    };
                    extra_above = extra.saturating_sub(enter.remove);
                    let spaces = text[..end].bytes().rev().take_while(|b| *b == b' ').count();
                    end -= spaces.min(extra_above);
                }
            }
            if back && end == 0 {
                continue;
            }
            let levels = tabs.levels(column(text, end, tabs.width), back);
            edits.push(Edit::new(Place::new(line, 0)..Place::new(line, end), levels));
            stays |= line == first && !selection.is_empty() && selection.start().at <= end;
        }
        let blank = selection.is_empty() && is_blank(self.text.line(first));
        let start = selection.start();
        Deed::new(edits, move |landed| {
            let kept = landed.kept;
            if blank {
                return Selection::at(landed.made[0].end);
            }
            // What's put in after the selection's start is selected with it.
            if stays && kept.start().at > start.at {
                return kept.over(Place::new(kept.start().line, start.at)..kept.end());
            }
            kept
        })
    }

    /// Makes another of the lines that the cursors are on, and puts the cursors on the one below or above.
    pub(super) fn copy_lines(&mut self, down: bool) {
        let mut repeated = self.repeated().into_iter();
        let deeds = self.each_in_order(|editor, selection| {
            editor.copy_lines_of(selection, down, repeated.next().unwrap_or_default())
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    fn copy_lines_of(&self, selection: Selection, down: bool, repeated: bool) -> Deed {
        let block = Block::of(&self.text, selection);
        let (start, end) = (Place::new(block.first, 0), self.text.end_of(block.last));
        let text = self.text.slice(start..end);
        let empty = down && text.is_empty();
        let edit = if repeated {
            same_line_end(&self.text, block.last)
        } else if down {
            Edit::insert(start, text + "\n")
        } else {
            Edit::insert(end, format!("\n{text}"))
        };
        Deed::new(vec![edit], move |landed| {
            let Range { mut start, mut end } = landed.kept.range();
            if empty {
                start = Place::new(start.line + 1, 0);
            }
            if empty || block.below {
                end = Place::new(end.line + usize::from(empty) + usize::from(block.below), 0);
            }
            selection.over(start..end)
        })
        .keep(block.selection, None)
    }

    /// Makes another of what's selected after it, or of the line when nothing is.
    pub(super) fn duplicate(&mut self) {
        let deeds = self.each(|editor, selection| {
            if selection.is_empty() {
                return editor.copy_lines_of(selection, true, false);
            }
            let edit = Edit::insert(selection.end(), editor.text.slice(selection.range()));
            Deed::new(vec![edit], |landed| {
                Selection::new(landed.made[0].start, landed.made[0].end)
            })
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// Changes the lines that the cursors are on with the line below or above, and indents them as is right there.
    pub(super) fn move_lines(&mut self, down: bool) {
        let deeds = self.each(|editor, selection| editor.move_lines_of(selection, down));
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    fn move_lines_of(&mut self, selection: Selection, down: bool) -> Deed {
        let at_edge = if down {
            selection.end().line + 1 == self.text.line_count()
        } else {
            selection.start().line == 0
        };
        if at_edge {
            return Deed::nothing(selection);
        }
        let block = Block::of(&self.text, selection);
        let Block { first, last, .. } = block;
        let other = if down { last + 1 } else { first - 1 };
        let end = self.text.end_of(last);
        let text = self.text.line(other).to_owned();
        if first == last && end.at == 0 {
            let there = Selection::at(Place::new(other, 0));
            if text.is_empty() {
                return Deed::go(block.whole(there));
            }
            let edits = vec![
                Edit::insert(end, text),
                Edit::delete(there.caret..self.text.end_of(other)),
            ];
            return Deed::new(edits, move |landed| block.whole(landed.kept)).keep(there, None);
        }
        let indents = self.rules.indentation.is_some();
        let mut shift = 0;
        let mut edits = if down {
            let text = if indents {
                self.indented_above(other, first)
            } else {
                text
            };
            if indents {
                shift = self.shift_below(block, &text);
            }
            vec![
                Edit::delete(end..self.text.end_of(other)),
                Edit::insert(Place::new(first, 0), text + "\n"),
            ]
        } else {
            if indents {
                shift = self.shift_above(first);
            }
            vec![
                Edit::delete(Place::new(other, 0)..Place::new(first, 0)),
                Edit::insert(end, format!("\n{text}")),
            ]
        };
        // The selection ends in indentation that goes.
        let mut shrinks = false;
        for line in first..=last {
            let text = self.text.line(line);
            let was = indentation(text);
            let now = self
                .tabs
                .of_columns(self.tabs.indented(text).saturating_add_signed(shift), self.tabs.width);
            if shift != 0 && now != was {
                shrinks |= line == last && block.selection.end().at <= was.len() && now.is_empty();
                edits.push(Edit::new(Place::new(line, 0)..Place::new(line, was.len()), now));
            }
        }
        Deed::new(edits, move |landed| {
            let kept = landed.kept;
            if shrinks && !block.below && kept.start().line < kept.end().line {
                return kept.over(kept.start()..Place::new(kept.end().line, 1));
            }
            block.whole(kept)
        })
        .keep(block.selection, None)
    }

    /// A line's text, indented as is right at the place of one above it.
    fn indented_above(&mut self, line: usize, place: usize) -> String {
        let text = self.text.line(line).to_owned();
        let was = self.tabs.indented(&text);
        let now = match self.shift_by_enter(line, place.checked_sub(1)) {
            Some(shift) => was.saturating_add_signed(shift),
            None => {
                let order = |at| if at == place { line } else { at };
                match self.good_at(place, &order, None).map(|good| self.tabs.indented(&good)) {
                    Some(good) if good != was => good,
                    _ => return text,
                }
            }
        };
        self.tabs.of_columns(now, self.tabs.width) + text.trim_start()
    }

    /// How much further lines are indented once the line below them is above them, with `text` on it.
    fn shift_below(&mut self, block: Block, text: &str) -> isize {
        let Block { first, last, .. } = block;
        let above = if is_blank(text) {
            first.checked_sub(1)
        } else {
            Some(last + 1)
        };
        if let Some(shift) = self.shift_by_enter(first, above) {
            return shift;
        }
        let order = |at| match at {
            at if at == first => last + 1,
            at if at > first && at <= last + 1 => at - 1,
            at => at,
        };
        // The rules see the line as it's indented now, as in VS Code.
        let code = self
            .colors
            .without_brackets(&self.text, last + 1, 0..self.text.line(last + 1).len());
        self.good_at(
            first + 1,
            &order,
            Some(Instead {
                line: first,
                text: text.to_owned(),
                code,
            }),
        )
        .map_or(0, |good| self.further(first, &good))
    }

    /// How much further lines from `first` on are indented once they're a line higher.
    fn shift_above(&mut self, first: usize) -> isize {
        if let Some(shift) = self.shift_by_enter(first, first.checked_sub(2)) {
            return shift;
        }
        let order = |at| if at == first - 1 { first } else { at };
        self.good_at(first - 1, &order, None)
            .map_or(0, |good| self.further(first, &good))
    }

    fn further(&self, line: usize, indentation: &str) -> isize {
        self.tabs.indented(indentation).cast_signed() - self.tabs.indented(self.text.line(line)).cast_signed()
    }

    fn good_at(&mut self, line: usize, order: &dyn Fn(usize) -> usize, instead: Option<Instead>) -> Option<String> {
        let (rules, tabs) = (self.rules.clone(), self.tabs);
        let mut lines = Lines {
            text: &self.text,
            colors: &mut self.colors,
            instead,
            order,
        };
        good(&mut lines, &rules, &tabs, line)
    }

    /// How much further a line is indented after the nearest line with something on it from `above` up, by what Enter does
    /// there. None when the line doesn't begin as Enter would begin it, such as with a comment's `*`.
    fn shift_by_enter(&mut self, line: usize, above: Option<usize>) -> Option<isize> {
        let above = (0..=above?).rev().find(|&above| !is_blank(self.text.line(above)))?;
        let (rules, tabs) = (self.rules.clone(), self.tabs);
        let end = self.text.end_of(above);
        let enter = indent::enter(&mut Lines::new(&self.text, &mut self.colors), &rules, end, end)?;
        let prefix = match enter.act {
            Act::None | Act::Indent => enter.indentation + &enter.append,
            Act::IndentOutdent => enter.indentation,
            Act::Outdent => tabs.unshifted(&enter.indentation) + &enter.append,
        };
        let text = self.text.line(line);
        if !text.trim_start().contains(prefix.trim_start()) {
            return None;
        }
        let mut indentation = indentation(&prefix).to_owned();
        if rules.indentation.as_ref().is_some_and(|rules| rules.decreases(text)) {
            indentation = tabs.unshifted(&indentation);
        }
        Some(self.further(line, &indentation))
    }

    /// Deletes the lines that the cursors are on.
    pub(super) fn delete_lines(&mut self) {
        if self.text.end() == Place::default() {
            return;
        }
        let mut blocks: Vec<(usize, usize, Place)> = Vec::new();
        for selection in self.selections() {
            let Block { first, last, .. } = Block::of(&self.text, selection);
            blocks.push((first, last, selection.caret));
        }
        blocks.sort_by_key(|&(first, last, _)| (first, last));
        blocks.dedup_by(|next, before| {
            let meet = before.1 + 1 >= next.0;
            if meet {
                before.1 = before.1.max(next.1);
            }
            meet
        });
        let (mut edits, mut after) = (Vec::new(), Vec::new());
        let mut gone = 0;
        for (first, last, caret) in blocks {
            // The line that the cursor is on then, where it's as far in as it was.
            let (range, next) = if last + 1 < self.text.line_count() {
                (Place::new(first, 0)..Place::new(last + 1, 0), Some(last + 1))
            } else if first > 0 {
                (self.text.end_of(first - 1)..self.text.end_of(last), Some(first - 1))
            } else {
                (Place::default()..self.text.end_of(last), None)
            };
            let line = range.start.line - gone;
            let at = next.map_or(0, |next| self.text.at_units(next, self.text.units(caret)).at);
            edits.push(Edit::delete(range));
            after.push(Selection::at(Place::new(line, at)));
            gone += last + 1 - first;
        }
        self.replace_apart(edits, after);
    }

    /// Makes one line of those that are selected or, with nothing selected, of a cursor's line and the one below it.
    pub(super) fn join_lines(&mut self) {
        let mut main = self.cursors[0].selection();
        let (mut edits, mut after) = (Vec::new(), Vec::new());
        let mut first = None;
        let mut gone = 0;
        for selection in self.to_join(&mut main) {
            let Range { start, end } = selection.range();
            let last = if start.line == end.line {
                (end.line + 1).min(self.text.line_count() - 1)
            } else {
                end.line
            };
            let (joined, piece) = self.joined(start.line..last + 1);
            let range = Place::new(start.line, 0)..self.text.end_of(last);
            if range.is_empty() {
                continue;
            }
            let line = start.line - gone;
            let result = if selection.is_empty() {
                Selection::at(Place::new(line, joined.len() - piece))
            } else {
                // As far into the line, and from its end, as they were.
                let end_units = if start.line == end.line {
                    self.text.units(end)
                } else {
                    let after = self.text.units(self.text.end_of(end.line)) - self.text.units(end);
                    joined.encode_utf16().count().saturating_sub(after)
                };
                let at = |units| Place::new(line, at_units(&joined, units));
                Selection::new(at(self.text.units(start)), at(end_units))
            };
            if range.start <= main.end() && main.start() <= range.end {
                first = Some(result);
            } else {
                after.push(result);
            }
            gone += last - start.line;
            edits.push(Edit::new(range, joined));
        }
        after.insert(0, first.unwrap_or(main));
        self.replace_apart(edits, after);
    }

    /// The selections whose lines are joined, those on the same lines as one.
    fn to_join(&self, main: &mut Selection) -> Vec<Selection> {
        let mut all: Vec<Selection> = Vec::new();
        for next in self.in_order() {
            let Some(before) = all.last_mut() else {
                all.push(next);
                continue;
            };
            let apart = before.end().line + usize::from(before.is_empty());
            if before.is_empty() && before.caret.line == next.start().line {
                if main == before {
                    *main = next;
                }
                *before = next;
            } else if next.start().line > apart {
                all.push(next);
            } else {
                *before = Selection::new(before.start(), next.end());
            }
        }
        all
    }

    /// Lines as one, with a space between what's on each, and how long the last piece that was added is.
    fn joined(&self, mut lines: Range<usize>) -> (String, usize) {
        let mut out = lines
            .next()
            .map_or_else(String::new, |first| self.text.line(first).to_owned());
        let mut piece = 0;
        for line in lines {
            let text = self.text.line(line).trim_start_matches([' ', '\t']);
            if text.is_empty() {
                piece = 0;
                continue;
            }
            piece = text.len();
            if out.ends_with([' ', '\t']) {
                out.truncate(out.trim_end().len());
                out.push(' ');
            } else if !out.is_empty() {
                out.push(' ');
                piece += 1;
            }
            out.push_str(text);
        }
        (out, piece)
    }
}

/// An edit that changes nothing, at a line's end. Only one cursor can have it, so that of others with it one stays. On the
/// last line too, where it's over the line after that one.
pub(super) fn same_line_end(text: &Text, line: usize) -> Edit {
    let break_line = if line + 1 < text.line_count() { "\n" } else { "" };
    Edit::new(text.end_of(line)..Place::new(line + 1, 0), break_line)
}

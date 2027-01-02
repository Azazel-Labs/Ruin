//! A field's text for a screen reader, which reads by the character, the word and the line, from where the caret is.

use super::lines::Rows;
use crate::document::{AccessLine, AccessText, Document, User};
use crate::dom::NodeId;
use crate::layout::Rect;

impl Document {
    /// Field `field`'s text as its lines are drawn, with `user`'s caret when they're editing it. `None` when it isn't a
    /// text field, or isn't drawn.
    pub(crate) fn access_text(&self, field: NodeId, user: User) -> Option<AccessText> {
        #[cfg(feature = "code-editor")]
        if self.is_code_editor(field) {
            return self.code_access_text(field, user);
        }
        let f = &self.fields.list[self.field_index(field)?];
        let (frame, _) = self.current.as_ref()?;
        let rows = Rows::of(frame, f.inner)?;
        let pad = frame.layout.box_of(f.inner)?.padding_box();
        // A placeholder isn't its text.
        let empty = f.value.is_empty() && f.preedit.user.is_none();
        let shown = if empty { "" } else { rows.shown() };
        let count = if empty { 1 } else { rows.count() };
        let lines = (0..count)
            .map(|i| {
                let row = rows.get(i);
                let end = if i + 1 < count {
                    rows.get(i + 1).start
                } else {
                    shown.len()
                };
                let text = shown.get(row.start.min(end)..end).unwrap_or("");
                let starts = text.char_indices().map(|(at, _)| row.start + at);
                let ([left, right], edges) = if empty {
                    ([row.left; 2], vec![0.0])
                } else {
                    rows.places(i, starts.chain([end]))
                };
                let rect = Rect::new(pad.x + left, pad.y + row.top, right - left, row.height);
                AccessLine {
                    text: text.to_owned(),
                    bounds: self.drawn_from(f.inner, rect),
                    edges,
                }
            })
            .collect();
        let selection = self.selection(user).filter(|e| e.field == field).map(|e| {
            [e.anchor, e.caret].map(|at| {
                let at = if empty { 0 } else { Self::shown_at(f, at) };
                let line = if empty { 0 } else { rows.row_of(at) };
                let start = rows.get(line).start;
                (line, shown.get(start..at).map_or(0, |s| s.chars().count()))
            })
        });
        Some(AccessText { lines, selection })
    }

    /// Selects in `field`, which `user` is editing, from the character `anchor` to the caret at `caret`: each a line of
    /// [`Document::access_text`]'s and a character of it. Returns whether both are in it.
    pub(crate) fn select_spoken(&mut self, user: User, field: NodeId, [anchor, caret]: [(usize, usize); 2]) -> bool {
        #[cfg(feature = "code-editor")]
        if self.is_code_editor(field) {
            return self.select_spoken_code(user, field, [anchor, caret]);
        }
        if self.selection(user).is_none_or(|e| e.field != field) {
            return false;
        }
        let Some(text) = self.access_text(field, user) else {
            return false;
        };
        let byte = |(line, character): (usize, usize)| {
            let before: usize = text.lines.get(..line)?.iter().map(|l| l.text.len()).sum();
            let line = &text.lines.get(line)?.text;
            let mut ends = line.char_indices().map(|(at, _)| at).chain([line.len()]);
            Some(before + ends.nth(character)?)
        };
        let (Some(anchor), Some(caret)) = (byte(anchor), byte(caret)) else {
            return false;
        };
        let Some(f) = self.field_index(field).map(|i| &self.fields.list[i]) else {
            return false;
        };
        let (anchor, caret) = (Self::value_at(f, anchor), Self::value_at(f, caret));
        self.select(user, anchor, caret);
        true
    }
}

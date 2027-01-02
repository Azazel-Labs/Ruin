//! A code editor's text for a screen reader.
//!
//! A short file is all there. Of one with thousands of lines there are those around the main cursor, as VS Code has it, so
//! that a reader isn't given a whole book again after each letter typed.

use super::super::field::lines::Rows;
use super::*;
use crate::document::{AccessLine, AccessNode, AccessText};

/// How many lines a page has: a reader has the one the cursor is in and those on either side.
const PAGE: usize = 1000;

impl View {
    /// The lines that a reader has.
    fn read_lines(&self) -> Range<usize> {
        let count = self.editor.text().line_count();
        if count <= 3 * PAGE {
            return 0..count;
        }
        let page = self.caret().line / PAGE;
        page.saturating_sub(1) * PAGE..((page + 2) * PAGE).min(count)
    }
}

impl Document {
    pub(super) fn code_view_of(&self, node: NodeId) -> Option<&View> {
        self.code.list.iter().find(|v| v.node == node)
    }

    /// Whether `node` is a code editor with more lines than a reader is given at once.
    pub(in crate::document) fn is_long_code(&self, node: NodeId) -> bool {
        self.code_view_of(node)
            .is_some_and(|v| v.read_lines().len() < v.editor.text().line_count())
    }

    /// What a reader hears of code editor `n` beside its text.
    pub(in crate::document) fn describe_code(&self, n: &mut AccessNode) {
        let Some(view) = self.code_view_of(n.node) else { return };
        n.first_line = view.read_lines().start;
        // Without a layout there's no text, and its value is all there is.
        if let Some(text) = &n.text {
            n.value = Some(text.lines.iter().map(|l| l.text.as_str()).collect());
        }
    }

    /// [`Document::access_text`] of a code editor.
    pub(in crate::document) fn code_access_text(&self, node: NodeId, user: User) -> Option<AccessText> {
        let view = self.code_view_of(node)?;
        let (frame, _) = self.current.as_ref()?;
        frame.layout.box_of(node)?;
        let text = view.editor.text();
        let read = view.read_lines();
        let mut lines: Vec<AccessLine> = (read.clone())
            .map(|line| {
                let end = if line + 1 < text.line_count() { "\n" } else { "" };
                AccessLine {
                    text: [text.line(line), end].concat(),
                    bounds: None,
                    edges: Vec::new(),
                }
            })
            .collect();
        // Only those in view are anywhere.
        for row in &view.rows {
            let line = row.line.checked_sub(read.start).and_then(|i| lines.get_mut(i));
            let (Some(line), Some(rows), Some(b)) = (line, Rows::of(frame, row.node), frame.layout.box_of(row.node))
            else {
                continue;
            };
            let pad = b.padding_box();
            // What's typed since the last frame isn't in it yet, and of an enormous line only the start is drawn.
            let drawn = rows.shown() == line.text.trim_end_matches('\n');
            let ends = line.text.char_indices().map(|(at, _)| at).chain([line.text.len()]);
            let ([left, right], edges) = rows.places(0, ends.filter(|_| drawn));
            let first = rows.get(0);
            let rect = Rect::new(pad.x + left, pad.y + first.top, right - left, first.height);
            line.bounds = self.drawn_from(row.node, rect);
            line.edges = edges;
        }
        let selection = (self.focused(user) == Some(node)).then(|| {
            let main = view.editor.selections()[0];
            [main.anchor, main.caret].map(|place| {
                if place.line < read.start {
                    (0, 0)
                } else if place.line >= read.end {
                    (lines.len() - 1, lines[lines.len() - 1].text.chars().count())
                } else {
                    let before = &text.line(place.line)[..place.at];
                    (place.line - read.start, before.chars().count())
                }
            })
        });
        Some(AccessText { lines, selection })
    }

    /// [`Document::select_spoken`] in a code editor, where it leaves one cursor.
    pub(in crate::document) fn select_spoken_code(
        &mut self,
        user: User,
        node: NodeId,
        [anchor, caret]: [(usize, usize); 2],
    ) -> bool {
        if self.focused(user) != Some(node) {
            return false;
        }
        let Some(view) = self.code.list.iter_mut().find(|v| v.node == node) else {
            return false;
        };
        let read = view.read_lines();
        let text = view.editor.text();
        let place = |(line, character): (usize, usize)| {
            let line = (line < read.len()).then(|| read.start + line)?;
            let whole = text.line(line);
            let mut ends = whole.char_indices().map(|(at, _)| at).chain([whole.len()]);
            match ends.nth(character) {
                Some(at) => Some(Place::new(line, at)),
                // After its line break the next line starts.
                None if character == whole.chars().count() + 1 && line + 1 < text.line_count() => {
                    Some(Place::new(line + 1, 0))
                }
                None => None,
            }
        };
        let (Some(anchor), Some(caret)) = (place(anchor), place(caret)) else {
            return false;
        };
        view.editor.set_selections([Selection::new(anchor, caret)]);
        view.reveal = Some(Reveal::Near);
        true
    }
}

//! The cursors, what they have selected, and the line they're on.

use super::*;
use crate::code::Selection;
use crate::document::field::lines::{Rows, over};
use crate::document::letters;

/// How far from the editor's side a cursor that's brought into view is, in pixels, as in VS Code.
const BESIDE: f32 = 30.0;

/// The boxes for them, which are used again as they come and go.
#[derive(Default)]
pub(super) struct Marks {
    current: Vec<NodeId>,
    selected: Vec<NodeId>,
    carets: Vec<NodeId>,
    composing: Vec<NodeId>,
}

/// Where one goes, and the style it has.
struct Mark {
    x: f32,
    y: f32,
    style: Option<String>,
}

impl Document {
    /// Puts an editor's cursors and selections where the live frame has the text they're in, and brings in the main cursor when
    /// that was asked for. Says whether that changed anything.
    pub(super) fn sync_code_marks(&mut self, view: &mut View) -> bool {
        let selections = view.editor.selections();
        let mut current = Vec::new();
        // A line with something selected isn't marked, as the two would be hard to tell apart.
        if selections.iter().all(Selection::is_empty) {
            let mut lines: Vec<usize> = selections.iter().map(|s| s.caret.line).collect();
            lines.sort_unstable();
            lines.dedup();
            let shown = view.rows.iter().map(|r| r.line);
            current.extend(shown.filter(|l| lines.binary_search(l).is_ok()).map(|line| Mark {
                x: 0.0,
                y: line as f32 * view.height,
                style: None,
            }));
        }
        let Some((frame, _)) = &self.current else { return false };
        let (mut selected, mut carets, mut composing) = (Vec::new(), Vec::new(), Vec::new());
        let composed = view.editor.composing();
        // Half of a letter shows that a selection goes on to the next line.
        let half = frame
            .styles
            .get(view.boxes.text)
            .map_or(4.0, |s| (s.font_size * 0.3).round());
        for row in &view.rows {
            let y = row.line as f32 * view.height;
            let here = |s: &&Selection| s.start().line <= row.line && row.line <= s.end().line;
            let mut found = selections.iter().filter(here).peekable();
            if found.peek().is_none() {
                continue;
            }
            let Some(text) = Rows::of(frame, row.node) else {
                continue;
            };
            for range in composed.iter().filter(|r| r.start.line == row.line) {
                for [left, right] in letters::joined(text.pieces(0, range.start.at..range.end.at)) {
                    composing.push(Mark {
                        x: left,
                        y,
                        style: Some(format!("width: {}px", right - left)),
                    });
                }
            }
            for s in found {
                let (start, end) = (s.start(), s.end());
                if !s.is_empty() {
                    let from = if start.line == row.line { start.at } else { 0 };
                    let to = if end.line == row.line { end.at } else { usize::MAX };
                    let mut pieces = text.pieces(0, from..to);
                    if end.line > row.line {
                        let right = text.extent(0)[1];
                        pieces.push([right, right + half]);
                    }
                    let pieces = letters::joined(pieces);
                    if !pieces.is_empty() {
                        let (x, style) = over(&pieces);
                        selected.push(Mark {
                            x,
                            y,
                            style: Some(style),
                        });
                    }
                }
                if s.caret.line == row.line {
                    let (x, ..) = text.caret(s.caret.at.min(text.shown().len()));
                    carets.push(Mark { x, y, style: None });
                }
            }
        }
        let mut changed = false;
        let Boxes {
            under,
            over,
            gutter,
            scroll,
            ..
        } = view.boxes;
        changed |= self.place_code_marks(&mut view.marks.current, under, "ruin-code-current", &current);
        changed |= self.place_code_marks(&mut view.marks.selected, under, "ruin-code-selected", &selected);
        changed |= self.place_code_marks(&mut view.marks.composing, over, "ruin-code-composing", &composing);
        if self.place_code_marks(&mut view.marks.carets, over, "ruin-code-caret", &carets) {
            changed = true;
            // One that moved is seen at once.
            self.animating.restart.extend(&view.marks.carets);
        }
        if view.reveal {
            view.reveal = false;
            changed |= self.reveal_code_caret(view);
        }
        // The numbers stay where they are as the text goes past.
        let x = self.media.scroll_offset(scroll).0;
        changed |= self.set_translate(gutter, Some((x, 0.0))).changed();
        changed
    }

    /// Scrolls to an editor's main cursor, where the live frame has it.
    fn reveal_code_caret(&mut self, view: &View) -> bool {
        let caret = view.caret();
        let Some((wide, tall)) = self.code_view(view) else {
            return false;
        };
        let Some((frame, _)) = &self.current else { return false };
        let (mut x, mut y) = self.media.scroll_offset(view.boxes.scroll);
        let line = caret.line as f32 * view.height;
        y = y.min(line).max(line + view.height - tall);
        let gutter = frame.layout.box_of(view.boxes.gutter).map_or(0.0, |b| b.rect.w);
        if let Some(row) = view.rows.iter().find(|r| r.line == caret.line)
            && let Some(text) = Rows::of(frame, row.node)
        {
            let at = text.caret(caret.at.min(text.shown().len())).0;
            let room = wide - gutter;
            if at < x {
                x = at - BESIDE;
            } else if at + 2.0 > x + room {
                x = at + BESIDE - room;
            }
        }
        self.scroll_set(view.boxes.scroll, (x, y))
    }

    /// Has one of `boxes` at each of `marks`, and the rest hidden.
    fn place_code_marks(&mut self, boxes: &mut Vec<NodeId>, parent: NodeId, tag: &str, marks: &[Mark]) -> bool {
        let mut changed = false;
        while boxes.len() < marks.len() {
            changed = true;
            boxes.push(self.append_element(parent, tag));
        }
        for (i, &node) in boxes.iter().enumerate() {
            let mark = marks.get(i);
            changed |= self.set_class(node, "on", mark.is_some()).changed();
            if let Some(mark) = mark {
                changed |= self.set_translate(node, Some((mark.x, mark.y))).changed();
                changed |= self.set_attr(node, "style", mark.style.as_deref()).changed();
            }
        }
        changed
    }
}

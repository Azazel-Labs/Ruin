//! The boxes of the lines in view, and their numbers.

use std::ops::Range;

use super::*;

/// How many characters of a line are shown, as in VS Code: a longer one is a file that nobody wrote, and laying all of it
/// out would take long.
const MOST_SHOWN: usize = 10_000;

/// How many lines an update colors at most. What's after them is colored by the next ones.
pub(super) const MOST_COLORED: usize = 2_000;

/// How tall a line is before there's a layout to say so, in pixels.
const GUESS: f32 = 19.0;

/// How wide what's beside the longest number is, in pixels.
pub(super) const BESIDE_DIGITS: f32 = 32.0;

/// A line in view.
pub(super) struct Row {
    /// Which it is.
    pub(super) line: usize,
    pub(super) node: NodeId,
    /// Its number, and the text that's in there.
    number: NodeId,
    digits: NodeId,
    text: String,
    /// Where each piece of it ends, and how it looks.
    pieces: Vec<(usize, u16)>,
    /// The pieces' elements, and the text in each. Those past the line's last piece are empty.
    parts: Vec<(NodeId, NodeId)>,
}

/// What the lines' boxes were last made for.
#[derive(Default, PartialEq)]
pub(super) struct Shown {
    version: u64,
    lines: Range<usize>,
    /// How tall they are, as bits.
    height: u32,
    /// The line the main cursor is on.
    at: usize,
    /// Every line in view has its colors.
    colored: bool,
    /// How many lines there are in all.
    count: usize,
    widest: u32,
    tab: usize,
}

impl Document {
    /// Shows the lines in view, and says whether that changed anything.
    pub(super) fn sync_code_rows(&mut self, view: &mut View, viewport: Viewport) -> bool {
        let (top, tall) = self.measure_code(view, viewport);
        let mut changed = false;
        let count = view.editor.text().line_count();
        let at = view.caret().line;
        let mut y = top;
        if view.reveal.is_some() {
            let line = at as f32 * view.height;
            y = y.min(line).max(line + view.height - tall).max(0.0);
            // When there's no such place to scroll to before the next layout, `sync_code_marks` scrolls there after it.
            let x = self.media.scroll_offset(view.boxes.scroll).0;
            changed |= self.current.is_some() && self.scroll_set(view.boxes.scroll, (x, y));
        }
        // One more than fit, as there's a part of one at each end.
        let fit = (tall / view.height).ceil() as usize + 1;
        view.editor
            .set_page(((tall / view.height).floor() as usize).saturating_sub(1).max(1));
        let first = ((y / view.height) as usize).min(count.saturating_sub(fit));
        let lines = first..count.min(first + fit);
        let colored = view.editor.color(lines.end, MOST_COLORED);
        if !colored {
            // The next frame goes on.
            self.wake_at(self.media.time);
        }
        let shown = Shown {
            version: view.editor.version(),
            lines: lines.clone(),
            height: view.height.to_bits(),
            at,
            colored,
            count,
            widest: view.widest.to_bits(),
            tab: view.editor.tabs().width,
        };
        if shown == view.shown && colored {
            return changed;
        }
        view.shown = shown;
        changed |= self.size_code(view, count);
        changed |= self.take_rows(view, &lines);
        for row in &mut view.rows {
            let (line, height) = (row.line, view.height);
            let digits = (line + 1).to_string();
            changed |= self.set_text(row.digits, &digits).changed();
            changed |= self.set_class(row.number, "on", line == at).changed();
            let down = Some((0.0, line as f32 * height));
            changed |= self.set_translate(row.node, down).changed();
            changed |= self.set_translate(row.number, down).changed();
            changed |= self.show_line(
                row,
                &view.editor,
                &mut view.looks,
                self.code.extensions.clone(),
                view.theme.as_deref(),
            );
        }
        changed
    }

    /// How far down an editor is scrolled and how tall what shows it is, in pixels. It also finds how tall a line is, and the
    /// widest of those that were laid out.
    fn measure_code(&self, view: &mut View, viewport: Viewport) -> (f32, f32) {
        let top = self.media.scroll_offset(view.boxes.scroll).1;
        let Some((frame, _)) = &self.current else {
            if view.height <= 0.0 {
                view.height = GUESS;
            }
            return (top, viewport.height);
        };
        let layout = &frame.layout;
        if let Some(row) = view.rows.first().and_then(|row| layout.box_of(row.node))
            && row.rect.h > 0.0
        {
            view.height = row.rect.h;
        } else if view.height <= 0.0 {
            view.height = GUESS;
        }
        for row in &view.rows {
            view.widest = view
                .widest
                .max(layout.box_of(row.node).map_or(0.0, |b| b.rect.w.ceil()));
        }
        (top, self.code_view(view).map_or(viewport.height, |(_, tall)| tall))
    }

    /// How wide and tall the part of an editor in view is, without its scrollbars.
    pub(super) fn code_view(&self, view: &View) -> Option<(f32, f32)> {
        let (frame, _) = self.current.as_ref()?;
        let space = frame.layout.box_of(view.boxes.space)?.rect;
        let scroll = frame.layout.box_of(view.boxes.scroll)?.padding_box();
        let (right, down) = self.scroll_range(view.boxes.scroll)?;
        // What can't be scrolled to is what's in view.
        let of = |whole: f32, range: f32, all: f32| if range > 0.0 { whole - range } else { all };
        Some((of(space.w, right, scroll.w), of(space.h, down, scroll.h)))
    }

    /// Makes room for all of an editor's lines, and for their numbers.
    fn size_code(&mut self, view: &View, count: usize) -> bool {
        let digits = count.max(1).ilog10() + 1;
        let style = format!(
            "--ruin-code-gutter: calc({}ch + {BESIDE_DIGITS}px); tab-size: {}",
            digits.max(3),
            view.editor.tabs().width
        );
        let a = self.set_attr(
            view.boxes.space,
            "style",
            Some(&format!(
                "{style}; height: calc({count} * 1lh); width: calc(var(--ruin-code-gutter) + {}px + 4ch)",
                view.widest
            )),
        );
        a.changed()
    }

    /// Has a box for each of these lines, and no others: one whose line went out of view is for one that came into it.
    fn take_rows(&mut self, view: &mut View, lines: &Range<usize>) -> bool {
        let mut free: Vec<Row> = Vec::new();
        let mut taken: Vec<Option<Row>> = lines.clone().map(|_| None).collect();
        for row in view.rows.drain(..) {
            match row.line.checked_sub(lines.start).and_then(|i| taken.get_mut(i)) {
                Some(place) if place.is_none() => *place = Some(row),
                _ => free.push(row),
            }
        }
        let mut changed = false;
        for (i, place) in taken.into_iter().enumerate() {
            let line = lines.start + i;
            let row = place.or_else(|| free.pop()).unwrap_or_else(|| {
                changed = true;
                let node = self.append_element(view.boxes.text, "ruin-code-line");
                let number = self.append_element(view.boxes.gutter, "ruin-code-number");
                let digits = self.append_text(number);
                Row {
                    line,
                    node,
                    number,
                    digits,
                    text: String::new(),
                    pieces: Vec::new(),
                    parts: Vec::new(),
                }
            });
            view.rows.push(Row { line, ..row });
        }
        for row in free {
            changed = true;
            // Both are in the page, so neither fails.
            let _ = self.remove(row.node);
            let _ = self.remove(row.number);
        }
        changed
    }

    /// Appends a text node with nothing in it yet.
    fn append_text(&mut self, parent: NodeId) -> NodeId {
        let text = self.tree.create(NodeKind::Text("".into()), Span::default());
        self.tree.append(parent, text);
        self.added(parent, text, false);
        text
    }

    /// Has a row show its line.
    fn show_line(
        &mut self,
        row: &mut Row,
        editor: &Editor,
        looks: &mut theme::Looks,
        extensions: Arc<Extensions>,
        theme: Option<&str>,
    ) -> bool {
        let whole = editor.text().line(row.line);
        let end = whole.char_indices().nth(MOST_SHOWN).map_or(whole.len(), |(i, _)| i);
        let text = &whole[..end];
        let theme = theme.and_then(|name| extensions.theme(name));
        let pieces = pieces(text, editor, row.line, |scopes| match (theme, editor.highlighter()) {
            (Some(theme), Some(highlighter)) => looks.of(theme, highlighter, scopes),
            _ => 0,
        });
        if text == row.text && pieces == row.pieces {
            return false;
        }
        let mut changed = false;
        let mut start = 0;
        for (i, &(end, look)) in pieces.iter().enumerate() {
            if i == row.parts.len() {
                let part = self.append_element(row.node, "ruin-code-piece");
                let inside = self.append_text(part);
                row.parts.push((part, inside));
            }
            let (part, inside) = row.parts[i];
            changed |= self.set_text(inside, &text[start..end]).changed();
            let class = Some(looks.class(look)).filter(|c| !c.is_empty());
            changed |= self.set_attr(part, "class", class).changed();
            start = end;
        }
        for &(_, inside) in &row.parts[pieces.len()..] {
            changed |= self.set_text(inside, "").changed();
        }
        text.clone_into(&mut row.text);
        row.pieces = pieces;
        changed
    }
}

/// Where each piece of a line that looks the same ends, and how that is.
fn pieces(
    text: &str,
    editor: &Editor,
    line: usize,
    mut look: impl FnMut(crate::code::Scopes) -> u16,
) -> Vec<(usize, u16)> {
    let mut out: Vec<(usize, u16)> = Vec::new();
    let mut start = 0;
    for token in editor.tokens(line) {
        let end = token.end.min(text.len());
        // The tokens of a line that isn't colored yet may be those it had before.
        if end <= start || !text.is_char_boundary(end) {
            continue;
        }
        let look = look(token.scopes);
        match out.last_mut() {
            Some(last) if last.1 == look => last.0 = end,
            _ => out.push((end, look)),
        }
        start = end;
    }
    if start < text.len() {
        match out.last_mut() {
            Some(last) if last.1 == 0 => last.0 = text.len(),
            _ => out.push((text.len(), 0)),
        }
    }
    out
}

//! The boxes of the lines in view, and their numbers.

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
    /// How many lines in sight are above it.
    row: usize,
    /// Whether it's folded, when there are lines that fold into it.
    pub(super) fold: Option<bool>,
    pub(super) node: NodeId,
    /// Its number, the text that's in there, and the arrow beside it, which comes with the first line here that folds.
    pub(super) number: NodeId,
    digits: NodeId,
    pub(super) arrow: Option<NodeId>,
    text: String,
    /// Where each piece of it ends, how it looks, and what's wrong with it that's seen: see [`problems::split`].
    pieces: Vec<(usize, u16, u8)>,
    /// The pieces' elements, and the text in each. Those past the line's last piece are empty.
    parts: Vec<(NodeId, NodeId)>,
}

/// A line to show: which it is, the row that it's on, and whether it's folded when it can be.
pub(super) type Place = (usize, usize, Option<bool>);

/// What the lines' boxes were last made for.
#[derive(Default, PartialEq)]
pub(super) struct Shown {
    version: u64,
    lines: Vec<Place>,
    /// How tall they are, as bits.
    height: u32,
    /// The line the main cursor is on.
    at: usize,
    /// Every line in view has its colors.
    colored: bool,
    /// How many lines there are in all, and how many of them are in sight.
    count: usize,
    rows: usize,
    widest: u32,
    /// What the minimap takes of their room, as bits.
    beside: u32,
    tab: usize,
    problems: u64,
    link: Option<Range<crate::code::Place>>,
}

impl Document {
    /// Shows the lines in view, and says whether that changed anything.
    pub(super) fn sync_code_rows(&mut self, view: &mut View, viewport: Viewport) -> bool {
        let (top, tall) = self.measure_code(view, viewport);
        let mut changed = false;
        let count = view.editor.text().line_count();
        let rows = view.editor.rows();
        let at = view.caret().line;
        let mut y = top;
        if let Some(how) = view.reveal {
            y = view.revealed(at, how, y, tall);
            // When there's no such place to scroll to before the next layout, `sync_code_marks` scrolls there after it.
            let x = self.media.scroll_offset(view.boxes.scroll).0;
            changed |= self.current.is_some() && self.scroll_set(view.boxes.scroll, (x, y));
        }
        // One more than fit, as there's a part of one at each end.
        let fit = (tall / view.height).ceil() as usize + 1;
        view.editor
            .set_page(((tall / view.height).floor() as usize).saturating_sub(1).max(1));
        let first = ((y / view.height) as usize).min(rows.saturating_sub(fit));
        let lines: Vec<Place> = (first..rows.min(first + fit))
            .map(|row| {
                let line = view.editor.line_on_row(row);
                (line, row, view.editor.fold_at(line).map(|fold| fold.closed))
            })
            .collect();
        let end = lines.last().map_or(0, |last| last.0 + 1);
        let colored = view.editor.color(end, MOST_COLORED);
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
            rows,
            widest: view.widest.to_bits(),
            beside: view.minimap.takes().to_bits(),
            tab: view.editor.tabs().width,
            problems: view.editor.problems_version(),
            link: view.link.text.clone(),
        };
        if shown == view.shown && colored {
            return changed;
        }
        view.find_tagged(lines.first().map_or(0, |first| first.0), end);
        view.shown = shown;
        changed |= self.size_code(view, count, rows);
        let mut all = std::mem::take(&mut view.rows);
        changed |= self.take_rows(&mut all, (view.boxes.text, view.boxes.gutter), &lines);
        for row in &mut all {
            changed |= self.set_class(row.number, "on", row.line == at).changed();
            let down = Some((0.0, row.down(view.height)));
            changed |= self.set_translate(row.node, down).changed();
            changed |= self.set_translate(row.number, down).changed();
            changed |= self.show_row(row, view);
        }
        view.rows = all;
        changed
    }

    /// Has a row show its line, the number of that, and the arrow when it folds.
    pub(super) fn show_row(&mut self, row: &mut Row, view: &mut View) -> bool {
        let digits = (row.line + 1).to_string();
        let mut changed = self.set_text(row.digits, &digits).changed();
        changed |= self.show_arrow(row);
        changed | self.show_line(row, view)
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
        let opened = view.editor.opened();
        if std::mem::replace(&mut view.opened, opened) != opened {
            // The rows have the text that was there before.
            view.widest = 0.0;
            return (top, self.code_view(view).map_or(viewport.height, |(_, tall)| tall));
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
        // What's said of a problem on the last line goes past the end.
        let down_to = self.problem_box_end(view).map_or(space.h, |end| space.h.max(end));
        let scroll = frame.layout.box_of(view.boxes.scroll)?.padding_box();
        let (right, down) = self.scroll_range(view.boxes.scroll)?;
        // What can't be scrolled to is what's in view.
        let of = |whole: f32, range: f32, all: f32| if range > 0.0 { whole - range } else { all };
        Some((of(space.w, right, scroll.w), of(down_to, down, scroll.h)))
    }

    /// Makes room for all of an editor's lines, and for their numbers.
    fn size_code(&mut self, view: &View, count: usize, rows: usize) -> bool {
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
                "{style}; height: calc({rows} * 1lh); width: calc(var(--ruin-code-gutter) + {}px + 4ch)",
                view.widest + view.minimap.takes()
            )),
        );
        a.changed()
    }

    /// Has a box for each of these lines, and no others: one whose line went out of view is for one that came into it.
    /// Lines are in `text`, and their numbers in `gutter`.
    pub(super) fn take_rows(&mut self, rows: &mut Vec<Row>, (text, gutter): (NodeId, NodeId), lines: &[Place]) -> bool {
        let mut free: Vec<Row> = Vec::new();
        let mut taken: Vec<Option<Row>> = lines.iter().map(|_| None).collect();
        for row in rows.drain(..) {
            let at = lines.binary_search_by_key(&row.line, |place| place.0);
            match at.map(|i| &mut taken[i]) {
                Ok(place) if place.is_none() => *place = Some(row),
                _ => free.push(row),
            }
        }
        let mut changed = false;
        for (&(line, at, fold), place) in lines.iter().zip(taken) {
            let row = place.or_else(|| free.pop()).unwrap_or_else(|| {
                changed = true;
                let node = self.append_element(text, "ruin-code-line");
                let number = self.append_element(gutter, "ruin-code-number");
                let digits = self.append_text(number);
                Row {
                    line,
                    row: at,
                    fold,
                    node,
                    number,
                    digits,
                    arrow: None,
                    text: String::new(),
                    pieces: Vec::new(),
                    parts: Vec::new(),
                }
            });
            rows.push(Row {
                line,
                row: at,
                fold,
                ..row
            });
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
    pub(super) fn append_text(&mut self, parent: NodeId) -> NodeId {
        let text = self.tree.create(NodeKind::Text("".into()), Span::default());
        self.tree.append(parent, text);
        self.added(parent, text, false);
        text
    }

    /// Has the arrow beside a line's number say whether it's folded, when it can be.
    fn show_arrow(&mut self, row: &mut Row) -> bool {
        let arrow = match row.arrow {
            Some(arrow) => arrow,
            None if row.fold.is_none() => return false,
            None => *row.arrow.insert(self.append_element(row.number, "ruin-code-arrow")),
        };
        let on = self.set_class(arrow, "on", row.fold.is_some()).changed();
        on | self.set_class(arrow, "closed", row.fold == Some(true)).changed()
    }

    /// Has a row show its line.
    fn show_line(&mut self, row: &mut Row, view: &mut View) -> bool {
        let View {
            editor,
            looks,
            theme,
            problems,
            ..
        } = view;
        let tagged = problems.tagged();
        let (editor, extensions, theme) = (&*editor, self.code.extensions.clone(), theme.as_deref());
        let whole = editor.text().line(row.line);
        let end = whole.char_indices().nth(MOST_SHOWN).map_or(whole.len(), |(i, _)| i);
        let text = &whole[..end];
        let theme = theme.and_then(|name| extensions.theme(name));
        let pieces = pieces(text, editor, row.line, |scopes| match (theme, editor.highlighter()) {
            (Some(theme), Some(highlighter)) => looks.of(theme, highlighter, scopes),
            _ => 0,
        });
        let pieces = problems::split(pieces, tagged, row.line);
        if text == row.text && pieces == row.pieces {
            return false;
        }
        let mut changed = false;
        let mut start = 0;
        for (i, &(end, look, flags)) in pieces.iter().enumerate() {
            if i == row.parts.len() {
                let part = self.append_element(row.node, "ruin-code-piece");
                let inside = self.append_text(part);
                row.parts.push((part, inside));
            }
            let (part, inside) = row.parts[i];
            changed |= self.set_text(inside, &text[start..end]).changed();
            let class = problems::tagged_class(looks.class(look), flags);
            let class = Some(class.as_str()).filter(|c| !c.is_empty());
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

impl View {
    /// Whether every line in view has its colors.
    pub(super) fn is_colored(&self) -> bool {
        self.shown.colored
    }
}

impl Row {
    /// How far down the text it is, in pixels, when each line is `height` tall.
    pub(super) fn down(&self, height: f32) -> f32 {
        self.row as f32 * height
    }

    /// What its text looks like is to be found again: the numbers that it's kept by are for other looks now.
    pub(super) fn forget(&mut self) {
        self.pieces.clear();
    }
}

/// How wide a digit is, and so every letter of a monospaced font, when the numbers of so many lines are so wide.
pub(super) fn letter_width(lines: usize, gutter: f32) -> f32 {
    let digits = (lines.max(1).ilog10() + 1).max(3) as f32;
    ((gutter - BESIDE_DIGITS) / digits).max(1.0)
}

/// Where each piece of a line that looks the same ends, and how that is.
pub(super) fn pieces(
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

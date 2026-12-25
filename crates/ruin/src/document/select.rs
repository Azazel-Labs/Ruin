//! Text selected on the page, outside text fields: a mouse or pen drags over text whose `user-select` is
//! `text` to select it, a double click selects a word and a triple click a whole paragraph, Ctrl+A selects all of
//! it, and Ctrl+C copies it. Each user has their own selection, drawn in their color under the glyphs. The
//! user-agent sheet makes the page unselectable and its text blocks (paragraphs, headings, list items, labels)
//! selectable, as an app wants it; a page changes that with `user-select`.
//!
//! A selection's ends are kept by the element the text flows in and how far into its text they are, so they
//! stay put while the page is laid out again around them. A finger selects as a phone has it: see
//! [`crate::document::touch_select`].

use std::ops::Range;

use crate::dom::{Diagnostic, Tree, USERS};
use crate::hash::FastMap;
use crate::layout::{LayoutResult, Rect, TextLayout};
use crate::paint::Highlight;

use crate::style::computed::{ComputedStyle, UserSelect, Visibility};
use crate::style::values::Color;
use crate::style::{CascadeInput, SelectionColors, Styles};

use crate::document::characters::word_at;
use crate::document::focus::User;
use crate::document::letters::{self, caret, letters, nearest};
use crate::document::{Document, NodeId};

#[cfg(test)]
mod tests;

/// Each user's selection color, as their selection in a text field has it.
const COLORS: [u32; USERS as usize] = [
    0x2f6fdf, 0xd93a3a, 0x2e9e4f, 0xd9a400, 0x9b4dd6, 0xe06a1b, 0x1aa3b3, 0xd6458f,
];

/// A place in the page's text: the `nth` text that flows in `owner`, `at` bytes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TextPoint {
    owner: NodeId,
    nth: u32,
    at: u32,
}

/// One user's selection: where it started and where it's dragged to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PageSelection {
    anchor: TextPoint,
    focus: TextPoint,
}

impl PageSelection {
    /// Whether it's of nothing: both ends are in one place.
    pub(crate) fn is_empty(&self) -> bool {
        self.anchor == self.focus
    }
}

/// What a user selected in a text field whose selections the page's `::selection` rules color: drawn as selected
/// text on the page is, not as the field's `ruin-selection` box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FieldSelection {
    /// The element the field shows its text in.
    pub inner: NodeId,
    /// The bytes of what it shows.
    pub range: Range<u32>,
}

/// Every user's selection on the page.
#[derive(Debug, Default)]
pub(crate) struct Selections {
    users: [Option<PageSelection>; USERS as usize],
    /// Those in text fields, in the order they're drawn.
    fields: Vec<FieldSelection>,
    /// Who selected the whole page while some of it was left out of layout: selected again once it's all laid out.
    whole: [bool; USERS as usize],
    /// Whether a selection changed since the highlights were worked out.
    pub(crate) stale: bool,
}

impl Selections {
    /// Whether anyone has a selection to highlight.
    pub(crate) fn any(&self) -> bool {
        self.in_fields() || self.users.iter().any(Option::is_some)
    }

    /// Whether any of those is in a text field.
    pub(crate) fn in_fields(&self) -> bool {
        !self.fields.is_empty()
    }

    /// Makes `fields` the selections in text fields. Returns whether they weren't.
    pub(crate) fn set_fields(&mut self, fields: Vec<FieldSelection>) -> bool {
        if self.fields == fields {
            return false;
        }
        self.fields = fields;
        self.stale = true;
        true
    }

    /// Whether someone selects the whole page, to be laid out whole.
    pub(crate) fn whole(&self) -> bool {
        self.whole.contains(&true)
    }

    /// The elements each selection of something starts and ends in.
    pub(crate) fn ends(&self) -> impl Iterator<Item = (NodeId, NodeId)> + '_ {
        let some = self.users.iter().flatten().filter(|s| !s.is_empty());
        some.map(|s| (s.anchor.owner, s.focus.owner))
    }

    /// `user`'s selection.
    pub(crate) fn of(&self, user: User) -> Option<PageSelection> {
        self.users[user.index()]
    }

    /// Makes `s` `user`'s selection.
    pub(crate) fn put(&mut self, user: User, s: PageSelection) {
        self.set(user, Some(s));
    }

    fn set(&mut self, user: User, s: Option<PageSelection>) -> bool {
        self.whole[user.index()] = false;
        let slot = &mut self.users[user.index()];
        if *slot == s {
            return false;
        }
        *slot = s;
        self.stale = true;
        true
    }
}

/// Whether the user can select what's styled `s` and drawn.
fn selectable_style(s: &ComputedStyle) -> bool {
    s.user_select == UserSelect::Text && s.visibility == Visibility::Visible
}

/// Whether the user can select any of text `t`.
fn selectable(styles: &Styles, t: &TextLayout) -> bool {
    t.content
        .run_styles
        .iter()
        .any(|r| styles.get(r.node).is_some_and(selectable_style))
}

/// `at`, moved back to a char boundary of `s` and into it.
fn floor(s: &str, at: u32) -> u32 {
    let mut at = (at as usize).min(s.len());
    while !s.is_char_boundary(at) {
        at -= 1;
    }
    at as u32
}

/// Where point `p` is in `layout`: the text's index and the byte, at a char boundary. `None` when that text
/// is gone.
fn resolve(layout: &LayoutResult, p: TextPoint) -> Option<(usize, u32)> {
    let mut nth = 0;
    for (i, t) in layout.texts.iter().enumerate() {
        if t.owner != p.owner {
            continue;
        }
        if nth == p.nth {
            return Some((i, floor(&t.content.text, p.at)));
        }
        nth += 1;
    }
    None
}

/// Byte `at` of text `i` as a point that stays with the text.
fn point(layout: &LayoutResult, i: usize, at: u32) -> TextPoint {
    let owner = layout.texts[i].owner;
    let nth = layout.texts[..i].iter().filter(|t| t.owner == owner).count() as u32;
    TextPoint { owner, nth, at }
}

/// Where a selection is in `layout`, its first end first; `None` when either end's text is gone.
fn span(layout: &LayoutResult, s: &PageSelection) -> Option<((usize, u32), (usize, u32))> {
    let (a, b) = (resolve(layout, s.anchor)?, resolve(layout, s.focus)?);
    Some(if b < a { (b, a) } else { (a, b) })
}

/// The selected bytes of each text a selection covers, in order: those of its ends' texts from and to them, and
/// all of those between that the user can select.
fn ranges<'a>(
    layout: &'a LayoutResult,
    styles: &'a Styles,
    s: &PageSelection,
) -> impl Iterator<Item = (usize, Range<u32>)> + 'a {
    let span = span(layout, s);
    let texts = span.map_or(0..0, |(a, b)| a.0..b.0 + 1);
    texts.filter_map(move |i| {
        let ((a, from), (b, to)) = span?;
        let t = &layout.texts[i];
        let from = if i == a { from } else { 0 };
        let to = if i == b { to } else { t.content.text.len() as u32 };
        (from < to && selectable(styles, t)).then_some((i, from..to))
    })
}

/// `whole`, a highlight, in the pieces that are each in one element, colored as the page's `::selection` rules have
/// it there (`colors`, of each element): appended to `out`, joined where they're alike.
fn piece(
    whole: &Highlight,
    tree: &Tree,
    layout: &LayoutResult,
    colors: &FastMap<NodeId, SelectionColors>,
    out: &mut Vec<Highlight>,
) {
    let from = out.len();
    for (node, range) in elements(whole, tree, layout) {
        let c = colors.get(&node).copied().unwrap_or_default();
        // A field's selection no rule colors is a box of the field's.
        if whole.field && !c.is_set() {
            continue;
        }
        let (color, ink) = if c.is_set() {
            (c.background.unwrap_or(Color::TRANSPARENT), c.ink)
        } else {
            (whole.color, None)
        };
        match out[from..].last_mut() {
            Some(h) if h.range.end == range.start && (h.color, h.ink) == (color, ink) => h.range.end = range.end,
            _ => out.push(Highlight {
                range,
                color,
                ink,
                ..whole.clone()
            }),
        }
    }
}

/// The elements a highlight is in, with the bytes of it in each.
fn elements<'a>(
    h: &Highlight,
    tree: &'a Tree,
    layout: &'a LayoutResult,
) -> impl Iterator<Item = (NodeId, Range<u32>)> + 'a {
    let t = &layout.texts[h.text as usize].content;
    let (from, to) = (h.range.start, h.range.end);
    t.runs.iter().filter_map(move |r| {
        let range = (r.range.start as u32).max(from)..(r.range.end as u32).min(to);
        let node = t.run_styles.get(r.style as usize)?.node;
        // Text in a `::first-line` is selected as the rest of its element's is.
        (!range.is_empty()).then(|| (tree.out_of_line(node), range))
    })
}

/// Works out what the selections highlight in `layout` into `out`, in order of text, and pushes onto `changed`
/// each text whose highlights aren't what they were. Returns whether any changed. `input` is what the page's
/// `::selection` rules are matched with.
pub(crate) fn highlights(
    sel: &Selections,
    input: CascadeInput<'_>,
    layout: &LayoutResult,
    styles: &mut Styles,
    diagnostics: &mut Vec<Diagnostic>,
    out: &mut Vec<Highlight>,
    changed: &mut Vec<usize>,
) -> bool {
    let mut now = Vec::new();
    for (u, s) in sel.users.iter().enumerate() {
        let Some(s) = s else { continue };
        let color = Color::from_hex(COLORS[u]).with_alpha(0.35);
        now.extend(ranges(layout, styles, s).map(|(i, range)| Highlight {
            text: i as u32,
            range,
            color,
            ink: None,
            field: false,
        }));
    }
    now.extend(sel.fields.iter().filter_map(|s| {
        let i = layout.texts.iter().position(|t| t.owner == s.inner)?;
        Some(Highlight {
            text: i as u32,
            range: s.range.clone(),
            color: Color::TRANSPARENT,
            ink: None,
            field: true,
        })
    }));
    if input.index.styles_selections() && !now.is_empty() {
        let mut nodes: Vec<NodeId> = now
            .iter()
            .flat_map(|h| elements(h, input.tree, layout).map(|(n, _)| n))
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        let tree = input.tree;
        let colors = crate::style::selection_colors(input, styles, &nodes, diagnostics);
        let colors = nodes.into_iter().zip(colors).collect();
        let whole = std::mem::take(&mut now);
        for h in &whole {
            piece(h, tree, layout, &colors, &mut now);
        }
    }
    // In order of text, each text's in order of user.
    now.sort_by_key(|h| h.text);
    if now == *out {
        return false;
    }
    let (mut i, mut j) = (0, 0);
    while i < out.len() || j < now.len() {
        let t = match (out.get(i), now.get(j)) {
            (Some(a), Some(b)) => a.text.min(b.text),
            (Some(a), None) => a.text,
            (None, Some(b)) => b.text,
            (None, None) => break,
        };
        let a = out[i..].iter().take_while(|h| h.text == t).count();
        let b = now[j..].iter().take_while(|h| h.text == t).count();
        if out[i..i + a] != now[j..j + b] {
            changed.push(t as usize);
        }
        i += a;
        j += b;
    }
    *out = now;
    true
}

/// The byte of text `t` nearest `(x, y)`, which is in the text's own coordinates: on the nearest line, the
/// boundary of the glyph nearest `x`, or the line's end past its last.
fn byte_at(t: &TextLayout, x: f32, y: f32) -> u32 {
    // Vertical text's lines run down: across them in its paragraph.
    let (x, y) = t.from_page(x, y);
    let p = &t.paragraph;
    // Of text in columns, the nearest column's.
    let lines = t.column_lines(x);
    let Some(line) = lines.iter().find(|l| y < l.top + l.height).or(lines.last()) else {
        return 0;
    };
    let letters = letters(p, line, &t.content.text);
    if let Some(at) = nearest(&letters, x - t.shift(line)).filter(|at| letters.iter().any(|l| l.range.start == *at)) {
        return at as u32;
    }
    let end = line.range.end as u32;
    // A line broken after a space ends before it, as a browser has it.
    let text = &t.content.text;
    let trimmed = text[..(end as usize).min(text.len())]
        .trim_end_matches([' ', '\n'])
        .len() as u32;
    if line.range.start as u32 <= trimmed && end as usize != text.len() {
        trimmed
    } else {
        end
    }
}

/// Where byte `at` of text `t` is, laid out: a line of no width as tall as the text's line there. A place where a line
/// broke is the next line's start, or for the `end` of a selection the end of the one before.
fn mark_at(t: &TextLayout, at: u32, end: bool) -> Option<Rect> {
    let p = &t.paragraph;
    let line = p
        .lines
        .iter()
        .find(|l| (at as usize) < l.range.end + usize::from(end))
        .or(p.lines.last())?;
    let shift = t.shift(line);
    let letters = letters(p, line, &t.content.text);
    // In text of both directions the end of a selection may be drawn away from what follows it.
    let x = letters::end_of(&letters, at as usize)
        .filter(|_| end)
        .or_else(|| caret(&letters, at as usize, usize::MAX))
        .unwrap_or(line.x);
    let r = t.rect_to_page(Rect::new(x + shift, line.top, 0.0, line.height));
    Some(Rect::new(t.rect.x + r.x, t.rect.y + r.y, r.w, r.h))
}

/// Whether `(x, y)`, in text `t`'s own coordinates, is over a line of its glyphs.
fn over_glyphs(t: &TextLayout, x: f32, y: f32) -> bool {
    let (x, y) = t.from_page(x, y);
    let p = &t.paragraph;
    p.lines.iter().any(|line| {
        let shift = t.shift(line);
        let (x0, x1) = p.glyphs[line.glyphs.clone()]
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), g| {
                (a.min(g.x + shift), b.max(g.x + shift + g.advance))
            });
        (line.top..line.top + line.height).contains(&y) && (x0..x1).contains(&x)
    })
}

impl Document {
    /// Whether the page's `::selection` rules color what's selected in the live frame's element `node`.
    pub(crate) fn selection_styled(&mut self, node: NodeId) -> bool {
        let (Some((frame, _)), Some(index)) = (self.current.as_mut(), self.index.as_ref()) else {
            return false;
        };
        if !index.styles_selections() {
            return false;
        }
        let input = CascadeInput {
            tree: &self.tree,
            atoms: &mut self.atoms,
            sheets: &self.sheets,
            index,
            source: self.page,
            viewport: (frame.viewport.width, frame.viewport.height),
            fonts: None,
        };
        let colors = crate::style::selection_colors(input, &mut frame.styles, &[node], &mut frame.diagnostics);
        colors[0].is_set()
    }

    /// Text `t`'s box on the page, scrolled where its scroll containers are, as [`Document::element_rect`] has
    /// boxes.
    fn text_rect(&self, t: &TextLayout) -> Rect {
        let mut rect = t.rect;
        for a in std::iter::once(t.owner).chain(self.tree.ancestors(t.owner)) {
            let (sx, sy) = self.media.scroll_offset(a);
            rect.x -= sx;
            rect.y -= sy;
        }
        rect
    }

    /// The selectable text nearest page point `(x, y)` and the byte in it there: of the texts on the line the
    /// point is on (or else the nearest line), the nearest across. With `within`, only a text in that element.
    fn text_point_at(&self, x: f32, y: f32, within: Option<NodeId>) -> Option<(usize, u32)> {
        let (frame, _) = self.current.as_ref()?;
        let mut best: Option<((f32, f32), usize, Rect)> = None;
        for (i, t) in frame.layout.texts.iter().enumerate() {
            if !selectable(&frame.styles, t) {
                continue;
            }
            if within.is_some_and(|w| t.owner != w && !self.tree.is_inside(t.owner, w)) {
                continue;
            }
            let r = self.text_rect(t);
            let away = |p: f32, start: f32, len: f32| (start - p).max(p - (start + len)).max(0.0);
            let d = (away(y, r.y, r.h), away(x, r.x, r.w));
            // Later texts are drawn over earlier ones: they win a tie.
            if best.is_none_or(|(b, ..)| d <= b) {
                best = Some((d, i, r));
            }
        }
        let (_, i, r) = best?;
        let t = &frame.layout.texts[i];
        Some((i, byte_at(t, x - r.x, y - r.y)))
    }

    /// Starts `user`'s selection at page point `(x, y)`, on the selectable text nearest it in `origin`, what
    /// their pointer went down on: there (`clicks` 1), on the word there (2), or on the whole text (3). Returns
    /// whether it started one: `origin` is selectable.
    pub(crate) fn start_page_selection(&mut self, user: User, origin: NodeId, x: f32, y: f32, clicks: u8) -> bool {
        let selectable = self
            .current
            .as_ref()
            .and_then(|(f, _)| f.styles.get(origin))
            .is_some_and(|s| s.user_select == UserSelect::Text);
        let at = if selectable {
            self.text_point_at(x, y, Some(self.text_scope(origin)))
        } else {
            None
        };
        let Some((i, at)) = at else {
            self.selections.set(user, None);
            return false;
        };
        let (frame, _) = self.current.as_ref().expect("a frame");
        let text = &frame.layout.texts[i].content.text;
        let (from, to) = match clicks {
            1 => (at, at),
            2 => {
                let word = word_at(text, at as usize);
                (word.start as u32, word.end as u32)
            }
            _ => (0, text.len() as u32),
        };
        let s = PageSelection {
            anchor: point(&frame.layout, i, from),
            focus: point(&frame.layout, i, to),
        };
        self.selections.set(user, Some(s));
        true
    }

    /// The element whose text a press on `node` selects in: the block it's in, the nearest box with text of its
    /// own (or `node`'s own parent chain's top, the page).
    fn text_scope(&self, node: NodeId) -> NodeId {
        let Some((frame, _)) = self.current.as_ref() else {
            return node;
        };
        let owns = |n: NodeId| {
            frame
                .layout
                .texts
                .iter()
                .any(|t| t.owner == n || self.tree.is_inside(t.owner, n))
        };
        std::iter::once(node)
            .chain(self.tree.ancestors(node))
            .find(|&n| frame.layout.box_of(n).is_some() && owns(n))
            .unwrap_or(node)
    }

    /// Drags `user`'s selection's end to the selectable text nearest page point `(x, y)`: in the element there
    /// with text of its own ([`Document::text_scope`]) when it has some to select, so a pointer in the gap
    /// between a column's paragraphs stays in the column rather than jumping to a sidebar's text beside the gap.
    /// Returns whether it moved.
    pub(crate) fn drag_page_selection(&mut self, user: User, x: f32, y: f32) -> bool {
        let Some(s) = self.selections.users[user.index()] else {
            return false;
        };
        let within = self.hit_test(x, y).map(|n| self.text_scope(n));
        let near = within.and_then(|w| self.text_point_at(x, y, Some(w)));
        let Some((i, at)) = near.or_else(|| self.text_point_at(x, y, None)) else {
            return false;
        };
        let (frame, _) = self.current.as_ref().expect("a frame");
        let focus = point(&frame.layout, i, at);
        self.selections.set(user, Some(PageSelection { focus, ..s }))
    }

    /// Runs `user`'s selection from `word`, which a finger selected first, to the word at page point `(x, y)`.
    pub(crate) fn drag_page_words(&mut self, user: User, word: PageSelection, x: f32, y: f32) {
        self.selections.set(user, Some(word));
        self.drag_page_selection(user, x, y);
        let (Some(s), Some((frame, _))) = (self.selections.of(user), self.current.as_ref()) else {
            return;
        };
        let layout = &frame.layout;
        let (Some((from, to)), Some((i, at))) = (span(layout, &word), resolve(layout, s.focus)) else {
            return;
        };
        let there = word_at(&layout.texts[i].content.text, at as usize);
        let s = if (i, at) < from {
            PageSelection {
                anchor: point(layout, to.0, to.1),
                focus: point(layout, i, there.start as u32),
            }
        } else if (i, at) > to {
            PageSelection {
                anchor: point(layout, from.0, from.1),
                focus: point(layout, i, there.end as u32),
            }
        } else {
            word
        };
        self.selections.set(user, Some(s));
    }

    /// Makes the end of `user`'s selection (or its start) the one that moves as it's dragged on.
    pub(crate) fn turn_page_selection(&mut self, user: User, end: bool) {
        let (Some(s), Some((frame, _))) = (self.selections.of(user), self.current.as_ref()) else {
            return;
        };
        let Some((a, b)) = span(&frame.layout, &s) else { return };
        let (a, b) = (point(&frame.layout, a.0, a.1), point(&frame.layout, b.0, b.1));
        let (anchor, focus) = if end { (a, b) } else { (b, a) };
        self.selections.set(user, Some(PageSelection { anchor, focus }));
    }

    /// Where the ends of `user`'s selection are drawn on the page, first the start (see [`mark_at`]), and the elements
    /// their text flows in.
    pub(crate) fn page_selection_ends(&self, user: User) -> Option<([Rect; 2], [NodeId; 2])> {
        let s = self.selections.of(user)?;
        let layout = &self.current.as_ref()?.0.layout;
        let (a, b) = span(layout, &s)?;
        let mark = |(i, at): (usize, u32), end| {
            let t = &layout.texts[i];
            let mut r = mark_at(t, at, end)?;
            let (sx, sy) = self.media.scroll_offset(t.owner);
            (r.x, r.y) = (r.x - sx, r.y - sy);
            self.drawn_from(t.owner, r)
        };
        let owners = [layout.texts[a.0].owner, layout.texts[b.0].owner];
        Some(([mark(a, false)?, mark(b, true)?], owners))
    }

    /// Whether page point `(x, y)` is on text `user` has selected.
    pub(crate) fn over_page_selection(&self, user: User, x: f32, y: f32) -> bool {
        let (Some(s), Some((frame, _))) = (self.selections.of(user), self.current.as_ref()) else {
            return false;
        };
        let Some((i, at)) = self.text_point_at(x, y, None) else {
            return false;
        };
        let t = &frame.layout.texts[i];
        let r = self.text_rect(t);
        over_glyphs(t, x - r.x, y - r.y)
            && ranges(&frame.layout, &frame.styles, &s).any(|(k, r)| k == i && (r.start..=r.end).contains(&at))
    }

    /// The selection of all the text on the page that can be selected; `None` when there's none.
    pub(crate) fn whole_page_selection(&self) -> Option<PageSelection> {
        let (frame, _) = self.current.as_ref()?;
        let texts = &frame.layout.texts;
        let first = texts.iter().position(|t| selectable(&frame.styles, t))?;
        let last = texts.iter().rposition(|t| selectable(&frame.styles, t))?;
        Some(PageSelection {
            anchor: point(&frame.layout, first, 0),
            focus: point(&frame.layout, last, texts[last].content.text.len() as u32),
        })
    }

    /// Selects all the text on the page `user` can select. Returns whether there's any.
    pub(crate) fn select_page(&mut self, user: User) -> bool {
        let Some(s) = self.whole_page_selection() else {
            return false;
        };
        self.selections.set(user, Some(s));
        self.selections.whole[user.index()] = self.current.as_ref().is_some_and(|(f, _)| f.styles.skipping);
        true
    }

    /// Selects the whole page again for whoever did while some of it was left out, now that it's laid out. Returns
    /// whether that's more than was selected.
    pub(crate) fn select_whole(&mut self) -> bool {
        let Some(s) = self.whole_page_selection() else {
            return false;
        };
        let whole = std::mem::take(&mut self.selections.whole);
        let each = User::ALL.into_iter().filter(|u| whole[u.index()]);
        each.fold(false, |more, user| self.selections.set(user, Some(s)) | more)
    }

    /// The text `user` has selected on the page, outside text fields: what they can select of it, each text
    /// that flows in a block of its own on a line of its own. `None` when they've selected nothing.
    pub fn page_selection(&self, user: User) -> Option<String> {
        let s = self.selections.users[user.index()]?;
        let (frame, _) = self.current.as_ref()?;
        let styles = &frame.styles;
        let mut out = String::new();
        let mut goes_on = true;
        for (i, range) in ranges(&frame.layout, styles, &s) {
            let t = &frame.layout.texts[i];
            if !goes_on {
                out.push('\n');
            }
            goes_on = self.starts_next(t.owner);
            for run in t.content.runs.iter() {
                let Some(style) = t.content.run_styles.get(run.style as usize) else {
                    continue;
                };
                if !styles.get(style.node).is_some_and(selectable_style) {
                    continue;
                }
                let from = (run.range.start as u32).max(range.start) as usize;
                let to = (run.range.end as u32).min(range.end) as usize;
                if from < to {
                    out.push_str(&t.content.text[from..to]);
                }
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// Whether the text in box `owner` goes on in the next text laid out: it's a floated `::first-letter`.
    fn starts_next(&self, owner: NodeId) -> bool {
        self.tree.first_letter(owner).is_some()
    }

    /// Whether `user`'s pointer is over text they can select in `node`, the element it hovers.
    pub(crate) fn over_selectable_text(&self, user: User, node: NodeId) -> bool {
        self.users[user.index()]
            .pointer
            .is_some_and(|at| self.selectable_text_at(node, at))
    }

    /// Whether page point `(x, y)` is on text flowing in `node` that can be selected.
    pub(crate) fn selectable_text_at(&self, node: NodeId, (x, y): (f32, f32)) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        if !frame.styles.get(node).is_some_and(selectable_style) {
            return false;
        }
        // The text an inline element is in flows in the box it's in.
        let Some(owner) = std::iter::once(node)
            .chain(self.tree.ancestors(node))
            .find(|&n| frame.layout.box_of(n).is_some())
        else {
            return false;
        };
        frame.layout.texts.iter().filter(|t| t.owner == owner).any(|t| {
            let r = self.text_rect(t);
            over_glyphs(t, x - r.x, y - r.y)
        })
    }

    /// Whether `user` has a selection on the page, even an empty one (a press on text, not dragged yet).
    pub(crate) fn has_page_selection(&self, user: User) -> bool {
        self.selections.users[user.index()].is_some()
    }

    /// Ends `user`'s drag selecting on the page: a selection of nothing (a click) is taken away. Returns whether
    /// they selected something.
    pub(crate) fn settle_page_selection(&mut self, user: User) -> bool {
        let Some(s) = self.selections.users[user.index()] else {
            return false;
        };
        let empty = self
            .current
            .as_ref()
            .and_then(|(f, _)| span(&f.layout, &s))
            .is_none_or(|(a, b)| a == b);
        if empty {
            self.selections.set(user, None);
        }
        !empty
    }

    /// Takes away `user`'s selection on the page. Returns whether they had one.
    pub fn clear_page_selection(&mut self, user: User) -> bool {
        self.selections.set(user, None)
    }

    /// Copies `user`'s selection on the page to [`Document::copied`]. Returns the element its first text flows in,
    /// or `None` when they've selected nothing.
    pub(crate) fn copy_page_selection(&mut self, user: User) -> Option<NodeId> {
        let text = self.page_selection(user)?;
        let s = self.selections.users[user.index()]?;
        let (frame, _) = self.current.as_ref()?;
        let ((first, _), _) = span(&frame.layout, &s)?;
        let owner = frame.layout.texts[first].owner;
        self.input.copied = text;
        self.send_copied();
        Some(owner)
    }
}

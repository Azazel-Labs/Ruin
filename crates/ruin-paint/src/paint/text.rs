//! Drawing text: glyph runs, decorations, shadows, highlights, and text moved or recolored in place.

use super::*;
use crate::layout::Upright;
use crate::style::computed::FontStyle;
use crate::text::{RunSpacing, Standing};

/// The shear of synthetic italics.
pub(crate) const ITALIC_SKEW: f32 = 0.2;

/// Draws text `t`, laid out again with nothing restyled, in place in `list`, as [`Builder::text`] and the edit
/// Moves text `t`'s glyph runs in `list` to where it is now, from `b`'s origin, when it's the paragraph it was,
/// drawn as glyph runs alone, as [`Builder::moved_text`] takes it into a new list. Pushes the commands that changed
/// to `changed`; returns false, changing nothing, when it isn't drawn so.
pub(crate) fn moved_text_in_place(
    b: &Builder<'_>,
    index: &PaintIndex,
    list: &mut DisplayList,
    t: usize,
    changed: &mut Vec<Range<usize>>,
) -> bool {
    let (styles, text) = (b.styles, &b.layout.texts[t]);
    let key = TextKey::of(text);
    let (Some(range), Some(runs)) = (index.text_cmds(t), index.run_ranges.get(t).cloned()) else {
        return false;
    };
    // A line of nothing but a button draws nothing, wherever it is.
    if range.is_empty()
        && let Some(&[TextRun::Boxes(was)]) = index.text_runs.get(runs.start as usize..runs.end as usize)
        && b.lone_box(text) == Some(was)
    {
        return true;
    }
    if key.paragraph == 0
        || text.content.has_boxes()
        || b.animated_stroke(text)
        || index.keys.get(t) != Some(&key)
        || runs == STALE_RUNS
        || runs.end as usize > index.text_runs.len()
        || range.end > list.cmds.len()
        || b.cut_limit(text).is_some()
        || b.text_fades(text)
        || text
            .content
            .spans
            .iter()
            .any(|s| !s.range.is_empty() && styles.get(s.node).is_some_and(span_decorated))
        || text.nodes().any(|n| styles.get(n).is_some_and(adorned))
        || !list.cmds[range.clone()].iter().all(|c| matches!(c, Cmd::Glyphs { .. }))
    {
        return false;
    }
    let runs = &index.text_runs[runs.start as usize..runs.end as usize];
    let mut drawn = 0;
    for r in runs {
        match *r {
            TextRun::Cut
            | TextRun::Fragment { .. }
            | TextRun::Area(_)
            | TextRun::TextShadow { .. }
            | TextRun::TextStroke { .. }
            | TextRun::Fade { .. } => {
                return false;
            }
            TextRun::Span(_) | TextRun::Boxes(_) => {}
            TextRun::Glyphs { drawn: was, style, .. } => {
                let now = text.node_of(style).and_then(|n| styles.get(n));
                if now.map(drawn_in) != Some(was) {
                    return false;
                }
                drawn += usize::from(was);
            }
        }
    }
    if drawn != range.len() {
        return false;
    }
    let local = [text.rect.x - b.origin.0, text.rect.y - b.origin.1];
    let mut at = range.start;
    for r in runs {
        let &TextRun::Glyphs { drawn: true, style, .. } = r else {
            continue;
        };
        let run = &text.content.run_styles[style as usize];
        let Some(s) = styles.get(run.of(text)) else { continue };
        let now = (
            s.text_color(),
            if run.synthetic_italic { ITALIC_SKEW } else { 0.0 },
            local,
        );
        if let Cmd::Glyphs {
            color, skew, origin, ..
        } = &mut list.cmds[at]
            && (*color, *skew, *origin) != now
        {
            (*color, *skew, *origin) = now;
            changed.push(at..at + 1);
        }
        at += 1;
    }
    true
}

/// [`patch_with`] makes of it would, when it was drawn as one glyph run and is laid out as one again, in the same
/// style, on one line with nothing cut: every other command it could draw depends on its style alone. Pushes its
/// command to `changed` if it changed; returns false, changing nothing, when the text isn't drawn so.
pub(crate) fn lane_text(
    engine: &TextEngine,
    layout: &LayoutResult,
    index: &mut PaintIndex,
    list: &mut DisplayList,
    t: usize,
    origins: &mut Origins,
    changed: &mut Vec<Range<usize>>,
) -> bool {
    let (Some(range), Some(&(space, cut)), Some(runs)) =
        (index.text_cmds(t), index.text_space.get(t), index.run_ranges.get(t))
    else {
        return false;
    };
    let style = match index.text_runs.get(runs.start as usize) {
        Some(&TextRun::Glyphs { drawn: true, style, .. }) if runs.len() == 1 && !cut && range.len() == 1 => style,
        _ => return false,
    };
    let text = &layout.texts[t];
    let (content, p) = (&*text.content, &*text.paragraph);
    let Some(first) = p.glyphs.first() else { return false };
    // An inline box's glyph isn't drawn (see `Builder::push_glyphs`): a text holding one is drawn afresh.
    if !content.spans.is_empty()
        || content.has_boxes()
        || p.lines.len() > 1
        || first.style != style
        || !p.one_style
            && p.glyphs[1..]
                .iter()
                .any(|g| g.font != first.font || g.size != first.size || g.style != style)
    {
        return false;
    }
    let at = range.start;
    let DisplayList { cmds, glyphs: all, .. } = list;
    let Some(Cmd::Glyphs {
        font,
        size,
        origin,
        glyphs,
        ..
    }) = cmds.get_mut(at)
    else {
        return false;
    };
    let o = origins.of(layout, space);
    let now = [text.rect.x - o.0, text.rect.y - o.1];
    let shift = p.lines.first().map_or(0.0, |l| text.shift(l));
    let place = |g: &crate::text::Glyph| GlyphPos {
        glyph: g.glyph,
        x: g.x + shift,
        y: g.y,
    };
    let (drawn, scale) = engine.drawn(first.font);
    let drawn = (drawn, first.size * scale);
    let mut same = (*font, *size) == drawn && *origin == now;
    // The glyphs past the run's end that are its room, in no run (and so counted dead).
    let n = p.glyphs.len();
    let room = match index.glyph_room.get(t) {
        Some(&end) if end > glyphs.end => end,
        _ => glyphs.end,
    };
    if glyphs.len() == n {
        // Written whether or not it's the same, without a branch on each: most change when any do.
        for (old, g) in all[glyphs.range()].iter_mut().zip(&p.glyphs) {
            let new = place(g);
            same &= *old == new;
            *old = new;
        }
    } else if (room - glyphs.start) as usize >= n {
        // More or fewer, in its room: what it no longer draws is dead, what it draws again isn't.
        index.dead = (index.dead + glyphs.len()).saturating_sub(n);
        let start = glyphs.start as usize;
        for (old, g) in all[start..start + n].iter_mut().zip(&p.glyphs) {
            *old = place(g);
        }
        glyphs.end = glyphs.start + n as u32;
        if let Some(r) = index.glyph_room.get_mut(t) {
            *r = room;
        }
        same = false;
    } else {
        // Moved to the end of the list with room to grow by half again: its room before is all dead now, and
        // its room after.
        let spare = (n / 2).max(2);
        index.dead += (room - glyphs.start) as usize + spare;
        let start = all.len() as u32;
        all.extend(p.glyphs.iter().map(place));
        all.resize(all.len() + spare, GlyphPos::default());
        *glyphs = GlyphRun {
            start,
            end: start + n as u32,
        };
        if let Some(r) = index.glyph_room.get_mut(t) {
            *r = all.len() as u32;
        }
        same = false;
    }
    // Drawn now from a layout its key may not say, as [`patch_with`] has it.
    index.keys[t] = NO_KEY;
    if !same {
        (*font, *size, *origin) = (drawn.0, drawn.1, now);
        changed.push(at..at + 1);
    }
    true
}

/// Adds `glyphs` to the end of `to`, as a run.
pub(crate) fn append_run(to: &mut Vec<GlyphPos>, glyphs: &[GlyphPos]) -> GlyphRun {
    let start = to.len() as u32;
    to.extend_from_slice(glyphs);
    GlyphRun {
        start,
        end: to.len() as u32,
    }
}

/// Recolors a text whose commands are `cmds` from what it drew from, `runs`, when its color is all that changed:
/// each run is drawn or not as it was, and no inline element draws a background or border, or fades (`faded`),
/// now or did before. Pushes each run's command and color to `out`; returns false, pushing nothing, otherwise.
pub(crate) fn recolor_runs(
    styles: &Styles,
    runs: &[TextRun],
    cmds: Range<usize>,
    faded: impl Fn(NodeId) -> bool,
    out: &mut Vec<(usize, Color)>,
) -> bool {
    let mark = out.len();
    let mut at = cmds.start;
    for &run in runs {
        match run {
            TextRun::Cut
            | TextRun::Fragment { .. }
            | TextRun::Area(_)
            | TextRun::TextShadow { .. }
            | TextRun::TextStroke { .. }
            | TextRun::Fade { .. } => {
                out.truncate(mark);
                return false;
            }
            TextRun::Span(node) => {
                if styles.get(node).is_some_and(span_decorated) || faded(node) {
                    out.truncate(mark);
                    return false;
                }
            }
            TextRun::Boxes(node) => {
                if styles.get(node).is_some_and(adorned) {
                    out.truncate(mark);
                    return false;
                }
            }
            TextRun::Glyphs { node, drawn, .. } => {
                let style = styles.get(node).filter(|s| drawn_in(s));
                if style.is_some() != drawn || styles.get(node).is_some_and(adorned) {
                    out.truncate(mark);
                    return false;
                }
                if let Some(style) = style {
                    out.push((at, style.text_color()));
                    at += 1;
                }
            }
        }
    }
    // Every command is a run: none was a decoration.
    if at != cmds.end {
        out.truncate(mark);
        return false;
    }
    true
}

/// Whether text in this style has decoration lines drawn through it.
pub(crate) fn decorated(style: &ComputedStyle) -> bool {
    !style.decorations.is_none()
}

/// Whether text in this style draws more than its glyphs: decoration lines or shadows (which only drawing it
/// again makes).
pub(crate) fn adorned(style: &ComputedStyle) -> bool {
    decorated(style) || !style.text_shadow.is_empty() || style.text_stroke_width > 0.0 || text_decor::emphasized(style)
}

/// Whether text in this style is drawn: visible, and not transparent.
pub(crate) fn drawn_in(style: &ComputedStyle) -> bool {
    style.visibility == Visibility::Visible && (!style.text_color().is_transparent() || style.text_stroke_width > 0.0)
}

/// The font metrics (as fractions of the font size) and edges an inline element's line fragments are measured
/// with.
pub(crate) struct SpanEdges {
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
    /// Padding plus border, top, right, bottom, left.
    pub(crate) outer: [f32; 4],
    pub(crate) border: [f32; 4],
}

/// A stretch of a line of text that's an inline element's: see [`span_fragments`].
pub(crate) struct SpanFragment {
    /// Out to its border edge.
    pub(crate) shape: RRect,
    pub(crate) border: [f32; 4],
    pub(crate) padding: [f32; 4],
    /// Whether the element's left and right edges are its own.
    pub(crate) left: bool,
    pub(crate) right: bool,
    /// The paragraph's glyphs from its first to its last.
    pub(crate) glyphs: Range<usize>,
}

/// The fragments of the inline element of span `span` on `line` of text `t`, which starts at `at`, from the left: around its glyphs there, as
/// tall as its font, out to its border edge and rounded by its radii. Broken over lines, it's sliced: its start edge
/// (padding, border and rounded corners) is only on the line it starts on, its end edge only on the line it ends on.
/// There's one, unless text around it goes between its letters (bidirectional text does): then its left edge is only on
/// the first and its right only on the last. None if it has no glyphs on that line.
pub(crate) fn span_fragments<'a>(
    t: &'a TextLayout,
    at: (f32, f32),
    line: &'a Line,
    span: usize,
    style: &'a ComputedStyle,
    ctx: &'a LengthCtx,
    edges: &'a SpanEdges,
) -> impl Iterator<Item = SpanFragment> + 'a {
    let glyphs = &t.paragraph.glyphs[line.glyphs.clone()];
    let shift = t.shift(line);
    let (dx, dy) = t.moved_span(span);
    // One with a block in it has text before the block and after it.
    let [before, after] = t.content.cut(span);
    let span = &t.content.spans[span];
    let starts = !before && line.range.contains(&span.range.start);
    let ends = !after && span.range.end > 0 && line.range.contains(&(span.range.end - 1));
    let (starts, ends) = if style.direction == crate::style::computed::TextDirection::Rtl {
        (ends, starts)
    } else {
        (starts, ends)
    };
    let mut pieces = crate::text::pieces(glyphs, &span.range).peekable();
    let mut first = true;
    // Spaces a line ends with aren't there, unless they're preserved.
    let written = match style.white_space.collapse {
        WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks => {
            let text = &t.content.text[line.range.clone()];
            line.range.start
                + text
                    .trim_end_matches(|c| c == ' ' || crate::layout::is_control(c))
                    .len()
        }
        _ => line.range.end,
    };
    std::iter::from_fn(move || {
        loop {
            let piece = pieces.next()?;
            let left = starts && std::mem::take(&mut first);
            let right = ends && pieces.peek().is_none();
            let mut x0 = f32::INFINITY;
            let mut x1 = f32::NEG_INFINITY;
            for g in &glyphs[piece.clone()] {
                if (g.cluster as usize) < written && span.range.contains(&(g.cluster as usize)) {
                    let x = g.x + shift - t.moved(g.cluster as usize).0 + dx;
                    x0 = x0.min(x);
                    x1 = x1.max(x + g.advance);
                }
            }
            // Letters set closer than they're wide.
            if x0 >= x1 {
                continue;
            }
            let mut border = edges.border;
            let mut padding = [0, 1, 2, 3].map(|s| edges.outer[s] - edges.border[s]);
            let mut outer = edges.outer;
            for (side, kept) in [(3, left), (1, right)] {
                if !kept {
                    (outer[side], border[side], padding[side]) = (0.0, 0.0, 0.0);
                }
            }
            let rect = Rect::new(
                at.0 + x0 - outer[3],
                at.1 + line.baseline + dy - edges.ascent * style.font_size - outer[0],
                x1 - x0 + outer[1] + outer[3],
                (edges.ascent + edges.descent) * style.font_size + outer[0] + outer[2],
            );
            // Top-left, top-right, bottom-right, bottom-left.
            let mut r = radii(style, rect, ctx);
            for (corner, kept) in [left, right, right, left].into_iter().enumerate() {
                if !kept {
                    r[corner] = 0.0;
                }
            }
            return Some(SpanFragment {
                shape: RRect::new(rect, r),
                border,
                padding,
                left,
                right,
                glyphs: line.glyphs.start + piece.start..line.glyphs.start + piece.end,
            });
        }
    })
}

/// `glyphs` of text `t` by their lines and by what moves them off those (see [`TextLayout::moved`]): each line, by its
/// place too, and those of its glyphs that go together, all of them in most text.
pub(crate) fn moved_apart(
    t: &TextLayout,
    glyphs: Range<usize>,
) -> impl Iterator<Item = (usize, &Line, Range<usize>)> + '_ {
    let p = &t.paragraph;
    let mut lines = p.lines.iter().enumerate();
    let mut rest = 0..0;
    let mut on = None;
    std::iter::from_fn(move || {
        while rest.is_empty() {
            let (n, line) = lines.next()?;
            rest = line.glyphs.start.max(glyphs.start)..line.glyphs.end.min(glyphs.end);
            on = Some((n, line));
        }
        let (n, line) = on?;
        let mut end = rest.end;
        if t.is_moved() {
            let by = |k: usize| t.moved(p.glyphs[k].cluster as usize);
            let first = by(rest.start);
            end = rest.clone().find(|&k| by(k) != first).unwrap_or(end);
        }
        let start = std::mem::replace(&mut rest.start, end);
        Some((n, line, start..end))
    })
}

/// Whether an inline element draws a background, border or outline around its text.
pub(crate) fn span_decorated(style: &ComputedStyle) -> bool {
    let decorated = !style.background_color.resolve(style.color).is_transparent()
        || style.background_image.is_some()
        || !style.box_shadow.is_empty()
        || style.border_style.iter().any(|&s| s != BorderStyle::None)
        || style.outline_style != BorderStyle::None
        || style.border_image.as_deref().is_some_and(|b| b.shows());
    decorated && style.visibility == Visibility::Visible
}

/// A paragraph's glyph runs, as `(start, end)` glyph indices: consecutive glyphs of one font, size and style.
pub(crate) fn glyph_runs(p: &Paragraph) -> impl Iterator<Item = (usize, usize)> + '_ {
    runs_in(p, 0..p.glyphs.len())
}

/// [`glyph_runs`] of these glyphs alone, or of all of them.
pub(crate) fn glyph_runs_of<'a>(
    p: &'a Paragraph,
    glyphs: Option<&'a [Range<usize>]>,
) -> impl Iterator<Item = (usize, usize)> + 'a {
    let whole = glyphs.is_none().then_some(0..p.glyphs.len());
    let ranges = whole.into_iter().chain(glyphs.unwrap_or_default().iter().cloned());
    ranges.flat_map(|r| runs_in(p, r))
}

fn runs_in(p: &Paragraph, range: Range<usize>) -> impl Iterator<Item = (usize, usize)> + '_ {
    let glyphs = &p.glyphs[..range.end];
    let mut i = range.start;
    std::iter::from_fn(move || {
        let first = glyphs.get(i)?;
        let j = glyphs[i + 1..]
            .iter()
            .position(|g| g.font != first.font || g.size != first.size || g.style != first.style)
            .map_or(glyphs.len(), |k| i + 1 + k);
        let run = (i, j);
        i = j;
        Some(run)
    })
}

/// Whether `line`, moved right by `shift`, runs past the end of a box from one of `limits` to the other: its left in a
/// box that ends there (`rtl`).
fn past(line: &Line, shift: f32, [left, right]: [f32; 2], rtl: bool) -> bool {
    if rtl {
        line.x + shift < left - 0.01
    } else {
        line.x + shift + line.width > right + 0.01
    }
}

impl<'a> Builder<'a> {
    pub(crate) fn text(&mut self, i: usize) {
        if !self.plainly_texted(i) {
            self.wholly_texted(i);
        }
    }

    /// Draws text `i`, whatever its styles and the host do to it.
    #[inline(never)]
    fn wholly_texted(&mut self, i: usize) {
        let layout = self.layout;
        let t = &layout.texts[i];
        let start = self.cmds.len();
        self.text_runs.clear();
        if t.turn().is_some() {
            self.boxes = t.content.has_boxes();
            self.vertical_text(i, t, start);
            self.boxes = false;
        } else if let Some(node) = self.lone_box(t).filter(|_| self.highlights(i).is_empty()) {
            self.text_runs.push(TextRun::Boxes(node));
        } else if !self.moved_text(i, t) {
            self.boxes = t.content.has_boxes();
            self.text_cmds(i, t, start);
            self.boxes = false;
        }
        let cut = self.index.is_some() && self.may_cut(t);
        self.index_text(i, t, start, cut);
    }

    /// Notes in the index what text `i` drew, from command `start` on and in `text_runs`, and whether its lines may
    /// be `cut` for an ellipsis.
    pub(crate) fn index_text(&mut self, i: usize, t: &TextLayout, start: usize, cut: bool) {
        let end = self.cmds.len();
        if let Some(index) = &mut self.index {
            index.texts[i] = narrow(start..end);
            index.drawn_texts.push(i as u32);
            index.text_units[i] = self.unit;
            index.text_space[i] = (self.space, cut);
            index.keys[i] = TextKey::of(t);
            let from = index.text_runs.len() as u32;
            index.text_runs.append(&mut self.text_runs);
            index.run_ranges[i] = from..index.text_runs.len() as u32;
            let nodes = t.nodes().chain(t.content.spans.iter().map(|s| s.node));
            index.node_texts.extend(nodes.map(|node| (node, i as u32)));
        }
    }

    /// The element whose text `t` is, when that's nothing but an inline box, which draws itself, such as a button alone
    /// on its line: then the text draws nothing, unless it's selected.
    fn lone_box(&self, t: &TextLayout) -> Option<NodeId> {
        let ([run], [style]) = (&t.content.runs[..], &t.content.run_styles[..]) else {
            return None;
        };
        let node = style.of(t);
        (run.inline_box.is_some()
            && t.content.spans.is_empty()
            && t.turn().is_none()
            && !self.styles.get(node).is_some_and(adorned)
            && !self.animated_stroke(t)
            && self.cut_limit(t).is_none())
        .then_some(node)
    }

    /// Draws vertical text `t` (text `i`): drawn as text across is, through its turn onto the page, but for its
    /// upright glyphs, drawn on the page after it, each run of them squeezed as it is. Its first command is `first_cmd`.
    fn vertical_text(&mut self, i: usize, t: &TextLayout, first_cmd: usize) {
        let Some([a, b, c, d, e, f]) = t.turn() else {
            return;
        };
        let (ox, oy) = self.text_at(t);
        // From the paragraph's place where it's drawn, `(ox, oy)` on, to the page.
        let (e, f) = (ox + e - (a * ox + c * oy), oy + f - (b * ox + d * oy));
        // Drawn again whenever it changes, rather than recolored or moved.
        self.text_runs.push(TextRun::Cut);
        self.cmds.push(Cmd::PushTransform([a, b, c, d, e, f]));
        self.text_cmds(i, t, first_cmd);
        self.cmds.push(Cmd::PopTransform);
        let p = &t.paragraph;
        let inks = text_highlight::Inks::new(self.highlights(i));
        // Those a cut line keeps, and its ellipsis.
        let cuts = std::mem::take(&mut self.cuts);
        let kept: Vec<Upright>;
        let upright = if cuts.is_empty() {
            &t.upright[..]
        } else {
            let hidden = |u: &&Upright| cuts.iter().any(|c| c.hidden.contains(&(u.glyph as usize)));
            kept = t.upright.iter().filter(|u| !hidden(u)).copied().collect();
            &kept[..]
        };
        for c in &cuts {
            let (Some((x, y)), Some(e), Some(style)) =
                (c.upright, c.ellipsis.glyphs.first(), self.run_style(t, c.style))
            else {
                continue;
            };
            let skew = self.skew(t, c.style);
            let place = GlyphPos { glyph: e.glyph, x, y };
            self.push_glyphs(
                e.font,
                e.size,
                style.text_color(),
                [skew, 0.0],
                [ox, oy],
                [place].into_iter(),
            );
        }
        self.cuts = cuts;
        let mut k = 0;
        while k < upright.len() {
            let u = upright[k];
            let g = p.glyphs[u.glyph as usize];
            let ink = inks.at(g.cluster);
            let same = upright[k..]
                .iter()
                .take_while(|v| {
                    let h = p.glyphs[v.glyph as usize];
                    (h.font, h.size, h.style, v.scale) == (g.font, g.size, g.style, u.scale)
                        && inks.at(h.cluster) == ink
                })
                .count();
            let run = &upright[k..k + same];
            k += same;
            let Some(style) = self.run_style(t, g.style) else {
                continue;
            };
            let skew = self.skew(t, g.style);
            // Combined text is squeezed across alone, about where the text is drawn.
            let squeezed = u.scale != 1.0;
            if squeezed {
                let by = u.scale;
                self.cmds
                    .push(Cmd::PushTransform([by, 0.0, 0.0, 1.0, ox * (1.0 - by), 0.0]));
            }
            let positions = run.iter().map(|v| GlyphPos {
                glyph: p.glyphs[v.glyph as usize].glyph,
                x: v.x / v.scale,
                y: v.y,
            });
            self.push_glyphs(
                g.font,
                g.size,
                ink.unwrap_or(style.text_color()),
                [skew, 0.0],
                [ox, oy],
                positions,
            );
            if squeezed {
                self.cmds.push(Cmd::PopTransform);
            }
        }
        if self.vertical_typography(t) {
            self.emphasis_marks(t, true);
        }
    }

    /// The highlights of text `i`.
    pub(crate) fn highlights(&self, i: usize) -> &'a [Highlight] {
        let all = &self.media.highlights[..];
        let from = all.partition_point(|h| (h.text as usize) < i);
        let to = from + all[from..].iter().take_while(|h| h.text as usize == i).count();
        &all[from..to]
    }

    /// Draws text `i`, laid out as `t`, whose first command, which its runs' places are told from, is `first_cmd`.
    pub(crate) fn text_cmds(&mut self, i: usize, t: &TextLayout, first_cmd: usize) {
        let (ox, oy) = self.text_at(t);
        let p = &t.paragraph;
        // What inline elements draw is faded by those that fade, and by those around them.
        let mut fades = self.fades_of(t);

        let lit = self.highlights(i);
        // Marked text's background is drawn between the elements' and the glyphs, so it's drawn in one part.
        let parts = if lit.is_empty() { self.text_parts(t) } else { Vec::new() };

        // Inline elements' backgrounds and borders, one fragment per line they touch.
        for (k, span) in t.content.spans.iter().enumerate() {
            if span.range.is_empty() {
                continue;
            }
            self.text_runs.push(TextRun::Span(span.node));
            if parts.is_empty() {
                self.fragments(i, t, k, None, first_cmd, &mut fades);
            }
        }
        if !parts.is_empty() {
            // Drawn again whenever it changes, rather than recolored or moved.
            self.text_runs.push(TextRun::Cut);
        }

        // Marked text, over the inline backgrounds and under the glyphs.
        self.fade_to(t, &mut fades, None, first_cmd);
        if !lit.is_empty() {
            // Drawn again whenever it changes, rather than recolored or moved.
            self.text_runs.push(TextRun::Cut);
            self.highlight_backgrounds(t, lit);
        }
        let inks = text_highlight::Inks::new(lit);

        // Glyph runs: consecutive glyphs of one font, size and style, each moved by its line's alignment.
        let mut line = 0;
        let mut shift = p.lines.first().map_or(0.0, |l| t.shift(l));
        self.cut_lines(t);
        let cuts = std::mem::take(&mut self.cuts);
        if parts.is_empty() {
            self.text_shadows(t, None, &cuts, first_cmd, &mut fades);
        }
        if !cuts.is_empty() {
            self.text_runs.push(TextRun::Cut);
        }
        if !lit.is_empty() {
            self.fade_to(t, &mut fades, None, first_cmd);
            self.highlight_under(t, lit, &cuts);
        }
        // The font and size the text's decoration lines are placed by: its first decorated run's, so one line
        // stays one line through bold or smaller words.
        let mut placed_by = None;
        for n in 0..parts.len().max(1) {
            let part = parts.get(n);
            if let Some(part) = part {
                for &(k, line) in &part.fragments {
                    self.fragments(i, t, k, Some(line), first_cmd, &mut fades);
                }
                self.text_shadows(t, Some(&part.glyphs), &cuts, first_cmd, &mut fades);
            }
            for (i, j) in glyph_runs_of(p, part.map(|p| &p.glyphs[..])) {
                let first = p.glyphs[i];
                let node = t.node_of(first.style);
                let style = self.run_style(t, first.style);
                self.fade_to(t, &mut fades, node, first_cmd);
                // Lines through the text, drawn even where its color is transparent: underlines and overlines go
                // under the glyphs, and line-throughs over them.
                let decorations = node
                    .and_then(|n| self.styles.get(n))
                    .filter(|s| s.visibility == Visibility::Visible && decorated(s))
                    .map(|s| s.decorations.clone());
                if let Some(d) = &decorations {
                    let by = *placed_by.get_or_insert((first.font, first.size));
                    self.decoration(t, i..j, by, [d.underline.clone(), d.overline.clone(), None], &cuts);
                }
                // The run whole, or where marked text has a color of its own, the pieces of one color. One of nothing but
                // inline boxes, such as a button alone on its line, has no glyph to draw.
                let boxes = self.boxes && p.glyphs[i..j].iter().all(|g| g.glyph == crate::text::INLINE_BOX);
                let mut from = if boxes { j } else { i };
                if let Some(node) = node.filter(|_| boxes) {
                    self.text_runs.push(TextRun::Boxes(node));
                }
                while from < j {
                    let ink = inks.at(p.glyphs[from].cluster);
                    let to = if inks.is_empty() {
                        j
                    } else {
                        let same = |g: &&crate::text::Glyph| inks.at(g.cluster) == ink;
                        from + p.glyphs[from..j].iter().take_while(same).count()
                    };
                    match node {
                        // Its color isn't the element's, to change with it.
                        Some(_) if ink.is_some() => self.text_runs.push(TextRun::Cut),
                        Some(node) => self.text_runs.push(TextRun::Glyphs {
                            node,
                            drawn: style.is_some(),
                            style: first.style,
                            command: (self.cmds.len() - first_cmd) as u32,
                        }),
                        None => {}
                    }
                    // Text drawn in no color of its own still shows in a highlight's.
                    let style = style.or_else(|| {
                        let own = self.styles.get(node.filter(|_| ink.is_some())?)?;
                        (own.visibility == Visibility::Visible).then_some(own)
                    });
                    if let Some(style) = style {
                        let skew = self.skew(t, first.style);
                        let (font, size, color) = (first.font, first.size, ink.unwrap_or(style.text_color()));
                        if p.lines.len() <= 1 && cuts.is_empty() {
                            // One line with nothing cut (most text): every glyph, moved by its alignment.
                            let positions = p.glyphs[from..to]
                                .iter()
                                .enumerate()
                                .filter(|&(k, _)| !t.is_upright(from + k))
                                .map(|(_, g)| GlyphPos {
                                    glyph: g.glyph,
                                    x: g.x + shift,
                                    y: g.y,
                                });
                            self.push_glyphs(font, size, color, [skew, 0.0], [ox, oy], positions);
                        } else {
                            let positions = p.glyphs[from..to].iter().enumerate().filter_map(|(k, g)| {
                                while line + 1 < p.lines.len() && from + k >= p.lines[line].glyphs.end {
                                    line += 1;
                                    shift = t.shift(&p.lines[line]);
                                }
                                (!Cut::hides(&cuts, line, from + k) && !t.is_upright(from + k)).then_some(GlyphPos {
                                    glyph: g.glyph,
                                    x: g.x + shift,
                                    y: g.y,
                                })
                            });
                            self.push_glyphs(font, size, color, [skew, 0.0], [ox, oy], positions);
                        }
                    }
                    if let (Some(style), Some(node)) = (style, node) {
                        self.stroke_last_glyphs(node, first_cmd, style);
                    }
                    from = to;
                }
                if let Some((d, by)) = decorations.zip(placed_by) {
                    self.decoration(t, i..j, by, [None, None, d.line_through], &cuts);
                }
            }
        }
        if !lit.is_empty() {
            self.fade_to(t, &mut fades, None, first_cmd);
            self.highlight_over(t, lit, &cuts);
        }
        for c in cuts.iter().filter(|c| c.upright.is_none()) {
            if let (Some(style), Some(node)) = (self.run_style(t, c.style), t.node_of(c.style)) {
                let skew = self.skew(t, c.style);
                let Some(&crate::text::Glyph { font, size, .. }) = c.ellipsis.glyphs.first() else {
                    continue;
                };
                self.fade_to(t, &mut fades, Some(node), first_cmd);
                self.text_runs.push(TextRun::Glyphs {
                    node,
                    drawn: true,
                    style: c.style,
                    command: (self.cmds.len() - first_cmd) as u32,
                });
                self.push_glyphs(font, size, style.text_color(), [skew, 0.0], [ox, oy], c.glyphs());
                self.stroke_last_glyphs(node, first_cmd, style);
            }
        }
        self.cuts = cuts;
        if !self.vertical_typography(t) {
            self.emphasis_marks(t, false);
        }

        // Inline elements' outlines, over their text, one per line fragment.
        for (k, span) in t.content.spans.iter().enumerate() {
            let Some(style) = self.styles.get(span.node) else {
                continue;
            };
            if span.range.is_empty()
                || style.outline_style == BorderStyle::None
                || style.visibility != Visibility::Visible
            {
                continue;
            }
            self.fade_to(t, &mut fades, Some(span.node), first_cmd);
            let sampled = self.sampled(span.node, style, (0.0, 0.0));
            let style = sampled.as_deref().unwrap_or(style);
            let ctx = self.ctx(style);
            let edges = self.span_edges(p, span, style, &ctx);
            for line in &p.lines {
                for part in span_fragments(t, (ox, oy), line, k, style, &ctx, &edges) {
                    self.outline(style, &ctx, part.shape);
                }
            }
        }
        self.fade_to(t, &mut fades, None, first_cmd);
    }

    /// Draws the background and borders of the inline element of text `i`'s span `k`, on each line or on one of them.
    fn fragments(
        &mut self,
        i: usize,
        t: &TextLayout,
        k: usize,
        line: Option<usize>,
        first_cmd: usize,
        fades: &mut Fades,
    ) {
        let p = &t.paragraph;
        let span = &t.content.spans[k];
        let at = self.text_at(t);
        let Some(style) = self.styles.get(span.node) else {
            return;
        };
        if style.visibility != Visibility::Visible || (!span_decorated(style) && !self.has_tracks(span.node)) {
            return;
        }
        self.fade_to(t, fades, Some(span.node), first_cmd);
        let sampled = self.sampled(span.node, style, (0.0, 0.0));
        let style = sampled.as_deref().unwrap_or(style);
        let ctx = self.ctx(style);
        let edges = self.span_edges(p, span, style, &ctx);
        let lines = line.map_or(&p.lines[..], |n| &p.lines[n..=n]);
        for line in lines {
            for part in span_fragments(t, at, line, k, style, &ctx, &edges) {
                let start = (self.cmds.len() - first_cmd) as u32;
                let (shape, left, right) = (part.shape, part.left, part.right);
                let glyphs = Some(SpanGlyphs {
                    text: i,
                    clusters: span.range.clone(),
                    line: part.glyphs,
                });
                let from = self.cmds.len();
                let edges = BgEdges {
                    padding: part.padding,
                    glyphs,
                    bordered: true,
                    placed: None,
                };
                let (radius_end, _) = self.decorate_shaped(span.node, style, &ctx, shape, part.border, &edges);
                if radius_end > from && Animatable::FRAGMENT.iter().any(|&p| self.track(span.node, p).is_some()) {
                    self.text_runs.push(TextRun::Fragment {
                        node: span.node,
                        start,
                        end: (radius_end - first_cmd) as u32,
                        mask: (u8::from(left) * 9) | (u8::from(right) * 6),
                    });
                    self.text_runs.push(TextRun::Area(shape.rect));
                }
            }
        }
    }

    fn stroke_last_glyphs(&mut self, node: NodeId, first_cmd: usize, style: &ComputedStyle) {
        let width = self.text_stroke_width(node);
        if width <= 0.0 {
            return;
        }
        let Some(Cmd::Glyphs {
            font,
            size,
            skew,
            origin,
            glyphs,
            ..
        }) = self.cmds.last().cloned()
        else {
            return;
        };
        let start = self.glyphs.len() as u32;
        self.glyphs.extend_from_within(glyphs.range());
        // `paint-order: stroke` draws it under the glyphs it outlines, which then come one command later.
        let under = style.svg.paint_order.stroke_first();
        let at = if under { self.cmds.len() - 1 } else { self.cmds.len() };
        if under && let Some(TextRun::Glyphs { command, .. }) = self.text_runs.last_mut() {
            *command += 1;
        }
        self.text_runs.push(TextRun::TextStroke {
            node,
            command: (at - first_cmd) as u32,
        });
        let stroke = Cmd::Glyphs {
            font,
            size,
            skew,
            origin,
            color: style.text_stroke_color.resolve(style.color),
            blur: 0.0,
            stroke: width,
            mask: false,
            glyphs: GlyphRun {
                start,
                end: self.glyphs.len() as u32,
            },
        };
        self.cmds.insert(at, stroke);
    }

    /// The shear of text `t`'s glyph runs in run style `style`: synthetic italics lean.
    pub(crate) fn skew(&self, t: &TextLayout, style: u32) -> f32 {
        if t.content
            .run_styles
            .get(style as usize)
            .is_some_and(|r| r.synthetic_italic)
        {
            ITALIC_SKEW
        } else {
            0.0
        }
    }

    /// The left and right edges text `t`'s lines end at, in its paragraph, when its container clips it and asks for an
    /// ellipsis and a line runs past its end, or when a `line-clamp` cut lines after its last: the container's
    /// content edges. None otherwise.
    pub(crate) fn cut_limit(&self, t: &TextLayout) -> Option<[f32; 2]> {
        if !self.may_cut(t) {
            return None;
        }
        let b = self.layout.box_of(t.owner)?;
        let right = b.rect.right() - b.border[1] - b.padding[1] - t.rect.x;
        let left = b.rect.x + b.border[3] + b.padding[3] - t.rect.x;
        let (left, right) = match t.turn() {
            None => (left, right),
            // Vertical lines end at its top and bottom.
            Some(_) => {
                let top = b.rect.y + b.border[0] + b.padding[0] - t.rect.y;
                let bottom = b.rect.bottom() - b.border[2] - b.padding[2] - t.rect.y;
                let (from, to) = (t.from_page(0.0, top).0, t.from_page(0.0, bottom).0);
                (from.min(to), from.max(to))
            }
        };
        let (limits, rtl) = ([left, right], self.ends_left(t));
        let over = |l: &Line| past(l, t.shift(l), limits, rtl);
        (t.paragraph.clamped || t.paragraph.lines.iter().any(over)).then_some(limits)
    }

    /// Whether the lines of text `t`'s container end at its left.
    fn ends_left(&self, t: &TextLayout) -> bool {
        self.styles
            .get(t.owner)
            .is_some_and(|s| s.direction == crate::style::computed::TextDirection::Rtl)
    }

    /// Whether text `t`'s lines may be cut short with an ellipsis: when its container clips it and asks for
    /// one, or a `line-clamp` cut lines after its last.
    pub(crate) fn may_cut(&self, t: &TextLayout) -> bool {
        t.paragraph.clamped || self.ellipsizes(t)
    }

    /// Whether text `t`'s container clips it and asks for an ellipsis, so that each line running past its end
    /// is cut short.
    fn ellipsizes(&self, t: &TextLayout) -> bool {
        self.styles.get(t.owner).is_some_and(|s| {
            let along = if t.turn().is_some() { s.overflow_y } else { s.overflow_x };
            s.text_overflow == TextOverflow::Ellipsis && along != Overflow::Visible
        })
    }

    /// Fills `cuts` with where text `t`'s lines end in an ellipsis: each line past its container's end (see
    /// [`Builder::cut_limit`]) keeps the glyphs that fit with the ellipsis after them.
    pub(crate) fn cut_lines(&mut self, t: &TextLayout) {
        self.cuts.clear();
        let Some(limits) = self.cut_limit(t) else {
            return;
        };
        let ends_left = self.ends_left(t);
        let p = &t.paragraph;
        let each = self.ellipsizes(t);
        // Where glyphs are on their line, wherever `position: relative` moves them.
        let own = |g: &crate::text::Glyph| g.x - t.moved(g.cluster as usize).0;
        for (n, line) in p.lines.iter().enumerate() {
            let shift = t.shift(line);
            // A clamped paragraph's last line always ends in one, after its last letter if there's room.
            let clamp = p.clamped && n + 1 == p.lines.len();
            if !clamp && (!each || !past(line, shift, limits, ends_left)) {
                continue;
            }
            // A clamp's goes where the line's own text ends, which may differ from its container's.
            let rtl = if clamp { line.rtl } else { ends_left };
            let [left, right] = limits;
            let glyphs = &p.glyphs[line.glyphs.clone()];
            let over = if rtl {
                glyphs.iter().rev().find(|g| own(g) + shift < left).or(glyphs.first())
            } else {
                glyphs
                    .iter()
                    .find(|g| own(g) + shift + g.advance > right)
                    .or(glyphs.last())
            };
            let Some(over) = over else {
                continue;
            };
            let of = t.content.runs.iter().find(|r| r.style == over.style);
            // In vertical lines whose letters all stand, it does too.
            let stands = t.turn().is_some()
                && of.is_some_and(|r| matches!(r.spacing.standing, Standing::Upright | Standing::Combined));
            let run = [crate::text::TextRun {
                features: Default::default(),
                line_height: None,
                range: 0..ELLIPSIS.len(),
                font: over.font,
                size: over.size,
                style: over.style,
                language: Default::default(),
                letter_spacing: 0.0,
                inline_box: None,
                vertical_align: crate::text::VerticalAlign::default(),
                edges: [0.0; 2],
                spaces: Default::default(),
                spacing: RunSpacing {
                    standing: if stands { Standing::Upright } else { Standing::Along },
                    ..Default::default()
                },
            }];
            let params = ParagraphParams {
                width: None,
                wrap: false,
                break_words: crate::text::BreakWords::Overflowing,
                align: TextAlign::Left,
                metrics: (None).into(),
                base_rtl: Some(false),
                max_lines: None,
                fit: None,
                wrap_style: Default::default(),
            };
            let ellipsis = self.engine.layout_shared(ELLIPSIS, &run, &params);
            let width = ellipsis.lines.first().map_or(0.0, |l| l.width);
            // The glyphs that fit before it, without the spaces that end the line.
            let (from, to) = (line.glyphs.start, line.glyphs.end);
            let (hidden, x) = if rtl {
                let ink = line.x - 0.01;
                let gone = glyphs
                    .iter()
                    .rposition(|g| own(g) + shift < left + width || own(g) < ink)
                    .map_or(0, |i| i + 1);
                let x = glyphs.get(gone).map_or(line.x + line.width, own);
                (from..from + gone, x + shift - width)
            } else {
                let ink = line.x + line.width + 0.01;
                let keep = glyphs
                    .iter()
                    .position(|g| own(g) + shift + g.advance > right - width || own(g) + g.advance > ink)
                    .unwrap_or(glyphs.len());
                let x = keep
                    .checked_sub(1)
                    .map_or(line.x, |k| own(&glyphs[k]) + glyphs[k].advance);
                (from + keep..to, x + shift)
            };
            let y = over.y - t.moved(over.cluster as usize).1;
            let upright = of.zip(ellipsis.glyphs.first()).filter(|_| stands).map(|(r, e)| {
                let central = self.engine.central_baseline(r.font, y, over.size);
                self.engine.stand_at(e, '\u{2026}', t.to_page(x, central))
            });
            self.cuts.push(Cut {
                line: n,
                hidden,
                x,
                y,
                style: over.style,
                ellipsis,
                upright,
            });
        }
    }

    /// What inline element `span`'s line fragments are measured with: the ascent and descent of the font its
    /// first glyph is in, and its padding and border widths.
    pub(crate) fn span_edges(
        &self,
        p: &Paragraph,
        span: &InlineSpan,
        style: &ComputedStyle,
        ctx: &LengthCtx,
    ) -> SpanEdges {
        let font = p
            .glyphs
            .iter()
            .find(|g| span.range.contains(&(g.cluster as usize)))
            .map(|g| g.font);
        let (ascent, descent) = font.map_or((0.8, 0.2), |f| {
            let (a, d, _) = self.engine.metrics(f);
            (a, d)
        });
        // Its running padding transitions, as its text was laid out with them.
        use crate::style::transition::layout::PADDINGS;
        let samples = &self.styles.layout_samples;
        let padding = map4([0, 1, 2, 3], |i| {
            let p = style.padding[i].resolve(0.0, ctx);
            samples.px(span.node, PADDINGS[i], Some(p), 0.0, ctx).unwrap_or(0.0)
        });
        let border = map4([0, 1, 2, 3], |i| style.border_px(i, ctx));
        SpanEdges {
            ascent,
            descent,
            outer: map4([0, 1, 2, 3], |i| padding[i] + border[i]),
            border,
        }
    }

    /// Draws decoration lines (underline, overline, line-through, each in its color and style if drawn) through
    /// the glyphs `glyphs` of text `t`, placed by the metrics of font `by` at its size, on each line they're on:
    /// from the first glyph's start to the last's end, without the spaces that end a line, and with gaps where
    /// an underline or overline skips the glyphs' ink. Each is snapped to whole pixels, so a thin line is crisp.
    pub(crate) fn decoration(
        &mut self,
        t: &TextLayout,
        glyphs: Range<usize>,
        by: (FontId, f32),
        lines: [Option<Arc<Decoration>>; 3],
        cuts: &[Cut],
    ) {
        let p = &t.paragraph;
        let (ox, oy) = self.text_at(t);
        let (font, size) = by;
        let (under_y, thickness) = self.engine.underline(font);
        let (ascent, descent, _) = self.engine.metrics(font);
        let heights = lines.each_ref().map(|line| {
            let Some(d) = line.as_deref() else { return 0.0 };
            let metric = d.font.as_ref().map_or(thickness * size, |f| {
                let font = self.engine.choose(&f.family, f.weight, FontStyle::when(f.italic)).font;
                self.engine.underline(font).1 * f.size
            });
            d.thickness.unwrap_or(metric).round().max(1.0)
        });
        let placing = text_decor::Placing {
            under: under_y * size,
            thickness: thickness * size,
            ascent: ascent * size,
            descent: descent * size,
        };
        let vertical = self.vertical_typography(t);
        let mut drawn = Vec::new();
        // What `position: relative` moves takes its lines along.
        for (n, line, glyphs) in moved_apart(t, glyphs) {
            let (dx, dy) = t.moved(p.glyphs[glyphs.start].cluster as usize);
            // What a cut leaves of the line is before what it hides, or after it.
            let shown = match cuts.iter().find(|c| c.line == n) {
                Some(c) if c.hidden.start == line.glyphs.start && c.hidden.end < line.glyphs.end => {
                    c.hidden.end..line.glyphs.end
                }
                Some(c) if !c.hidden.is_empty() => line.glyphs.start..c.hidden.start,
                _ => line.glyphs.clone(),
            };
            let (a, b) = (shown.start.max(glyphs.start), shown.end.min(glyphs.end));
            if a >= b {
                continue;
            }
            let (mut x0, mut x1) = (f32::INFINITY, f32::NEG_INFINITY);
            for g in &p.glyphs[a..b] {
                x0 = x0.min(g.x);
                x1 = x1.max(g.x + g.advance);
            }
            let (x0, x1) = (x0.max(line.x + dx), x1.min(line.x + line.width + dx));
            if x0 >= x1 {
                continue;
            }
            let shift = t.shift(line);
            for (kind, (d, h)) in lines.iter().zip(heights).enumerate() {
                let Some(d) = d.as_deref() else { continue };
                let top = (oy + line.baseline + dy + text_decor::line_top(kind, d, h, &placing, vertical)).round();
                if kind == 2 {
                    self.decoration_line(d, Rect::new(ox + x0 + shift, top, x1 - x0, h), ox + x0 + shift);
                    continue;
                }
                // What it skips is the ink of all it's drawn across, a double line's two.
                let band = if d.style == DecorationStyle::Double {
                    [top - h - oy, top + 2.0 * h - oy]
                } else {
                    [top - oy, top + h - oy]
                };
                self.ink_skipped(t, d, n, [x0, x1], band, cuts, &mut drawn);
                for &[s, e] in &drawn {
                    self.decoration_line(d, Rect::new(ox + s + shift, top, e - s, h), ox + x0 + shift);
                }
            }
        }
    }

    /// Draws one decoration line where a solid one fills `rect`, as thick as it is tall: a piece of one from
    /// `from`, where its dots or dashes start.
    pub(crate) fn decoration_line(&mut self, d: &Decoration, rect: Rect, from: f32) {
        let h = rect.h;
        let fill = |rect: Rect, paint| Cmd::Fill {
            joins: [false; 4],
            shape: RRect::new(rect, [0.0; 4]),
            paint,
        };
        match d.style {
            DecorationStyle::Solid => self.cmds.push(fill(rect, Paint::Solid(d.color))),
            DecorationStyle::Double => {
                // Centered on where the solid line is.
                for dy in [-h, h] {
                    self.cmds
                        .push(fill(Rect { y: rect.y + dy, ..rect }, Paint::Solid(d.color)));
                }
            }
            DecorationStyle::Dotted | DecorationStyle::Dashed => {
                // A repeating gradient, on and off, from a whole pixel so each dot or dash is crisp.
                let on = if d.style == DecorationStyle::Dotted { h } else { 3.0 * h };
                let x = from.round();
                let clear = d.color.with_alpha(0.0);
                let stops = [(0.0, d.color), (0.5, d.color), (0.5, clear), (1.0, clear)];
                self.cmds.push(fill(
                    rect,
                    Paint::Linear {
                        start: [x, rect.y],
                        end: [x + 2.0 * on, rect.y],
                        stops: stops.map(|(offset, color)| Stop { offset, color }).into(),
                        repeat: true,
                        tile: None,
                    },
                ));
            }
            DecorationStyle::Wavy => {
                // Half waves up and down, a stroke as thick as the line, about its middle.
                let (half, rise) = (2.0 * h.max(1.0), 2.0 * h.max(1.0));
                let mut b = vector::PathBuilder::new();
                b.move_to([0.0, 0.0]);
                let (mut x, mut up) = (0.0, true);
                while x < rect.w {
                    let step = half.min(rect.w - x);
                    let y = if up { -rise } else { rise } * step / half;
                    b.quad_to([x + 0.5 * step, y], [x + step, 0.0]);
                    (x, up) = (x + step, !up);
                }
                self.cmds.push(Cmd::Path {
                    path: Arc::new(b.finish()),
                    transform: [1.0, 0.0, 0.0, 1.0, rect.x, rect.y + 0.5 * h],
                    style: vector::PathStyle::Stroke(vector::Stroke {
                        width: h,
                        ..Default::default()
                    }),
                    brush: Brush::Solid(d.color),
                });
            }
        }
    }

    /// Draws text `i`, laid out as `t`, by moving the glyph runs the previous build drew for it, when it has the
    /// same [`TextKey`], draws the same runs and no inline element's background or border: its glyphs are where
    /// they were in its paragraph, so only its origin, colors and skew are set again. Returns false, drawing
    /// nothing, otherwise; then its old runs are emptied to fill again.
    pub(crate) fn moved_text(&mut self, i: usize, t: &TextLayout) -> bool {
        let styles = self.styles;
        // A patch has no list before to move from; selected text draws more than its glyphs.
        if self.prev.is_none() || !self.highlights(i).is_empty() || self.animated_stroke(t) {
            return false;
        }
        // Text an inline element fades draws its fades again.
        let cut = self.cut_limit(t).is_some() || self.text_fades(t);
        let Some(prev) = &mut self.prev else {
            return false;
        };
        let local = (t.rect.x - self.origin.0, t.rect.y - self.origin.1);
        let range = prev.texts.get(i).map_or(0..0, wide);
        let runs = prev.run_ranges.get(i).cloned().unwrap_or(STALE_RUNS);
        let key = TextKey::of(t);
        let same = key.paragraph != 0
            && !t.content.has_boxes()
            && prev.keys.get(i) == Some(&key)
            && runs != STALE_RUNS
            && (runs.end as usize) <= prev.text_runs.len()
            && range.end <= prev.cmds.len()
            && prev.cmds[range.clone()].iter().all(|c| matches!(c, Cmd::Glyphs { .. }));
        let spans = t.content.spans.iter().filter(|s| !s.range.is_empty());
        let old = &prev.text_runs[if same {
            runs.start as usize..runs.end as usize
        } else {
            0..0
        }];
        let mut drawn = 0;
        let same = same
            && !spans.clone().any(|s| styles.get(s.node).is_some_and(span_decorated))
            && !t.nodes().any(|n| styles.get(n).is_some_and(adorned))
            && !cut
            && old.iter().all(|r| match *r {
                TextRun::Cut
                | TextRun::Fragment { .. }
                | TextRun::Area(_)
                | TextRun::TextShadow { .. }
                | TextRun::TextStroke { .. }
                | TextRun::Fade { .. } => false,
                TextRun::Span(_) | TextRun::Boxes(_) => true,
                TextRun::Glyphs { drawn: was, style, .. } => {
                    let now = t.node_of(style).map(|n| styles.get(n).is_some_and(drawn_in));
                    drawn += usize::from(was);
                    now == Some(was)
                }
            })
            && drawn == range.len();
        if !same {
            return false;
        }
        self.text_runs.extend(spans.map(|s| TextRun::Span(s.node)));
        let first = self.cmds.len();
        let mut at = range.start;
        for r in &prev.text_runs[runs.start as usize..runs.end as usize] {
            let &TextRun::Glyphs { drawn, style, .. } = r else {
                continue;
            };
            let run = &t.content.run_styles[style as usize];
            let node = run.of(t);
            self.text_runs.push(TextRun::Glyphs {
                node,
                drawn,
                style,
                command: (self.cmds.len() - first) as u32,
            });
            let Some(s) = styles.get(node).filter(|_| drawn) else {
                continue;
            };
            let mut cmd = std::mem::replace(&mut prev.cmds[at], Cmd::PopClip);
            at += 1;
            if let Cmd::Glyphs {
                color,
                skew,
                origin,
                glyphs,
                ..
            } = &mut cmd
            {
                *color = s.text_color();
                *skew = if run.synthetic_italic { ITALIC_SKEW } else { 0.0 };
                *origin = [local.0, local.1];
                *glyphs = append_run(&mut self.glyphs, &prev.glyphs[glyphs.range()]);
            }
            self.cmds.push(cmd);
        }
        if let Some(index) = &mut self.index {
            index.moved += self.cmds.len() - first;
        }
        true
    }

    pub(crate) fn animated_stroke(&self, text: &TextLayout) -> bool {
        self.animates(Animatable::TextStrokeWidth)
            && text
                .nodes()
                .any(|n| self.media.text_stroke_width_track(self.tree, self.styles, n).is_some())
    }

    /// The style a text's glyph run of style `style` is drawn in, if it's drawn: visible, and not transparent.
    pub(crate) fn run_style(&self, t: &TextLayout, style: u32) -> Option<&'a ComputedStyle> {
        let node = t.node_of(style)?;
        self.styles.get(node).filter(|s| {
            drawn_in(s)
                || (s.visibility == Visibility::Visible
                    && (self.text_fill_track(node).is_some() || self.text_stroke_width(node) > 0.0))
        })
    }

    /// Recolors text `i`, drawn as `old` (at `start` in the list) from the layout it has now, when its color is
    /// all that can have changed: it draws the same glyph runs, and no inline element's background or border.
    /// Pushes each run's command and color to `out`; returns false, pushing nothing, when it draws anything else.
    pub(crate) fn recolor(&self, i: usize, old: &[Cmd], start: usize, out: &mut Vec<(usize, Color)>) -> bool {
        let t = &self.layout.texts[i];
        let p = &t.paragraph;
        let decorated = t
            .content
            .spans
            .iter()
            .any(|span| !span.range.is_empty() && self.styles.get(span.node).is_some_and(span_decorated))
            || t.nodes().any(|n| self.styles.get(n).is_some_and(adorned));
        if decorated || self.animated_stroke(t) || self.text_fades(t) {
            return false;
        }
        let mark = out.len();
        let mut old = old.iter().enumerate();
        for (g, end) in glyph_runs(p) {
            let first = p.glyphs[g];
            let Some(style) = self.run_style(t, first.style) else {
                continue;
            };
            let skew = if t.content.run_styles[first.style as usize].synthetic_italic {
                ITALIC_SKEW
            } else {
                0.0
            };
            let (drawn, scale) = self.engine.drawn(first.font);
            match old.next() {
                Some((
                    k,
                    Cmd::Glyphs {
                        font,
                        size,
                        skew: s,
                        glyphs,
                        ..
                    },
                )) if (*font, *size, *s, glyphs.len()) == (drawn, first.size * scale, skew, end - g) => {
                    out.push((start + k, style.text_color()));
                }
                _ => {
                    out.truncate(mark);
                    return false;
                }
            }
        }
        if old.next().is_some() {
            out.truncate(mark);
            return false;
        }
        true
    }

    /// Pushes a glyph run, its glyphs at the end of the builder's: in `font` at `size` as it's laid out, which may be
    /// drawn in another at another ([`TextEngine::drawn`]).
    pub(crate) fn push_glyphs(
        &mut self,
        font: FontId,
        size: f32,
        color: Color,
        [skew, blur]: [f32; 2],
        origin: [f32; 2],
        positions: impl Iterator<Item = GlyphPos>,
    ) {
        let (font, scale) = self.engine.drawn(font);
        let size = size * scale;
        let start = self.glyphs.len() as u32;
        // A run with glyphs cut for an ellipsis can't say how many it keeps, only how many at most: room for that
        // many at once, not growing a few at a time.
        let (fewest, most) = positions.size_hint();
        self.glyphs.reserve(most.unwrap_or(fewest));
        if self.boxes {
            // An inline box's glyph holds its place in the text; the box draws itself.
            self.glyphs
                .extend(positions.filter(|g| g.glyph != crate::text::INLINE_BOX));
        } else {
            self.glyphs.extend(positions);
        }
        let glyphs = GlyphRun {
            start,
            end: self.glyphs.len() as u32,
        };
        self.cmds.push(Cmd::Glyphs {
            font,
            size,
            color,
            skew,
            blur,
            stroke: 0.0,
            mask: false,
            origin,
            glyphs,
        });
    }
}

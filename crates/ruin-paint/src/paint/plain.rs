//! The short way to draw what most of a page is: boxes with no more than a background color and a border, and
//! lines of text in one style.
//!
//! [`Builder::boxed`] and [`Builder::text`] look for everything CSS can do to a box or a text, one after
//! another, for each: more code than a processor keeps at hand, fetched again for every card of a page of them.
//! Here a style is looked through once ([`Builder::plain_style`]), and what's plain in it is drawn by a little
//! code that comes to the same commands and the same index.

use super::*;
use crate::paint::text::ITALIC_SKEW;

/// Which styles were looked through: a few, as many of a page's elements share one.
const KINDS: usize = 16;

/// What [`Builder::plain_style`] remembers of the styles it looked through: each one's place in [`Styles`]
/// with what was found of it in the lowest bits, at the place its own lowest bits say.
#[derive(Clone, Copy)]
pub(crate) struct Plain {
    kinds: [u32; KINDS],
    /// Nothing on the page animates, and no view transition draws parts of it elsewhere.
    still: bool,
    /// No box is part of a table or an equation, or takes on the opacity of one it isn't drawn in.
    boxes: bool,
    /// Nor does the host move, hide or fill any ([`Media::sets`]).
    unset: bool,
}

/// A box in this style draws no more than its background color and its border.
const BOX: u32 = 1;
/// Text in this style draws its glyphs alone.
const TEXT: u32 = 2;
const BITS: u32 = 2;

#[cfg(test)]
thread_local! {
    /// Draws everything the long way, as the tests do to compare.
    pub(crate) static THE_LONG_WAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Plain {
    pub(crate) fn of(media: &Media, layout: &LayoutResult) -> Plain {
        let still = media.tracks.is_empty() && media.view_transition.is_none();
        #[cfg(test)]
        let still = still && !THE_LONG_WAY.get();
        #[cfg(feature = "math")]
        let math = layout.marked().next().is_some();
        #[cfg(not(feature = "math"))]
        let math = false;
        Plain {
            kinds: [u32::MAX; KINDS],
            still,
            boxes: !layout.has_tables() && !layout.has_continuations() && !layout.fades_apart() && !math,
            unset: media.sets_none(),
        }
    }
}

/// Whether a box styled so draws no more than its background color and its border, whatever its size: nothing
/// that moves, fades, clips, masks, filters or scrolls it, or draws anything else.
pub(super) fn plain_box(s: &ComputedStyle) -> bool {
    s.visibility == Visibility::Visible
        && s.opacity >= 1.0
        && s.mix_blend_mode == BlendMode::Normal
        && s.isolation != Isolation::Isolate
        && !s.has_transform()
        && !s.preserves_3d()
        && !s.clips()
        && !scrolls(s)
        && matches!(s.clip_path, ClipPathValue::None)
        && s.mask_image.is_none()
        && s.filter.is_empty()
        && s.backdrop_filter.is_empty()
        && s.box_shadow.is_empty()
        && s.background_image.is_none()
        && s.background_layers.is_none()
        && s.border_image.is_none()
        && s.corner_shape.is_none()
        && s.outline_style == BorderStyle::None
        && s.effect.is_none()
        && s.look().is_none()
        && !s.has_gap_rules()
        && s.crisp_edges == 0.0
        && s.content.replacement().is_none()
}

impl<'a> Builder<'a> {
    /// What's plain of element `node`'s style ([`BOX`], [`TEXT`]), and the style.
    #[inline]
    fn plain_style(&mut self, node: NodeId) -> Option<(u32, &'a ComputedStyle)> {
        let (at, style) = self.styles.shared(node)?;
        let known = self.plain.kinds[at as usize % KINDS];
        if known >> BITS == at && known != u32::MAX {
            return Some((known, style));
        }
        Some((self.look_through(at, style), style))
    }

    #[cold]
    #[inline(never)]
    fn look_through(&mut self, at: u32, style: &ComputedStyle) -> u32 {
        let found = (u32::from(plain_box(style)) * BOX) | (u32::from(drawn_in(style) && !adorned(style)) * TEXT);
        // A page with more styles than the bits left can number has these looked through each time.
        if at < u32::MAX >> BITS {
            self.plain.kinds[at as usize % KINDS] = (at << BITS) | found;
        }
        found
    }

    /// Draws box `i` if it's plain; returns false, having drawn nothing, when it's for [`Builder::boxed`].
    pub(crate) fn plainly_boxed(&mut self, i: usize) -> bool {
        let layout = self.layout;
        let b = &layout.boxes[i];
        let Plain {
            still, boxes, unset, ..
        } = self.plain;
        if !still
            || !boxes
            || self.plane.is_some()
            || !(unset || !self.media.sets(b.node))
            || self.canvas.root == Some(b.node)
        {
            return false;
        }
        let Some((found, style)) = self.plain_style(b.node) else {
            return false;
        };
        // What an svg and a canvas draw goes in their content box. In an inline element, a box takes on its opacity.
        if found & BOX == 0
            || (self.svg_tag.is_some() || self.canvas_tag.is_some()) && self.draws_by_kind(b.node)
            || !self.parent_boxed(b.node)
        {
            return false;
        }
        let (origin, space) = (self.origin, self.space);
        let group = b.children.len() >= 2;
        if group {
            let o = group_origin(b.rect);
            self.cmds.push(group_transform(o, origin));
            (self.origin, self.space) = (o, i as u32);
        }
        let rect = Rect::new(b.rect.x - self.origin.0, b.rect.y - self.origin.1, b.rect.w, b.rect.h);
        let start = self.cmds.len();
        let (seamed, radius_len) = self.plain_decor(b, rect, style);
        let end = self.cmds.len();
        if let Some(index) = &mut self.index {
            if seamed {
                index.seamed.push(b.node);
            }
            index.box_units[i] = self.unit;
            index.drawn_boxes.push(i as u32);
            let flags = BoxCmds::BOXED_PARENT | if group { BoxCmds::GROUP } else { 0 };
            let mut bc = BoxCmds::painted(flags, 0, start..end, space);
            bc.radius_len = cmd_index(radius_len);
            index.boxes[i] = bc;
        }
        for &child in layout.children(b) {
            self.item(child);
        }
        let outline = self.cmds.len();
        if let Some(index) = &mut self.index {
            let bc = &mut index.boxes[i];
            bc.outline = Span::new(outline..outline);
            bc.set(BoxCmds::INERT, !group && !span_decorated(style));
        }
        if group {
            self.cmds.push(Cmd::PopTransform);
            (self.origin, self.space) = (origin, space);
        }
        true
    }

    /// Box `b`'s style, if it's plain now and was drawn plain, as `bc`.
    #[inline(always)]
    fn still_plain(&mut self, bc: &BoxCmds, b: &BoxLayout) -> Option<&'a ComputedStyle> {
        let Plain {
            still, boxes, unset, ..
        } = self.plain;
        if !still || !boxes || !bc.drawn_plain() || !(unset || !self.media.sets(b.node)) {
            return None;
        }
        // What draws the page's canvas is never drawn plain, and another element drawing it now is a rebuild.
        debug_assert!(self.canvas.root != Some(b.node));
        let (found, style) = self.plain_style(b.node)?;
        (found & BOX != 0).then_some(style)
    }

    /// [`Builder::recolor_box`] of box `b`, drawn as `bc`, when it's plain now and was then: false, having pushed
    /// nothing, when it isn't, or draws something else now.
    pub(crate) fn plainly_recolored(
        &mut self,
        list: &DisplayList,
        bc: &BoxCmds,
        b: &BoxLayout,
        out: &mut Vec<(usize, DecorColor)>,
    ) -> bool {
        (self.still_plain(bc, b)).is_some_and(|style| self.recolor_drawn(list, bc, b, style, out))
    }

    /// Queues what box `i`, plain now and drawn plain in the list `index` is of, draws now: where its group moved to,
    /// and its background and border. Returns false, having queued nothing, when it's for the long way: it was or is
    /// anything else, or it draws in another number of commands.
    pub(crate) fn plainly_patched(
        &mut self,
        list: &DisplayList,
        index: &mut PaintIndex,
        origins: &mut Origins,
        i: usize,
        edits: &mut Vec<Edit>,
    ) -> bool {
        let layout = self.layout;
        let b = &layout.boxes[i];
        let bc = index.boxes[i];
        let group = bc.group();
        if group.is_some() != (b.children.len() >= 2) || !self.parent_boxed(b.node) {
            return false;
        }
        let Some(style) = self.still_plain(&bc, b) else {
            return false;
        };
        // What's seen through its perspective, now or as it was drawn, may be seen another way.
        let projected = |item: &Item| match item {
            Item::Box(c) => index.boxes[*c].projected(),
            Item::Text(_) => false,
        };
        if style.perspective.is_some() || layout.children(b).iter().any(projected) {
            return false;
        }
        let around = origins.of(layout, bc.space);
        self.origin = match group {
            Some(_) => origins.of(layout, i as u32),
            None => around,
        };
        let (x, y) = self.origin;
        let rect = Rect::new(b.rect.x - x, b.rect.y - y, b.rect.w, b.rect.h);
        let at = self.cmds.len();
        let (seamed, radius_len) = self.plain_decor(b, rect, style);
        let len = self.cmds.len() - at;
        if len != bc.decor.len() || radius_len != bc.radius_len as usize {
            self.cmds.truncate(at);
            return false;
        }
        if len > 0 {
            edits.push(Edit::new(bc.decor.range(), at));
        }
        if seamed {
            index.seamed.push(b.node);
        }
        if let Some(g) = group {
            let (x, y) = (x - around.0, y - around.1);
            if !matches!(list.cmds.get(g), Some(Cmd::PushTransform([.., tx, ty])) if *tx == x && *ty == y) {
                edits.push(Edit::new(g..g + 1, self.cmds.len()));
                self.cmds.push(group_transform(self.origin, around));
            }
        }
        index.boxes[i].set(BoxCmds::INERT, group.is_none() && !span_decorated(style));
        true
    }

    /// [`Builder::box_decor`] of a plain box, whose border box is `rect` in the coordinates being drawn in.
    fn plain_decor(&mut self, b: &BoxLayout, rect: Rect, style: &ComputedStyle) -> (bool, usize) {
        let background = style.background_color.resolve(style.color);
        let filled = !background.is_transparent() && self.canvas.from != Some(b.node);
        let bordered = b.border != [0.0; 4];
        if !filled && !bordered {
            return (false, 0);
        }
        let shape = RRect::new(rect, radii(style, rect, &self.ctx(style)));
        let colors = map4(style.border_color, |c| c.resolve(style.color));
        let ring =
            (0..4).all(|k| b.border[k] >= 2.0 && style.border_style[k] == BorderStyle::Solid && colors[k].a >= 1.0);
        let start = self.cmds.len();
        if filled {
            self.cmds.push(Cmd::Fill {
                joins: [false; 4],
                shape: fill_insets(b.border, colors, style.border_style).map_or(shape, |s| shape.inset(s)),
                paint: Paint::Solid(background),
            });
        }
        if bordered {
            self.border(shape, b.border, colors, style.border_style, false);
        }
        let radius_len = self.cmds.len() - start;
        let seamed = ring && {
            let local = BoxLayout { rect, ..b.clone() };
            self.seam_underlays(&local, style, shape)
        };
        (seamed, radius_len)
    }

    /// Draws text `i` if it's plain: one style's, on one line, with nothing to cut from it, or nothing but an inline
    /// box, which draws itself. Returns false, having drawn nothing, when it's for [`Builder::text`].
    pub(crate) fn plainly_texted(&mut self, i: usize) -> bool {
        let layout = self.layout;
        let t = &layout.texts[i];
        let content = &t.content;
        let ([run], [run_style]) = (&content.runs[..], &content.run_styles[..]) else {
            return false;
        };
        let p = &t.paragraph;
        if !self.plain.still
            || !self.media.highlights.is_empty()
            || !content.spans.is_empty()
            || p.lines.len() > 1
            || t.turn().is_some()
            || !t.upright.is_empty()
            || self.may_cut(t)
            || self.was_drawn(i)
        {
            return false;
        }
        let node = run_style.of(t);
        let Some((found, style)) = self.plain_style(node) else {
            return false;
        };
        if found & TEXT == 0 {
            return false;
        }
        let start = self.cmds.len();
        self.text_runs.clear();
        if run.inline_box.is_some() {
            self.text_runs.push(TextRun::Boxes(node));
        } else {
            let (ox, oy) = self.text_at(t);
            let shift = p.lines.first().map_or(0.0, |l| t.shift(l));
            let skew = if run_style.synthetic_italic { ITALIC_SKEW } else { 0.0 };
            for (from, to) in glyph_runs(p) {
                let glyphs = &p.glyphs[from..to];
                let first = glyphs[0];
                self.text_runs.push(TextRun::Glyphs {
                    node,
                    drawn: true,
                    style: first.style,
                    command: (self.cmds.len() - start) as u32,
                });
                let positions = glyphs.iter().map(|g| GlyphPos {
                    glyph: g.glyph,
                    x: g.x + shift,
                    y: g.y,
                });
                self.push_glyphs(
                    first.font,
                    first.size,
                    style.text_color(),
                    [skew, 0.0],
                    [ox, oy],
                    positions,
                );
            }
        }
        self.index_text(i, t, start, false);
        true
    }

    /// Whether the list this one replaces drew text `i`, which may be moved from there ([`Builder::moved_text`]).
    #[inline]
    fn was_drawn(&self, i: usize) -> bool {
        let keys = self.prev.as_ref().map(|p| &p.keys);
        matches!(keys.and_then(|k| k.get(i)), Some(TextKey::Paragraph { .. }))
    }
}

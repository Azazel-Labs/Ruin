//! Backgrounds' layers beyond their images: the box each is placed in (`background-origin`), what it's attached
//! to (`background-attachment`), where it shows (`background-clip`, through the text's glyphs for `text`) and how
//! it mixes with the layers under it (`background-blend-mode`).
//!
//! Most boxes have none of it ([`ComputedStyle::background_layers`] is `None`): their layers are placed in the
//! padding box and shown in the border box, as [`Builder::decorate`] draws them, and nothing here costs them more
//! than a check. A layer blended with what's under it draws into a layer of its own, composited by its mode onto
//! a layer that holds the element's background alone (so it doesn't mix with the page), as `mix-blend-mode`'s are.
//! A layer clipped to the text draws inside a mask of the glyphs of the element's text, drawn again in the mask
//! from the same runs: one mask for the whole background when every layer is clipped so, the usual case.

mod images;
pub(crate) use images::MaskPlace;

use super::*;
use crate::style::computed::{BackgroundLayers, BgAttachment, BgBox, BgClip};

/// The box `decorate` draws a background in, besides its border and padding edges: its padding widths (the
/// content box is inside them), and for an inline element's fragment, the glyphs of it on its line (text `text`'s
/// clusters `clusters`, on the line of glyphs `line`), which a background clipped to the text shows through.
#[derive(Clone, Debug, Default)]
pub(crate) struct BgEdges {
    pub(crate) padding: [f32; 4],
    pub(crate) glyphs: Option<SpanGlyphs>,
    /// Whether it draws its border: a table's cells that share theirs don't.
    pub(crate) bordered: bool,
    /// Where its images are placed, when it isn't in the box they're drawn in: a table row's, behind each cell.
    pub(crate) placed: Option<Rect>,
}

/// An inline element's glyphs on one line of a text: see [`BgEdges`].
#[derive(Clone, Debug)]
pub(crate) struct SpanGlyphs {
    pub(crate) text: usize,
    pub(crate) clusters: Range<usize>,
    pub(crate) line: Range<usize>,
}

impl BgEdges {
    /// A box's: its padding, its glyphs those of the texts it holds.
    pub(crate) fn of(b: &BoxLayout) -> BgEdges {
        BgEdges {
            padding: b.padding,
            glyphs: None,
            bordered: true,
            placed: None,
        }
    }
}

/// How one box's background is drawn: see the module's comment.
pub(crate) struct BgPlan<'s> {
    layers: Option<&'s BackgroundLayers>,
    /// The border, padding and content boxes' shapes.
    shapes: [RRect; 3],
    /// See [`BgEdges::placed`].
    placed: Option<Rect>,
    /// Where `fixed` layers are placed: the viewport, in the coordinates being drawn in; `None` where they're
    /// placed as `scroll` ones are (under a transform).
    viewport: Option<Rect>,
    /// Where a scroll container's `local` layers are placed: its padding box moved by its scroll offset and as
    /// big as what it scrolls; `None` for a box that isn't one.
    scrolled: Option<Rect>,
    /// How many layers there are: the images', or one, the color's.
    count: usize,
    /// Every layer, and the color, clipped to the text: one mask around them all.
    all_text: bool,
    /// Some layer blends with what's under it: the background draws into a layer of its own.
    isolated: bool,
    /// The layer being drawn, and where its commands start.
    open: Option<(usize, usize)>,
    /// The glyphs a text clip shows through: an inline fragment's, or `None` for those of the box's texts.
    glyphs: Option<SpanGlyphs>,
    /// What the whole background draws in was opened.
    opened: bool,
    /// All of the page's canvas, when it's drawn there, clipped to nothing else (`page_canvas.rs`).
    canvas: Option<RRect>,
}

impl<'s> BgPlan<'s> {
    /// Where layer `k` shows when it isn't the border box (`None`, which `decorate` draws in the
    /// fill's shape): its padding or content box.
    pub(crate) fn clip(&self, k: usize) -> Option<RRect> {
        if self.canvas.is_some() {
            return self.canvas;
        }
        match self.clipped_to(k) {
            BgClip::BorderBox | BgClip::Text => None,
            BgClip::PaddingBox => Some(self.shapes[1]),
            BgClip::ContentBox => Some(self.shapes[2]),
        }
    }

    /// What layer `k` is clipped to: nothing but the border box, on the canvas.
    fn clipped_to(&self, k: usize) -> BgClip {
        match self.canvas {
            Some(_) => BgClip::BorderBox,
            None => BackgroundLayers::clip(self.layers, k),
        }
    }

    /// Has it drawn on the page's canvas, over all of `bounds`.
    pub(crate) fn on_canvas(&mut self, bounds: RRect) {
        (self.canvas, self.scrolled, self.all_text) = (Some(bounds), None, false);
    }

    /// Where the background color shows when it isn't the border box: as the last layer's clip says, which
    /// is the entry after the images' when there's one (`background`'s last layer had a color and no image).
    pub(crate) fn color_clip(&self) -> Option<RRect> {
        self.clip(self.color_layer())
    }

    /// The layer whose clip the color takes: see [`Self::color_clip`].
    fn color_layer(&self) -> usize {
        let clips = self.layers.and_then(|l| l.clip.as_ref()).map_or(0, |c| c.len());
        if clips > self.count { self.count } else { self.count - 1 }
    }

    /// The area layer `k` is placed in (its positioning area).
    pub(crate) fn area(&self, k: usize) -> Rect {
        if let Some(area) = self.placed {
            return area;
        }
        let Some(layers) = self.layers else {
            return self.shapes[1].rect;
        };
        let attachment = BackgroundLayers::attachment(Some(layers), k);
        let origin = BackgroundLayers::origin(Some(layers), k);
        match (attachment, self.viewport, self.scrolled) {
            (BgAttachment::Fixed, Some(viewport), _) => viewport,
            (BgAttachment::Local, _, Some(area)) => {
                // The padding box scrolled; the border box and content box are the same distances outside and in.
                let [pad, content] = [self.shapes[1].rect, self.shapes[2].rect];
                let edge = |outer: Rect, inner: Rect| {
                    [
                        inner.y - outer.y,
                        outer.right() - inner.right(),
                        outer.bottom() - inner.bottom(),
                        inner.x - outer.x,
                    ]
                };
                match origin {
                    BgBox::PaddingBox => area,
                    BgBox::ContentBox => inset(area, edge(pad, content)),
                    BgBox::BorderBox => inset(area, edge(self.shapes[0].rect, pad).map(|v| -v)),
                }
            }
            _ => match origin {
                BgBox::BorderBox => self.shapes[0].rect,
                BgBox::PaddingBox => self.shapes[1].rect,
                BgBox::ContentBox => self.shapes[2].rect,
            },
        }
    }

    /// Whether layer `k` is placed in the padding box and shown in the border box, as most are: what
    /// `decorate`'s own shortcuts (a gradient without a tile, a tile taken on under an opaque border) are for.
    pub(crate) fn plain(&self, k: usize) -> bool {
        self.canvas.is_none()
            && self.layers.is_none_or(|l| {
                BackgroundLayers::clip(Some(l), k) != BgClip::PaddingBox
                    && BackgroundLayers::clip(Some(l), k) != BgClip::ContentBox
                    && BackgroundLayers::origin(Some(l), k) == BgBox::PaddingBox
                    && BackgroundLayers::attachment(Some(l), k) == BgAttachment::Scroll
            })
    }
}

fn inset(r: Rect, [t, right, b, l]: [f32; 4]) -> Rect {
    Rect::new(r.x + l, r.y + t, (r.w - l - right).max(0.0), (r.h - t - b).max(0.0))
}

/// Notes in `index` what box `node`'s background, styled `style`, depends on besides its own style: the scroll
/// containers that move it ([`scroll_ties`]), and its text, when it shows through the glyphs.
pub(crate) fn note(
    index: &mut PaintIndex,
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    node: NodeId,
    style: &ComputedStyle,
) {
    if style.background_layers.is_none() {
        return;
    }
    scroll_ties(tree, styles, node, style, &mut index.scroll_bgs);
    if clips_to_text(style) && layout.box_index(node).is_some() {
        index.text_bgs.push(node);
    }
}

/// `nodes` with the boxes whose backgrounds the change of `nodes` and `texts` moves or draws again (see
/// [`note`]), in order, or `None` when there are none.
pub(crate) fn tied(
    index: &PaintIndex,
    tree: &Tree,
    layout: &LayoutResult,
    nodes: &[NodeId],
    texts: &[usize],
) -> Option<Vec<NodeId>> {
    if index.scroll_bgs.is_empty() && index.text_bgs.is_empty() {
        return None;
    }
    let mut more: Vec<NodeId> = index
        .scroll_bgs
        .iter()
        .filter(|(s, n)| s != n && nodes.contains(s))
        .map(|&(_, n)| n)
        .collect();
    if !index.text_bgs.is_empty() {
        let owners = texts.iter().filter_map(|&t| layout.texts.get(t).map(|t| t.owner));
        for n in nodes.iter().copied().chain(owners) {
            for a in std::iter::once(n).chain(tree.ancestors(n)) {
                if index.text_bgs.contains(&a) {
                    more.push(a);
                }
            }
        }
    }
    if more.is_empty() {
        return None;
    }
    more.extend_from_slice(nodes);
    more.sort_unstable();
    more.dedup();
    Some(more)
}

/// The scroll containers whose scrolling moves where box `node` (styled `style`) draws its background, other
/// than with the rest of it: those it's in, for its `fixed` layers (which stay on the viewport), and itself, for
/// its `local` ones (which move with its content). Pushed to `out` as (scroll container, box) pairs.
pub(crate) fn scroll_ties(
    tree: &Tree,
    styles: &Styles,
    node: NodeId,
    style: &ComputedStyle,
    out: &mut Vec<(NodeId, NodeId)>,
) {
    let Some(layers) = style.background_layers.as_deref() else {
        return;
    };
    let Some(list) = &layers.attachment else {
        return;
    };
    let count = style.background_image.as_ref().map_or(1, |l| l.len());
    let has = |a: BgAttachment| (0..count.max(list.len())).any(|k| list[k % list.len()] == a);
    if has(BgAttachment::Local) && scrolls(style) {
        out.push((node, node));
    }
    if has(BgAttachment::Fixed) && fixed_allowed(tree, styles, node, styles.get(node).unwrap_or(style)) {
        for a in tree.ancestors(node) {
            if styles.get(a).is_some_and(scrolls) {
                out.push((a, node));
            }
        }
    }
}

/// Whether box `node`'s `fixed` layers are placed on the viewport: not when it or a box it's in is transformed,
/// where they're placed as `scroll` ones are.
fn fixed_allowed(tree: &Tree, styles: &Styles, node: NodeId, style: &ComputedStyle) -> bool {
    !style.has_transform()
        && tree
            .ancestors(node)
            .all(|a| styles.get(a).is_none_or(|s| !s.has_transform() && !s.preserves_3d()))
}

/// Whether box `node`'s background is drawn through its text's glyphs, so a patch of its text draws it again.
pub(crate) fn clips_to_text(style: &ComputedStyle) -> bool {
    style
        .background_layers
        .as_deref()
        .and_then(|l| l.clip.as_ref())
        .is_some_and(|c| c.contains(&BgClip::Text))
}

impl<'a> Builder<'a> {
    /// The plan of box `node`'s background, whose border box is `shape` and padding box `padding_shape`, of `count`
    /// layers.
    pub(crate) fn bg_plan<'s>(
        &self,
        node: NodeId,
        style: &'s ComputedStyle,
        shape: RRect,
        padding_shape: RRect,
        edges: &BgEdges,
        count: usize,
    ) -> BgPlan<'s> {
        let layers = style.background_layers.as_deref();
        // Only a layer that says so is placed in the content box, or ends there.
        let content_shape = match layers {
            Some(_) => padding_shape.inset(edges.padding),
            None => padding_shape,
        };
        let mut plan = BgPlan {
            layers,
            shapes: [shape, padding_shape, content_shape],
            placed: edges.placed,
            viewport: None,
            scrolled: None,
            count,
            all_text: false,
            isolated: false,
            open: None,
            glyphs: edges.glyphs.clone(),
            opened: false,
            canvas: None,
        };
        let Some(l) = layers else {
            return plan;
        };
        let color = plan.color_layer();
        plan.all_text = (0..count)
            .chain([color])
            .all(|k| BackgroundLayers::clip(Some(l), k) == BgClip::Text);
        plan.isolated = (0..count).any(|k| BackgroundLayers::blend(Some(l), k) != BlendMode::Normal);
        if l.attachment.is_some() {
            let has = |a: BgAttachment| (0..count).any(|k| BackgroundLayers::attachment(Some(l), k) == a);
            let own = self.styles.get(node).unwrap_or(style);
            if has(BgAttachment::Fixed) && self.plane.is_none() && fixed_allowed(self.tree, self.styles, node, own) {
                // The viewport's corner on the page, where the scroll containers it's in have moved it to.
                let (mut x, mut y) = (-self.origin.0, -self.origin.1);
                for a in self.tree.ancestors(node) {
                    if self.styles.get(a).is_some_and(scrolls) {
                        let (dx, dy) = self.media.scroll_offset(a);
                        (x, y) = (x + dx, y + dy);
                    }
                }
                plan.viewport = Some(Rect::new(x, y, self.viewport.0, self.viewport.1));
            }
            if has(BgAttachment::Local) && scrolls(style) {
                let pad = padding_shape.rect;
                let (dx, dy) = self.media.scroll_offset(node);
                let (rx, ry) = self.media.scroll_range.get(&node).copied().unwrap_or_default();
                plan.scrolled = Some(Rect::new(pad.x - dx, pad.y - dy, pad.w + rx, pad.h + ry));
            }
        }
        plan
    }

    /// Opens what the whole background draws in: a layer of its own when a layer blends, and the text's mask
    /// when it's all clipped to the text.
    pub(crate) fn bg_open(&mut self, plan: &mut BgPlan<'_>, node: NodeId) {
        if plan.layers.is_none() {
            return;
        }
        plan.opened = true;
        if plan.all_text {
            self.text_mask(plan, node);
        } else if plan.isolated {
            // Bounded by the border box, a pixel more all round for its antialiased edge.
            let around = plan.canvas.unwrap_or(plan.shapes[0]).rect;
            self.cmds.push(Cmd::PushClip(RRect::new(around, [0.0; 4]).outset(1.0)));
            self.cmds.push(Cmd::PushLayer {
                opacity: 1.0,
                blend: BlendMode::Normal,
            });
        }
    }

    /// Starts drawing layer `k` (`None`: the color, under them all), ending the one before.
    pub(crate) fn bg_layer(&mut self, plan: &mut BgPlan<'_>, node: NodeId, k: Option<usize>) {
        if plan.layers.is_none() {
            return;
        }
        self.bg_seal(plan, node);
        plan.open = Some((k.unwrap_or(usize::MAX), self.cmds.len()));
    }

    /// Ends the last layer, and what the whole background draws in.
    pub(crate) fn bg_close(&mut self, plan: &mut BgPlan<'_>, node: NodeId) {
        if !plan.opened {
            return;
        }
        self.bg_seal(plan, node);
        if plan.all_text {
            self.cmds.extend([Cmd::PopMask, Cmd::PopClip]);
        } else if plan.isolated {
            self.cmds.extend([Cmd::PopLayer, Cmd::PopClip]);
        }
    }

    /// Ends the layer being drawn: what it drew goes into the text's mask when it alone is clipped to the text,
    /// and into a layer of its own when it blends.
    fn bg_seal(&mut self, plan: &mut BgPlan<'_>, node: NodeId) {
        let Some((k, start)) = plan.open.take() else {
            return;
        };
        if self.cmds.len() == start {
            return;
        }
        // The color is under every layer, mixed with none, and clipped as the last is.
        let (clip, blend) = match k {
            usize::MAX => (plan.clipped_to(plan.color_layer()), BlendMode::Normal),
            k => (plan.clipped_to(k), BackgroundLayers::blend(plan.layers, k)),
        };
        let drawn = self.cmds.len() - start;
        if clip == BgClip::Text && !plan.all_text {
            self.text_mask(plan, node);
            let opened = self.cmds.len() - start - drawn;
            self.cmds[start..].rotate_right(opened);
            self.cmds.extend([Cmd::PopMask, Cmd::PopClip]);
        }
        if blend != BlendMode::Normal {
            self.cmds.insert(start, Cmd::PushLayer { opacity: 1.0, blend });
            self.cmds.push(Cmd::PopLayer);
        }
    }

    /// Opens a mask of the glyphs of box `node`'s text (or the fragment's, for an inline element's), around its
    /// border box: what's drawn until its `PopMask` and `PopClip` shows only through them.
    fn text_mask(&mut self, plan: &BgPlan<'_>, node: NodeId) {
        // A pixel more all round: the clip only bounds the mask's layer, and mustn't cut the border box's edge.
        let bounds = RRect::new(plan.shapes[0].rect, [0.0; 4]).outset(1.0);
        self.cmds.push(Cmd::PushClip(bounds));
        self.cmds.push(Cmd::PushMask {
            luminance: false,
            inverted: false,
        });
        match &plan.glyphs {
            Some(span) => {
                let span = span.clone();
                self.mask_glyphs(span.text, Some((&span.clusters, &span.line)));
            }
            None => {
                if let Some(i) = self.layout.box_index(node) {
                    self.mask_box_glyphs(i);
                }
            }
        }
        self.cmds.push(Cmd::MaskContent);
    }

    /// The glyphs of the texts box `i` holds, and of the boxes in it that move with it: not those of a scroll
    /// container (which move as it scrolls) or a transformed box.
    fn mask_box_glyphs(&mut self, i: usize) {
        let layout = self.layout;
        for &item in layout.children(&layout.boxes[i]) {
            match item {
                Item::Text(t) => self.mask_glyphs(t, None),
                Item::Box(j) => {
                    let style = self.styles.get(layout.boxes[j].node);
                    if style.is_some_and(|s| !scrolls(s) && !s.has_transform()) {
                        self.mask_box_glyphs(j);
                    }
                }
            }
        }
    }

    /// Text `i`'s visible glyphs, opaque, as its glyph runs are drawn; with `only`, those of the clusters in its
    /// first range on the line of glyphs in its second. Vertical text's aren't drawn.
    fn mask_glyphs(&mut self, i: usize, only: Option<(&Range<usize>, &Range<usize>)>) {
        let t = &self.layout.texts[i];
        if t.turn().is_some() {
            return;
        }
        let (ox, oy) = self.text_at(t);
        let p = &t.paragraph;
        for (a, b) in glyph_runs(p) {
            let first = p.glyphs[a];
            let shown = t
                .node_of(first.style)
                .and_then(|n| self.styles.get(n))
                .is_some_and(|s| s.visibility == Visibility::Visible);
            if !shown {
                continue;
            }
            let (a, b) = match only {
                Some((_, line)) => (a.max(line.start), b.min(line.end)),
                None => (a, b),
            };
            if a >= b {
                continue;
            }
            let skew = self.skew(t, first.style);
            let mut line = p.lines.partition_point(|l| l.glyphs.end <= a);
            let positions = (a..b).filter_map(|k| {
                while line + 1 < p.lines.len() && k >= p.lines[line].glyphs.end {
                    line += 1;
                }
                let g = &p.glyphs[k];
                let kept = only.is_none_or(|(clusters, _)| clusters.contains(&(g.cluster as usize)));
                let shift = p.lines.get(line).map_or(0.0, |l| t.shift(l));
                // An inline box's glyph holds its place in the text; the box draws itself.
                (kept && !t.is_upright(k) && g.glyph != crate::text::INLINE_BOX).then_some(GlyphPos {
                    glyph: g.glyph,
                    x: g.x + shift,
                    y: g.y,
                })
            });
            self.push_glyphs(first.font, first.size, Color::BLACK, [skew, 0.0], [ox, oy], positions);
            // A run of the fragment's on other lines, or all spaces, drew none.
            if let Some(Cmd::Glyphs { glyphs, .. }) = self.cmds.last()
                && glyphs.start == glyphs.end
            {
                self.cmds.pop();
            }
        }
    }
}

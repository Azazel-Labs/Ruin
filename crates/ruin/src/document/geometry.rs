//! Where elements are drawn, and where a point of the page is in an element's own box. Each goes through the
//! boxes the element is drawn in as painting and hit testing go through them: those that hold its box, which
//! for an out-of-flow box (a popup, `position: fixed`) aren't its parents in the tree.

use crate::dom::NodeId;
use crate::layout::{Item, LayoutResult, Rect, TableMark};
use crate::paint::{DrawnIn, Placement};
use crate::style::computed::ComputedStyle;
use crate::style::transform3d as t3;

use crate::document::{Document, TextRange};

/// The corners of a rectangle as it's taken from a box's own coordinates out to the page.
pub(super) struct Corners([[f32; 2]; 4]);

impl Corners {
    pub(super) fn of(rect: Rect) -> Corners {
        let (x0, y0, x1, y1) = (rect.x, rect.y, rect.right(), rect.bottom());
        Corners([[x0, y0], [x1, y0], [x0, y1], [x1, y1]])
    }

    pub(super) fn shift(&mut self, x: f32, y: f32) {
        for c in &mut self.0 {
            c[0] += x;
            c[1] += y;
        }
    }

    /// Takes them out of a box drawn as `placed` has it. Returns false, and leaves them, where nothing of it shows.
    pub(super) fn go_through(&mut self, placed: &Placement) -> bool {
        match placed {
            Placement::Flat(t) => {
                for c in &mut self.0 {
                    *c = crate::paint::vector::apply(t, *c);
                }
            }
            // Seen in perspective, the box around what its corners come to.
            p => {
                let Some([x0, y0, x1, y1]) = p.bounds(self.edges()) else {
                    return false;
                };
                self.0 = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]];
            }
        }
        true
    }

    /// The box around them.
    pub(super) fn bounds(&self) -> Rect {
        let [x0, y0, x1, y1] = self.edges();
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    fn edges(&self) -> [f32; 4] {
        let [mut x0, mut y0] = self.0[0];
        let [mut x1, mut y1] = self.0[0];
        for [x, y] in self.0 {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        [x0, y0, x1, y1]
    }
}

impl Document {
    /// Where element `node` is drawn in the live frame, in page pixels: its border box, or for an inline
    /// element, what its text covers. The scroll containers it's drawn in move it, and so do those an anchored box
    /// it's in follows its anchor through; transforms don't (see [`Document::drawn_rect`]). `None` when it isn't
    /// rendered or there's no frame yet.
    pub fn element_rect(&self, node: NodeId) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let mut rect = self.laid_out_rect(node)?;
        for (i, a) in self.holders(&frame.layout, node).enumerate() {
            let (sx, sy) = if i == 0 {
                (0.0, 0.0)
            } else {
                self.media.scroll_offset(a)
            };
            let (fx, fy) = self.media.follow.get(&a).copied().unwrap_or_default();
            rect.x += fx - sx;
            rect.y += fy - sy;
        }
        Some(rect)
    }

    /// Where element `node` is drawn in the live frame, in page pixels, moved by the scroll containers it's drawn
    /// in and by the transforms it's drawn through, its own and those of the boxes holding it (a host's
    /// translates, running transitions): the box around its corners. A window placed with a translate has its
    /// fields here. A fixed box in it isn't moved by it, as it isn't drawn in it: the window's translate, unlike
    /// a CSS transform, doesn't hold fixed boxes. A shape in an `svg`, which has no box of its own, is where its
    /// fill and its stroke are drawn, and a group of them is around all of theirs.
    pub fn drawn_rect(&self, node: NodeId) -> Option<Rect> {
        match self.laid_out_rect(node) {
            Some(rect) => {
                let b = self.current()?.layout.box_of(node);
                self.drawn_from(node, b.map_or(rect, |b| self.media.drawn_size(b)))
            }
            None => {
                let (svg, rect) = self.shapes_rect(node)?;
                self.drawn_from(svg, rect)
            }
        }
    }

    /// Element `node`'s border box as big as it's drawn, before scrolling and transforms. `None` for an element with no
    /// box of its own.
    #[cfg(any(feature = "reflector", feature = "remote"))]
    pub(crate) fn drawn_box(&self, node: NodeId) -> Option<Rect> {
        Some(self.media.drawn_size(self.current()?.layout.box_of(node)?))
    }

    /// The margins element `node`'s box was laid out with: top, right, bottom, left.
    #[cfg(any(feature = "reflector", feature = "remote"))]
    pub(crate) fn used_margin(&self, node: NodeId) -> Option<[f32; 4]> {
        self.layouter.used_margin(node)
    }

    /// [`Document::drawn_rect`], or for an element with no box (`display: contents`), the rectangle around what's in it.
    pub(crate) fn around(&self, node: NodeId) -> Option<Rect> {
        let styles = &self.current()?.styles;
        if !styles.unboxed(node) {
            return self.drawn_rect(node);
        }
        let mut all: Option<Rect> = None;
        for child in self.tree.rendered(node) {
            let rects = match self.tree.node(child).text() {
                Some(t) => self.text_rects(&TextRange::new(child, 0..t.len())),
                None => self.around(child).into_iter().collect(),
            };
            for r in rects {
                all = Some(all.map_or(r, |a| {
                    let (x, y) = (a.x.min(r.x), a.y.min(r.y));
                    Rect::new(x, y, a.right().max(r.right()) - x, a.bottom().max(r.bottom()) - y)
                }));
            }
        }
        all
    }

    /// The svg that draws `node`, a shape or a group of them in it, and the box around what `node` draws, laid out
    /// with the svg's box.
    pub(super) fn shapes_rect(&self, node: NodeId) -> Option<(NodeId, Rect)> {
        let (frame, index) = self.current.as_ref()?;
        let (svg, i) = self
            .tree
            .ancestors(node)
            .find_map(|a| Some((a, frame.layout.box_index(a)?)))?;
        let rect = index.svg_shapes_rect(&frame.display_list, &frame.layout, i, svg, |n| {
            self.tree.is_inside(n, node)
        })?;
        Some((svg, rect))
    }

    /// Where `rect`, laid out with element `node`'s box (a part of it, say), is drawn: as [`Document::drawn_rect`]
    /// has the box itself.
    pub(crate) fn drawn_from(&self, node: NodeId, rect: Rect) -> Option<Rect> {
        self.drawn_through(node, rect, true)
    }

    /// [`Document::drawn_from`], but for `node`'s own transforms.
    pub(crate) fn drawn_around(&self, node: NodeId, rect: Rect) -> Option<Rect> {
        self.drawn_through(node, rect, false)
    }

    fn drawn_through(&self, node: NodeId, rect: Rect, own: bool) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let mut at = Corners::of(rect);
        // From the element out, as hit testing goes in: each box's transform maps its own coordinates to its
        // holder's content, which its holder's scroll moves.
        for (a, placement) in self.placements(&frame.layout, node) {
            if a != node {
                let (sx, sy) = self.media.scroll_offset(a);
                at.shift(-sx, -sy);
            }
            if let Some(p) = placement.filter(|_| own || a != node)
                && !at.go_through(&p)
            {
                return None;
            }
        }
        Some(at.bounds())
    }

    /// How much of the page shows what's in element `node`: `page`, cut to each box that clips it, itself among them.
    /// `None` when that leaves nothing.
    pub(crate) fn shown_within(&self, node: NodeId, page: Rect) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let axes = |n: NodeId| frame.styles.get(n).map_or([false; 2], ComputedStyle::clip_axes);
        let mut left = page;
        for a in self.holders(&frame.layout, node) {
            let axes = axes(a);
            if axes == [false; 2] {
                continue;
            }
            let r = crate::paint::clip_window(self.drawn_rect(a)?, axes);
            let (x1, y1) = (left.right().min(r.right()), left.bottom().min(r.bottom()));
            (left.x, left.y) = (left.x.max(r.x), left.y.max(r.y));
            (left.w, left.h) = (x1 - left.x, y1 - left.y);
        }
        (left.w > 0.0 && left.h > 0.0).then_some(left)
    }

    /// Where page point (`x`, `y`) is in element `node`'s box: pixels right and down from its border box's
    /// top-left corner, in the element's own pixels as it's laid out (a box a transform draws twice its size
    /// still measures its own width). The point is taken back through everything the element is drawn
    /// through, as hit testing takes it: the scroll containers it's in, transforms, the translates a host set
    /// (a dragged window), and a fixed box's place. What a press or a drag ([`crate::document::EventKind::Press`],
    /// [`crate::document::EventKind::Drag`]) means to the element it's on, with no page, layout or screen coordinates to
    /// mix up. `None` when it isn't rendered, there's no frame yet, or a transform flattens the point away.
    pub fn point_in(&self, node: NodeId, x: f32, y: f32) -> Option<(f32, f32)> {
        let rect = self.laid_out_rect(node)?;
        let (px, py) = self.to_laid_out(node, x, y)?;
        Some((px - rect.x, py - rect.y))
    }

    /// How far across element `node`'s box page point (`x`, `y`) is, `(across, down)`: each 0 at its border
    /// box's left or top edge and 1 at its right or bottom edge, held to that range, so a drag past an edge
    /// stays at it. [`Document::point_in`] over the box's size: the same wherever the element is moved,
    /// scrolled, scaled or turned to. What a slider's track or a color picker's square sets from a press or a
    /// drag on it. An axis the box has no size on is 0. `None` as for [`Document::point_in`].
    pub fn fraction_in(&self, node: NodeId, x: f32, y: f32) -> Option<(f32, f32)> {
        let rect = self.laid_out_rect(node)?;
        let (px, py) = self.to_laid_out(node, x, y)?;
        let share = |p: f32, start: f32, len: f32| {
            if len > 0.0 {
                ((p - start) / len).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        Some((share(px, rect.x, rect.w), share(py, rect.y, rect.h)))
    }

    /// Page point (`x`, `y`) in the coordinates `node`'s box is laid out in, before scrolling and transforms: the
    /// point taken back through the transforms `node` is drawn through, its own and those of the boxes holding
    /// it, and their scrolls, as hit testing takes it. `None` when there's no frame, or a transform flattens the
    /// point away.
    fn to_laid_out(&self, node: NodeId, x: f32, y: f32) -> Option<(f32, f32)> {
        let (frame, _) = self.current.as_ref()?;
        let chain: Vec<(NodeId, Option<Placement>)> = self.placements(&frame.layout, node).collect();
        let mut p = [x, y];
        // From the outside in, undoing what drawn_rect does from the inside out.
        for &(a, placed) in chain.iter().rev() {
            if let Some(placed) = placed {
                p = placed.unproject(p)?;
            }
            if a != node {
                let (sx, sy) = self.media.scroll_offset(a);
                p[0] += sx;
                p[1] += sy;
            }
        }
        Some((p[0], p[1]))
    }

    /// [`Document::holders`] with how each is drawn ([`ruin::paint::placement_now`]). A plane of a 3D scene is
    /// drawn through its own transform and those of the planes holding it, up to the box starting the scene: it
    /// stands for them all, and they're passed over.
    pub(super) fn placements<'a>(
        &'a self,
        layout: &'a LayoutResult,
        node: NodeId,
    ) -> impl Iterator<Item = (NodeId, Option<Placement>)> + 'a {
        let mut holders = self.holders(layout, node);
        std::iter::from_fn(move || {
            let a = holders.next()?;
            let (frame, _) = self.current.as_ref()?;
            let (styles, viewport) = (&frame.styles, (frame.viewport.width, frame.viewport.height));
            let carries = |n: NodeId| styles.get(n).is_some_and(ComputedStyle::preserves_3d);
            // The planes from `a` out to the box starting its scene.
            let mut planes = vec![a];
            while let Some(h) = self.holder(layout, *planes.last()?).filter(|&h| carries(h)) {
                planes.push(h);
            }
            if planes.len() == 1 {
                let placed = crate::paint::placement_now(&self.tree, styles, layout, viewport, &self.media, a);
                return Some((a, placed));
            }
            let m = planes.iter().rev().fold(t3::IDENTITY, |m, &p| {
                let own = crate::paint::scene_matrix(&self.tree, styles, layout, viewport, &self.media, p);
                t3::mul(&m, &own)
            });
            for _ in 1..planes.len() {
                holders.next();
            }
            let placed = styles
                .get(a)
                .map(|s| crate::paint::placement_of(s, &m, DrawnIn::when(self.media.in_world)));
            Some((a, placed))
        })
    }

    /// `node`, then the elements whose boxes hold it, from the innermost out: what it's drawn and hit in.
    pub(crate) fn holders<'a>(&'a self, layout: &'a LayoutResult, node: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        std::iter::successors(Some(node), move |&n| self.holder(layout, n))
    }

    /// The element whose box holds `node`'s as painting and hit testing find it: the nearest up the tree whose
    /// box has it among its children. That's its containing block for an out-of-flow box (the page's root for a
    /// fixed box, unless a transform or a filter holds it) and its stacking context for one with a `z-index`.
    /// For an element with no box (an inline element), the nearest with one, which draws its text. `None` at
    /// the top.
    fn holder(&self, layout: &LayoutResult, node: NodeId) -> Option<NodeId> {
        let own = layout.box_index(node).map(Item::Box);
        self.tree.ancestors(node).find(|&a| {
            layout
                .box_of(a)
                .is_some_and(|b| own.is_none_or(|i| layout.children(b).contains(&i)))
        })
    }

    /// Element `node`'s box (or its text's) as laid out, before scrolling and transforms.
    pub(super) fn laid_out_rect(&self, node: NodeId) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let layout = &frame.layout;
        let own = layout.box_index(node);
        let boxed = own.map(|i| layout.boxes[i].rect);
        // An inline element split around a block has that one's box, and its text.
        if boxed.is_some() && !own.is_some_and(|i| matches!(layout.table_mark(i), Some(TableMark::Split { .. }))) {
            return boxed;
        }
        let mut found = boxed;
        for t in &layout.texts {
            let p = &t.paragraph;
            for span in t.content.spans.iter().filter(|s| s.node == node) {
                for line in &p.lines {
                    let shift = t.shift(line);
                    let glyphs = &p.glyphs[line.glyphs.clone()];
                    if !glyphs.iter().any(|g| span.range.contains(&(g.cluster as usize))) {
                        continue;
                    }
                    // The spaces a line ends with take no room, where its text ends.
                    let written = t.written(line);
                    let gone = glyphs.iter().filter(|g| g.cluster as usize >= written);
                    let end = if line.rtl {
                        gone.map(|g| g.x + g.advance).reduce(f32::max)
                    } else {
                        gone.map(|g| g.x).reduce(f32::min)
                    };
                    for g in glyphs {
                        if span.range.contains(&(g.cluster as usize)) {
                            let (x, advance) = match end {
                                Some(end) if g.cluster as usize >= written => (end, 0.0),
                                _ => (g.x, g.advance),
                            };
                            // Vertical text's glyphs are turned onto the page.
                            let y = line.top + t.moved(g.cluster as usize).1;
                            let r = t.rect_to_page(Rect::new(x + shift, y, advance, line.height));
                            let r = Rect::new(t.rect.x + r.x, t.rect.y + r.y, r.w, r.h);
                            found = Some(found.map_or(r, |f| {
                                let (x, y) = (f.x.min(r.x), f.y.min(r.y));
                                Rect::new(x, y, (f.x + f.w).max(r.x + r.w) - x, (f.y + f.h).max(r.y + r.h) - y)
                            }));
                        }
                    }
                }
            }
        }
        found
    }
}

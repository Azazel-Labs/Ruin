//! Hit testing, scrolling, and offsets set from code.

use super::*;
use crate::Change;

#[cfg(test)]
thread_local! {
    /// Looks into every box, as the tests do to compare.
    pub(crate) static EVERY_BOX: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The hit area is the union of the fragments. The gap belongs to the container.
#[inline]
fn contains_point(frame: &Frame, i: usize, rect: Rect, x: f32, y: f32) -> bool {
    rect.contains(x, y)
        || (frame.layout.has_continuations()
            && frame
                .layout
                .continuations(i)
                .any(|part| part.contains(x - rect.x, y - rect.y)))
}

impl Document {
    /// Whether `n` is an app's own view: a `canvas`, or an `img` showing an engine texture
    /// ([`Image::external`](crate::image::Image::external)). A window host passes the pointer over one to its app.
    pub fn is_app_view(&self, n: NodeId) -> bool {
        let canvas = self.tree.element(n).is_some_and(|e| self.atoms.name(e.tag) == "canvas");
        let content = || {
            let image = content_image(&self.current()?.styles, n)?;
            self.media.upright_sprite(image.picture()?.0)
        };
        let external = |s: &crate::paint::Sprite| s.image.texture_key().is_some();
        canvas || content().map_or_else(|| self.media.images.get(&n).is_some_and(external), |s| external(&s))
    }

    /// The topmost element at a point of the live frame, in page pixels; `None` outside every box, or when
    /// there's no frame yet. Over text, it's the innermost inline element the glyph there is in (a link, a
    /// `span`). Elements with `pointer-events: none` or that aren't visible are passed over. A transformed
    /// element is hit where it's drawn.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<NodeId> {
        self.hit_test_without(x, y, None)
    }

    /// Whether a mouse pressed at a point of the live frame, in page pixels, moves the window the page is in, as on a
    /// title bar: the topmost element there has `window-drag: move`. Ruin's own window asks this. A host with a window
    /// of its own asks it before it gives a press to [`Document::input`], and drags the window instead when it's so.
    pub fn window_drag_at(&self, x: f32, y: f32) -> bool {
        let style = self.hit_test(x, y).and_then(|n| self.current()?.styles.get(n));
        style.is_some_and(|s| s.window_drag == WindowDrag::Move)
    }

    /// [`Document::hit_test`] as if `skip`, and everything in it, weren't there: what's under an element being
    /// dragged.
    pub(crate) fn hit_test_without(&self, x: f32, y: f32, skip: Option<NodeId>) -> Option<NodeId> {
        // What's under a modal dialog is out of reach.
        self.hit(x, y, skip, false).filter(|&n| !self.inert(n))
    }

    /// The innermost element drawn at a point of the live frame, as [`Document::hit_test`] finds it but counting
    /// those with `pointer-events: none` too: what an inspector picks when it picks what's painted, such as a
    /// label or an overlay the pointer passes through.
    pub fn painted_at(&self, x: f32, y: f32) -> Option<NodeId> {
        self.hit(x, y, None, true)
    }

    /// [`Document::hit_test_without`], or with `painted`, [`Document::painted_at`].
    fn hit(&self, x: f32, y: f32, skip: Option<NodeId>, painted: bool) -> Option<NodeId> {
        let (frame, index) = self.current.as_ref()?;
        /// What a search passes over (`skip`, and everything in it), whether it hits what's painted, whether every
        /// box is where it's laid out but for its style's transform and what scrolled, and the paint index, which keeps the 3D scenes
        /// drawn.
        #[derive(Clone, Copy)]
        struct Seek<'a> {
            skip: Option<NodeId>,
            painted: bool,
            still: bool,
            index: &'a PaintIndex,
        }
        /// Whether the point is outside box `b`, where it's laid out, and beside every line of its one text, if it has
        /// one: most boxes of a page of many are so, and hold nothing to hit unless a transform moves them. `false`
        /// for a box that holds more.
        #[inline]
        fn misses(frame: &Frame, i: usize, b: &BoxLayout, x: f32, y: f32) -> bool {
            if contains_point(frame, i, b.rect, x, y) {
                return false;
            }
            match *frame.layout.children(b) {
                [] => true,
                [Item::Text(t)] => {
                    let t = &frame.layout.texts[t];
                    let (_, y) = t.from_page(x - t.rect.x, y - t.rect.y);
                    !t.is_moved()
                        && t.paragraph.lines.iter().all(|l| y < l.top || y >= l.top + l.height)
                        && !t.rect.contains(x, y)
                }
                _ => false,
            }
        }
        /// Whether style `s` is hit: visible, and taking the pointer unless what's painted is hit.
        fn takes(s: &ComputedStyle, painted: bool) -> bool {
            (painted || s.pointer_events != PointerEvents::None) && s.visibility == Visibility::Visible
        }
        /// The innermost inline element of text `t` whose glyph is at the point.
        fn inline_at(tree: &Tree, frame: &Frame, t: usize, x: f32, y: f32, painted: bool) -> Option<NodeId> {
            let t = &frame.layout.texts[t];
            let p = &t.paragraph;
            let inside = t.rect.contains(x, y);
            let (x, y) = t.from_page(x - t.rect.x, y - t.rect.y);
            let line = p.lines.iter().find(|l| y >= l.top && y < l.top + l.height);
            // Beside every line and outside its box nothing of it is hit, which is so of most texts a pointer
            // passes over: they're passed over without reading their spans.
            if line.is_none() && !inside && !t.is_moved() {
                return None;
            }
            let spans = &t.content.spans;
            if spans.is_empty() && !(frame.styles.contents && inside) {
                // An outside marker is a detached text leaf, without an inline span or a principal box.
                // Its generated owner maps to the originating list item after the normal ancestor clips.
                return (inside
                    && frame
                        .styles
                        .get(t.owner)
                        .is_some_and(|s| s.marker.is_some() && takes(s, painted)))
                .then_some(t.owner);
            }
            // Lines side by side, in columns, may share a height.
            let g = p
                .lines
                .iter()
                .filter(|l| t.is_moved() || (y >= l.top && y < l.top + l.height))
                .find_map(|line| {
                    let shift = t.shift(line);
                    p.glyphs[line.glyphs.clone()]
                        .iter()
                        .filter(|g| {
                            // Off its line, where `position: relative` moves it.
                            let y = y - t.moved(g.cluster as usize).1;
                            y >= line.top && y < line.top + line.height
                        })
                        .find(|g| x >= g.x + shift && x < g.x + shift + g.advance)
                })?;
            // Text written in an element with no box is that element's.
            if frame.styles.contents
                && let Some(run) = t.content.run_styles.get(g.style as usize)
                && let n = tree.out_of_line(run.of(t))
                && frame.styles.unboxed(n)
            {
                return frame.styles.get(n).filter(|s| takes(s, painted)).map(|_| n);
            }
            let at = g.cluster as usize;
            spans
                .iter()
                .rev()
                // What styles the first line is no element: it's in the block.
                .filter(|s| s.range.contains(&at) && !tree.is_first_line(s.node))
                .min_by_key(|s| s.range.len())
                .map(|s| s.node)
                .filter(|&n| frame.styles.get(n).is_some_and(|s| takes(s, painted)))
        }
        fn search(
            tree: &Tree,
            frame: &Frame,
            media: &Media,
            items: &[Item],
            x: f32,
            y: f32,
            seek: Seek<'_>,
        ) -> Option<NodeId> {
            let viewport = (frame.viewport.width, frame.viewport.height);
            for &item in items.iter().rev() {
                let i = match item {
                    Item::Box(i) => i,
                    Item::Text(t) => match inline_at(tree, frame, t, x, y, seek.painted) {
                        Some(n) => return Some(n),
                        None => continue,
                    },
                };
                let b = &frame.layout.boxes[i];
                // What `position-visibility` hides isn't hit, nor what's in it.
                if Some(b.node) == seek.skip || media.hides(b.node) {
                    continue;
                }
                let style = frame.styles.get(b.node);
                let laid = seek.still && style.is_none_or(|s| !s.has_transform() && !s.preserves_3d());
                if laid && misses(frame, i, b, x, y) && !media.scroll.contains_key(&b.node) {
                    continue;
                }
                // A box starting a 3D scene is hit as the scene is drawn: its planes' pieces, the nearest first.
                if style.is_some_and(ComputedStyle::preserves_3d) {
                    match scene_at(tree, frame, media, i, x, y, seek) {
                        Some(n) => return Some(n),
                        None => continue,
                    }
                }
                // The point in the box's own coordinates.
                let (mut x, mut y) = (x, y);
                let moves = style.is_some_and(|s| crate::paint::may_move(s, media, b.node));
                if let Some(p) = moves
                    .then(|| crate::paint::placement_now(tree, &frame.styles, &frame.layout, viewport, media, b.node))
                    .flatten()
                {
                    // A transform that flattens it or turns it away, or a point past its horizon, leaves nothing
                    // to hit.
                    let Some(q) = p.unproject([x, y]) else {
                        continue;
                    };
                    [x, y] = q;
                }
                if let Some(n) = within(tree, frame, media, i, style, x, y, seek, false) {
                    return Some(n);
                }
            }
            None
        }
        /// What of box `i`, styled `style`, is hit at (`x`, `y`), in its own coordinates: what it holds, then
        /// itself. A plane that carries a 3D scene on (`planes`) holds planes the scene hits, and only its text here.
        #[allow(clippy::too_many_arguments)]
        fn within(
            tree: &Tree,
            frame: &Frame,
            media: &Media,
            i: usize,
            style: Option<&ComputedStyle>,
            x: f32,
            y: f32,
            seek: Seek<'_>,
            planes: bool,
        ) -> Option<NodeId> {
            let b = &frame.layout.boxes[i];
            // Where its clip path or its mask hides it, neither it nor what it holds is hit.
            if !seek.index.box_shows(&frame.display_list, &frame.layout, i, [x, y]) {
                return None;
            }
            // What its overflow clips is hit only inside its padding box, and a scroll container's content
            // where it's scrolled to.
            let axes = style.map_or([false; 2], ComputedStyle::clip_axes);
            let drawn = media.drawn_size(b);
            if axes == [false; 2] || crate::paint::clip_window(drawn.inset(b.border), axes).contains(x, y) {
                let (sx, sy) = media.scroll_offset(b.node);
                let children = frame.layout.children(b);
                let found = if planes {
                    let texts: Vec<Item> = children
                        .iter()
                        .copied()
                        .filter(|c| matches!(c, Item::Text(_)))
                        .collect();
                    search(tree, frame, media, &texts, x + sx, y + sy, seek)
                } else {
                    search(tree, frame, media, children, x + sx, y + sy, seek)
                };
                if found.is_some() {
                    return found;
                }
            }
            let style = style?;
            if !contains_point(frame, i, drawn, x, y) {
                return None;
            }
            // An svg's shapes are hit where they're drawn, the topmost first, and the svg itself elsewhere in
            // its box.
            let shape = seek
                .index
                .svg_shape_at(&frame.display_list, &frame.layout, i, b.node, [x, y], |n| {
                    seek.skip.is_none_or(|s| s != n && !tree.ancestors(n).any(|a| a == s))
                        && frame.styles.get(n).is_some_and(|s| takes(s, seek.painted))
                });
            shape.or(takes(style, seek.painted).then_some(b.node))
        }
        /// What of the 3D scene box `i` starts is hit at (`x`, `y`): the pieces of its planes from the front, each
        /// where it's drawn.
        fn scene_at(
            tree: &Tree,
            frame: &Frame,
            media: &Media,
            i: usize,
            x: f32,
            y: f32,
            seek: Seek<'_>,
        ) -> Option<NodeId> {
            // As the list draws it, sorted when it was drawn; one it doesn't draw is sorted here.
            let sorted;
            let scene = match seek.index.scene_of(frame.layout.boxes[i].node) {
                Some(scene) => scene,
                None => {
                    let viewport = (frame.viewport.width, frame.viewport.height);
                    sorted = crate::paint::scene(tree, &frame.styles, &frame.layout, viewport, media, i);
                    &sorted
                }
            };
            for k in (0..scene.pieces.len()).rev() {
                let plane = &scene.planes[scene.pieces[k].plane as usize];
                let node = frame.layout.boxes[plane.i as usize].node;
                if seek
                    .skip
                    .is_some_and(|s| s == node || tree.ancestors(node).any(|a| a == s))
                {
                    continue;
                }
                let Some([x, y]) = scene.at(k, [x, y]) else {
                    continue;
                };
                let style = frame.styles.get(node);
                if let Some(n) = within(tree, frame, media, plane.i as usize, style, x, y, seek, plane.extends) {
                    return Some(n);
                }
            }
            None
        }
        #[cfg(not(test))]
        let every = false;
        #[cfg(test)]
        let every = EVERY_BOX.get();
        // A generated box is hit as its element.
        search(
            &self.tree,
            frame,
            &self.media,
            frame.layout.root(),
            x,
            y,
            Seek {
                skip,
                painted,
                still: !every && self.media.moves_none(),
                index,
            },
        )
        .map(|n| self.tree.outside_generated(n))
    }

    /// How far scroll container `node` is scrolled, `(x, y)`: how far its content is moved left and up.
    pub fn scroll_offset(&self, node: NodeId) -> (f32, f32) {
        self.media.scroll_offset(node)
    }

    /// How far scroll container `node` can scroll in the live frame, `(x, y)`: how far its content reaches past
    /// its padding box, on each axis that scrolls. Its end padding comes after the margins of what's in its flow, but
    /// not after what's positioned or overflows that. `None` when it isn't a scroll container
    /// in the live frame: one has `overflow: scroll` or `auto`, or `hidden` with `scroll-snap-type`,
    /// `scroll-marker-group`, `container-type: scroll-state` or a `::scroll-button()`.
    pub fn scroll_range(&self, node: NodeId) -> Option<(f32, f32)> {
        let (frame, _) = self.current.as_ref()?;
        scroll_range_in(&frame.styles, &frame.layout, node)
    }

    /// [`Document::scroll_range`], kept until the next layout.
    pub(crate) fn kept_scroll_range(&mut self, node: NodeId) -> Option<(f32, f32)> {
        if let Some(&(_, r)) = self.scroll_ranges.iter().find(|(n, _)| *n == node) {
            return Some(r);
        }
        let r = self.scroll_range(node)?;
        self.scroll_ranges.push((node, r));
        Some(r)
    }

    /// How far a user scrolls `node` by hand: [`Document::scroll_range`], but for the axes only its style and the app
    /// scroll (`overflow: hidden`). `None` when that's all of them.
    pub(crate) fn hand_scroll_range(&mut self, node: NodeId) -> Option<(f32, f32)> {
        let (w, h) = self.kept_scroll_range(node)?;
        let s = self.current.as_ref()?.0.styles.get(node)?;
        let (x, y) = (s.overflow_x.user_scrolls(), s.overflow_y.user_scrolls());
        (x || y).then_some((if x { w } else { 0.0 }, if y { h } else { 0.0 }))
    }

    /// Scrolls scroll container `node` to `offset`, kept within its range, or, when it snaps
    /// (`scroll-snap-type`), to the snap position nearest it: at once, or gliding there as the clock runs when it
    /// has `scroll-behavior: smooth`. It's changed when it moved, or will, and fails when `node` isn't a scroll container.
    /// The next update moves its content by rewriting one transform.
    ///
    /// What was changed before this (rows added at its end, say) counts, though it isn't laid out yet: until the next update
    /// its offset can be past its range in the live frame, and then it's kept within the new one. So an offset of
    /// `f32::MAX` goes to the end of what was just added. One that snaps goes by the live frame alone.
    ///
    /// Before the page's first update nothing is laid out: the offset is where the first frame has it, kept
    /// within its range then, for a list opened where it was left.
    pub fn scroll_to(&mut self, node: NodeId, offset: (f32, f32)) -> Change {
        self.skip.reveal = None;
        if self.current.is_none() {
            if self.tree.element(node).is_none() {
                return Change::Failed(self.why_not(node));
            }
            let to = (offset.0.max(0.0), offset.1.max(0.0));
            self.tree.touch(node, crate::dom::Touch::Changed);
            return Change::when(self.media.scroll.insert(node, to) != Some(to));
        }
        if self.kept_scroll_range(node).is_none() {
            return Change::Failed(self.why_not(node));
        }
        self.anchoring.beyond.retain(|&n| n != node);
        // What was changed before is counted in where it's to be.
        let pending = !(self.splices.is_empty() && self.restyle.is_empty() && self.texts_changed.is_empty());
        if pending && self.scroll_beyond(node, offset) {
            return Change::Changed;
        }
        let moved = self.scroll_snapped(node, offset, SnapIntent::Nearest);
        if moved && pending {
            self.anchoring.told.push((Some(node), false));
        }
        Change::when(moved)
    }

    /// Scrolls `node` past how far it goes in the live frame, if `offset` is, for the next layout to say how far it goes.
    fn scroll_beyond(&mut self, node: NodeId, offset: (f32, f32)) -> bool {
        let (w, h) = self.kept_scroll_range(node).unwrap_or_default();
        if !(offset.0 > w || offset.1 > h) || self.snaps(node) {
            return false;
        }
        let to = (offset.0.max(0.0), offset.1.max(0.0));
        self.anchoring.beyond.push(node);
        self.anchoring.told.push((Some(node), true));
        self.send_scroll(node, to);
        true
    }

    /// Keeps what was scrolled past its range within what it is now that the changes before that are taken in.
    pub(crate) fn keep_beyond(&mut self) {
        for node in std::mem::take(&mut self.anchoring.beyond) {
            let (x, y) = self.media.scroll_offset(node);
            if let Some((w, h)) = self.kept_scroll_range(node)
                && (x > w || y > h)
            {
                self.media.scroll.insert(node, (x.min(w), y.min(h)));
            }
        }
    }

    /// Scrolls scroll container `node` to `offset`, kept within its range, whether or not it snaps there.
    pub(crate) fn scroll_set(&mut self, node: NodeId, offset: (f32, f32)) -> bool {
        let Some((w, h)) = self.kept_scroll_range(node) else {
            return false;
        };
        let to = if self.anchoring.beyond.contains(&node) {
            (offset.0.max(0.0), offset.1.max(0.0))
        } else {
            (offset.0.clamp(0.0, w), offset.1.clamp(0.0, h))
        };
        if to == self.media.scroll_offset(node) {
            return false;
        }
        if to == (0.0, 0.0) {
            self.media.scroll.remove(&node);
        } else {
            self.media.scroll.insert(node, to);
        }
        self.tree.touch(node, crate::dom::Touch::Changed);
        if !self.scrolled.contains(&node) {
            self.scrolled.push(node);
        }
        self.use_bar(node);
        true
    }

    /// Moves element `node`'s box by `offset`, `(x, y)` in pixels, through a translate before its `transform`,
    /// as CSS's `translate` property does; `None` takes it away. Nothing is restyled or laid out: the next update
    /// repaints the box alone, and hit testing follows it. What places or animates many boxes every frame (a
    /// virtual list's rows, a dragged item) moves them this way.
    pub fn set_translate(&mut self, node: NodeId, offset: Option<(f32, f32)>) -> Change {
        self.set_offset(node, offset.map(|(x, y)| Translate::px(x, y)))
    }

    /// Moves element `node`'s box as [`Document::set_translate`] does, by pixels and percentages of its own size
    /// ([`Translate`]): what CSS's `translate: 40% 0` would, without the style text, its parsing or a restyle. A
    /// slider's fill or a progress bar's moves this way each time its value changes.
    pub fn set_offset(&mut self, node: NodeId, offset: Option<Translate>) -> Change {
        if self.tree.element(node).is_none() {
            return Change::Failed(self.why_not(node));
        }
        if self.media.translate.get(&node).copied() == offset {
            return Change::Unchanged;
        }
        let was = match offset {
            Some(o) => self.media.translate.insert(node, o),
            None => self.media.translate.remove(&node),
        };
        // A fixed box the host starts or stops placing is on the page, or holds its place in the window.
        if was.is_some() != offset.is_some() && self.page_scroll != (0.0, 0.0) {
            self.follow_page();
        }
        // What's in it is drawn with it from now on.
        if let Some(n) = self.tree.get_mut(node)
            && offset.is_some()
            && !n.placed
        {
            n.placed = true;
            self.layouter.read_anew();
        }
        self.tree.touch(node, crate::dom::Touch::Changed);
        // Each node once: the list is sorted and deduplicated as the update takes it.
        self.translated.push(node);
        Change::Changed
    }

    /// How far [`Document::set_translate`] moved element `node`, in pixels, if it did (not counting the
    /// percentages [`Document::set_offset`] can add: see [`Document::offset`]).
    pub fn translate(&self, node: NodeId) -> Option<(f32, f32)> {
        self.media.translate.get(&node).map(|t| (t.x, t.y))
    }

    /// How far [`Document::set_offset`] or [`Document::set_translate`] moved element `node`, if they did.
    pub fn offset(&self, node: NodeId) -> Option<Translate> {
        self.media.translate.get(&node).copied()
    }

    /// Scrolls scroll container `node` by `delta`, as [`Document::scroll_to`] does, but one that snaps goes on
    /// to the next snap position the way it scrolls (as a key or a scrollbar's page does), unless a
    /// `scroll-snap-stop: always` one is on the way. One still gliding (`scroll-behavior: smooth`) goes on from
    /// where it was going.
    pub fn scroll_by(&mut self, node: NodeId, delta: (f32, f32)) -> bool {
        self.skip.reveal = None;
        let from = self.scroll_heading(node);
        let moved = self.scroll_onward(node, delta);
        self.note_scrolled(node, from);
        moved
    }

    /// [`Document::scroll_by`], but not a scroll by an amount as `@container scroll-state(scrolled)` has it: one that
    /// brings something into view.
    pub(crate) fn scroll_onward(&mut self, node: NodeId, delta: (f32, f32)) -> bool {
        let (x, y) = self.scroll_aim(node);
        self.scroll_snapped(node, (x + delta.0, y + delta.1), SnapIntent::Onward)
    }

    /// The innermost scroll container at a point of the live frame that can scroll some way by `delta`: what a
    /// wheel there scrolls. `None` when none can, and the page scrolls instead, or when one that can't keeps the
    /// scroll from what's around it (`overscroll-behavior`).
    pub fn scroller_at(&mut self, x: f32, y: f32, delta: (f32, f32)) -> Option<NodeId> {
        let at = self.hit_test(x, y);
        self.scroller_from(at, delta).0
    }

    /// The innermost scroll container from `node` out that can scroll some way by `delta`, and what of `delta`
    /// reaches it: one on the way that can't move along an axis, and whose `overscroll-behavior` there isn't
    /// `auto`, passes none of it on. With none, what of `delta` reaches the page (the host's to scroll).
    pub(crate) fn scroller_from(&mut self, node: Option<NodeId>, delta: (f32, f32)) -> (Option<NodeId>, (f32, f32)) {
        let mut delta = delta;
        let mut at = node;
        while let Some(n) = at {
            if let Some((w, h)) = self.hand_scroll_range(n) {
                let (sx, sy) = self.media.scroll_offset(n);
                let moves = |d: f32, s: f32, range: f32| (d < 0.0 && s > 0.0) || (d > 0.0 && s < range);
                if moves(delta.0, sx, w) || moves(delta.1, sy, h) {
                    // An axis only its style scrolls stays where it is.
                    let (all_x, all_y) = self.kept_scroll_range(n).unwrap_or_default();
                    let by = |d: f32, range: f32, all: f32| if range < all { 0.0 } else { d };
                    return (Some(n), (by(delta.0, w, all_x), by(delta.1, h, all_y)));
                }
                delta = self.kept_by(n, delta);
                if delta == (0.0, 0.0) {
                    return (None, delta);
                }
            }
            at = self.tree.node(n).parent();
        }
        (None, delta)
    }

    /// What of `rest`, left over by a scroll of scroll container `node`, reaches the page: nothing along an axis
    /// that it or a scroll container around it keeps (`overscroll-behavior` other than `auto`).
    pub(crate) fn past_scrollers(&mut self, node: NodeId, rest: (f32, f32)) -> (f32, f32) {
        let mut rest = rest;
        let mut at = Some(node);
        while let Some(n) = at
            && rest != (0.0, 0.0)
        {
            if self.hand_scroll_range(n).is_some() {
                rest = self.kept_by(n, rest);
            }
            at = self.tree.node(n).parent();
        }
        rest
    }

    /// What of `delta`, a scroll from `node`, reaches scroll container `scroller` around it: nothing along an axis
    /// that a scroll container between them keeps.
    pub(crate) fn reaching(&mut self, node: Option<NodeId>, scroller: NodeId, delta: (f32, f32)) -> (f32, f32) {
        let mut delta = delta;
        let mut at = node;
        while let Some(n) = at
            && n != scroller
        {
            if self.hand_scroll_range(n).is_some() {
                delta = self.kept_by(n, delta);
            }
            at = self.tree.node(n).parent();
        }
        delta
    }

    /// `delta` with the axes scroll container `node` keeps from what's around it taken out.
    pub(crate) fn kept_by(&self, node: NodeId, delta: (f32, f32)) -> (f32, f32) {
        let Some(s) = self.current.as_ref().and_then(|(f, _)| f.styles.get(node)) else {
            return delta;
        };
        let pass = |d: f32, b: crate::style::computed::OverscrollBehavior| if b.chains() { d } else { 0.0 };
        (pass(delta.0, s.overscroll[0]), pass(delta.1, s.overscroll[1]))
    }
}

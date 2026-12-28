//! What a view transition draws: pictures of the page as it was, kept as the commands that drew them, and the page as
//! it is now, each in a box of the transition's own (see `Document::start_view_transition`). What's taken out of the page
//! with an `@-ruin-exit-style` leaves as such a picture too.

use super::*;

/// Part of a page as it was drawn: its commands, with every transition where it was. Drawn anywhere, at any size, as
/// sharp as it was: it's no bitmap.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    cmds: Vec<Cmd>,
    glyphs: Vec<GlyphPos>,
    /// Where its box's top-left corner is in the coordinates its commands are in.
    at: (f32, f32),
}

impl Snapshot {
    /// All of `list`, or what box `of` and all it holds drew in it, without the boxes `without`, which `layout` laid
    /// out and `index` has the places of. The whole page's corner is at `at`, and a box's that
    /// far from its own. `None` when the
    /// box drew nothing.
    pub fn of(
        list: &DisplayList,
        index: &PaintIndex,
        layout: &LayoutResult,
        of: Option<NodeId>,
        without: &[NodeId],
        at: (f32, f32),
    ) -> Option<Snapshot> {
        Self::part(list, index, layout, of, without, at, false)
    }

    /// What box `node` and all it holds drew, but for the transform, opacity, clip path and filter the whole was drawn
    /// through, for another box to have in their place; `None` when it drew nothing. The second is whether its filter
    /// is still in it, which one under a mask stays.
    pub fn bare(
        list: &DisplayList,
        index: &PaintIndex,
        layout: &LayoutResult,
        node: NodeId,
    ) -> Option<(Snapshot, bool)> {
        let bc = index.boxes.get(layout.box_index(node)?)?;
        let filtered = bc.filter().is_some() && bc.mask().is_some();
        Some((
            Self::part(list, index, layout, Some(node), &[], (0.0, 0.0), true)?,
            filtered,
        ))
    }

    /// Whether what `node` drew is drawn through a perspective, or along a motion path.
    pub fn projected(index: &PaintIndex, layout: &LayoutResult, node: NodeId) -> bool {
        let i = layout.box_index(node);
        i.and_then(|i| index.boxes.get(i)).is_some_and(BoxCmds::projected)
    }

    fn part(
        list: &DisplayList,
        index: &PaintIndex,
        layout: &LayoutResult,
        of: Option<NodeId>,
        without: &[NodeId],
        at: (f32, f32),
        bare: bool,
    ) -> Option<Snapshot> {
        let place = |node: NodeId| {
            let i = layout.box_index(node)?;
            let b = index.boxes.get(i).filter(|b| b.is_painted())?;
            Some((i, wide(&b.extent()), b.space))
        };
        let (range, at) = match of {
            None => (0..list.cmds.len(), at),
            Some(node) => {
                let (i, range, space) = place(node)?;
                let (x, y) = PaintIndex::origin(layout, space);
                let r = layout.boxes[i].rect;
                let mut range = range;
                if bare {
                    // What it opens first it closes last.
                    let b = &index.boxes[i];
                    let own = [
                        b.transform(),
                        b.layer(),
                        b.clip_path(),
                        b.filter().filter(|_| b.mask().is_none()),
                    ];
                    let own = own.into_iter().flatten().count();
                    range = range.start + own..range.end - own;
                }
                (range, (r.x - x + at.0, r.y - y + at.1))
            }
        };
        let mut cuts: Vec<Range<usize>> = without
            .iter()
            .filter(|&&n| Some(n) != of)
            .filter_map(|&n| Some(place(n)?.1))
            .filter(|r| r.start >= range.start && r.end <= range.end)
            .collect();
        cuts.sort_unstable_by_key(|r| (r.start, std::cmp::Reverse(r.end)));
        let (mut cmds, mut glyphs) = (Vec::with_capacity(range.len()), Vec::new());
        let mut cuts = cuts.into_iter().peekable();
        let mut i = range.start;
        while i < range.end {
            // One in another that's cut out goes with it.
            while cuts.peek().is_some_and(|c| c.start < i) {
                cuts.next();
            }
            if let Some(c) = cuts.next_if(|c| c.start == i && !c.is_empty()) {
                i = c.end;
                continue;
            }
            let from = list.animated.partition_point(|&(c, _)| (c as usize) < i);
            let ties = list.animated[from..].partition_point(|&(c, _)| c as usize == i);
            let mut cmd = animated_tracks(
                &list.cmds[i],
                &list.tracks,
                &list.animated[from..from + ties],
                list.time,
            );
            match &mut cmd {
                Cmd::AnimatedShadow(s) => cmd = s.draw(s.value),
                Cmd::Glyphs { glyphs: run, .. } => {
                    let start = glyphs.len() as u32;
                    glyphs.extend_from_slice(list.run(*run));
                    *run = GlyphRun {
                        start,
                        end: glyphs.len() as u32,
                    };
                }
                _ => {}
            }
            cmds.push(cmd);
            i += 1;
        }
        Some(Snapshot { cmds, glyphs, at })
    }

    /// How many commands it draws.
    pub fn len(&self) -> usize {
        self.cmds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty()
    }

    /// `rect` of a page filled with its canvas color under it all.
    pub fn over(mut self, canvas: Color, rect: Rect) -> Snapshot {
        if !canvas.is_transparent() {
            self.cmds.insert(0, canvas_fill(canvas, rect));
        }
        self
    }
}

fn canvas_fill(canvas: Color, rect: Rect) -> Cmd {
    Cmd::Fill {
        shape: RRect::new(rect, [0.0; 4]),
        paint: Paint::Solid(canvas),
        joins: [false; 4],
    }
}

/// What one of a view transition's boxes shows.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewPicture {
    /// The page, or one of its elements, as it was.
    Old(Arc<Snapshot>),
    /// An element as it is now.
    New(NodeId),
    /// The page as it is now, `rect` of it (its size, and where the host scrolled it to), without the elements the
    /// transition shows apart.
    Page(Rect),
}

/// A view transition as it's drawn: over the page, in boxes of its own, with what those show taken out of it.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewTransition {
    /// The box that has it all.
    pub overlay: NodeId,
    /// The boxes that travel and those that grow as they do, whose tracks are the transition's, in order.
    pub driven: Vec<NodeId>,
    /// The boxes that hold two pictures of one thing, an old and a new.
    pub pairs: Vec<NodeId>,
    pub pictures: FastMap<NodeId, ViewPicture>,
    /// The elements it shows, in order: drawn in their pictures alone.
    pub shown: Vec<NodeId>,
    /// Whether it shows the page too, rather than what it shows being over the page.
    pub page: bool,
}

impl ViewTransition {
    /// Whether `node`'s transform is the transition's to animate.
    pub fn drives(&self, node: NodeId) -> bool {
        self.driven.binary_search(&node).is_ok()
    }

    /// Whether `node` isn't drawn where it is in the page.
    pub(crate) fn takes(&self, node: NodeId) -> bool {
        node == self.overlay || self.shown.binary_search(&node).is_ok()
    }
}

impl Builder<'_> {
    /// Draws the page, or the running view transition with it.
    pub(crate) fn page(&mut self) {
        let layout = self.layout;
        let Some(view) = self.media.view_transition.clone() else {
            for &item in layout.root() {
                self.item(item);
            }
            return;
        };
        if !view.page {
            for &item in layout.root() {
                self.item(item);
            }
        }
        if let Some(i) = layout.box_index(view.overlay) {
            self.showing = Some(view.overlay);
            self.boxed(i);
        }
        self.showing = None;
    }

    /// Whether a running view transition draws box `node` elsewhere than here.
    #[inline]
    pub(crate) fn shown_elsewhere(&self, node: NodeId) -> bool {
        match &self.media.view_transition {
            Some(view) => self.showing != Some(node) && view.takes(node),
            None => false,
        }
    }

    /// The picture of what left the page that box `b` shows.
    pub(crate) fn leaving_picture(&mut self, b: &BoxLayout) {
        if self.media.leaving.is_empty() {
            return;
        }
        if let Some(picture) = self.media.leaving.get(&b.node).cloned() {
            self.snapshot(b, &picture);
        }
    }

    /// Draws `picture` in box `b`.
    fn snapshot(&mut self, b: &BoxLayout, picture: &Snapshot) {
        let (x, y) = (b.rect.x - picture.at.0, b.rect.y - picture.at.1);
        self.cmds.push(Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, x, y]));
        let base = self.glyphs.len() as u32;
        self.glyphs.extend_from_slice(&picture.glyphs);
        self.cmds.extend(picture.cmds.iter().map(|c| {
            let mut c = c.clone();
            if let Cmd::Glyphs { glyphs, .. } = &mut c {
                (glyphs.start, glyphs.end) = (glyphs.start + base, glyphs.end + base);
            }
            c
        }));
        self.cmds.push(Cmd::PopTransform);
    }

    /// The picture box `b` of a view transition shows.
    pub(crate) fn view_picture(&mut self, b: &BoxLayout) {
        let Some(view) = &self.media.view_transition else {
            return;
        };
        let Some(picture) = view.pictures.get(&b.node).cloned() else {
            return;
        };
        let layout = self.layout;
        let to = |at: (f32, f32)| Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, b.rect.x - at.0, b.rect.y - at.1]);
        let (item, at) = match picture {
            ViewPicture::Old(old) => {
                self.snapshot(b, &old);
                return;
            }
            ViewPicture::New(node) => match layout.box_index(node) {
                Some(i) => (Some((i, node)), (layout.boxes[i].rect.x, layout.boxes[i].rect.y)),
                None => return,
            },
            ViewPicture::Page(rect) => (None, (rect.x, rect.y)),
        };
        // In the page's own coordinates, as it's drawn without the transition.
        self.cmds.push(to(at));
        let origin = std::mem::take(&mut self.origin);
        let (space, unit) = (self.space, self.unit);
        (self.space, self.unit) = (NO_CMD, NO_CMD);
        let showing = self.showing;
        match (item, picture) {
            (Some((i, node)), _) => {
                self.showing = Some(node);
                self.boxed(i);
            }
            (None, ViewPicture::Page(rect)) => {
                self.showing = None;
                let (canvas, _) = canvas_background(self.tree, self.atoms, self.styles);
                if !canvas.is_transparent() {
                    self.cmds.push(canvas_fill(canvas, rect));
                }
                for &item in layout.root() {
                    self.item(item);
                }
            }
            _ => {}
        }
        self.showing = showing;
        (self.origin, self.space, self.unit) = (origin, space, unit);
        self.cmds.push(Cmd::PopTransform);
    }
}

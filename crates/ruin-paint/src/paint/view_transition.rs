//! What a view transition draws: pictures of the page as it was, kept as the commands that drew them, and the page as
//! it is now, each in a box of the transition's own (see `Document::start_view_transition`). What's taken out of the page
//! with an `@-ruin-exit-style` leaves as such a picture too.

use super::*;
use ruin_css::sort::Sort as _;

/// Part of a page as it was drawn: its commands, with every transition where it was. Drawn anywhere, at any size, as
/// sharp as it was: it's no bitmap.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    cmds: Vec<Cmd>,
    glyphs: Vec<GlyphPos>,
    /// Where its box's top-left corner is in the coordinates its commands are in.
    at: (f32, f32),
    /// The older pictures in it, of a transition that ran when it was taken.
    fades: Vec<Fade>,
}

/// How many pictures deep a [`Snapshot`] is at most: one taken in a transition has that one's old pictures in it, which
/// have the one before's, and so on for as long as a page starts one before the last is over.
const DEEPEST: usize = 8;

/// An old picture on its way out in a [`Snapshot`].
#[derive(Clone, Debug, PartialEq)]
struct Fade {
    /// Its commands.
    old: Range<usize>,
    /// The layer or the opacity that what took its place comes in through.
    new: Option<usize>,
    /// When its transition would have been over.
    end: f64,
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
        Self::part(list, index, layout, of, without, at, false, None)
    }

    /// [`Snapshot::of`] while `view` runs, which would be over at `end`. The old pictures it has in it are let go of
    /// once their own transitions would have been over, or when they're too deep, so that a page that keeps starting
    /// transitions draws no more for it.
    #[allow(clippy::too_many_arguments)]
    pub fn during(
        list: &DisplayList,
        index: &PaintIndex,
        layout: &LayoutResult,
        of: Option<NodeId>,
        without: &[NodeId],
        at: (f32, f32),
        view: &ViewTransition,
        end: f64,
    ) -> Option<Snapshot> {
        let mut picture = Self::part(list, index, layout, of, without, at, false, Some((view, end)))?;
        picture.let_go(list.time);
        Some(picture)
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
            Self::part(list, index, layout, Some(node), &[], (0.0, 0.0), true, None)?,
            filtered,
        ))
    }

    /// Whether what `node` drew is drawn through a perspective, or along a motion path.
    pub fn projected(index: &PaintIndex, layout: &LayoutResult, node: NodeId) -> bool {
        let i = layout.box_index(node);
        i.and_then(|i| index.boxes.get(i)).is_some_and(BoxCmds::projected)
    }

    #[allow(clippy::too_many_arguments)]
    fn part(
        list: &DisplayList,
        index: &PaintIndex,
        layout: &LayoutResult,
        of: Option<NodeId>,
        without: &[NodeId],
        at: (f32, f32),
        bare: bool,
        view: Option<(&ViewTransition, f64)>,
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
        cuts.order_by_key(|r| (r.start, std::cmp::Reverse(r.end)));
        let (mut cmds, mut glyphs) = (Vec::with_capacity(range.len()), Vec::new());
        // Where each command went, for the old pictures among them.
        let mut went = vec![None; if view.is_some() { range.len() } else { 0 }];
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
            if let Some(went) = went.get_mut(i - range.start) {
                *went = Some(cmds.len());
            }
            cmds.push(cmd);
            i += 1;
        }
        let mut fades = Vec::new();
        if let Some((view, end)) = view {
            let went = |i: usize| went.get(i.checked_sub(range.start)?).copied().flatten();
            for f in &view.fading {
                f.found(index, layout, view, end, &list.cmds, &went, &mut fades);
            }
        }
        Some(Snapshot {
            cmds,
            glyphs,
            at,
            fades,
        })
    }

    /// Lets go of the old pictures whose transitions would be over at `time`, and of those [`DEEPEST`] down: what came
    /// in their place is all there.
    fn let_go(&mut self, time: f64) {
        self.fades.order_by_key(|f| (f.old.start, std::cmp::Reverse(f.old.end)));
        let mut gone: Vec<Range<usize>> = Vec::new();
        // Where those around the next one end.
        let mut around: Vec<usize> = Vec::new();
        let cmds = &mut self.cmds;
        self.fades.retain(|f| {
            if gone.last().is_some_and(|g| f.old.start < g.end) {
                return false;
            }
            while around.last().is_some_and(|&end| end <= f.old.start) {
                around.pop();
            }
            if f.end > time && around.len() < DEEPEST {
                around.push(f.old.end);
                return true;
            }
            if let Some(Cmd::PushLayer { opacity, .. } | Cmd::PushOpacity { opacity }) = f.new.map(|n| &mut cmds[n]) {
                *opacity = 1.0;
            }
            gone.push(f.old.clone());
            false
        });
        if gone.is_empty() {
            return;
        }
        let (all, runs) = (std::mem::take(&mut self.cmds), std::mem::take(&mut self.glyphs));
        let mut next = gone.iter().peekable();
        for (i, mut cmd) in all.into_iter().enumerate() {
            while next.next_if(|g| g.end <= i).is_some() {}
            if next.peek().is_some_and(|g| g.contains(&i)) {
                continue;
            }
            if let Cmd::Glyphs { glyphs: run, .. } = &mut cmd {
                let start = self.glyphs.len() as u32;
                self.glyphs.extend_from_slice(&runs[wide(&(run.start..run.end))]);
                *run = GlyphRun {
                    start,
                    end: self.glyphs.len() as u32,
                };
            }
            self.cmds.push(cmd);
        }
        let now = |i: usize| i - gone.iter().take_while(|g| g.end <= i).map(|g| g.len()).sum::<usize>();
        for f in &mut self.fades {
            f.old = now(f.old.start)..now(f.old.end);
            f.new = f.new.map(now);
        }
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
            for f in &mut self.fades {
                f.old = f.old.start + 1..f.old.end + 1;
                f.new = f.new.map(|n| n + 1);
            }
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

/// An old picture a view transition shows going out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fading {
    /// The box that fades, and the one in it that has the picture.
    pub old: NodeId,
    pub picture: NodeId,
    /// The box of what comes in its place, when there's any.
    pub new: Option<NodeId>,
}

impl Fading {
    /// Adds this one, and those in its picture, to the `fades` of a [`Snapshot`] of what `cmds` are `went` to it, if
    /// it's there.
    #[allow(clippy::too_many_arguments)]
    fn found(
        &self,
        index: &PaintIndex,
        layout: &LayoutResult,
        view: &ViewTransition,
        end: f64,
        cmds: &[Cmd],
        went: &dyn Fn(usize) -> Option<usize>,
        fades: &mut Vec<Fade>,
    ) {
        let drawn = |node: NodeId| index.boxes.get(layout.box_index(node)?).filter(|b| b.is_painted());
        // All of a range goes together: what's cut out of a snapshot is boxes, whole.
        let place = |r: Range<usize>| Some(went(r.start)?..went(r.end.checked_sub(1)?)? + 1);
        let Some(old) = drawn(self.old).and_then(|b| place(wide(&b.extent()))) else {
            return;
        };
        let new = self.new.and_then(drawn).and_then(|b| went(b.layer()?));
        fades.push(Fade { old, new, end });
        // In its picture's box: the way to where it is, its commands, and the way back.
        let (Some(b), Some(ViewPicture::Old(picture))) = (drawn(self.picture), view.pictures.get(&self.picture)) else {
            return;
        };
        let at = b.content().start as usize;
        let back = at + 1 + picture.cmds.len();
        if !matches!(cmds.get(at), Some(Cmd::PushTransform(_))) || !matches!(cmds.get(back), Some(Cmd::PopTransform)) {
            debug_assert!(false, "a view transition's picture is where its box has its content");
            return;
        }
        let Some(first) = went(at + 1) else { return };
        fades.extend(picture.fades.iter().map(|f| Fade {
            old: f.old.start + first..f.old.end + first,
            new: f.new.map(|n| n + first),
            end: f.end,
        }));
    }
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
    /// The old ones of those.
    pub fading: Vec<Fading>,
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
                let canvas = PageCanvas::of(self.tree, self.atoms, self.styles, self.media).color;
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

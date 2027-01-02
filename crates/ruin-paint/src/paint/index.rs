//! The paint index: where each box and text drew in the list, so a change can be painted in place.

use super::*;
use ruin_css::sort::Sort as _;

/// Where each box's and each text's commands are in a display list, so that a change to an element that
/// doesn't affect layout can repaint just its commands ([`patch`]).
#[derive(Clone, Debug, Default)]
pub struct PaintIndex {
    /// The scroll containers that clip, in the order they're drawn in, with what of their content is drawn.
    pub(crate) windows: Vec<Window>,
    /// Where each is, by box, unless that's the order they're in: see [`window_of`].
    pub(crate) windows_by_box: Vec<u32>,
    /// The scroll containers' children, each in its container's window.
    pub(crate) units: Vec<Unit>,
    /// Parallel to the layout's boxes, and to its texts: the unit each is in, or [`NO_CMD`] outside any.
    pub(crate) box_units: Vec<u32>,
    pub(crate) text_units: Vec<u32>,
    /// The units a patch changed, kept for the next.
    pub(crate) changed_units: Vec<u32>,
    /// Set by [`scroll`] when a scroll container scrolled into a chunk that draws other children: nothing else
    /// changed since the list was built or patched, so the next build takes its children's reaches from this one.
    pub(crate) reaches_hold: bool,
    /// Parallel to the layout's boxes.
    pub(crate) boxes: Vec<BoxCmds>,
    /// The boxes and texts the last build wrote the commands of, so the next resets just those (see [`rebuild`]):
    /// a scroll container that scrolled into another chunk builds again, and its unseen children cost nothing.
    pub(crate) drawn_boxes: Vec<u32>,
    pub(crate) drawn_texts: Vec<u32>,
    /// Parallel to the layout's texts: all of a text's commands (inline decorations, then glyph runs), as `u32`
    /// positions (see [`PaintIndex::text_cmds`]).
    pub(crate) texts: Vec<Range<u32>>,
    /// Which texts' runs or inline spans take their style from which element, as (element, text) pairs in order:
    /// one list, searched, rather than a list per element.
    pub(crate) node_texts: Vec<(NodeId, u32)>,
    /// The elements whose border lays its color under their children's edges ([`Builder::seam_underlays`]),
    /// so a patch of a child patches them too: maybe out of order, repeated, or stale since a patch.
    pub(crate) seamed: Vec<NodeId>,
    /// (Scroll container, element) pairs: the element's background moves otherwise than with the rest of it when
    /// the container scrolls ([`background::scroll_ties`]), so a scroll patches it. Maybe repeated or stale.
    pub(crate) scroll_bgs: Vec<(NodeId, NodeId)>,
    /// The boxes whose background shows through their text's glyphs, drawn again in their decor, so a patch of a
    /// text in one patches it too. Maybe repeated or stale.
    pub(crate) text_bgs: Vec<NodeId>,
    /// Parallel to `texts`: where each text's runs are in `text_runs`, or `STALE_RUNS` when a patch changed how
    /// many it has.
    pub(crate) run_ranges: Vec<Range<u32>>,
    /// What each text drew from, text after text: its inline spans and glyph runs, so a text that's only
    /// recolored is recolored from these and the styles, without reading its layout.
    pub(crate) text_runs: Vec<TextRun>,
    /// Parallel to `texts`: what each text's glyph runs were made from, or the room a patch gave them.
    pub(crate) keys: Vec<TextKey>,
    /// Whether the last build drew a view transition, which no patch takes out of the list again.
    pub(crate) shows_view: bool,
    /// The last build's list and index while building the next, and their emptied buffers between builds.
    pub(crate) prev: Prev,
    /// Who drew the page's canvas, and how much of it there was.
    pub(crate) canvas: DrawnBy,
    pub(crate) canvas_rect: Rect,
    /// The commands that drew it ahead of the root element's box.
    pub(crate) canvas_ahead: Range<usize>,
    /// The list's glyphs that patches left in no run, which the next build drops.
    pub(crate) dead: usize,
    /// How many glyph runs the last build moved from the list before it rather than draw again.
    pub(crate) moved: usize,
    /// The commands a patch builds, kept for the next.
    pub(crate) scratch: Vec<Cmd>,
    /// The glyphs a patch draws, kept for the next.
    pub(crate) patch_glyphs: Vec<GlyphPos>,
    /// Svg elements' parsed attributes, and the build that last used them.
    pub(crate) svg: SlimMap<NodeId, svg::Parsed>,
    pub(crate) svg_gen: u32,
    /// Working memory for drawing animations, kept between builds.
    pub(crate) lottie: lottie::Scratch,
    /// Working memory for laying out svg text, kept between builds.
    pub(crate) svg_text: svg::TextScratch,
    /// A patch's lists, kept for the next.
    pub(crate) work: PatchWork,
    /// The boxes whose drawing reads an element outside their own svg.
    pub(crate) readers: Vec<NodeId>,
    /// Each svg element's shapes, for hit testing, as it last drew them: where each [`Cmd::Path`] of a shape is in
    /// the svg box's content (counted from its start, so it holds where the list moves the box), and the element
    /// it's hit as, in drawing order.
    pub(crate) svg_shapes: SlimMap<NodeId, Vec<(u32, NodeId)>>,
    /// Parallel to `texts`: the box of the group each text is drawn in (or [`NO_CMD`]), and whether its
    /// container may cut it short with an ellipsis (so its width counts, see [`Builder::cut_limit`]).
    pub(crate) text_space: Vec<(u32, bool)>,
    /// A splice's lists, kept for the next.
    pub(crate) splice: splice::Work,
    /// What the last [`slide`] did to the list, for [`PaintIndex::take_splice`], and whether a renderer can
    /// splice it in (see [`Splice`]).
    pub(crate) edit: Splice,
    pub(crate) edit_ok: bool,
    /// Whether the last [`patch`] spliced the list in a way a renderer can't splice in (a box drawn again whole
    /// that opens a layer, mask or clip path): it takes the list whole.
    pub(crate) edit_whole: bool,
    /// The element that splice was for, when a renderer can't take it and paint can tell: the box drawn again
    /// whole, or the one that drew what went in, that opens a layer, mask, filter or canvas. The update takes it
    /// ([`PaintIndex::take_unspliced`]) with its reason.
    pub(crate) unspliced: Option<NodeId>,
    /// How many times the list was built whole, and spliced.
    pub(crate) builds: u64,
    pub(crate) splices: u64,
    /// Set by a splice, which works out where every unit reaches and which are drawn, for the patch after it to
    /// take as they are.
    pub(crate) reached: bool,
    /// Why the last [`patch`], [`scroll`], [`slide`] or [`splice`] turned its change down, if it did.
    pub(crate) fallback: Option<Fallback>,
    /// The 3D scenes drawn ([`scene`]), sorted by the elements starting them, and the boxes drawn in them,
    /// sorted: a change in one draws it again whole, its planes sorted and cut again.
    pub(crate) scenes: Vec<DrawnScene>,
    pub(crate) scene_boxes: Vec<u32>,
    /// The planes of 3D scenes drawn again after their first piece, each copy in order: the plane's box, and how
    /// far past the box's commands the copy is. Its commands play the tracks the first's do.
    pub(crate) copies: Vec<(u32, i64)>,
}

impl PaintIndex {
    /// Whether the list has a view transition's pictures in it, running or not.
    #[doc(hidden)]
    pub fn shows_view(&self) -> bool {
        self.shows_view
    }

    /// Where the coordinates of group `g` (a box, or [`NO_CMD`] for the page) start in `layout`.
    #[inline]
    pub(crate) fn origin(layout: &LayoutResult, g: u32) -> (f32, f32) {
        match layout.boxes.get(g as usize) {
            Some(b) if g != NO_CMD => group_origin(b.rect),
            _ => (0.0, 0.0),
        }
    }

    /// Whether box `i` was drawn at all: not at `opacity: 0`, or scrolled out of sight.
    pub fn draws(&self, i: usize) -> bool {
        self.boxes.get(i).is_some_and(BoxCmds::is_painted)
    }

    /// Whether box `i` is drawn differently in `new` than it was in `old`, which have the same boxes: whether its
    /// border or padding changed, or where it is in the coordinates it's drawn in. A box in a group that moved
    /// with it is drawn the same; a group that moved has its transform rewritten.
    #[inline]
    pub fn box_moved(&self, old: &LayoutResult, new: &LayoutResult, i: usize) -> bool {
        self.box_moved_in(old, new, i, &mut Spaces::default())
    }

    /// [`PaintIndex::box_moved`], keeping in `spaces` where the coordinates the last box asked about were drawn
    /// in start, for boxes and texts after it in the same ones.
    #[inline]
    pub fn box_moved_in(&self, old: &LayoutResult, new: &LayoutResult, i: usize, spaces: &mut Spaces) -> bool {
        let (a, b) = (&old.boxes[i], &new.boxes[i]);
        if let Some(moved) = self.culled_moved(old, new, Item::Box(i), a.rect, b.rect) {
            return moved;
        }
        self.drawn_box_moved_in(old, new, i, i, |g| g, spaces)
    }

    /// [`PaintIndex::box_moved`] for a box that isn't in a scroll container's child that isn't drawn, at `i` in
    /// `old` and `j` in `new`, `map` taking a box in `old` to where it is in `new`.
    #[inline]
    pub(crate) fn drawn_box_moved(
        &self,
        old: &LayoutResult,
        new: &LayoutResult,
        i: usize,
        j: usize,
        map: impl Fn(u32) -> u32,
    ) -> bool {
        self.drawn_box_moved_in(old, new, i, j, map, &mut Spaces::default())
    }

    /// [`PaintIndex::drawn_box_moved`], with the origins in `spaces`.
    #[inline]
    pub(crate) fn drawn_box_moved_in(
        &self,
        old: &LayoutResult,
        new: &LayoutResult,
        i: usize,
        j: usize,
        map: impl Fn(u32) -> u32,
        spaces: &mut Spaces,
    ) -> bool {
        let (a, b) = (&old.boxes[i], &new.boxes[j]);
        if a.border != b.border || a.padding != b.padding {
            return true;
        }
        #[cfg(feature = "math")]
        if !old.same_marks(i, new, j) {
            return true;
        }
        if !old.same_table_mark(i, new, j) || !old.same_gaps(i, new, j) || !old.same_pieces(i, new, j) {
            return true;
        }
        let Some(bc) = self.boxes.get(i) else {
            return a.rect != b.rect;
        };
        if bc.inert() {
            return false;
        }
        let local = |r: Rect, o: (f32, f32)| (r.x - o.0, r.y - o.1, r.w, r.h);
        let space = if bc.space == NO_CMD { NO_CMD } else { map(bc.space) };
        let (oa, ob) = (
            Spaces::of(&mut spaces.old, old, bc.space),
            Spaces::of(&mut spaces.new, new, space),
        );
        if bc.group().is_none() {
            return local(a.rect, oa) != local(b.rect, ob);
        }
        let (ga, gb) = (group_origin(a.rect), group_origin(b.rect));
        // What's in the group is drawn in its coordinates, asked about next.
        Spaces::keep(&mut spaces.old, i as u32, ga);
        Spaces::keep(&mut spaces.new, j as u32, gb);
        (ga.0 - oa.0, ga.1 - oa.1) != (gb.0 - ob.0, gb.1 - ob.1) || local(a.rect, ga) != local(b.rect, gb)
    }

    /// Whether text `t` is drawn differently in `new` than it was in `old`, its content the same: where it is in
    /// the coordinates it's drawn in, its paragraph, or how it's aligned in a width that changed. Its width
    /// counts alone only where its container may cut it short.
    #[inline]
    pub fn text_moved(&self, old: &LayoutResult, new: &LayoutResult, t: usize) -> bool {
        self.text_moved_in(old, new, t, &mut Spaces::default())
    }

    /// [`PaintIndex::text_moved`], with the origins in `spaces` (see [`PaintIndex::box_moved_in`]).
    #[inline]
    pub fn text_moved_in(&self, old: &LayoutResult, new: &LayoutResult, t: usize, spaces: &mut Spaces) -> bool {
        let (a, b) = (&old.texts[t], &new.texts[t]);
        if !TextKey::same(a, b) {
            return true;
        }
        if let Some(moved) = self.culled_moved(old, new, Item::Text(t), a.rect, b.rect) {
            return moved;
        }
        self.drawn_text_moved_in(old, new, t, t, |g| g, spaces)
    }

    /// [`PaintIndex::text_moved`] for a text whose paragraph and key are as they were, that isn't in a scroll
    /// container's child that isn't drawn, at `t` in `old` and `u` in `new`, `map` taking a box in `old` to
    /// where it is in `new`.
    #[inline]
    pub(crate) fn drawn_text_moved(
        &self,
        old: &LayoutResult,
        new: &LayoutResult,
        t: usize,
        u: usize,
        map: impl Fn(u32) -> u32,
    ) -> bool {
        self.drawn_text_moved_in(old, new, t, u, map, &mut Spaces::default())
    }

    /// [`PaintIndex::drawn_text_moved`], with the origins in `spaces`.
    #[inline]
    pub(crate) fn drawn_text_moved_in(
        &self,
        old: &LayoutResult,
        new: &LayoutResult,
        t: usize,
        u: usize,
        map: impl Fn(u32) -> u32,
        spaces: &mut Spaces,
    ) -> bool {
        let (a, b) = (&old.texts[t], &new.texts[u]);
        let Some(&(space, cut)) = self.text_space.get(t) else {
            return a.rect != b.rect;
        };
        let (oa, ob) = (
            Spaces::of(&mut spaces.old, old, space),
            Spaces::of(&mut spaces.new, new, if space == NO_CMD { NO_CMD } else { map(space) }),
        );
        (a.rect.x - oa.0, a.rect.y - oa.1) != (b.rect.x - ob.0, b.rect.y - ob.1) || (cut && a.rect != b.rect)
    }

    /// For `item`, at `a` in `old` and `b` in `new`, in a scroll container's child that isn't drawn: whether
    /// the child moved, for the item that's the child, or for what it holds, whether it moved inside it. The
    /// child that moved is checked it still doesn't reach into view; what moves with it draws nothing.
    pub(crate) fn culled_moved(
        &self,
        old: &LayoutResult,
        new: &LayoutResult,
        item: Item,
        a: Rect,
        b: Rect,
    ) -> Option<bool> {
        let (units, i) = match item {
            Item::Box(i) => (&self.box_units, i),
            Item::Text(t) => (&self.text_units, t),
        };
        let unit = units
            .get(i)
            .and_then(|&u| self.units.get(u as usize))
            .filter(|u| !u.drawn)?;
        if unit.item == item {
            return Some(a != b);
        }
        let rect = |l: &LayoutResult| match unit.item {
            Item::Box(r) => l.boxes[r].rect,
            Item::Text(r) => l.texts[r].rect,
        };
        let (ra, rb) = (rect(old), rect(new));
        let local = |r: Rect, o: Rect| (r.x - o.x, r.y - o.y, r.w, r.h);
        Some(local(a, ra) != local(b, rb))
    }

    /// Whether box `i` (or text `i`, when `text`) is a scroll container's child that isn't drawn.
    #[inline]
    pub(crate) fn culled(&self, i: usize, text: bool) -> bool {
        let units = if text { &self.text_units } else { &self.box_units };
        units
            .get(i)
            .and_then(|&u| self.units.get(u as usize))
            .is_some_and(|u| !u.drawn)
    }

    /// Where the window of the scroll container at box `i` is in `windows`, if it's one that clips.
    #[inline]
    pub(crate) fn window(&self, i: usize) -> Option<usize> {
        window_of(&self.windows, &self.windows_by_box, i)
    }

    /// Whether window `w`, moved to `rect`, draws the same children as it does.
    pub(crate) fn window_holds(&self, w: usize, rect: [f32; 4]) -> bool {
        let w = &self.windows[w];
        let units = &self.units[w.first as usize..(w.first + w.count) as usize];
        // Sorted, none outside the span it had and the one it would have is drawn, either way.
        let looked = if w.sorted {
            let now = span_of(units, rect);
            &units[w.span.0.min(now.0) as usize..w.span.1.max(now.1) as usize]
        } else {
            units
        };
        looked.iter().all(|u| into_window(u.reach, rect) == u.drawn)
    }

    /// Moves window `w` to `rect`, which [`PaintIndex::window_holds`] found draws the same children.
    pub(crate) fn move_window(&mut self, w: usize, rect: [f32; 4]) {
        let window = &mut self.windows[w];
        window.rect = rect;
        if window.sorted {
            window.span = span_of(
                &self.units[window.first as usize..(window.first + window.count) as usize],
                rect,
            );
        }
    }

    /// The boxes whose drawing reads an element outside their own svg: a `use` of a symbol in another svg, a
    /// `clip-path: url(#id)`, a gradient defined elsewhere. A change in any svg repaints them.
    pub fn readers(&self) -> &[NodeId] {
        &self.readers
    }

    /// The element each of a list's `cmds` commands draws for, as `layout` laid it out: the innermost box whose
    /// commands hold it, or for a text's the block its text flows in; `None` for what no box drew (the canvas,
    /// a scroll container's chunk of children not drawn). What a frame capture links each draw to.
    pub fn owners(&self, layout: &LayoutResult, cmds: usize) -> Vec<Option<NodeId>> {
        let mut owners = vec![None; cmds];
        let mut spans: Vec<(Range<usize>, NodeId)> = Vec::new();
        for (i, b) in self.boxes.iter().enumerate() {
            if !b.is_painted() || self.culled(i, false) || b.decor.start == NO_CMD {
                continue;
            }
            let r = b.extent();
            let (start, end) = (r.start as usize, (r.end as usize).min(cmds));
            if let Some(node) = layout.boxes.get(i).map(|b| b.node)
                && start < end
            {
                spans.push((start..end, node));
            }
        }
        // Outer boxes first, so the boxes they hold write over them.
        spans.order_by_key(|(r, _)| (std::cmp::Reverse(r.len()), r.start));
        for (r, node) in spans {
            owners[r].fill(Some(node));
        }
        for (t, text) in layout.texts.iter().enumerate() {
            if self.culled(t, true) {
                continue;
            }
            if let Some(r) = self.text_cmds(t).filter(|r| r.end <= cmds) {
                owners[r].fill(Some(text.owner));
            }
        }
        owners
    }

    /// The element command `cmd` of a list of `cmds` commands draws for: [`PaintIndex::owners`]'s for that one
    /// command, found without listing the rest.
    pub fn owner(&self, layout: &LayoutResult, cmds: usize, cmd: usize) -> Option<NodeId> {
        if cmd >= cmds {
            return None;
        }
        for (t, text) in layout.texts.iter().enumerate().rev() {
            if !self.culled(t, true) && self.text_cmds(t).is_some_and(|r| r.end <= cmds && r.contains(&cmd)) {
                return Some(text.owner);
            }
        }
        // The innermost box holding it: the shortest span, the one sorted last of equal ones.
        let mut best: Option<(usize, usize, NodeId)> = None;
        for (i, b) in self.boxes.iter().enumerate() {
            if !b.is_painted() || self.culled(i, false) || b.decor.start == NO_CMD {
                continue;
            }
            let r = b.extent();
            let (start, end) = (r.start as usize, (r.end as usize).min(cmds));
            if !(start..end).contains(&cmd) {
                continue;
            }
            let Some(node) = layout.boxes.get(i).map(|b| b.node) else {
                continue;
            };
            let len = end - start;
            if best.is_none_or(|(shortest, at, _)| len < shortest || (len == shortest && start >= at)) {
                best = Some((len, start, node));
            }
        }
        best.map(|(_, _, node)| node)
    }

    /// Why a [`patch`], [`scroll`], [`slide`] or [`splice`] turned its change down (returned `None` or false)
    /// since this was last asked, or `None` when none did. Taking it clears it, so a reason read is the one
    /// the call just made gave.
    pub fn take_fallback(&mut self) -> Option<Fallback> {
        self.fallback.take()
    }

    /// How many times [`rebuild`] built the list whole, for telling what a change cost: a patch or a splice
    /// doesn't count.
    pub fn builds(&self) -> u64 {
        self.builds
    }

    /// How many times [`splice`] took a change in what scroll containers hold.
    pub fn splices(&self) -> u64 {
        self.splices
    }

    /// Takes back a list of changed commands that [`patch`] or [`scroll`] handed out, for the next to fill
    /// rather than allocate its own.
    pub fn give_back(&mut self, mut ranges: Vec<Range<usize>>) {
        if ranges.capacity() > self.work.spare.capacity() {
            ranges.clear();
            self.work.spare = ranges;
        }
    }

    /// Whether the last [`patch`] spliced the list, putting commands in or taking them out (a background that
    /// shows on hover, a box that starts a fade drawn again with its layer), or the last [`slide`] did and a
    /// renderer can splice it in: [`PaintIndex::take_splice`] hands it out, or says a renderer takes the list
    /// whole.
    pub fn spliced(&self) -> bool {
        self.edit_ok || self.edit_whole
    }

    /// What the [`slide`] or [`patch`] just made did to the list, with `changed` (what the [`scroll`] after it, or
    /// the patch, changed in place), when a renderer can splice it in: `None` (taking `changed` back) when the
    /// slide or patch cut or added a layer, mask, filter or canvas.
    pub fn take_splice(&mut self, changed: Vec<Range<usize>>) -> Option<Splice> {
        if !std::mem::take(&mut self.edit_ok) | std::mem::take(&mut self.edit_whole) {
            self.give_back(changed);
            return None;
        }
        let mut edit = std::mem::take(&mut self.edit);
        edit.changed = changed;
        Some(edit)
    }

    /// The element the last splice a renderer can't take was for (see [`PaintIndex::take_splice`]), when paint
    /// could tell.
    pub fn take_unspliced(&mut self) -> Option<NodeId> {
        self.unspliced.take()
    }

    /// The element that drew what a renderer can't splice in (a layer, mask, filter or canvas) in the first of
    /// `runs`, in `list` as this index places it in `layout`, that holds such a thing, when one does.
    pub(crate) fn unspliced_in(
        &self,
        layout: &LayoutResult,
        list: &DisplayList,
        runs: &[Range<usize>],
    ) -> Option<NodeId> {
        let r = runs.iter().find(|r| !Cmd::splice_in_groups(&list.cmds[(*r).clone()]))?;
        let groups = |c: &Cmd| {
            matches!(
                c,
                Cmd::PushProjection(_)
                    | Cmd::PopProjection
                    | Cmd::PushTransform(_)
                    | Cmd::PopTransform
                    | Cmd::PushOpacity { .. }
                    | Cmd::PopOpacity
                    | Cmd::PushClip(_)
                    | Cmd::PushClipPath(_)
                    | Cmd::PopClip
            )
        };
        let at = list.cmds[r.clone()].iter().position(|c| !c.draws_only() && !groups(c));
        let at = r.start + at.unwrap_or(0);
        self.owner(layout, list.cmds.len(), at)
    }

    /// Takes back a splice that [`PaintIndex::take_splice`] handed out, for the next slide to fill rather than
    /// allocate its own.
    pub fn give_back_splice(&mut self, mut edit: Splice) {
        self.give_back(std::mem::take(&mut edit.changed));
        if edit.cut.capacity() + edit.added.capacity() > self.edit.cut.capacity() + self.edit.added.capacity() {
            edit.cut.clear();
            edit.added.clear();
            self.edit = edit;
        }
    }
}

/// A command range a patch replaces, and where its replacement starts in the builder's commands: indices as
/// `u32`s, half the room of `usize`s, in a list as long as the commands a restyle changes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Edit {
    pub(crate) start: u32,
    pub(crate) end: u32,
    pub(crate) from: u32,
}

impl Edit {
    #[inline]
    pub(crate) fn new(range: Range<usize>, from: usize) -> Edit {
        Edit {
            start: range.start as u32,
            end: range.end as u32,
            from: from as u32,
        }
    }
}

/// The lists [`patch`] fills: the edits it makes (the range of the list each replaces, and where its commands
/// start in the builder's), the texts it redraws, and the commands that changed.
#[derive(Clone, Debug, Default)]
pub(crate) struct PatchWork {
    pub(crate) edits: Vec<Edit>,
    /// The texts to repaint, and whether each was laid out again.
    pub(crate) texts: Vec<(u32, bool)>,
    /// Glyph runs recolored in place: the command, and its new color.
    pub(crate) recolors: Vec<(usize, Color)>,
    /// Boxes' fills and borders recolored in place: the command, and its new colors.
    pub(crate) decor_colors: Vec<(usize, DecorColor)>,
    pub(crate) changed: Vec<Range<usize>>,
    /// Animations to draw over what they drew, once nothing else can fail: the box, and where it draws.
    pub(crate) lotties: Vec<(usize, draw::LottieFit)>,
    /// A bit per command, marking those that changed, to merge many changes in order without sorting them.
    pub(crate) marks: Vec<u64>,
    /// The builder's list of what a text drew from, kept between builds.
    pub(crate) text_runs: Vec<TextRun>,
    /// The builder's list of the running tracks' elements and properties ([`Running`]), kept between builds.
    pub(crate) running: Vec<(NodeId, Animatable)>,
    /// The list of changed commands the next patch or scroll hands out, given back with
    /// [`PaintIndex::give_back`].
    pub(crate) spare: Vec<Range<usize>>,
    /// The scrollbars a scroll draws, before they replace those in the list.
    pub(crate) bars: Vec<Cmd>,
    /// The boxes whose decor a patch draws in another number of commands, and what's drawn where one had none.
    pub(crate) resizes: Vec<resize::Resize>,
    /// The boxes a patch draws again whole, what they hold too (see [`redraw`](crate::paint::redraw)).
    pub(crate) redraws: Vec<redraw::Redraw>,
    pub(crate) near: resize::Near,
    /// The tree the layout's list is drawn in, to tell what's at the place of one drawn now and not before.
    pub(crate) holders: resize::Holders,
}

/// One thing a text drew from (see `PaintIndex::text_runs`). Every text on a page keeps one at least, so it's 20 bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TextRun {
    /// An inline element over some of its text, which draws a background or border behind it when decorated.
    Span(NodeId),
    /// Animated text-shadow pass, relative to the text's first command, and its CSS list entry.
    TextShadow { node: NodeId, command: u32, slot: u32 },
    /// Centered foreground outline, relative to the text's first command.
    TextStroke { node: NodeId, command: u32 },
    /// Decoration commands for one inline fragment, relative to the text's first command. Its [`TextRun::Area`] is next.
    Fragment {
        node: NodeId,
        start: u32,
        end: u32,
        mask: u8,
    },
    /// Where the fragment before it is.
    Area(Rect),
    /// A foreground glyph run and its exact command offset, relative to the text's first command.
    /// Keeps shadows, ellipses and equal colors from making animation bindings ambiguous.
    Glyphs {
        node: NodeId,
        drawn: bool,
        style: u32,
        command: u32,
    },
    /// A run of nothing but inline boxes, which draw themselves: it draws nothing, unless its element's text is adorned
    /// (underlined, say).
    Boxes(NodeId),
    /// Lines of the text end in an ellipsis, so it's drawn again rather than recolored or moved.
    Cut,
    /// An inline element's fade (see `fade.rs`), relative to the text's first command, for its opacity's
    /// track to be tied to.
    Fade { node: NodeId, command: u32 },
}

const _: () = assert!(size_of::<TextRun>() == 20);

/// Where a line of text overflowing a container that asks for an ellipsis is cut: its glyphs `hidden`, its last or
/// for text read from the right its first, aren't drawn, and the ellipsis is, from `x` on the baseline at `y` (in the paragraph, aligned), shaped in the
/// font, size and style of the glyph that crossed the edge.
#[derive(Clone, Debug)]
pub(crate) struct Cut {
    pub(crate) line: usize,
    pub(crate) hidden: Range<usize>,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) style: u32,
    pub(crate) ellipsis: Arc<Paragraph>,
    /// Where on the page it's drawn, from its text's top left, when it stands upright in a vertical line.
    pub(crate) upright: Option<(f32, f32)>,
}

impl Cut {
    /// Whether glyph `g` of line `line` is cut, by any of `cuts`.
    pub(crate) fn hides(cuts: &[Cut], line: usize, g: usize) -> bool {
        cuts.iter().any(|c| c.line == line && c.hidden.contains(&g))
    }

    /// The ellipsis's glyphs, placed in the paragraph.
    pub(crate) fn glyphs(&self) -> impl Iterator<Item = GlyphPos> + '_ {
        let base = self.ellipsis.lines.first().map_or(0.0, |l| l.baseline);
        self.ellipsis.glyphs.iter().map(move |e| GlyphPos {
            glyph: e.glyph,
            x: self.x + e.x,
            y: self.y + e.y - base,
        })
    }
}

/// What ends a cut line.
pub(crate) const ELLIPSIS: &str = "\u{2026}";

/// A patch that gives a glyph run room to grow also invalidates its paragraph key. Only one
/// of those is needed at a time, even for a counter that changes length every frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TextKey {
    /// Two texts with the same paragraph and alignment draw the same glyphs.
    Paragraph {
        paragraph: u64,
        align: u16,
        /// The alignment width as bits, zero for start-aligned text.
        width: u32,
        /// The direction of the lines and which glyphs stand upright.
        frame: crate::layout::Frame,
        upright: u64,
    },
    /// No reusable paragraph. Where the run's room ends in the list's glyphs, or zero for none.
    Patched(u32),
}

pub(crate) const NO_KEY: TextKey = TextKey::Patched(0);
#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<TextKey>() == 24);

impl TextKey {
    /// An exact encoding. Each of the four choices for justification takes two bits,
    /// so even a justified paragraph fits beside the frame and width in one word.
    #[inline]
    fn alignment(align: TextAlign) -> u16 {
        use crate::text::{JustifyBy, LineAlign};
        let line = |a| -> u16 {
            match a {
                LineAlign::Left => 0,
                LineAlign::Right => 1,
                LineAlign::Center => 2,
                LineAlign::Justify => 3,
            }
        };
        match align {
            TextAlign::Left => 0,
            TextAlign::Right => 1,
            TextAlign::Center => 2,
            TextAlign::SpaceBetween => 3,
            TextAlign::SpaceAround => 4,
            TextAlign::Justify(j) => {
                let by = match j.by {
                    JustifyBy::Auto => 0,
                    JustifyBy::Words => 1,
                    JustifyBy::Characters => 2,
                };
                0x100 | (by << 6) | (line(j.start) << 4) | (line(j.last) << 2) | line(j.lines)
            }
        }
    }

    /// Whether `a` and `b` have the same paragraph and key, without reading the paragraph: `a` may be in a
    /// layout that [lent](Held::Lent) it on.
    #[inline]
    pub(crate) fn same(a: &TextLayout, b: &TextLayout) -> bool {
        let width = |t: &TextLayout| {
            if t.align == TextAlign::Left {
                0
            } else {
                t.align_width.to_bits()
            }
        };
        Held::ptr_eq(&a.paragraph, &b.paragraph)
            && a.align == b.align
            && width(a) == width(b)
            && a.frame == b.frame
            && a.upright == b.upright
    }

    #[inline]
    pub(crate) fn of(t: &TextLayout) -> TextKey {
        TextKey::Paragraph {
            paragraph: t.paragraph.id,
            align: Self::alignment(t.align),
            width: if t.align == TextAlign::Left {
                0
            } else {
                t.align_width.to_bits()
            },
            frame: t.frame,
            upright: t.upright.bits(),
        }
    }
}

#[test]
fn text_keys_distinguish_all_alignments() {
    use crate::text::{Justify, JustifyBy, LineAlign};
    use TextAlign::{Center, Left, Right, SpaceAround, SpaceBetween};
    let mut seen = std::collections::BTreeSet::new();
    for align in [Left, Right, Center, SpaceBetween, SpaceAround] {
        assert!(seen.insert(TextKey::alignment(align)));
    }
    let sides = [LineAlign::Left, LineAlign::Right, LineAlign::Center, LineAlign::Justify];
    for lines in sides {
        for last in sides {
            for start in sides {
                for by in [JustifyBy::Auto, JustifyBy::Words, JustifyBy::Characters] {
                    let align = TextAlign::Justify(Justify { lines, last, start, by });
                    assert!(seen.insert(TextKey::alignment(align)), "{align:?}");
                }
            }
        }
    }
}

/// The list a rebuild replaces and where its texts' commands are (see [`PaintIndex`]), to move them from.
#[derive(Clone, Debug, Default)]
pub(crate) struct Prev {
    /// The scroll containers' windows and units, and whether their reaches hold for this build.
    pub(crate) windows: Vec<Window>,
    pub(crate) windows_by_box: Vec<u32>,
    pub(crate) units: Vec<Unit>,
    pub(crate) reaches_hold: bool,
    pub(crate) cmds: Vec<Cmd>,
    pub(crate) glyphs: Vec<GlyphPos>,
    pub(crate) texts: Vec<Range<u32>>,
    pub(crate) run_ranges: Vec<Range<u32>>,
    pub(crate) text_runs: Vec<TextRun>,
    pub(crate) keys: Vec<TextKey>,
    /// The texts the build that wrote `texts`, `run_ranges` and `keys` wrote: those not at their defaults.
    pub(crate) drawn_texts: Vec<u32>,
}

impl Prev {
    /// Takes the windows and units of `index`, which is built again, and leaves it these to fill.
    pub(crate) fn swap_windows(&mut self, index: &mut PaintIndex) {
        std::mem::swap(&mut self.windows, &mut index.windows);
        std::mem::swap(&mut self.windows_by_box, &mut index.windows_by_box);
        std::mem::swap(&mut self.units, &mut index.units);
    }
}

/// A text's place in `PaintIndex::run_ranges` once a patch changed how many runs it has: recolored from its layout.
pub(crate) const STALE_RUNS: Range<u32> = u32::MAX..u32::MAX;

/// Where one box's commands are in the list. Every rebuild writes one per box, so it's kept small (36 bytes):
/// positions are `u32`, and those that follow from others aren't kept. A box draws, in order: its
/// `PushTransform`, `PushLayer` or `PushOpacity`, clip path's `PushClipPath`, mask, `PushFilter` and group's
/// `PushTransform` (each when it has one, one command each but the mask), then its decor, its `PushClip` when its
/// overflow clips, its content, a scroll container's `PushTransform`, its children, its scrollbars and its
/// outline. So the ones before its decor are found back from where its decor starts, its clip is where its decor
/// ends and its content starts after that, and a scroll container's transform is where its content ends. Only
/// [`Builder::boxed`] writes one, and a patch rewrites commands only in place, so these hold.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BoxCmds {
    /// Its shadows, background and border.
    pub(crate) decor: Span,
    /// Leading decor commands following the CSS corner radii, before border images and seam underlays.
    pub(crate) radius_len: u32,
    /// Where an svg's or a lottie's drawing, inside its clip, ends (see [`BoxCmds::content`]).
    pub(crate) content_end: u32,
    /// How many commands its mask takes, from the clip to its region through `MaskContent`.
    mask_len: u32,
    /// Where a scroll container's scrollbars start, right before its `PopClip` (see [`scrollbar_cmds`]), or
    /// [`NO_CMD`].
    pub(crate) bars: u32,
    /// Its outline, after its children and outside its clip.
    pub(crate) outline: Span,
    /// The box of the group it's in, or [`NO_CMD`]: its transform, or what it draws when it's no group, is in
    /// that one's coordinates.
    pub(crate) space: u32,
    /// [`BoxCmds::PAINTED`] and the rest.
    flags: u16,
}

/// A box without one of the commands [`BoxCmds`] keeps the place of.
pub(crate) const NO_CMD: u32 = u32::MAX;

const _: () = assert!(size_of::<BoxCmds>() == 40);

impl BoxCmds {
    /// Whether the box was painted at all (it isn't at `opacity: 0`).
    pub(crate) const PAINTED: u16 = 1;
    /// Whether it opens nothing and draws nothing however it's laid out ([`Builder::draws_nothing`]), as a
    /// paragraph in a card doesn't: moving it or resizing it changes no command.
    pub(crate) const INERT: u16 = 1 << 1;
    /// Whether its element is of a kind that draws in its content box, an svg or a canvas
    /// ([`Builder::draws_by_kind`]), kept so a restyle needn't look at the element again.
    pub(crate) const BY_KIND: u16 = 1 << 2;
    /// It has a transform.
    pub(crate) const TRANSFORM: u16 = 1 << 3;
    /// Its opacity made a layer.
    pub(crate) const LAYER: u16 = 1 << 4;
    /// It has a clip path.
    pub(crate) const CLIP_PATH: u16 = 1 << 5;
    /// It has a mask.
    pub(crate) const MASK: u16 = 1 << 6;
    /// It has a filter.
    pub(crate) const FILTER: u16 = 1 << 7;
    /// It opens a group (see [`groups`]): what it draws, and what's under it, is in the group's coordinates.
    pub(crate) const GROUP: u16 = 1 << 8;
    /// Its overflow clips.
    pub(crate) const CLIP: u16 = 1 << 9;
    /// It's a scroll container, its content scrolled through a transform of its own.
    pub(crate) const SCROLL: u16 = 1 << 10;
    /// Its transform's command is a [`Cmd::PushProjection`] (a 3D transform seen in perspective).
    pub(crate) const PROJECTED: u16 = 1 << 11;
    /// Its element's parent has a box of its own (or it has no parent): no inline element around it takes part
    /// in its opacity, so [`Builder::box_fade`] needn't walk up to look. Unset, it's looked for.
    pub(crate) const BOXED_PARENT: u16 = 1 << 12;
    /// Everything that makes it open something.
    const OPENS: u16 = Self::TRANSFORM
        | Self::LAYER
        | Self::CLIP_PATH
        | Self::MASK
        | Self::FILTER
        | Self::GROUP
        | Self::CLIP
        | Self::SCROLL;

    /// A painted box opening what `flags` says, its mask `mask_len` commands long, its decor at `decor`.
    #[inline]
    pub(crate) fn painted(flags: u16, mask_len: usize, decor: Range<usize>, space: u32) -> BoxCmds {
        let decor = Span::new(decor);
        BoxCmds {
            decor,
            radius_len: 0,
            content_end: decor.end,
            mask_len: cmd_index(mask_len),
            bars: NO_CMD,
            outline: Span::default(),
            space,
            flags: flags | Self::PAINTED,
        }
    }

    #[inline]
    pub(crate) fn has(&self, flag: u16) -> bool {
        self.flags & flag != 0
    }

    #[inline]
    pub(crate) fn set(&mut self, flag: u16, on: bool) {
        self.flags = if on { self.flags | flag } else { self.flags & !flag };
    }

    /// Whether it opens anything: a transform, a layer, a clip, a mask, a scroll container's transform or a
    /// group's.
    pub(crate) fn opens(&self) -> bool {
        self.has(Self::OPENS)
    }

    /// Whether the box was painted with a parent that has a box, opening nothing but maybe a group and drawing nothing
    /// but its decor, as one drawn the short way is ([`Builder::plainly_boxed`]).
    #[inline]
    pub(crate) fn drawn_plain(&self) -> bool {
        let looked = Self::PAINTED | Self::BOXED_PARENT | Self::BY_KIND | Self::PROJECTED | Self::OPENS;
        self.flags & (looked & !Self::GROUP) == Self::PAINTED | Self::BOXED_PARENT
            && self.bars == NO_CMD
            && self.content().len() == 0
            && self.outline.len() == 0
    }

    /// Whether it opens something before its decor: a transform, a layer, a clip path, a mask, a filter or a
    /// group.
    pub(crate) fn opens_before_decor(&self) -> bool {
        self.has(Self::TRANSFORM | Self::LAYER | Self::CLIP_PATH | Self::MASK | Self::FILTER | Self::GROUP)
    }

    /// Whether the box was painted at all.
    #[inline]
    pub(crate) fn is_painted(&self) -> bool {
        self.has(Self::PAINTED)
    }

    #[inline]
    pub(crate) fn inert(&self) -> bool {
        self.has(Self::INERT)
    }

    #[inline]
    pub(crate) fn by_kind(&self) -> bool {
        self.has(Self::BY_KIND)
    }

    /// The commands before its decor, found back from where it starts: its transform's, its layer's, its clip
    /// path's, its mask's start, its filter's and its group's places, each [`NO_CMD`] without one.
    fn before_decor(&self) -> [u32; 6] {
        let mut at = self.decor.start;
        let mut back = |flag: u16, n: u32| {
            if self.has(flag) {
                at -= n;
                at
            } else {
                NO_CMD
            }
        };
        let group = back(Self::GROUP, 1);
        let filter = back(Self::FILTER, 1);
        let mask = back(Self::MASK, self.mask_len);
        let clip_path = back(Self::CLIP_PATH, 1);
        let layer = back(Self::LAYER, 1);
        let transform = back(Self::TRANSFORM, 1);
        [transform, layer, clip_path, mask, filter, group]
    }

    /// All it drew, what it holds too: from what it opens first to after what it closes last.
    pub(crate) fn extent(&self) -> Range<u32> {
        let start = self
            .before_decor()
            .into_iter()
            .min()
            .unwrap_or(NO_CMD)
            .min(self.decor.start);
        let flag = |f: u16| u32::from(self.has(f));
        let closes = flag(Self::GROUP)
            + flag(Self::FILTER)
            + 2 * flag(Self::MASK)
            + flag(Self::CLIP_PATH)
            + flag(Self::LAYER)
            + flag(Self::TRANSFORM);
        start..self.outline.end + closes
    }

    pub(crate) fn transform(&self) -> Option<usize> {
        self.has(Self::TRANSFORM).then(|| self.before_decor()[0] as usize)
    }

    /// Whether its [`BoxCmds::transform`] is a projection.
    pub(crate) fn projected(&self) -> bool {
        self.has(Self::PROJECTED)
    }

    pub(crate) fn layer(&self) -> Option<usize> {
        self.has(Self::LAYER).then(|| self.before_decor()[1] as usize)
    }

    pub(crate) fn clip_path(&self) -> Option<usize> {
        self.has(Self::CLIP_PATH).then(|| self.before_decor()[2] as usize)
    }

    /// Its mask's commands, from the clip to its region through `MaskContent`.
    pub(crate) fn mask(&self) -> Option<Range<usize>> {
        self.has(Self::MASK).then(|| {
            let start = self.before_decor()[3] as usize;
            start..start + self.mask_len as usize
        })
    }

    pub(crate) fn filter(&self) -> Option<usize> {
        self.has(Self::FILTER).then(|| self.before_decor()[4] as usize)
    }

    /// The `PushTransform` its group opens, when it's one.
    pub(crate) fn group(&self) -> Option<usize> {
        self.has(Self::GROUP).then(|| self.decor.start as usize - 1)
    }

    /// Its `PushClip`, when its overflow clips: where its decor ends.
    pub(crate) fn clip(&self) -> Option<usize> {
        self.has(Self::CLIP).then_some(self.decor.end as usize)
    }

    /// An svg's or a lottie's drawing, inside its clip.
    #[inline]
    pub(crate) fn content(&self) -> Span {
        Span {
            start: self.decor.end + u32::from(self.has(Self::CLIP)),
            end: self.content_end,
        }
    }

    /// The `PushTransform` its content is scrolled through, when it's a scroll container: where its content
    /// ends.
    pub(crate) fn scroll(&self) -> Option<usize> {
        self.has(Self::SCROLL).then_some(self.content_end as usize)
    }

    pub(crate) fn bars(&self) -> Option<usize> {
        some_cmd(self.bars)
    }

    /// Moves its places by `f`, and the ends of its ranges by `end` (see [`splice::shift`]).
    pub(crate) fn shift(&mut self, f: impl Fn(u32) -> u32, end: impl Fn(u32) -> u32) {
        let span = |s: &mut Span| {
            (s.start, s.end) = (f(s.start), if s.end == s.start { f(s.end) } else { end(s.end) });
        };
        let content_empty = self.content().len() == 0;
        span(&mut self.decor);
        // An empty content is a place right after the decor (and the clip): it stays there.
        self.content_end = if content_empty {
            self.content().start
        } else {
            end(self.content_end)
        };
        if self.bars != NO_CMD {
            self.bars = f(self.bars);
        }
        span(&mut self.outline);
    }

    /// Moves all its places by `at`.
    pub(crate) fn add(&mut self, at: u32) {
        self.decor = Span {
            start: self.decor.start + at,
            end: self.decor.end + at,
        };
        self.content_end += at;
        if self.bars != NO_CMD {
            self.bars += at;
        }
        self.outline = Span {
            start: self.outline.start + at,
            end: self.outline.end + at,
        };
    }
}

impl Default for BoxCmds {
    fn default() -> Self {
        BoxCmds {
            decor: Span::default(),
            radius_len: 0,
            content_end: 0,
            mask_len: 0,
            bars: NO_CMD,
            outline: Span::default(),
            space: NO_CMD,
            flags: 0,
        }
    }
}

/// A text's commands' place in the list, from where [`PaintIndex::texts`] keeps it.
#[inline]
pub(crate) fn wide(r: &Range<u32>) -> Range<usize> {
    r.start as usize..r.end as usize
}

/// [`wide`]'s inverse, for a range of the list's commands (which never number past `u32`).
#[inline]
pub(crate) fn narrow(r: Range<usize>) -> Range<u32> {
    r.start as u32..r.end as u32
}

impl PaintIndex {
    /// Whether every drawn box's places, found back from its decor and content (see [`BoxCmds`]), hold the
    /// commands they're for in `cmds`: checked once a splice or a slide moved them.
    pub(crate) fn places_hold(&self, cmds: &[Cmd]) -> bool {
        let is = |at: Option<usize>, ok: fn(&Cmd) -> bool| at.is_none_or(|a| cmds.get(a).is_some_and(ok));
        let transform = |c: &Cmd| matches!(c, Cmd::PushTransform(_));
        let projection = |c: &Cmd| matches!(c, Cmd::PushProjection(_));
        self.drawn_boxes.iter().all(|&i| {
            let bc = &self.boxes[i as usize];
            is(bc.transform(), if bc.projected() { projection } else { transform })
                && is(bc.layer(), |c| {
                    matches!(c, Cmd::PushLayer { .. } | Cmd::PushOpacity { .. })
                })
                // A clip path that's a rounded rectangle (a circle of a square) clips as a box's overflow does.
                && is(bc.clip_path(), |c| matches!(c, Cmd::PushClipPath(_) | Cmd::PushClip(_)))
                && is(bc.filter(), |c| matches!(c, Cmd::PushFilter(_)))
                && is(bc.group(), transform)
                && is(bc.clip(), |c| matches!(c, Cmd::PushClip(_) | Cmd::PushClipPath(_)))
                && is(bc.scroll(), transform)
        })
    }

    /// Where `self` puts a drawn box's, text's or scroll container child's commands other than `fresh` does,
    /// each said: a test's check that an index a patch moved has every place where a build puts it, empty ones
    /// too (where a later patch would put commands in).
    #[doc(hidden)]
    pub fn place_differences(&self, fresh: &PaintIndex) -> Vec<String> {
        let mut out = Vec::new();
        let sorted = |v: &[u32]| {
            let mut v = v.to_vec();
            v.sort_unstable();
            v
        };
        let (boxes, texts) = (sorted(&self.drawn_boxes), sorted(&self.drawn_texts));
        if boxes != sorted(&fresh.drawn_boxes) || texts != sorted(&fresh.drawn_texts) {
            out.push("other boxes or texts drawn".into());
            return out;
        }
        let places = |bc: &BoxCmds| {
            (
                bc.decor.range(),
                bc.radius_len,
                bc.content_end,
                bc.bars,
                bc.outline.range(),
                bc.flags,
            )
        };
        for &i in &boxes {
            let (a, b) = (places(&self.boxes[i as usize]), places(&fresh.boxes[i as usize]));
            if a != b {
                out.push(format!("box {i}: {a:?}, fresh {b:?}"));
            }
        }
        for &t in &texts {
            let (a, b) = (&self.texts[t as usize], &fresh.texts[t as usize]);
            if a != b {
                out.push(format!("text {t}: {a:?}, fresh {b:?}"));
            }
        }
        let drawn = |ix: &PaintIndex| -> Vec<(Item, Range<usize>)> {
            ix.units
                .iter()
                .filter(|u| u.drawn)
                .map(|u| (u.item, u.cmds.range()))
                .collect()
        };
        if drawn(self) != drawn(fresh) {
            out.push(format!("units {:?}, fresh {:?}", drawn(self), drawn(fresh)));
        }
        // The 3D scenes: their runs and planes, the boxes drawn in them, and the copies of their planes.
        let scenes = |ix: &PaintIndex| -> Vec<_> {
            ix.scenes
                .iter()
                .map(|d| {
                    let planes: Vec<u32> = d.scene.planes.iter().map(|p| p.i).collect();
                    (d.node, d.i, d.cmds.clone(), d.space, planes)
                })
                .collect()
        };
        if scenes(self) != scenes(fresh) {
            out.push(format!("scenes {:?}, fresh {:?}", scenes(self), scenes(fresh)));
        }
        if self.scene_boxes != fresh.scene_boxes {
            out.push(format!(
                "scene boxes {:?}, fresh {:?}",
                self.scene_boxes, fresh.scene_boxes
            ));
        }
        let copies = |ix: &PaintIndex| {
            let mut c = ix.copies.clone();
            c.order();
            c
        };
        if copies(self) != copies(fresh) {
            out.push(format!("copies {:?}, fresh {:?}", copies(self), copies(fresh)));
        }
        out
    }

    /// Text `t`'s commands' place in the list, if the index has it.
    #[inline]
    pub(crate) fn text_cmds(&self, t: usize) -> Option<Range<usize>> {
        self.texts.get(t).map(wide)
    }

    /// Where inline element `node`'s box on each line of text `t` is drawn, when something in it animates (see
    /// [`TextRun::Fragment`]).
    pub(crate) fn fragments_of(&self, t: usize, node: NodeId) -> impl Iterator<Item = Range<usize>> + '_ {
        let runs = self.run_ranges.get(t).filter(|r| **r != STALE_RUNS);
        let runs = runs.map_or(&[][..], |r| &self.text_runs[r.start as usize..r.end as usize]);
        let first = self.text_cmds(t).map_or(0, |r| r.start);
        runs.iter().filter_map(move |r| match *r {
            TextRun::Fragment {
                node: n, start, end, ..
            } if n == node => Some(first + start as usize..first + end as usize),
            _ => None,
        })
    }
}

/// The origin of the group last asked about, kept for the boxes after it in the same one.
#[derive(Clone, Copy)]
pub(crate) struct Origins {
    pub(crate) group: u32,
    pub(crate) origin: (f32, f32),
}

impl Default for Origins {
    fn default() -> Origins {
        Origins {
            group: NO_CMD,
            origin: (0.0, 0.0),
        }
    }
}

/// Whether nodes are in a sorted list, asked about mostly in order: each answer starts where the last left off, so
/// a patch of thousands of nodes walks the list once instead of searching it for each.
#[derive(Default)]
pub(crate) struct Sorted {
    /// How many of the list's entries come before the node last asked about.
    at: usize,
}

impl Sorted {
    /// Whether `node` is in `sorted`.
    #[inline]
    pub(crate) fn contains(&mut self, sorted: &[NodeId], node: NodeId) -> bool {
        let at = self.seek(sorted, node, |&n| n);
        sorted.get(at) == Some(&node)
    }

    /// Where the first of `sorted` (in order of `key`) at or after `node` is.
    #[inline]
    pub(crate) fn seek<T>(&mut self, sorted: &[T], node: NodeId, key: impl Fn(&T) -> NodeId) -> usize {
        // One before the last asked about is looked for from the start.
        if self.at > sorted.len() || (self.at > 0 && key(&sorted[self.at - 1]) >= node) {
            self.at = 0;
        }
        let rest = &sorted[self.at..];
        self.at += match rest.iter().take(4).position(|t| key(t) >= node) {
            Some(k) => k,
            None => rest.partition_point(|t| key(t) < node),
        };
        self.at
    }
}

/// Where the coordinates last asked about start in the layouts before and after a change, kept for the boxes
/// and texts after in the same ones (see [`PaintIndex::box_moved_in`]): the two last, for a card's boxes and
/// the next card, in what holds the cards.
#[derive(Clone, Copy, Default)]
pub struct Spaces {
    old: [Origins; 2],
    new: [Origins; 2],
}

impl Spaces {
    /// [`PaintIndex::origin`] for box `g` of `layout`, from `kept` when it's one of the last two.
    #[inline]
    fn of(kept: &mut [Origins; 2], layout: &LayoutResult, g: u32) -> (f32, f32) {
        if kept[0].group != g {
            if kept[1].group == g {
                kept.swap(0, 1);
            } else {
                Self::keep(kept, g, PaintIndex::origin(layout, g));
            }
        }
        kept[0].origin
    }

    /// Keeps `origin` as where box `g`'s coordinates start, the last asked about.
    #[inline]
    fn keep(kept: &mut [Origins; 2], g: u32, origin: (f32, f32)) {
        kept[1] = kept[0];
        kept[0] = Origins { group: g, origin };
    }
}

impl Origins {
    /// [`PaintIndex::origin`] for box `g`, from the last when it's the same box.
    #[inline]
    pub(crate) fn of(&mut self, layout: &LayoutResult, g: u32) -> (f32, f32) {
        if g != self.group {
            (self.group, self.origin) = (g, PaintIndex::origin(layout, g));
        }
        self.origin
    }
}

/// Where the coordinates of box `rect`'s group start: its corner, down to whole pixels, so that the group's
/// translation is by whole pixels and what's in it lands on the pixels it would without one.
#[inline]
pub(crate) fn group_origin(rect: Rect) -> (f32, f32) {
    (floor_px(rect.x), floor_px(rect.y))
}

/// `x` rounded down, inline: on baseline x86-64, `f32::floor` is a call into libc. One of 2^23 or more is whole
/// already.
#[inline]
pub(crate) fn floor_px(x: f32) -> f32 {
    if x.abs() >= 8_388_608.0 || x.is_nan() {
        return x;
    }
    let t = x as i32 as f32;
    if t > x { t - 1.0 } else { t }
}

/// The transform of a group at `origin` inside coordinates that start at `outer`.
#[inline]
pub(crate) fn group_transform(origin: (f32, f32), outer: (f32, f32)) -> Cmd {
    Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, origin.0 - outer.0, origin.1 - outer.1])
}

/// A place in the list kept by [`BoxCmds`], `None` at [`NO_CMD`].
#[inline]
pub(crate) fn some_cmd(at: u32) -> Option<usize> {
    (at != NO_CMD).then_some(at as usize)
}

/// A place in the list as a `u32`. A list of four billion commands (over half a terabyte) can't be built.
#[inline]
pub(crate) fn cmd_index(at: usize) -> u32 {
    u32::try_from(at)
        .ok()
        .filter(|&a| a != NO_CMD)
        .expect("a display list has fewer than 4294967295 commands")
}

/// A range of commands, as [`BoxCmds`] keeps it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Span {
    pub(crate) start: u32,
    pub(crate) end: u32,
}

impl Span {
    #[inline]
    pub(crate) fn new(r: Range<usize>) -> Span {
        Span {
            start: cmd_index(r.start),
            end: cmd_index(r.end),
        }
    }

    #[inline]
    pub(crate) fn range(self) -> Range<usize> {
        self.start as usize..self.end as usize
    }

    #[inline]
    pub(crate) fn len(self) -> usize {
        (self.end - self.start) as usize
    }
}

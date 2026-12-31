//! A patch that changes what a box opens, or whether it's drawn at all (a transform that comes or goes as a
//! transition starts or ends, the layer of a fade that starts or ends, a box faded in from nothing): the box and
//! what it holds are drawn again where they go, their old commands cut, and every place in the index after them
//! moved, as a fresh build would have them, rather than the list being built again.
//!
//! A box draws itself and what it holds in one run of the list: one that was drawn is drawn again in place of
//! that run. One that wasn't, or drew nothing, goes right after the drawn item before it among the children of
//! the box it's drawn in (its parent, or the box it's lifted to by a `z-index` or placed in out of flow), or else
//! where those children start; everything else drawn at that place must be told to be before it or after it (as
//! [`resize`] tells them apart for a decor that had no commands), or else the list is built again.
//!
//! Text drawn in another number of commands than it was (text that drew nothing shows up) draws the box it's in
//! again whole too.
//!
//! A 3D scene a change is in is drawn again whole the same way, in the run of commands it drew: sorted and cut
//! again. When it draws as many commands as it did (a turning cube), they're written over the old ones, and only
//! those that differ are changed.

use super::*;
use ruin_css::sort::{Sort as _, Starts as _};

/// A box a patch draws again whole, with what it holds: box `i` and the `boxes` after it, the texts `texts`,
/// the run of commands it drew, `at..end` (empty where one that drew nothing goes), and the space it's drawn in.
/// One that drew nothing goes in as its parent's child `order`, the box `parent`. `scene` when it starts a 3D
/// scene the list draws; `unit` the scroll container's child it's in, or [`NO_CMD`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Redraw {
    i: u32,
    boxes: u32,
    texts: (u32, u32),
    at: u32,
    end: u32,
    space: u32,
    parent: u32,
    order: u32,
    scene: bool,
    unit: u32,
}

impl Redraw {
    /// Whether box `j` is drawn again with it.
    #[inline]
    pub(crate) fn holds(&self, j: usize) -> bool {
        (self.i as usize..(self.i + self.boxes) as usize).contains(&j)
    }

    /// Whether it drew nothing before, once [`plan`] has placed it.
    pub(crate) fn drew_nothing(&self) -> bool {
        self.at == self.end
    }

    /// The boxes drawn again.
    pub(crate) fn boxes<'a>(&self, layout: &'a LayoutResult) -> &'a [BoxLayout] {
        &layout.boxes[self.i as usize..(self.i + self.boxes) as usize]
    }

    /// Whether text `t` is drawn again with it.
    #[inline]
    pub(crate) fn holds_text(&self, t: usize) -> bool {
        (self.texts.0 as usize..self.texts.1 as usize).contains(&t)
    }
}

/// Queues box `i` to be drawn again whole, with what it holds. Fails when it can't be: it's in a scroll
/// container's child (drawn when in its window), but for a 3D scene drawn in one, which is drawn again in its run;
/// or what it holds isn't a run of boxes and texts.
pub(crate) fn queue(
    redraws: &mut Vec<Redraw>,
    index: &PaintIndex,
    layout: &LayoutResult,
    i: usize,
) -> Result<(), Fallback> {
    let unit = *index.box_units.get(i).ok_or(Fallback::RedrawInScroller)?;
    if unit != NO_CMD && index.drawn_scene(i).is_none_or(|s| s.cmds.is_empty()) {
        return Err(Fallback::RedrawInScroller);
    }
    let (boxes, texts) = splice::extent(layout, i).ok_or(Fallback::RedrawNotARun)?;
    redraws.push(Redraw {
        i: i as u32,
        boxes: boxes as u32,
        texts: (texts.start as u32, texts.end as u32),
        at: NO_CMD,
        end: NO_CMD,
        space: NO_CMD,
        parent: NO_CMD,
        order: 0,
        scene: false,
        unit,
    });
    Ok(())
}

/// Finds where each of `redraws` goes, before anything is written: fails when one can't be drawn again in place
/// (it holds a scroll container, or what's at the place it goes can't be told apart), or two meet. Those drawn
/// again with another are dropped.
pub(crate) fn plan(
    index: &PaintIndex,
    near: &mut resize::Near,
    holders: &mut resize::Holders,
    layout: &LayoutResult,
    styles: &Styles,
    redraws: &mut Vec<Redraw>,
) -> Result<(), Fallback> {
    holders.reset();
    redraws.order_by_key(|r| (r.i, std::cmp::Reverse(r.boxes)));
    let mut last = None;
    redraws.retain(|r| {
        let inside = last.is_some_and(|l: Redraw| l.holds(r.i as usize));
        if !inside {
            last = Some(*r);
        }
        !inside
    });
    for r in redraws.iter_mut() {
        let i = r.i as usize;
        // A scroll container's children are drawn by its window, which a build makes: one held, now or
        // before, is a rebuild.
        let range = i..i + r.boxes as usize;
        if index.windows.iter().any(|w| range.contains(&(w.scroller as usize)))
            || layout.boxes[range.clone()]
                .iter()
                .any(|b| styles.get(b.node).is_some_and(scrolls))
        {
            return Err(Fallback::RedrawHoldsScroller);
        }
        // A scene is drawn again in its run. A plane of one alone is a rebuild: it's copied for its pieces.
        let scene = index.drawn_scene(i);
        r.scene = scene.is_some();
        if let Some(s) = scene
            && !s.cmds.is_empty()
        {
            (r.at, r.end, r.space) = (s.cmds.start, s.cmds.end, s.space);
            continue;
        }
        if !r.scene && index.scene_boxes.binary_search(&(i as u32)).is_ok() {
            return Err(Fallback::Space3d);
        }
        let bc = &index.boxes[i];
        let run = bc.extent();
        if bc.is_painted() && !run.is_empty() {
            (r.at, r.end, r.space) = (run.start, run.end, bc.space);
        } else {
            // One that drew nothing goes where it is among what's drawn: where it was, if it was drawn.
            holders.of(layout);
            let Some((at, space, parent, order)) = place(index, layout, holders, i) else {
                return Err(Fallback::RedrawUnplaced);
            };
            if bc.is_painted() && run.start != at {
                return Err(Fallback::RedrawNotARun);
            }
            near.find_placed(index, holders, i, at);
            if !resize::told_apart(index, near, i, at) {
                return Err(Fallback::RedrawUnplaced);
            }
            (r.at, r.end, r.space, r.parent, r.order) = (at, at, space, parent, order);
        }
    }
    // In the order they're drawn, and [`apply`] draws them from the last: of two at one place, the one that had
    // commands there first, then the one that goes in before it. Those that go in at one place are children of
    // one box, in their order (with what's drawn between them drawing nothing); others there can't be told apart.
    redraws.order_by_key(|r| (r.at, r.end, r.order));
    let apart = redraws.windows(2).all(|w| {
        let together = w[0].at == w[0].end && w[1].at == w[1].end && w[0].at == w[1].at;
        w[0].end <= w[1].at && (!together || w[0].parent == w[1].parent)
    });
    if apart { Ok(()) } else { Err(Fallback::RedrawsOverlap) }
}

/// Where box `i`, which drew nothing, goes, the space it's drawn in, the box it's drawn in (as `holders` have it,
/// [`NO_CMD`] for a top-level item), and which of that box's children it is: right after the
/// drawn item before it among them, or where they start. `None` when the box it's in isn't drawn, or draws its
/// children in a scroll container's window.
fn place(
    index: &PaintIndex,
    layout: &LayoutResult,
    holders: &resize::Holders,
    i: usize,
) -> Option<(u32, u32, u32, u32)> {
    let (p, k) = holders.get(Item::Box(i))?;
    let (children, start, space) = if p == NO_CMD {
        // The top-level items are drawn from the list's start, in the page's coordinates.
        (layout.root(), 0, NO_CMD)
    } else {
        let pc = &index.boxes[p as usize];
        if !pc.is_painted() || index.box_units[p as usize] != NO_CMD || index.window(p as usize).is_some() {
            return None;
        }
        let start = pc.content_end + u32::from(pc.scroll().is_some());
        let space = if pc.group().is_some() { p } else { pc.space };
        (layout.children(&layout.boxes[p as usize]), start, space)
    };
    let before = children[..k as usize].iter().rev().find_map(|&c| match c {
        Item::Box(j) => index.boxes[j].is_painted().then(|| index.boxes[j].extent().end),
        Item::Text(t) => index.drawn_texts.contains(&(t as u32)).then(|| index.texts[t].end),
    });
    Some((before.unwrap_or(start), space, p, k))
}

/// How long an index's lists are before something is drawn again, for [`Drawn::since`].
pub(super) struct Marks {
    boxes: usize,
    texts: usize,
    scenes: usize,
    node_texts: usize,
}

impl Marks {
    pub(super) fn of(index: &PaintIndex) -> Marks {
        Marks {
            boxes: index.drawn_boxes.len(),
            texts: index.drawn_texts.len(),
            scenes: index.scenes.len(),
            node_texts: index.node_texts.len(),
        }
    }
}

/// What was drawn again apart from the list, its places from 0: taken out of the index while what's there makes room.
pub(super) struct Drawn {
    boxes: Vec<u32>,
    texts: Vec<u32>,
    scenes: Vec<DrawnScene>,
    /// How many of the index's `node_texts` are in order; those after them are its own.
    sorted: usize,
}

impl Drawn {
    /// What `index` has had added since `marks`.
    pub(super) fn since(marks: &Marks, index: &mut PaintIndex) -> Drawn {
        Drawn {
            boxes: index.drawn_boxes.split_off(marks.boxes),
            texts: index.drawn_texts.split_off(marks.texts),
            scenes: index.scenes.split_off(marks.scenes),
            sorted: marks.node_texts,
        }
    }

    /// Puts it back in `index`, now that its commands are in the list from `s` on.
    pub(super) fn place(self, index: &mut PaintIndex, s: u32) {
        for &j in &self.boxes {
            index.boxes[j as usize].add(s);
        }
        for &t in &self.texts {
            let range = &mut index.texts[t as usize];
            *range = range.start + s..range.end + s;
        }
        index.drawn_boxes.extend(self.boxes);
        index.drawn_texts.extend(self.texts);
        index.scenes.extend(self.scenes.into_iter().map(|mut d| {
            d.cmds = d.cmds.start + s..d.cmds.end + s;
            d
        }));
        let mut drew = index.node_texts.split_off(self.sorted);
        drew.order();
        drew.dedup();
        for x in drew {
            let at = index.node_texts.partition_point(|&y| y < x);
            if index.node_texts.get(at) != Some(&x) {
                index.node_texts.insert(at, x);
            }
        }
    }
}

/// Draws each of `redraws`, which [`plan`] placed, again: from the last, so the places before stay put. Records
/// the splice in `index` for [`PaintIndex::take_splice`]; `changed`, commands changed in place before, move too
/// (those cut go).
pub(crate) fn apply(
    b: &mut Builder<'_>,
    list: &mut DisplayList,
    index: &mut PaintIndex,
    near: &mut resize::Near,
    holders: &resize::Holders,
    redraws: &[Redraw],
    changed: &mut Vec<Range<usize>>,
) {
    let layout = b.layout;
    let mut edit = std::mem::take(&mut index.edit);
    edit.cut.clear();
    edit.added.clear();
    let (mut draws_only, mut in_place, mut unspliced) = (true, false, None);
    for r in redraws.iter().filter(|r| r.end > r.at && !r.scene) {
        let run = r.at as usize..r.end as usize;
        draws_only &= spliceable(&list.cmds[run.clone()], layout, r.i, &mut unspliced);
        edit.cut.push(run);
    }
    // The builder's own commands and glyphs (the patch's, written already) are kept aside while it draws into
    // the list's.
    let (cmds, glyphs) = (std::mem::take(&mut b.cmds), std::mem::take(&mut b.glyphs));
    // From the last: one that goes in where a later one went in already goes before it, which is after it then.
    for r in redraws.iter().rev() {
        let (i, s, e) = (r.i as usize, r.at, r.end);
        if s == e {
            near.find_placed(index, holders, i, s);
        }
        forget(index, i..i + r.boxes as usize, r.texts.0 as usize..r.texts.1 as usize);
        let (marks, glyphs_before) = (Marks::of(index), list.glyphs.len());
        b.glyphs = std::mem::take(&mut list.glyphs);
        b.index = Some(std::mem::take(index));
        (b.origin, b.space, b.unit) = (PaintIndex::origin(layout, r.space), r.space, r.unit);
        b.boxed(i);
        *index = b.index.take().expect("the index lent to the builder");
        list.glyphs = std::mem::take(&mut b.glyphs);
        let n = b.cmds.len() as u32;
        let new = Drawn::since(&marks, index);
        // A scene that drew as many commands as it did is written over what it drew, as a patch is, unless a group
        // starts or ends elsewhere among them: one box lost its background as the next one got its own.
        let over = r.scene && s < e && in_step(&list.cmds[s as usize..e as usize], &b.cmds);
        if over {
            changed.retain(|c| c.end <= s as usize || c.start >= e as usize);
            write_over(list, index, &mut b.cmds, s as usize, glyphs_before, changed);
            in_place = true;
        } else {
            // A scene's run is cut here, as it is where it was: those after it were drawn first.
            if r.scene && e > s {
                let run = s as usize..e as usize;
                draws_only &= spliceable(&list.cmds[run.clone()], layout, r.i, &mut unspliced);
                edit.cut.push(run);
            }
            // What was there before moves past it, then it goes in.
            if s == e {
                resize::insert(list, index, near, i, s, n, changed);
            } else {
                changed.retain(|c| c.end <= s as usize || c.start >= e as usize);
                resize::replace(list, index, i, s, e, n, changed);
            }
            for c in list.cmds.splice(s as usize..e as usize, b.cmds.drain(..)) {
                if let Cmd::Glyphs { glyphs, .. } = c {
                    index.dead += glyphs.len();
                }
            }
        }
        new.place(index, s);
        // Those added after it (drawn before, from the last) move with what's after it.
        let by = i64::from(n) - i64::from(e - s);
        for a in edit.added.iter_mut() {
            *a = (a.start as i64 + by) as usize..(a.end as i64 + by) as usize;
        }
        if n > 0 && !over {
            let run = s as usize..(s + n) as usize;
            draws_only &= spliceable(&list.cmds[run.clone()], layout, r.i, &mut unspliced);
            edit.added.push(run);
        }
    }
    (b.cmds, b.glyphs) = (cmds, glyphs);
    index.scenes.order_by_key(|d| d.node);
    index.scene_boxes.sort_unstable();
    index.scene_boxes.dedup();
    edit.cut.order_by_start();
    edit.added.order_by_start();
    splice::merge_touching(&mut edit.cut);
    splice::merge_touching(&mut edit.added);
    // Scenes written over what they drew alone are a patch, to a renderer.
    let patch = in_place && edit.cut.is_empty() && edit.added.is_empty();
    index.edit = edit;
    // A splice a renderer can't take (a layer, mask or canvas cut or added) is a list built anew, to it.
    index.edit_ok = draws_only && !patch;
    index.edit_whole = !draws_only;
    index.unspliced = unspliced;
    debug_assert!(index.places_hold(&list.cmds), "a redraw keeps every box's places");
}

/// Whether a renderer can splice in `cmds`, box `i`'s drawn again ([`Cmd::splice_in_groups`]): when it can't,
/// the box is why, unless one before it was.
fn spliceable(cmds: &[Cmd], layout: &LayoutResult, i: u32, why: &mut Option<NodeId>) -> bool {
    let ok = Cmd::splice_in_groups(cmds);
    if !ok && why.is_none() {
        *why = layout.boxes.get(i as usize).map(|b| b.node);
    }
    ok
}

/// Whether `now` can be written over `was`, one command for each: only draws go over other kinds of draws, so each
/// group and clip starts and ends where it did, and what's drawn is in the ones it was in.
fn in_step(was: &[Cmd], now: &[Cmd]) -> bool {
    was.len() == now.len()
        && was
            .iter()
            .zip(now)
            .all(|(a, b)| std::mem::discriminant(a) == std::mem::discriminant(b) || (a.draws_only() && b.draws_only()))
}

/// Writes the commands a scene drew again, `cmds`, over those it drew at `s`, as many: those that differ go in
/// and are `changed`. Text drawn as it was keeps its glyph run, the runs drawn again from `glyphs_before` on
/// going (or, when one is kept, dead).
fn write_over(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    cmds: &mut Vec<Cmd>,
    s: usize,
    glyphs_before: usize,
    changed: &mut Vec<Range<usize>>,
) {
    let (mut kept, mut unused) = (false, 0);
    for (k, cmd) in cmds.drain(..).enumerate() {
        let at = s + k;
        let old = &list.cmds[at];
        if same(old, &cmd, &list.glyphs) {
            if let Cmd::Glyphs { glyphs, .. } = cmd {
                unused += glyphs.len();
            }
            continue;
        }
        kept |= matches!(cmd, Cmd::Glyphs { .. });
        if let Cmd::Glyphs { glyphs, .. } = std::mem::replace(&mut list.cmds[at], cmd) {
            index.dead += glyphs.len();
        }
        changed.push(at..at + 1);
    }
    if kept {
        index.dead += unused;
    } else {
        list.glyphs.truncate(glyphs_before);
    }
}

/// Whether command `a` draws what `b` does, their glyph runs in `glyphs`.
fn same(a: &Cmd, b: &Cmd, glyphs: &[GlyphPos]) -> bool {
    match (a, b) {
        (
            Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                mask,
                origin,
                glyphs: x,
            },
            Cmd::Glyphs {
                font: f,
                size: sz,
                color: c,
                skew: sk,
                blur: bl,
                stroke: st,
                mask: m,
                origin: o,
                glyphs: y,
            },
        ) => {
            (font, size, color, skew, blur, stroke, mask, origin) == (f, sz, c, sk, bl, st, m, o)
                && glyphs[x.range()] == glyphs[y.range()]
        }
        _ => a == b,
    }
}

/// Puts where the boxes `boxes` and texts `texts` were in the index back to its defaults, as a fresh build
/// leaves what it doesn't draw, with the 3D scenes started in them and their planes.
pub(crate) fn forget(index: &mut PaintIndex, boxes: Range<usize>, texts: Range<usize>) {
    let within = |j: u32| boxes.contains(&(j as usize));
    index.scenes.retain(|d| !within(d.i));
    index.scene_boxes.retain(|&j| !within(j));
    index.copies.retain(|&(j, _)| !within(j));
    let PaintIndex {
        boxes: box_cmds,
        drawn_boxes,
        texts: text_cmds,
        drawn_texts,
        keys,
        run_ranges,
        text_space,
        glyph_room,
        node_texts,
        dead,
        ..
    } = index;
    drawn_boxes.retain(|&j| !boxes.contains(&(j as usize)));
    for bc in &mut box_cmds[boxes] {
        *bc = BoxCmds::default();
    }
    drawn_texts.retain(|&t| {
        let out = texts.contains(&(t as usize));
        if out {
            let t = t as usize;
            let runs = std::mem::replace(&mut run_ranges[t], 0..0);
            if runs != STALE_RUNS {
                *dead += runs.len();
            }
            text_cmds[t] = 0..0;
            keys[t] = NO_KEY;
            text_space[t] = (NO_CMD, false);
            glyph_room[t] = 0;
        }
        !out
    });
    node_texts.retain(|&(_, t)| !texts.contains(&(t as usize)));
}

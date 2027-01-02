//! Splicing a change in what boxes hold into a display list, rather than building it again: a row added to a
//! long list, one taken out, the rows after it moved; a line added to a feed, a text that shows up.
//!
//! The old layout and the new are matched by element. Every box and text is in both, in the same order, but for
//! whole children of scroll containers that clip (their [`Unit`]s) that are only in one, and what's in boxes
//! whose children changed otherwise, which are drawn again whole ([`redrawn`]). The index is renumbered to the
//! new layout; the children taken out, or moved out of their container's window, have their commands taken out
//! of the list; those added, or moved into the window, are drawn into it where they go; the boxes drawn again
//! are drawn in place of what they drew. The children that only moved are left for [`patch`](crate::paint::patch) to
//! move, as a change that keeps the list's shape is: a row that's a group has its transform rewritten, and a
//! child that isn't drawn has its reach moved with it.

use super::*;
use ruin_css::sort::{Sort as _, Starts as _};

mod redrawn;
use redrawn::Root;

/// A run of boxes (or texts) a change took out of the layout and the run it put in its place: at `at` in the old
/// layout's numbering, `gone` of them out and `new` in. `shift` is how far the ones after it moved, counting
/// every seam up to it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seam {
    at: u32,
    gone: u32,
    new: u32,
    shift: i64,
}

/// Where box (or text) `x` of the old layout, one that's in both, is in the new: from a map made by [`fill`].
#[inline]
fn mapped(map: &[u32], x: usize) -> usize {
    map[x] as usize
}

/// Where each of the `len` boxes (or texts) of the old layout is in the new, by its `seams`, or [`NO_CMD`] for
/// one taken out.
fn fill(map: &mut Vec<u32>, seams: &[Seam], len: usize) {
    map.clear();
    map.reserve(len);
    let (mut x, mut shift, mut s) = (0, 0i64, 0);
    while x < len {
        if let Some(seam) = seams.get(s).filter(|seam| seam.at as usize == x) {
            map.extend(std::iter::repeat_n(NO_CMD, (seam.gone as usize).min(len - x)));
            (x, shift, s) = (x + seam.gone as usize, seam.shift, s + 1);
            continue;
        }
        map.push((x as i64 + shift) as u32);
        x += 1;
    }
}

/// Where `item` of the old layout, one that's in both, is in the new.
#[inline]
fn mapped_item(boxes: &[u32], texts: &[u32], item: Item) -> Item {
    match item {
        Item::Box(i) => Item::Box(mapped(boxes, i)),
        Item::Text(t) => Item::Text(mapped(texts, t)),
    }
}

/// What a scroll container's children became, in order: one that's in both, by where it was among them; one
/// taken out, the same; one added, by where it is now.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Kept(u32),
    Gone(u32),
    New(u32),
}

/// How a unit's child changed: not at all; only moved, by so far, so its reach moves as far; or otherwise, so
/// its reach is worked out again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Was {
    Same,
    Moved([f32; 2]),
    Changed,
}

/// A splice's lists, kept between splices.
#[derive(Clone, Debug, Default)]
pub(crate) struct Work {
    boxes: Vec<Seam>,
    texts: Vec<Seam>,
    /// Where each old box and text is in the new layout (see [`fill`]).
    box_map: Vec<u32>,
    text_map: Vec<u32>,
    ops: Vec<Op>,
    /// The windows whose children changed, each with its run of `ops`.
    seamed: Vec<(u32, u32, u32)>,
    /// Parallel to the old units.
    was: Vec<Was>,
    /// The new units and windows, and where each new unit was in the old ([`NO_CMD`] for a child added).
    units: Vec<Unit>,
    windows: Vec<Window>,
    from: Vec<u32>,
    /// Parallel to the old units: where each is in the new, or [`NO_CMD`] for one taken out.
    map: Vec<u32>,
    /// The old units whose commands are taken out, the new units drawn now, and those not drawn now.
    drop: Vec<u32>,
    draw: Vec<u32>,
    culled: Vec<u32>,
    /// The ranges of commands taken out, in order.
    cuts: Vec<Range<u32>>,
    /// The texts of elements drawn by the splice, to merge in among the others.
    added: Vec<(NodeId, u32)>,
    /// The units drawn now, each with where its commands go ([`draw_units`]).
    places: Vec<Place>,
    /// The boxes whose children changed, drawn again whole, in box order.
    roots: Vec<Root>,
    /// What's drawn at the place of a root that drew nothing, and the tree of the layout it's found in.
    near: resize::Near,
    holders: resize::Holders,
}

/// A unit drawn into the list: where its commands go among those already there, its space, and the ends of
/// what it drew (commands, boxes, texts and 3D scenes) once drawn.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Place {
    at: u32,
    unit: u32,
    space: u32,
    cmds: u32,
    boxes: u32,
    texts: u32,
    scenes: u32,
    /// The drawn child of its window it goes right after, or [`NO_CMD`] at the start of the window.
    after: u32,
}

/// Brings `list` and `index`, built (and maybe patched) from `old`, to the shape of `layout`, a layout of the
/// same page in which children of scroll containers that clip were added or taken out, or children of other
/// boxes (and anything else may have moved or changed), as [`rebuild`] would have it but for what moved or
/// changed: those boxes' elements are pushed to `nodes`, and those texts to `texts`, for a [`patch`] to finish
/// with, as it does when the layout kept its shape. `nodes` holds the elements restyled since the list was drawn;
/// `texts` must be empty. Returns false, changing nothing, when the change is another kind: then the list is
/// built again. What it did to the list is recorded for [`PaintIndex::take_splice`], which hands it out when a
/// renderer can splice it in.
#[allow(clippy::too_many_arguments)]
pub fn splice(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    old: &LayoutResult,
    nodes: &mut Vec<NodeId>,
    texts: &mut Vec<usize>,
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> bool {
    crate::jobs::with_room_for(styles.deepest, || {
        splice_here(
            list, index, old, nodes, texts, tree, atoms, styles, layout, engine, viewport, media,
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn splice_here(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    old: &LayoutResult,
    nodes: &mut Vec<NodeId>,
    texts: &mut Vec<usize>,
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> bool {
    profiling::scope!("ruin splice paint");
    let canvas = PageCanvas::of(tree, atoms, styles, media).by;
    let (boxes, texts_now) = (old.boxes.len(), old.texts.len());
    // A window inside another's child would have to come and go with it: that's built again.
    index.fallback = if index.reaches_hold {
        Some(Fallback::ScrolledIntoNewChunk)
    } else if !texts.is_empty() {
        Some(Fallback::TextsPending)
    } else if !same_root(old, layout) {
        Some(Fallback::RootChanged)
    } else {
        index_mismatch(index, list, boxes, texts_now, canvas)
    };
    if index.fallback.is_some() {
        return false;
    }
    let mut work = std::mem::take(&mut index.splice);
    let mut b = Builder {
        tree,
        atoms,
        canvas_tag: atoms.get("canvas"),
        svg_tag: atoms.get("svg"),
        media,
        running: Running::of(media, std::mem::take(&mut index.work.running)),
        glyphs: Vec::new(),
        prev: None,
        text_runs: std::mem::take(&mut index.work.text_runs),
        cuts: Vec::new(),
        boxes: false,
        svg: std::mem::take(&mut index.svg),
        svg_gen: index.svg_gen,
        styles,
        layout,
        engine,
        viewport,
        canvas,
        cmds: std::mem::take(&mut index.scratch),
        index: None,
        lottie: std::mem::take(&mut index.lottie),
        svg_text: std::mem::take(&mut index.svg_text),
        readers: std::mem::take(&mut index.readers),
        svg_shapes: std::mem::take(&mut index.svg_shapes),
        svg_hit: None,
        svg_used: Default::default(),
        svg_patterns: Default::default(),
        svg_boxes: Default::default(),
        read_outside: std::cell::Cell::new(false),
        origin: (0.0, 0.0),
        space: NO_CMD,
        unit: NO_CMD,
        plain: Plain::of(media, layout),
        plane: None,
        showing: None,
    };
    let restyled = nodes.len();
    let diffed = diff(&mut work, &b, index, old, nodes, texts);
    index.fallback = diffed.err();
    let ok = diffed.is_ok();
    if ok {
        apply(&mut work, &mut b, list, index, old);
        debug_assert!(index.places_hold(&list.cmds), "a splice keeps every box's places");
    } else {
        nodes.truncate(restyled);
        texts.clear();
    }
    recycle_paths(&mut b.lottie, &mut b.cmds);
    index.scratch = b.cmds;
    index.work.text_runs = b.text_runs;
    index.work.running = b.running.keys;
    index.svg = b.svg;
    index.lottie = b.lottie;
    index.svg_text = b.svg_text;
    index.readers = b.readers;
    index.svg_shapes = b.svg_shapes;
    index.splice = work;
    ok
}

/// Moves the windows of the scroll containers `nodes` to their scroll offsets in `media`, when [`scroll`](crate::paint::scroll)
/// found one moved into a chunk that draws other children, with nothing else changed since the list was built or
/// patched: the children that left a window have their commands taken out of the list, and those that came into
/// it are drawn into it where they go, as [`rebuild`] would have them, so only what came into view is drawn.
/// [`scroll`](crate::paint::scroll) then moves the content. Returns false, changing nothing, when a child that came into
/// a window is or holds a scroll container that clips (its window would be new), or a window is in another's
/// child: then the list is built again.
#[allow(clippy::too_many_arguments)]
pub fn slide(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    nodes: &[NodeId],
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> bool {
    crate::jobs::with_room_for(styles.deepest, || {
        slide_here(list, index, nodes, tree, atoms, styles, layout, engine, viewport, media)
    })
}

#[allow(clippy::too_many_arguments)]
fn slide_here(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    nodes: &[NodeId],
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> bool {
    profiling::scope!("ruin slide paint");
    let canvas = PageCanvas::of(tree, atoms, styles, media).by;
    let (boxes, texts) = (layout.boxes.len(), layout.texts.len());
    // Not scrolled into another chunk: [`scroll`](crate::paint::scroll) said why.
    if !index.reaches_hold {
        index.fallback = index.fallback.or(Some(Fallback::NotAScroller));
        return false;
    }
    index.fallback = index_mismatch(index, list, boxes, texts, canvas);
    if index.fallback.is_some() {
        return false;
    }
    let mut work = std::mem::take(&mut index.splice);
    let Work {
        drop,
        draw,
        cuts,
        added,
        places,
        ..
    } = &mut work;
    (index.edit_ok, index.edit_whole, index.unspliced) = (false, false, None);
    drop.clear();
    draw.clear();
    cuts.clear();
    // The children that leave each window and those that come into it: of a sorted one, those in the span it had
    // or has now.
    let mut fits = true;
    for &node in nodes {
        let Some(w) = layout.box_index(node).and_then(|i| index.window(i)) else {
            continue;
        };
        let window = index.windows[w];
        let rect = window_rect(layout, media, window.scroller as usize);
        let units = &index.units[window.first as usize..(window.first + window.count) as usize];
        let looked = if window.sorted {
            let now = span_of(units, rect);
            window.span.0.min(now.0)..window.span.1.max(now.1)
        } else {
            0..window.count
        };
        for u in looked.map(|k| window.first + k) {
            let unit = index.units[u as usize];
            match (unit.drawn, into_window(unit.reach, rect)) {
                (true, false) => drop.push(u),
                (false, true) => {
                    fits &= !clips_scrolled(layout, styles, unit.item);
                    draw.push(u);
                }
                _ => {}
            }
        }
    }
    if !fits {
        index.splice = work;
        index.fallback = Some(Fallback::NewWindow);
        return false;
    }
    drop.sort_unstable();
    drop.dedup();
    draw.sort_unstable();
    draw.dedup();
    let mut b = Builder {
        tree,
        atoms,
        canvas_tag: atoms.get("canvas"),
        svg_tag: atoms.get("svg"),
        media,
        running: Running::of(media, std::mem::take(&mut index.work.running)),
        glyphs: Vec::new(),
        prev: None,
        text_runs: std::mem::take(&mut index.work.text_runs),
        cuts: Vec::new(),
        boxes: false,
        svg: std::mem::take(&mut index.svg),
        svg_gen: index.svg_gen,
        styles,
        layout,
        engine,
        viewport,
        canvas,
        cmds: std::mem::take(&mut index.scratch),
        index: None,
        lottie: std::mem::take(&mut index.lottie),
        svg_text: std::mem::take(&mut index.svg_text),
        readers: std::mem::take(&mut index.readers),
        svg_shapes: std::mem::take(&mut index.svg_shapes),
        svg_hit: None,
        svg_used: Default::default(),
        svg_patterns: Default::default(),
        svg_boxes: Default::default(),
        read_outside: std::cell::Cell::new(false),
        origin: (0.0, 0.0),
        space: NO_CMD,
        unit: NO_CMD,
        plain: Plain::of(media, layout),
        plane: None,
        showing: None,
    };
    // Out of view: their commands out of the list, and all they hold in their units, as a build leaves them.
    let mut units = std::mem::take(&mut index.units);
    cuts.extend(drop.iter().map(|&u| {
        let s = units[u as usize].cmds;
        s.start..s.end
    }));
    for &u in drop.iter() {
        (units[u as usize].drawn, units[u as usize].cmds) = (false, Span::default());
    }
    // What a renderer splices in: the cuts, merged, then what's added (once drawn), if all of it only draws.
    let mut edit = std::mem::take(&mut index.edit);
    edit.cut.clear();
    edit.added.clear();
    edit.cut.extend(
        cuts.iter()
            .filter(|r| !r.is_empty())
            .map(|r| r.start as usize..r.end as usize),
    );
    edit.cut.order_by_start();
    merge_touching(&mut edit.cut);
    let mut draws_only = edit.cut.iter().all(|r| Cmd::splice_in_groups(&list.cmds[r.clone()]));
    let windows = std::mem::take(&mut index.windows);
    let dead = cut(index, list, drop, cuts, &mut units, &windows);
    (index.units, index.windows) = (units, windows);
    for &u in drop.iter() {
        let item = index.units[u as usize].item;
        mark_culled(layout, index, item, u);
    }
    for &node in nodes {
        if let Some(i) = layout.box_index(node)
            && let Some(w) = index.window(i)
        {
            index.move_window(w, window_rect(layout, media, i));
        }
    }
    draw_units(&mut b, list, index, draw, added, places);
    sort_scenes(index);
    let mut before = 0;
    for p in places.iter() {
        let (start, end) = ((p.at + before) as usize, (p.at + p.cmds) as usize);
        before = p.cmds;
        if start < end {
            draws_only &= Cmd::splice_in_groups(&list.cmds[start..end]);
            edit.added.push(start..end);
        }
    }
    merge_touching(&mut edit.added);
    index.unspliced = if draws_only {
        None
    } else {
        index.unspliced_in(layout, list, &edit.added)
    };
    index.edit = edit;
    (index.edit_ok, index.edit_whole) = (draws_only, false);
    index.dead += dead;
    index.reaches_hold = false;
    index.splices += 1;
    recycle_paths(&mut b.lottie, &mut b.cmds);
    index.scratch = b.cmds;
    index.work.text_runs = b.text_runs;
    index.work.running = b.running.keys;
    index.svg = b.svg;
    index.lottie = b.lottie;
    index.svg_text = b.svg_text;
    index.readers = b.readers;
    index.svg_shapes = b.svg_shapes;
    index.splice = work;
    attach_tracks(list, index, tree, styles, layout, viewport, media, &mut Vec::new());
    debug_assert!(index.places_hold(&list.cmds), "a slide keeps every box's places");
    true
}

/// Puts the index's 3D scenes back in order, by the elements starting them, and the boxes drawn in them, once
/// some were drawn anew.
fn sort_scenes(index: &mut PaintIndex) {
    index.scenes.order_by_key(|d| d.node);
    index.scene_boxes.sort_unstable();
    index.scene_boxes.dedup();
}

/// Whether `old` and `new` have the same top-level items, of the same elements: an out-of-flow box whose
/// containing block is the viewport is one, and another taking its place takes its number too.
fn same_root(old: &LayoutResult, new: &LayoutResult) -> bool {
    let (a, b) = (old.root(), new.root());
    a.len() == b.len()
        && a.iter().zip(b).all(|(&x, &y)| match (x, y) {
            (Item::Box(x), Item::Box(y)) => old.boxes[x].node == new.boxes[y].node,
            (Item::Text(x), Item::Text(y)) => old.texts[x].owner == new.texts[y].owner,
            _ => false,
        })
}

/// Joins ranges, in order of where they start, that touch or are in each other: what a box drawn again draws has in it
/// what came near the view in the same change.
pub(crate) fn merge_touching(ranges: &mut Vec<Range<usize>>) {
    let mut n = 0;
    for k in 0..ranges.len() {
        let r = ranges[k].clone();
        if n > 0 && r.start <= ranges[n - 1].end {
            ranges[n - 1].end = ranges[n - 1].end.max(r.end);
        } else {
            ranges[n] = r;
            n += 1;
        }
    }
    ranges.truncate(n);
}

/// The boxes of the subtree at box `i` (a run from it) and its texts (a run too), or `None` when they aren't
/// runs.
pub(crate) fn extent(l: &LayoutResult, i: usize) -> Option<(usize, Range<usize>)> {
    fn walk(l: &LayoutResult, item: Item, boxes: &mut (usize, usize), texts: &mut (usize, usize, usize)) {
        match item {
            Item::Text(t) => *texts = (texts.0.min(t), texts.1.max(t + 1), texts.2 + 1),
            Item::Box(i) => {
                *boxes = (boxes.0 + 1, boxes.1.max(i));
                for &child in l.children(&l.boxes[i]) {
                    walk(l, child, boxes, texts);
                }
            }
        }
    }
    let (mut boxes, mut texts) = ((0, i), (usize::MAX, 0, 0));
    walk(l, Item::Box(i), &mut boxes, &mut texts);
    if boxes.1 + 1 != i + boxes.0 {
        return None;
    }
    if texts.2 == 0 {
        return Some((boxes.0, 0..0));
    }
    (texts.1 - texts.0 == texts.2).then_some((boxes.0, texts.0..texts.1))
}

/// The seams between `old` and `new`, found by walking their boxes together: a box only in `old` starts a
/// subtree taken out, one only in `new` a subtree added, and what a box that isn't a scroll container holds is
/// one when its children changed (it's one of `roots`, drawn again whole). Fails when there are none, or a box
/// is in both but somewhere else, or a box whose children changed can't be drawn again whole (one in a 3D scene's
/// plane, which may be copied for its pieces, can't).
#[allow(clippy::too_many_arguments)]
fn seams(
    old: &LayoutResult,
    new: &LayoutResult,
    index: &PaintIndex,
    styles: &Styles,
    near: &mut resize::Near,
    holders: &mut resize::Holders,
    boxes: &mut Vec<Seam>,
    texts: &mut Vec<Seam>,
    roots: &mut Vec<Root>,
) -> Result<(), Fallback> {
    let (ob, nb) = (&old.boxes, &new.boxes);
    let (mut i, mut j) = (0, 0);
    let mut shift = 0i64;
    let mut text = |texts: &mut Vec<Seam>, at: usize, gone: usize, new: usize| {
        let at = at as u32;
        if texts.last().is_some_and(|l| l.at > at) {
            return false;
        }
        shift += new as i64 - gone as i64;
        texts.push(Seam {
            at,
            gone: gone as u32,
            new: new as u32,
            shift,
        });
        true
    };
    let mut acc = 0i64;
    while i < ob.len() || j < nb.len() {
        if i < ob.len() && j < nb.len() && ob[i].node == nb[j].node {
            if index.boxes[i].scroll().is_some() || redrawn::same_children(old, new, i, j) {
                (i, j) = (i + 1, j + 1);
                continue;
            }
            // One drawn in a 3D scene is in a plane, which may be copied for its pieces.
            if index.scene_boxes.binary_search(&(i as u32)).is_ok() {
                return Err(Fallback::Space3d);
            }
            // What it holds is drawn again: one seam, after it.
            let Some(root) = redrawn::root(old, new, index, styles, near, holders, i, j) else {
                return Err(Fallback::LayoutReshaped);
            };
            let (gone, added) = (root.boxes.0 - 1, root.boxes.1 - 1);
            if gone > 0 || added > 0 {
                acc += i64::from(added) - i64::from(gone);
                boxes.push(Seam {
                    at: i as u32 + 1,
                    gone,
                    new: added,
                    shift: acc,
                });
            }
            let (to, tn) = (root.old_texts(), root.new_texts());
            if !to.is_empty() || !tn.is_empty() {
                let at = if to.is_empty() {
                    tn.start as i64 - texts.last().map_or(0, |l| l.shift)
                } else {
                    to.start as i64
                };
                if at < 0 || !text(texts, at as usize, to.len(), tn.len()) {
                    return Err(Fallback::LayoutReshaped);
                }
            }
            roots.push(root);
            (i, j) = (i + root.boxes.0 as usize, j + root.boxes.1 as usize);
            continue;
        }
        if i < ob.len() && new.box_index(ob[i].node).is_none() {
            let Some((n, t)) = extent(old, i) else {
                return Err(Fallback::LayoutReshaped);
            };
            if !t.is_empty() && !text(texts, t.start, t.len(), 0) {
                return Err(Fallback::LayoutReshaped);
            }
            acc -= n as i64;
            boxes.push(Seam {
                at: i as u32,
                gone: n as u32,
                new: 0,
                shift: acc,
            });
            i += n;
            continue;
        }
        if j < nb.len() && old.box_index(nb[j].node).is_none() {
            let Some((n, t)) = extent(new, j) else {
                return Err(Fallback::LayoutReshaped);
            };
            // Where its texts go among the old ones: as far back as the texts added and taken out so far moved
            // them.
            let at = t.start as i64 - texts.last().map_or(0, |l| l.shift);
            if !t.is_empty() && (at < 0 || !text(texts, at as usize, 0, t.len())) {
                return Err(Fallback::LayoutReshaped);
            }
            acc += n as i64;
            boxes.push(Seam {
                at: i as u32,
                gone: 0,
                new: n as u32,
                shift: acc,
            });
            j += n;
            continue;
        }
        return Err(Fallback::LayoutReshaped);
    }
    if boxes.is_empty() && roots.is_empty() {
        return Err(Fallback::LayoutReshaped);
    }
    Ok(())
}

/// Marks unit `u` (if it's one) as changed.
#[inline]
fn change(was: &mut [Was], u: u32) {
    if let Some(w) = was.get_mut(u as usize) {
        *w = Was::Changed;
    }
}

/// Marks unit `u` as moved by `by`, unless it changed otherwise.
#[inline]
fn moved(was: &mut [Was], u: u32, by: [f32; 2]) {
    if let Some(w) = was.get_mut(u as usize)
        && *w == Was::Same
    {
        *w = Was::Moved(by);
    }
}

/// For a box or text at `a` in the old layout and `b` in the new, in a child of a scroll container (unit `u`,
/// whose item is `root`, at `ra` and `rb`): how the child changed, as [`PaintIndex::culled_moved`] tells it, but
/// for the child only moving, its size the same, which moves its reach.
#[inline]
fn unit_change(was: &mut [Was], u: u32, is_root: bool, a: Rect, b: Rect, ra: Rect, rb: Rect) {
    if is_root {
        if a != b {
            if (a.w, a.h) == (b.w, b.h) {
                moved(was, u, [b.x - a.x, b.y - a.y]);
            } else {
                change(was, u);
            }
        }
    } else if (a.x - ra.x, a.y - ra.y, a.w, a.h) != (b.x - rb.x, b.y - rb.y, b.w, b.h) {
        change(was, u);
    }
}

/// Matches `old` with the builder's layout, and works out the new units and windows, and what moved or changed:
/// see [`splice`]. False when the change isn't one a splice takes; nothing in `index` is changed either way.
fn diff(
    work: &mut Work,
    b: &Builder<'_>,
    index: &PaintIndex,
    old: &LayoutResult,
    nodes: &mut Vec<NodeId>,
    texts: &mut Vec<usize>,
) -> Result<(), Fallback> {
    let new = b.layout;
    let Work {
        boxes: box_seams,
        texts: text_seams,
        box_map,
        text_map,
        ops,
        seamed,
        was,
        units,
        windows,
        from,
        map,
        drop,
        draw,
        culled,
        cuts,
        added: _,
        places: _,
        roots,
        near,
        holders,
    } = work;
    for v in [&mut *drop, &mut *draw, &mut *culled, &mut *map, &mut *from] {
        v.clear();
    }
    box_seams.clear();
    text_seams.clear();
    ops.clear();
    seamed.clear();
    units.clear();
    windows.clear();
    cuts.clear();
    roots.clear();
    holders.reset();
    seams(old, new, index, b.styles, near, holders, box_seams, text_seams, roots)?;
    if !redrawn::apart(roots, index) {
        return Err(Fallback::LayoutReshaped);
    }
    fill(box_map, box_seams, old.boxes.len());
    fill(text_map, text_seams, old.texts.len());
    let (box_seams, text_seams, box_map, text_map) = (&box_seams[..], &text_seams[..], &box_map[..], &text_map[..]);
    was.clear();
    was.resize(index.units.len(), Was::Same);
    // The children holding what was restyled are reached again.
    for &node in nodes.iter() {
        if let Some(i) = old.box_index(node) {
            change(was, index.box_units[i]);
        }
        let at = index.node_texts.partition_point(|&(n, _)| n < node);
        for &(_, t) in index.node_texts[at..].iter().take_while(|&&(n, _)| n == node) {
            change(was, index.text_units[t as usize]);
        }
    }
    let rect_of = |l: &LayoutResult, item: Item| match item {
        Item::Box(r) => l.boxes[r].rect,
        Item::Text(r) => l.texts[r].rect,
    };
    // The boxes in both, in order, with the same children but for whole children of windows added or taken out,
    // and the roots, what they hold drawn again.
    let (ob, nb) = (&old.boxes, &new.boxes);
    let (mut i, mut j, mut s, mut r) = (0, 0, 0, 0);
    loop {
        while let Some(seam) = box_seams.get(s).filter(|seam| seam.at as usize == i) {
            i += seam.gone as usize;
            j += seam.new as usize;
            s += 1;
        }
        if i >= ob.len() {
            break;
        }
        if j >= nb.len() || ob[i].node != nb[j].node {
            return Err(Fallback::BoxMoved);
        }
        let (a, c) = (&ob[i], &nb[j]);
        if roots.get(r).is_some_and(|root| root.old as usize == i) {
            r += 1;
            // Its child, if it's in one, reaches somewhere else; it moved, its parent may lay a seam under it.
            change(was, index.box_units[i]);
            let unit = index.units.get(index.box_units[i] as usize);
            if unit.is_none_or(|unit| unit.drawn)
                && index.drawn_box_moved(old, new, i, j, |g| mapped(box_map, g as usize) as u32)
            {
                nodes.push(c.node);
            }
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let (ca, cc) = (old.children(a), new.children(c));
        let scroller = index.boxes[i].scroll().is_some();
        let start = ops.len();
        let (mut p, mut q, mut seamed_here) = (0, 0, false);
        loop {
            let (x, y) = (ca.get(p).copied(), cc.get(q).copied());
            // A child box taken out is the root of a seam (and so mapped nowhere); one added isn't in the old
            // layout, which only needs asking when the children don't line up.
            if let Some(Item::Box(x)) = x
                && box_map[x] == NO_CMD
            {
                if !scroller {
                    return Err(Fallback::LayoutReshaped);
                }
                ops.push(Op::Gone(p as u32));
                (p, seamed_here) = (p + 1, true);
                continue;
            }
            match (x, y) {
                (Some(x), Some(y)) if mapped_item(box_map, text_map, x) == y => {
                    if scroller {
                        ops.push(Op::Kept(p as u32));
                    }
                    (p, q) = (p + 1, q + 1);
                    continue;
                }
                (None, None) => break,
                _ => {}
            }
            if let Some(Item::Box(y)) = y
                && old.box_index(nb[y].node).is_none()
            {
                if !scroller {
                    return Err(Fallback::LayoutReshaped);
                }
                ops.push(Op::New(q as u32));
                (q, seamed_here) = (q + 1, true);
                continue;
            }
            return Err(Fallback::BoxMoved);
        }
        if seamed_here {
            let Some(w) = index.window(i) else {
                return Err(Fallback::LayoutReshaped);
            };
            seamed.push((w as u32, start as u32, ops.len() as u32));
        } else {
            ops.truncate(start);
        }
        // A unit's reach moves with it when what's in it only moved with it; a box drawn that moved is moved.
        let u = index.box_units[i];
        let unit = index.units.get(u as usize);
        if let Some(&Unit { item: root, .. }) = unit {
            let (ra, rb) = (rect_of(old, root), rect_of(new, mapped_item(box_map, text_map, root)));
            unit_change(was, u, root == Item::Box(i), a.rect, c.rect, ra, rb);
        }
        if unit.is_none_or(|unit| unit.drawn)
            && index.drawn_box_moved(old, new, i, j, |g| mapped(box_map, g as usize) as u32)
        {
            nodes.push(c.node);
        }
        (i, j) = (i + 1, j + 1);
    }
    if j != nb.len() || s != box_seams.len() || r != roots.len() {
        return Err(Fallback::BoxMoved);
    }
    // The texts in both, in order, from the same elements.
    let (ot, nt) = (&old.texts, &new.texts);
    let (mut t, mut u, mut s) = (0, 0, 0);
    loop {
        while let Some(seam) = text_seams.get(s).filter(|seam| seam.at as usize == t) {
            t += seam.gone as usize;
            u += seam.new as usize;
            s += 1;
        }
        if t >= ot.len() {
            break;
        }
        let (Some(a), Some(c)) = (ot.get(t), nt.get(u)) else {
            return Err(Fallback::TextCountChanged);
        };
        if a.owner != c.owner {
            return Err(Fallback::TextOwnerChanged);
        }
        let same = Held::ptr_eq(&a.content, &c.content);
        // Another content, styled by the same nodes; one lent on to another text isn't known.
        if !same
            && !a
                .content
                .get()
                .is_some_and(|x| crate::layout::same_nodes(x, &c.content))
        {
            return Err(Fallback::TextOwnerChanged);
        }
        let redrawn = !same || !TextKey::same(a, c);
        let k = index.text_units[t];
        let unit = index.units.get(k as usize);
        match unit {
            Some(_) if redrawn => change(was, k),
            Some(&Unit { item: root, .. }) => {
                let (ra, rb) = (rect_of(old, root), rect_of(new, mapped_item(box_map, text_map, root)));
                unit_change(was, k, root == Item::Text(t), a.rect, c.rect, ra, rb);
            }
            None => {}
        }
        if unit.is_none_or(|unit| unit.drawn)
            && (redrawn || index.drawn_text_moved(old, new, t, u, |g| mapped(box_map, g as usize) as u32))
        {
            texts.push(u);
        }
        (t, u) = (t + 1, u + 1);
    }
    if u != nt.len() || s != text_seams.len() {
        return Err(Fallback::TextCountChanged);
    }
    // A scroll container taken out (hidden, or removed) takes its window and what's in it: not a change a splice
    // takes.
    if index.windows.iter().any(|w| box_map[w.scroller as usize] == NO_CMD) {
        return Err(Fallback::ScrollerRemoved);
    }
    // The units, window by window: those kept, reaching where they do now; those added; whether each is drawn.
    map.resize(index.units.len(), NO_CMD);
    let mut next = seamed.iter().peekable();
    for (w, window) in index.windows.iter().enumerate() {
        let scroller = mapped(box_map, window.scroller as usize);
        let first = units.len();
        let mut keep = |u: usize, units: &mut Vec<Unit>, from: &mut Vec<u32>| {
            let mut unit = index.units[u];
            unit.item = mapped_item(box_map, text_map, unit.item);
            unit.reach = match was[u] {
                Was::Same => unit.reach,
                Was::Moved([x, y]) => [
                    unit.reach[0] + x,
                    unit.reach[1] + y,
                    unit.reach[2] + x,
                    unit.reach[3] + y,
                ],
                Was::Changed => b.reach_in(unit.item, scroller),
            };
            map[u] = units.len() as u32;
            units.push(unit);
            from.push(u as u32);
        };
        match next.peek() {
            Some(&&(sw, start, end)) if sw as usize == w => {
                next.next();
                let children = new.children(&nb[scroller]);
                for &op in &ops[start as usize..end as usize] {
                    match op {
                        Op::Kept(p) => keep((window.first + p) as usize, units, from),
                        Op::Gone(p) => {
                            let u = window.first + p;
                            if index.units[u as usize].drawn {
                                drop.push(u);
                            }
                        }
                        Op::New(q) => {
                            let item = children[q as usize];
                            units.push(Unit {
                                item,
                                window: w as u32,
                                drawn: false,
                                reach: b.reach_in(item, scroller),
                                cmds: Span::default(),
                            });
                            from.push(NO_CMD);
                        }
                    }
                }
            }
            _ => {
                for u in window.first..window.first + window.count {
                    keep(u as usize, units, from);
                }
            }
        }
        let rect = window_rect(new, b.media, scroller);
        let mut sorted = true;
        for k in first..units.len() {
            let unit = units[k];
            sorted = sorted && (k == first || in_order(units[k - 1].reach, unit.reach));
            match (unit.drawn, into_window(unit.reach, rect)) {
                (true, false) => {
                    drop.push(from[k]);
                    culled.push(k as u32);
                    units[k].drawn = false;
                }
                (false, true) => draw.push(k as u32),
                (false, false) if from[k] == NO_CMD => culled.push(k as u32),
                _ => {}
            }
        }
        let count = (units.len() - first) as u32;
        windows.push(Window {
            scroller: scroller as u32,
            rect,
            first: first as u32,
            count,
            sorted,
            span: if sorted {
                span_of(&units[first..], rect)
            } else {
                (0, count)
            },
        });
    }
    // What's drawn now holds no scroll container that clips: its window would be new.
    if draw
        .iter()
        .any(|&k| clips_scrolled(new, b.styles, units[k as usize].item))
    {
        return Err(Fallback::NewWindow);
    }
    if !redrawn::settle(roots, index, units, map, draw, culled) {
        return Err(Fallback::LayoutReshaped);
    }
    drop.sort_unstable();
    Ok(())
}

/// Whether `item` is or holds a scroll container that clips: drawn, its window would be new.
fn clips_scrolled(l: &LayoutResult, styles: &Styles, item: Item) -> bool {
    let Item::Box(i) = item else { return false };
    let b = &l.boxes[i];
    styles.get(b.node).is_some_and(|s| scrolls(s) && s.clips())
        || l.children(b).iter().any(|&c| clips_scrolled(l, styles, c))
}

/// Moves every command place in the index's drawn boxes (the first `boxes` of them), texts (the first `texts`)
/// and 3D scenes' runs (the first `scenes`), the drawn `units` (those that may be, in `windows`) and the list's
/// `animated` commands, by `f`, and the ends of their ranges by `end` (which tells a range that ends where commands
/// go in, and so doesn't take them, from one after it); an empty range is a place, moved by `f`. Each is given the
/// unit the place is in (that of a box, a text or a scene, or the unit itself; [`NO_CMD`] for one in none, and for
/// a command), so that the places at the end of a unit can stay before what goes in after it.
#[allow(clippy::too_many_arguments)]
fn shift(
    index: &mut PaintIndex,
    boxes: usize,
    texts: usize,
    scenes: usize,
    units: &mut [Unit],
    windows: &[Window],
    animated: &mut [(u32, u32)],
    f: impl Fn(u32, u32) -> u32,
    end: impl Fn(u32, u32) -> u32,
) {
    let PaintIndex {
        boxes: box_cmds,
        box_units,
        drawn_boxes,
        texts: text_cmds,
        text_units,
        drawn_texts,
        scenes: drawn_scenes,
        ..
    } = index;
    // A scene's run is in the unit its box is in, as the planes drawn in it are.
    for d in &mut drawn_scenes[..scenes] {
        let u = box_units[d.i as usize];
        let e = if d.cmds.is_empty() {
            f(d.cmds.end, u)
        } else {
            end(d.cmds.end, u)
        };
        d.cmds = f(d.cmds.start, u)..e;
    }
    for &i in &drawn_boxes[..boxes] {
        let u = box_units[i as usize];
        box_cmds[i as usize].shift(|v| f(v, u), |v| end(v, u));
    }
    for &t in &drawn_texts[..texts] {
        let u = text_units[t as usize];
        let r = &mut text_cmds[t as usize];
        let e = if r.start == r.end { f(r.end, u) } else { end(r.end, u) };
        *r = f(r.start, u)..e;
    }
    // Of a sorted window, only the children in its span may be drawn: a long list's others aren't looked at.
    for w in windows {
        let (a, b) = if w.sorted { w.span } else { (0, w.count) };
        let first = w.first + a;
        for (k, unit) in units[first as usize..(w.first + b) as usize].iter_mut().enumerate() {
            let (u, s) = (first + k as u32, &mut unit.cmds);
            if unit.drawn && s.start != NO_CMD {
                (s.start, s.end) = (
                    f(s.start, u),
                    if s.end == s.start { f(s.end, u) } else { end(s.end, u) },
                );
            }
        }
    }
    for (c, _) in animated {
        *c = f(*c, NO_CMD);
    }
}

/// Takes the commands of the units `drop` (in order), at `cuts` (which it leaves spent), out of the list, and puts
/// where their boxes and texts were in the index back to its defaults, as a fresh build leaves what it doesn't draw;
/// every command place after them, in the index and in `units`' drawn ones (in `windows`), moves back. Returns how
/// many glyphs went with them.
fn cut(
    index: &mut PaintIndex,
    list: &mut DisplayList,
    drop: &[u32],
    cuts: &mut [Range<u32>],
    units: &mut [Unit],
    windows: &[Window],
) -> usize {
    if drop.is_empty() {
        return 0;
    }
    let gone = |u: u32| u != NO_CMD && drop.binary_search(&u).is_ok();
    let mut dead = 0;
    cuts.order_by_start();
    let PaintIndex {
        boxes,
        box_units,
        drawn_boxes,
        texts,
        text_units,
        drawn_texts,
        keys,
        run_ranges,
        text_space,
        node_texts,
        scenes,
        scene_boxes,
        copies,
        ..
    } = index;
    scenes.retain(|d| !gone(box_units[d.i as usize]));
    scene_boxes.retain(|&j| !gone(box_units[j as usize]));
    copies.retain(|&(j, _)| !gone(box_units[j as usize]));
    drawn_boxes.retain(|&i| {
        let out = gone(box_units[i as usize]);
        if out {
            boxes[i as usize] = BoxCmds::default();
        }
        !out
    });
    drawn_texts.retain(|&t| {
        let t = t as usize;
        let out = gone(text_units[t]);
        if out {
            let runs = std::mem::replace(&mut run_ranges[t], 0..0);
            if runs != STALE_RUNS {
                dead += runs.len();
            }
            texts[t] = 0..0;
            keys[t] = NO_KEY;
            text_space[t] = (NO_CMD, false);
        }
        !out
    });
    node_texts.retain(|&(_, t)| !gone(text_units[t as usize]));
    let mut k = 0usize;
    let mut c = 0usize;
    list.cmds.retain(|cmd| {
        while c < cuts.len() && cuts[c].end as usize <= k {
            c += 1;
        }
        let out = cuts.get(c).is_some_and(|r| r.start as usize <= k);
        if out && let Cmd::Glyphs { glyphs, .. } = cmd {
            dead += glyphs.len();
        }
        k += 1;
        !out
    });
    list.animated.retain(|&(c, _)| !cuts.iter().any(|r| r.contains(&c)));
    // Cuts that meet are one (a slide's rows leave from one end, one after another), and each cut's end
    // becomes how many commands went up to it, so a place finds what went before it by a search, not by counting
    // them all: a cut is its start, and its length the difference from the one before.
    let mut n = 0;
    for k in 0..cuts.len() {
        let r = cuts[k].clone();
        if n > 0 && cuts[n - 1].end == r.start {
            cuts[n - 1].end = r.end;
        } else {
            cuts[n] = r;
            n += 1;
        }
    }
    let cuts = &mut cuts[..n];
    let mut gone_by = 0;
    for r in cuts.iter_mut() {
        gone_by += r.end - r.start;
        r.end = gone_by;
    }
    let cuts = &cuts[..];
    let f = |v: u32| {
        let i = cuts.partition_point(|r| r.start < v);
        if i == 0 {
            return v;
        }
        let before = if i > 1 { cuts[i - 2].end } else { 0 };
        let r = &cuts[i - 1];
        let end = r.start + (r.end - before);
        v - before - (end.min(v) - r.start)
    };
    let (nb, nt, ns) = (index.drawn_boxes.len(), index.drawn_texts.len(), index.scenes.len());
    shift(
        index,
        nb,
        nt,
        ns,
        units,
        windows,
        &mut list.animated,
        |v, _| f(v),
        |v, _| f(v),
    );
    dead
}

/// Draws the units `draw` into the list, each where it goes among its window's others, as a fresh build would:
/// all are drawn in one go, in the order they go in, and then the commands already there move once.
fn draw_units(
    b: &mut Builder<'_>,
    list: &mut DisplayList,
    index: &mut PaintIndex,
    draw: &[u32],
    added: &mut Vec<(NodeId, u32)>,
    places: &mut Vec<Place>,
) {
    let layout = b.layout;
    // Where each goes among the commands as they are: after the drawn child before it in its window, or else
    // at the start of its scroller's content. The texts of elements are still in order, those drawn now go in
    // after.
    let sorted = index.node_texts.len();
    places.clear();
    for &k in draw.iter() {
        let unit = index.units[k as usize];
        let window = index.windows[unit.window as usize];
        let s = window.scroller as usize;
        let bc = index.boxes[s];
        let from = window.first + if window.sorted { window.span.0 } else { 0 };
        let after = (from.min(k)..k)
            .rev()
            .find(|&u| index.units[u as usize].drawn)
            .unwrap_or(NO_CMD);
        let at = match after {
            NO_CMD => bc.content_end + 1,
            u => index.units[u as usize].cmds.end,
        };
        let space = if bc.group().is_some() { s as u32 } else { bc.space };
        mark_culled(layout, index, unit.item, NO_CMD);
        places.push(Place {
            at,
            unit: k,
            space,
            after,
            ..Place::default()
        });
    }
    places.sort_unstable();
    // Drawn one after another, as they go in: each one's commands are where they go less where the first
    // goes, less those that go before it.
    let (db, dt, ds) = (index.drawn_boxes.len(), index.drawn_texts.len(), index.scenes.len());
    b.cmds.clear();
    b.glyphs = std::mem::take(&mut list.glyphs);
    b.index = Some(std::mem::take(index));
    for p in places.iter_mut() {
        (b.origin, b.space, b.unit) = (PaintIndex::origin(layout, p.space), p.space, p.unit);
        let item = b.index.as_ref().expect("the index lent to the builder").units[p.unit as usize].item;
        b.item(item);
        let lent = b.index.as_ref().expect("the index lent to the builder");
        (p.cmds, p.boxes, p.texts, p.scenes) = (
            b.cmds.len() as u32,
            lent.drawn_boxes.len() as u32,
            lent.drawn_texts.len() as u32,
            lent.scenes.len() as u32,
        );
    }
    *index = b.index.take().expect("the index lent to the builder");
    list.glyphs = std::mem::take(&mut b.glyphs);
    // Those already there move past what went in before them; a range that ends where commands go in
    // doesn't take them, and neither does a place at the end of the child they go in after (a row's empty
    // outline), which is before them.
    let (mut units, windows) = (std::mem::take(&mut index.units), std::mem::take(&mut index.windows));
    {
        let places = &places[..];
        let before = |v: u32, end: bool, unit: u32| {
            places
                .iter()
                .take_while(|p| {
                    if end || (unit != NO_CMD && p.after == unit) {
                        p.at < v
                    } else {
                        p.at <= v
                    }
                })
                .last()
                .map_or(0, |p| p.cmds)
        };
        shift(
            index,
            db,
            dt,
            ds,
            &mut units,
            &windows,
            &mut list.animated,
            |v, u| v + before(v, false, u),
            |v, u| v + before(v, true, u),
        );
    }
    (index.units, index.windows) = (units, windows);
    // What each drew, where it went.
    let (mut c, mut bi, mut ti, mut si) = (0u32, db, dt, ds);
    for p in places.iter() {
        let at = p.at;
        for d in &mut index.scenes[si..p.scenes as usize] {
            d.cmds = d.cmds.start + at..d.cmds.end + at;
        }
        for &i in &index.drawn_boxes[bi..p.boxes as usize] {
            index.boxes[i as usize].add(at);
        }
        for &t in &index.drawn_texts[ti..p.texts as usize] {
            let r = &mut index.texts[t as usize];
            *r = r.start + at..r.end + at;
        }
        let u = &mut index.units[p.unit as usize];
        (u.drawn, u.cmds) = (
            true,
            Span {
                start: at + c,
                end: at + p.cmds,
            },
        );
        (c, bi, ti, si) = (p.cmds, p.boxes as usize, p.texts as usize, p.scenes as usize);
    }
    // Into the list from the last, so the places before stay put.
    let mut from = b.cmds.len();
    for (i, p) in places.iter().enumerate().rev() {
        let start = if i == 0 { 0 } else { places[i - 1].cmds as usize };
        debug_assert_eq!(from, p.cmds as usize);
        list.cmds.splice(p.at as usize..p.at as usize, b.cmds.drain(start..));
        from = start;
    }
    added.clear();
    added.extend(index.node_texts.drain(sorted..));
    added.order();
    added.dedup();
    for &e in added.iter() {
        let at = index.node_texts.partition_point(|&x| x < e);
        if index.node_texts.get(at) != Some(&e) {
            index.node_texts.insert(at, e);
        }
    }
}

/// Splices what [`diff`] found, from `old`, into the list and the index.
fn apply(work: &mut Work, b: &mut Builder<'_>, list: &mut DisplayList, index: &mut PaintIndex, old: &LayoutResult) {
    let layout = b.layout;
    let Work {
        boxes: box_seams,
        texts: text_seams,
        box_map,
        text_map,
        units,
        windows,
        map,
        drop,
        draw,
        culled,
        cuts,
        added,
        places,
        roots,
        near,
        holders,
        ..
    } = work;
    // The commands of the children taken out or out of view, and of the boxes drawn again: what a renderer
    // splices out.
    redrawn::runs(roots, index);
    cuts.extend(drop.iter().map(|&u| {
        let s = index.units[u as usize].cmds;
        s.start..s.end
    }));
    let mut edit = std::mem::take(&mut index.edit);
    edit.cut.clear();
    edit.added.clear();
    edit.cut.extend(
        cuts.iter()
            .map(|r| r.start as usize..r.end as usize)
            .chain(roots.iter().filter(|r| r.drawn).map(|r| r.at as usize..r.end as usize))
            .filter(|r| !r.is_empty()),
    );
    edit.cut.order_by_start();
    merge_touching(&mut edit.cut);
    let mut draws_only = edit.cut.iter().all(|r| Cmd::splice_in_groups(&list.cmds[r.clone()]));
    // Named while the index is still the old layout's.
    let unspliced = if draws_only {
        None
    } else {
        index.unspliced_in(old, list, &edit.cut)
    };
    let dead = cut(index, list, drop, cuts, units, windows);
    redrawn::take(roots, index);
    // Renumbered to the new layout.
    for seam in box_seams.iter().rev() {
        let (r, n) = (seam.at as usize..(seam.at + seam.gone) as usize, seam.new as usize);
        index
            .boxes
            .splice(r.clone(), std::iter::repeat_n(BoxCmds::default(), n));
        index.box_units.splice(r, std::iter::repeat_n(NO_CMD, n));
    }
    for seam in text_seams.iter().rev() {
        let (r, n) = (seam.at as usize..(seam.at + seam.gone) as usize, seam.new as usize);
        index.texts.splice(r.clone(), std::iter::repeat_n(0..0, n));
        index.text_units.splice(r.clone(), std::iter::repeat_n(NO_CMD, n));
        index.keys.splice(r.clone(), std::iter::repeat_n(NO_KEY, n));
        index.run_ranges.splice(r.clone(), std::iter::repeat_n(0..0, n));
        index.text_space.splice(r, std::iter::repeat_n((NO_CMD, false), n));
    }
    let (box_map, text_map) = (&box_map[..], &text_map[..]);
    let to_box = |g: u32| {
        if g == NO_CMD {
            NO_CMD
        } else {
            mapped(box_map, g as usize) as u32
        }
    };
    for i in index.drawn_boxes.iter_mut() {
        *i = to_box(*i);
        let bc = &mut index.boxes[*i as usize];
        bc.space = to_box(bc.space);
    }
    for t in index.drawn_texts.iter_mut() {
        *t = mapped(text_map, *t as usize) as u32;
        let s = &mut index.text_space[*t as usize];
        s.0 = to_box(s.0);
    }
    for (_, t) in index.node_texts.iter_mut() {
        *t = mapped(text_map, *t as usize) as u32;
    }
    // The 3D scenes kept, their planes, the boxes drawn in them and their planes' copies, all in boxes kept.
    for d in index.scenes.iter_mut() {
        (d.i, d.space) = (to_box(d.i), to_box(d.space));
        for plane in d.scene.planes.iter_mut() {
            plane.i = to_box(plane.i);
        }
    }
    for j in index.scene_boxes.iter_mut() {
        *j = to_box(*j);
    }
    for (j, _) in index.copies.iter_mut() {
        *j = to_box(*j);
    }
    for root in roots.iter_mut() {
        root.space = to_box(root.space);
    }
    for u in index.box_units.iter_mut().chain(index.text_units.iter_mut()) {
        if *u != NO_CMD {
            *u = map[*u as usize];
        }
    }
    std::mem::swap(&mut index.units, units);
    std::mem::swap(&mut index.windows, windows);
    by_box(&index.windows, &mut index.windows_by_box);
    for &k in culled.iter() {
        let item = index.units[k as usize].item;
        mark_culled(layout, index, item, k);
    }
    redrawn::draw(b, list, index, near, holders, roots);
    draw_units(b, list, index, draw, added, places);
    sort_scenes(index);
    edit.added.extend(
        redrawn::drawn(roots, index).chain(
            draw.iter()
                .map(|&k| index.units[k as usize].cmds.range())
                .filter(|r| !r.is_empty()),
        ),
    );
    edit.added.order_by_start();
    merge_touching(&mut edit.added);
    draws_only &= edit.added.iter().all(|r| Cmd::splice_in_groups(&list.cmds[r.clone()]));
    index.unspliced = match draws_only {
        true => None,
        false => unspliced.or_else(|| index.unspliced_in(layout, list, &edit.added)),
    };
    index.edit = edit;
    (index.edit_ok, index.edit_whole) = (draws_only, false);
    index.dead += dead;
    index.splices += 1;
    index.reached = true;
}

//! Changing a display list in place: patches, scrolling, and their work.

use super::*;
use ruin_css::sort::Starts as _;
use ruin_css::style::computed::Display;

/// Repaints in place the boxes of `nodes` and the text they style, and the texts at `texts` (indices into the
/// layout's texts), after changes to their styles or their layout; of the boxes of `redrawn`, none of them in
/// `nodes`, it repaints only what they draw in their content box (an animation's frame, an svg's drawing), their
/// style and box being as they were. Of `nodes`, those also in `recolored` (in order) changed only in their colors
/// and were laid out where they were: their fills and borders are recolored in place. Those also in `moved` (in
/// order) changed only in where their transform puts them (a translate, a transform animation the renderer doesn't
/// run), restyled no more than that and laid out where they were: their transforms alone are rewritten. The layout
/// must have the same boxes and texts in the same order as the one the list was built from. Returns the ranges of commands that changed, merged and
/// in order. `None` means the change altered the list's shape (a box gained or lost a shadow, a layer or its
/// paint, a clip moved, text gained a line, say) and it must be built again; nothing is changed then.
#[allow(clippy::too_many_arguments)]
pub fn patch(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    nodes: &[NodeId],
    recolored: &[NodeId],
    moved: &[NodeId],
    redrawn: &[NodeId],
    texts: &[usize],
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> Option<Vec<Range<usize>>> {
    crate::jobs::with_room_for(styles.deepest, || {
        patch_here(
            list, index, nodes, recolored, moved, redrawn, texts, tree, atoms, styles, layout, engine, viewport, media,
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn patch_here(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    nodes: &[NodeId],
    recolored: &[NodeId],
    moved: &[NodeId],
    redrawn: &[NodeId],
    texts: &[usize],
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> Option<Vec<Range<usize>>> {
    profiling::scope!("ruin patch paint");
    let PageCanvas { color: canvas, by } = PageCanvas::of(tree, atoms, styles, media);
    // A splice is this patch's, if it makes one.
    (index.edit_ok, index.edit_whole, index.unspliced) = (false, false, None);
    // A scroll container scrolled into a chunk that draws other children: built again, from its reaches.
    index.fallback = if index.reaches_hold {
        Some(Fallback::ScrolledIntoNewChunk)
    } else if by != index.canvas {
        Some(Fallback::CanvasOwnerChanged)
    } else if canvas != list.canvas && media.view_transition.is_some() {
        // The transition's picture of the page is filled with it.
        Some(Fallback::ViewTransition)
    } else if index.boxes.len() != layout.boxes.len() {
        Some(Fallback::BoxCountChanged)
    } else if index.texts.len() != layout.texts.len() {
        Some(Fallback::TextCountChanged)
    } else if index.dead > DEAD_GLYPHS.max(list.glyphs.len().saturating_sub(index.dead)) {
        Some(Fallback::DeadGlyphs)
    } else {
        None
    };
    if index.fallback.is_some() {
        return None;
    }
    let mut b = Builder {
        tree,
        atoms,
        canvas_tag: atoms.get("canvas"),
        svg_tag: atoms.get("svg"),
        media,
        running: Running::of(media, std::mem::take(&mut index.work.running)),
        glyphs: std::mem::take(&mut index.patch_glyphs),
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
        canvas: by,
        cmds: std::mem::take(&mut index.scratch),
        index: None,
        lottie: std::mem::take(&mut index.lottie),
        svg_text: std::mem::take(&mut index.svg_text),
        readers: std::mem::take(&mut index.readers),
        svg_shapes: std::mem::take(&mut index.svg_shapes),
        svg_hit: None,
        svg_used: 0,
        svg_boxes: Default::default(),
        read_outside: std::cell::Cell::new(false),
        origin: (0.0, 0.0),
        space: NO_CMD,
        unit: NO_CMD,
        plain: Plain::of(media, layout),
        plane: None,
        showing: None,
    };
    let mut work = std::mem::take(&mut index.work);
    // A child's change may change what its parent's border lays under its edges: the parent is patched too.
    let seam_nodes = seamed_parents(index, tree, nodes);
    let nodes = seam_nodes.as_deref().unwrap_or(nodes);
    // A scroll moves the backgrounds tied to it, and a text change the backgrounds drawn through it.
    let tied_nodes = tied(index, tree, layout, nodes, texts);
    let nodes = tied_nodes.as_deref().unwrap_or(nodes);
    // An inline element's opacity is that of the boxes it holds too (see `fade.rs`), and a box's that of those that fade
    // with it from outside it: they're patched with it.
    let held_nodes = inline_held(tree, layout, styles, nodes);
    let nodes = held_nodes.as_deref().unwrap_or(nodes);
    // A table draws the borders its cells share.
    let table_nodes = tables::bordered_tables(tree, layout, nodes);
    let nodes = table_nodes.as_deref().unwrap_or(nodes);
    // What the root element draws of the page's canvas is another element's background, as big as the page.
    let page = canvas_rect(layout.size, viewport);
    let canvas_nodes = with_canvas(&by, page != index.canvas_rect, nodes);
    let nodes = canvas_nodes.as_deref().unwrap_or(nodes);
    let changed = Changed {
        nodes,
        recolored,
        moved,
        redrawn,
        texts,
    };
    // A change that would draw other children of a scroll container than it does is a rebuild.
    let mut result = if by.ahead && by.root.is_some_and(|n| nodes.contains(&n)) {
        // The canvas isn't in the box that's drawn again.
        index.fallback = Some(Fallback::CanvasOwnerChanged);
        None
    } else if b.windows_hold(index, nodes, texts) {
        patch_with(&mut b, &mut work, list, index, changed, canvas)
            .map_err(|why| index.fallback = Some(why))
            .ok()
    } else {
        index.fallback = Some(Fallback::WindowChanged);
        None
    };
    if let Some(ranges) = &mut result {
        index.canvas_rect = page;
        let mut tied = Vec::new();
        attach_tracks(list, index, tree, styles, layout, viewport, media, &mut tied);
        if !tied.is_empty() {
            ranges.extend(tied.into_iter().map(|c| c..c + 1));
            ranges.order_by_start();
            let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
            for r in ranges.drain(..) {
                match merged.last_mut() {
                    Some(m) if r.start <= m.end => m.end = m.end.max(r.end),
                    _ => merged.push(r),
                }
            }
            *ranges = merged;
        }
    }
    index.work = work;
    index.work.text_runs = std::mem::take(&mut b.text_runs);
    index.work.running = std::mem::take(&mut b.running.keys);
    // Whatever happened, the builder's memory goes back for the next patch.
    recycle_paths(&mut b.lottie, &mut b.cmds);
    b.glyphs.clear();
    (index.patch_glyphs, index.scratch, index.svg, index.lottie) = (b.glyphs, b.cmds, b.svg, b.lottie);
    index.readers = b.readers;
    index.svg_shapes = b.svg_shapes;
    index.svg_text = b.svg_text;
    result
}

/// `nodes` and the parents of them whose border lays its color under their children's edges, in order, if any
/// are: `None` when it's just `nodes`.
fn seamed_parents(index: &mut PaintIndex, tree: &Tree, nodes: &[NodeId]) -> Option<Vec<NodeId>> {
    if index.seamed.is_empty() {
        return None;
    }
    index.seamed.sort_unstable();
    index.seamed.dedup();
    let seamed = &index.seamed;
    let parent = |n: NodeId| {
        tree.get(n)
            .and_then(|n| n.parent())
            .filter(|p| seamed.binary_search(p).is_ok())
    };
    if !nodes.iter().any(|&n| parent(n).is_some()) {
        return None;
    }
    let mut all: Vec<NodeId> = nodes
        .iter()
        .copied()
        .chain(nodes.iter().filter_map(|&n| parent(n)))
        .collect();
    all.sort_unstable();
    all.dedup();
    Some(all)
}

/// `nodes` with the boxes that take on the opacity of one of them: those the inline elements among them hold (see
/// [`fade::held_boxes`]), and those that aren't drawn in the box they fade with. `None` when there are none.
fn inline_held(tree: &Tree, layout: &LayoutResult, styles: &Styles, nodes: &[NodeId]) -> Option<Vec<NodeId>> {
    let mut held = Vec::new();
    for &n in nodes {
        // One that has no box at all now may have been inline.
        let boxless = |s: &ComputedStyle| s.display.is_inline() || s.display == Display::Contents;
        if layout.box_index(n).is_none() && styles.get(n).is_some_and(boxless) {
            fade::held_boxes(tree, layout, n, &mut held);
        }
        if layout.fades_apart() {
            held.extend(layout.fades_too(n).filter_map(|n| layout.box_index(n)));
        }
    }
    if held.is_empty() {
        return None;
    }
    let mut all: Vec<NodeId> = nodes
        .iter()
        .copied()
        .chain(held.into_iter().map(|i| layout.boxes[i].node))
        .collect();
    all.sort_unstable();
    all.dedup();
    Some(all)
}

/// Moves the content of the scroll containers `nodes` to their offsets in `media`, rewriting each one's scroll
/// transform and scrollbars (to their ranges in `media` too) and nothing else. Returns the commands that changed, in order, or `None` if one isn't a scroll
/// container in the list, or one scrolled so far that other children of it are drawn: then [`slide`] its window
/// along, or [`patch`] them instead, or [`rebuild`], with nothing else changed since the list was built or patched.
pub fn scroll(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    layout: &LayoutResult,
    styles: &Styles,
    media: &Media,
    nodes: &[NodeId],
) -> Option<Vec<Range<usize>>> {
    profiling::scope!("ruin scroll paint");
    let result = scroll_in_place(list, index, layout, styles, media, nodes);
    index.fallback = result.as_ref().err().copied();
    result.ok()
}

/// [`scroll`]'s work: the commands that changed, or why it can't.
fn scroll_in_place(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    layout: &LayoutResult,
    styles: &Styles,
    media: &Media,
    nodes: &[NodeId],
) -> Result<Vec<Range<usize>>, Fallback> {
    index.reaches_hold = false;
    let not = Fallback::NotAScroller;
    // A background that doesn't move with what scrolls is patched instead.
    if index.scroll_bgs.iter().any(|(s, _)| nodes.contains(s)) {
        return Err(Fallback::ScrolledBackground);
    }
    let mut bars = std::mem::take(&mut index.work.bars);
    bars.clear();
    // Every one is checked first, so nothing changes when one can't be scrolled in place.
    for &node in nodes {
        let b = layout.box_index(node).ok_or(not)?;
        // A plane of a 3D scene drawn in pieces scrolls in each.
        if index.scene_boxes.binary_search(&(b as u32)).is_ok() {
            return Err(Fallback::Space3d);
        }
        let bc = index.boxes.get(b).ok_or(not)?;
        let i = bc.scroll().ok_or(not)?;
        matches!(list.cmds.get(i), Some(Cmd::PushTransform(_)))
            .then_some(())
            .ok_or(not)?;
        if let Some(at) = bc.bars() {
            // Drawn where the clip is, the padding box in the coordinates the box draws in.
            let (Some(Cmd::PushClip(clip)), Some(style)) = (bc.clip().and_then(|c| list.cmds.get(c)), styles.get(node))
            else {
                return Err(Fallback::ScrollbarsChanged);
            };
            let start = bars.len();
            scrollbar_cmds(&mut bars, node, clip.rect, media, style);
            if !same_bars(&list.cmds, at, &bars[start..]) {
                index.work.bars = bars;
                return Err(Fallback::ScrollbarsChanged);
            }
        }
        if let Some(w) = index.window(b) {
            let rect = window_rect(layout, media, b);
            if index.windows[w].rect != rect && !index.window_holds(w, rect) {
                index.reaches_hold = true;
                return Err(Fallback::ScrolledIntoNewChunk);
            }
        }
    }
    // Scrolled into another chunk that draws the same children: the window is the new one from now on.
    for &node in nodes {
        let b = layout.box_index(node).ok_or(not)?;
        if let Some(w) = index.window(b) {
            index.move_window(w, window_rect(layout, media, b));
        }
    }
    let mut changed = std::mem::take(&mut index.work.spare);
    changed.clear();
    changed.reserve(nodes.len());
    let mut drawn = bars.drain(..);
    for &node in nodes {
        let bc = index.boxes[layout.box_index(node).ok_or(not)?];
        let i = bc.scroll().ok_or(not)?;
        let cmd = scroll_transform(media.scroll_offset(node));
        // The lines in its gaps have one of their own.
        let lines = styles.get(node).is_some_and(rules_scroll);
        for i in lines.then(|| bc.content().start as usize).into_iter().chain([i]) {
            if list.cmds[i] != cmd {
                list.cmds[i] = cmd.clone();
                changed.push(i..i + 1);
            }
        }
        if let Some(at) = bc.bars() {
            let mut end = at;
            while !matches!(list.cmds[end], Cmd::PopClip) {
                let cmd = drawn.next().ok_or(Fallback::ScrollbarsChanged)?;
                if list.cmds[end] != cmd {
                    list.cmds[end] = cmd;
                    changed.push(end..end + 1);
                }
                end += 1;
            }
        }
    }
    drop(drawn);
    index.work.bars = bars;
    changed.order_by_start();
    changed.dedup();
    Ok(changed)
}

/// Whether a scroll container's scrollbars, at `at` in `cmds`, are as many commands as those that replace them, `new`,
/// and of the same kinds, with the container's `PopClip` after them.
pub(crate) fn same_bars(cmds: &[Cmd], at: usize, new: &[Cmd]) -> bool {
    let kind = std::mem::discriminant::<Cmd>;
    cmds.get(at..at + new.len())
        .is_some_and(|old| old.iter().zip(new).all(|(old, new)| kind(old) == kind(new)))
        && matches!(cmds.get(at + new.len()), Some(Cmd::PopClip))
}

/// Whether the nearest box `node` is in wasn't drawn, so nothing in it was. The boxes that keep it from being
/// drawn (fully transparent, or turned away) are stacking contexts, so what's in them is drawn inside them.
fn in_undrawn(tree: &Tree, layout: &LayoutResult, index: &PaintIndex, node: NodeId) -> bool {
    tree.ancestors(node)
        .find_map(|a| layout.box_index(a))
        .is_some_and(|j| index.boxes.get(j).is_some_and(|bc| !bc.is_painted()))
}

/// What [`patch`] repaints: see it.
#[derive(Clone, Copy)]
pub(crate) struct Changed<'a> {
    pub(crate) nodes: &'a [NodeId],
    pub(crate) recolored: &'a [NodeId],
    pub(crate) moved: &'a [NodeId],
    pub(crate) redrawn: &'a [NodeId],
    pub(crate) texts: &'a [usize],
}

/// Queues what box `i`, `inner` in its group's coordinates, draws under its content now: its shadows, background and
/// border. Returns how many commands they take, or `None` when it couldn't: more than before, or fewer, may not fit in
/// the list.
#[allow(clippy::too_many_arguments)]
fn patch_decor(
    b: &mut Builder<'_>,
    list: &DisplayList,
    index: &mut PaintIndex,
    near: &mut resize::Near,
    inner: &BoxLayout,
    (i, style): (usize, &ComputedStyle),
    edits: &mut Vec<Edit>,
    resizes: &mut Vec<resize::Resize>,
) -> Option<usize> {
    let node = inner.node;
    let at = b.cmds.len();
    let (seamed, radius_len) = b.box_decor(inner, style);
    if seamed {
        index.seamed.push(node);
    }
    note(index, b.tree, b.styles, b.layout, node, style);
    b.note_canvas(node, &mut index.scroll_bgs);
    let bc = &index.boxes[i];
    // A decor that takes more commands or fewer now (a background that shows on hover) is spliced in.
    let decor_len = b.cmds.len() - at;
    if decor_len != bc.decor.len() || radius_len != bc.radius_len as usize {
        if !resize::fits(list, index, near, b.layout, b.tree, b.styles, i, &b.cmds[at..]) {
            return None;
        }
        resizes.push(resize::Resize {
            i: i as u32,
            at: bc.decor.start,
            was: bc.decor.len() as u32,
            from: at as u32,
            len: decor_len as u32,
            radius_len: radius_len as u32,
        });
    } else {
        edits.push(Edit::new(bc.decor.range(), at));
    }
    Some(decor_len)
}

/// [`patch`]'s work, with its builder.
pub(crate) fn patch_with(
    b: &mut Builder<'_>,
    work: &mut PatchWork,
    list: &mut DisplayList,
    index: &mut PaintIndex,
    changed_now: Changed<'_>,
    canvas: Color,
) -> Result<Vec<Range<usize>>, Fallback> {
    let Changed {
        nodes,
        recolored,
        moved,
        redrawn,
        texts,
    } = changed_now;
    let (layout, styles) = (b.layout, b.styles);
    // Build every replacement first, so a change that can't be patched leaves the list as it was. Each edit is
    // the range of the list it replaces and where its commands start in `b.cmds`.
    let PatchWork {
        edits,
        texts: redraw,
        recolors,
        decor_colors,
        changed,
        marks,
        spare,
        lotties,
        resizes,
        redraws,
        near,
        holders,
        ..
    } = work;
    edits.clear();
    resizes.clear();
    redraws.clear();
    lotties.clear();
    redraw.clear();
    recolors.clear();
    decor_colors.clear();
    changed.clear();
    redraw.extend(texts.iter().map(|&t| (t as u32, true)));
    let texts = redraw;
    // A 3D scene a change is in is sorted and drawn again whole, with what it holds.
    if !index.scenes.is_empty() {
        let mut scenes = Vec::new();
        index.scenes_changed(b.tree, layout, &changed_now, &mut scenes);
        for i in scenes {
            redraw::queue(redraws, index, layout, i)?;
        }
    }
    // Nodes in order (as they usually are) find their texts from where the last left off.
    let (mut from, mut last) = (0, None);
    // The last group's origin, as most boxes in a row are in the same group (a card's), or are the group the
    // next ones are in.
    let mut origins = Origins::default();
    // Which of the nodes only moved or were only recolored, found by walking those lists along with them.
    let (mut in_moved, mut in_recolored) = (Sorted::default(), Sorted::default());
    // Whether any mask or decoration's image on the page animates.
    let images_move = b.running.kinds & const { kinds(&MASK) | kinds(&DECOR_IMAGES) } != 0;
    let tables = layout.has_tables();
    for &node in nodes {
        // Moved, the root element draws another part of the page's canvas.
        let only_moved = in_moved.contains(moved, node) && b.canvas.root != Some(node);
        if last.is_some_and(|l| node < l) {
            from = 0;
        }
        last = Some(node);
        // One only moved by its transform draws its texts as they were, inside it.
        if !only_moved {
            let rest = &index.node_texts[from..];
            from += match rest.iter().take(4).position(|&(n, _)| n >= node) {
                Some(k) => k,
                None => rest.partition_point(|&(n, _)| n < node),
            };
            texts.extend(
                index.node_texts[from..]
                    .iter()
                    .take_while(|&&(n, _)| n == node)
                    .map(|&(_, t)| (t, false)),
            );
        }
        let Some(i) = layout.box_index(node) else { continue };
        // A scroll container's child that isn't drawn, and still doesn't reach into view, draws nothing. One in a
        // box drawn again whole is drawn with it.
        if index.culled(i, false) || redraws.iter().any(|r| r.holds(i)) {
            continue;
        }
        let bc = &index.boxes[i];
        // One in a box that isn't drawn isn't either, whatever it changed to (a hidden enemy's health bar moving,
        // say), until that box is drawn again, which patches or rebuilds it with what's in it.
        if !bc.is_painted() && in_undrawn(b.tree, layout, index, node) {
            continue;
        }
        // One drawn with its parent boxed whose parent has no box now (a floated or positioned span back in its
        // line) is drawn again whole: the inline elements it's in now may fade it, and may later.
        if bc.has(BoxCmds::BOXED_PARENT) && !b.parent_boxed(node) {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        // Restyled in its colors alone, it may take them in place, below.
        let colors_alone = in_recolored.contains(recolored, node);
        // Most of the boxes a theme or a resize changes: a card, with its background and border.
        let plainly = if colors_alone {
            b.plainly_recolored(list, &index.boxes[i], &layout.boxes[i], decor_colors)
        } else if only_moved {
            false
        } else if tables && tables::clips_by_parts(layout, styles, index, i) {
            // A table whose parts clip what's in them for it, or did, is drawn again whole, with them.
            redraw::queue(redraws, index, layout, i)?;
            continue;
        } else {
            b.plainly_patched(list, index, &mut origins, i, edits)
        };
        if plainly {
            continue;
        }
        let bc = &index.boxes[i];
        let style = styles.get(node).ok_or(Fallback::Unstyled)?;
        let fades = b.fades(node) || fade::keeps_fade(style);
        let (opacity, faded) = b.drawn_fade(bc, node, style, fades);
        let may_layer = b.may_layer(node);
        let blend = if may_layer {
            style.mix_blend_mode
        } else {
            BlendMode::Normal
        };
        let layered = opacity < 1.0 || faded || blend != BlendMode::Normal;
        let painted = (style.opacity > 0.0 || fades) && !b.media.hides(node) && !b.media.host_draws(style);
        // One drawn now and not before, or the other way, or that starts or ends a fade's layer, is drawn again
        // whole, with what it holds.
        if painted != bc.is_painted() || (painted && layered != bc.layer().is_some()) {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        if !painted {
            continue;
        }
        // Restyled in its colors alone, and where it was: its fills and borders take them in place.
        if colors_alone && b.recolor_box(list, bc, &layout.boxes[i], style, decor_colors) {
            continue;
        }
        b.origin = origins.of(layout, bc.space);
        let outer = b.local(&layout.boxes[i], style);
        let sampled = b.sampled(node, style, (outer.rect.w, outer.rect.h));
        let style = sampled.as_deref().unwrap_or(style);
        let transform = b.placed_at(style, &layout.boxes[i], &outer);
        let projected = matches!(transform, Some(Placement::Projected(_)));
        // One turned away now is drawn no more, and a perspective its children are seen through (or were) is
        // theirs too: a rebuild, unless each is drawn again anyway (a 3D scene it holds, which moved with it).
        let children = || {
            layout.children(&layout.boxes[i]).iter().filter_map(|c| match c {
                Item::Box(j) => Some(*j),
                _ => None,
            })
        };
        let holds_projected = || {
            children().any(|j| index.boxes.get(j).is_some_and(BoxCmds::projected))
                && children().any(|j| !redraws.iter().any(|r| r.holds(j)))
        };
        let seen_through = || style.perspective.is_some() && children().any(|j| !redraws.iter().any(|r| r.holds(j)));
        // One that starts a 3D scene now is drawn again whole, its scene sorted.
        if style.preserves_3d() {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        if transform == Some(Placement::Hidden) || projected != bc.projected() || seen_through() || holds_projected() {
            return Err(Fallback::Projection);
        }
        // One whose transform came or went (a transition that starts or ends) is drawn again whole.
        if transform.is_some() != bc.transform().is_some() {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        match (bc.transform(), transform) {
            (Some(at), Some(Placement::Flat(t))) => {
                edits.push(Edit::new(at..at + 1, b.cmds.len()));
                b.cmds.push(Cmd::PushTransform(t));
            }
            (Some(at), Some(Placement::Projected(p))) => {
                edits.push(Edit::new(at..at + 1, b.cmds.len()));
                b.cmds.push(Cmd::PushProjection(p));
            }
            _ => {}
        }
        // Its style and box as they were, all else it draws is too, but for a clip path, a mask, a background or a
        // border image that animates.
        if only_moved {
            // Most often nothing on the page animates one of those.
            if b.running.kinds & const { kinds(&[Animatable::ClipPath]) | kinds(&MASK) | kinds(&DECOR_IMAGES) } == 0 {
                continue;
            }
            if b.track(node, Animatable::ClipPath).is_some() && !b.patch_clip_path(list, bc, &outer, style, edits) {
                redraw::queue(redraws, index, layout, i)?;
                continue;
            }
            if !images_move {
                continue;
            }
            if b.tracks_any(node, &MASK) {
                b.patch_mask(list, bc, &outer, style, edits)?;
            }
            if b.tracks_any(node, &DECOR_IMAGES) {
                if bc.group().is_some() {
                    b.origin = origins.of(layout, i as u32);
                }
                let inner = b.local(&layout.boxes[i], style);
                if patch_decor(b, list, index, near, &inner, (i, style), edits, resizes).is_none() {
                    redraw::queue(redraws, index, layout, i)?;
                }
            }
            continue;
        }
        if let Some(l) = bc.layer() {
            // One that became isolated, or stopped being, is a pass more or less, and one blended another way
            // copies what's under it or stops: a rebuild.
            let isolated = may_layer && style.isolation == Isolation::Isolate || blend != BlendMode::Normal;
            let cmd = match list.cmds.get(l) {
                Some(Cmd::PushLayer { blend: was, .. }) if isolated && *was == blend => {
                    Cmd::PushLayer { opacity, blend }
                }
                Some(Cmd::PushOpacity { .. }) if !isolated => Cmd::PushOpacity { opacity },
                _ => {
                    redraw::queue(redraws, index, layout, i)?;
                    continue;
                }
            };
            edits.push(Edit::new(l..l + 1, b.cmds.len()));
            b.cmds.push(cmd);
        }
        // One that changed what clips it is drawn again whole, but for a clip path that only changed its shape.
        if !b.patch_clip_path(list, bc, &outer, style, edits)
            || bc.clip().is_some() != b.clips(&layout.boxes[i], style)
            || bc.clip().is_some_and(|c| {
                // Along shaped corners that move, it's clipped to where they are now.
                let clip = b.overflow_clip(&outer, style);
                match (list.cmds.get(c), &clip) {
                    (Some(was), clip) if was == clip => false,
                    (Some(Cmd::PushClipPath(_)), Cmd::PushClipPath(_)) => {
                        edits.push(Edit::new(c..c + 1, b.cmds.len()));
                        b.cmds.push(clip);
                        false
                    }
                    _ => true,
                }
            })
        {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        match bc.scroll() {
            Some(at) if scrolls(style) => {
                edits.push(Edit::new(at..at + 1, b.cmds.len()));
                b.cmds.push(scroll_transform(b.media.scroll_offset(node)));
            }
            None if !scrolls(style) => {}
            _ => return Err(Fallback::ScrollerChanged),
        }
        let masked = b.patch_mask(list, bc, &outer, style, edits)?;
        // A filter that came or went is a pass more or less: drawn again whole. One that changed is rewritten.
        match (bc.filter(), b.box_filter(node, style)) {
            (None, None) => {}
            (Some(at), Some(f)) => {
                if list.cmds.get(at) != Some(&f) {
                    edits.push(Edit::new(at..at + 1, b.cmds.len()));
                    b.cmds.push(f);
                }
            }
            _ => {
                redraw::queue(redraws, index, layout, i)?;
                continue;
            }
        }
        // A group moves to where it is now, and draws in its own coordinates.
        let group = transform.is_none() && !layered && bc.clip_path().is_none() && !masked && bc.filter().is_none();
        if (group && b.groups(&outer, style)) != bc.group().is_some() {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        if let Some(at) = bc.group() {
            let o = origins.of(layout, i as u32);
            // Restyled where it was (a theme), its transform is as it was. (A group's is only ever a move.)
            let (x, y) = (o.0 - b.origin.0, o.1 - b.origin.1);
            if !matches!(list.cmds.get(at), Some(Cmd::PushTransform([.., tx, ty])) if *tx == x && *ty == y) {
                edits.push(Edit::new(at..at + 1, b.cmds.len()));
                b.cmds.push(group_transform(o, b.origin));
            }
            b.origin = o;
        }
        let inner = b.local(&layout.boxes[i], style);
        let Some(decor_len) = patch_decor(b, list, index, near, &inner, (i, style), edits, resizes) else {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        };
        let bc = &index.boxes[i];
        let at = b.cmds.len();
        b.content(&inner, style);
        if b.cmds.len() - at != bc.content().len() {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        edits.push(Edit::new(bc.content().range(), at));
        if let Some(bars) = bc.bars() {
            let at = b.cmds.len();
            scrollbar_cmds(&mut b.cmds, node, inner.padding_box(), b.media, style);
            let n = b.cmds.len() - at;
            if !same_bars(&list.cmds, bars, &b.cmds[at..]) {
                return Err(Fallback::ScrollbarsChanged);
            }
            edits.push(Edit::new(bars..bars + n, at));
        }
        let at = b.cmds.len();
        b.box_outline(&inner, style);
        if b.cmds.len() - at != bc.outline.len() {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        edits.push(Edit::new(bc.outline.range(), at));
        // Restyled, it may draw something somewhere else (a lottie that started), or nothing anywhere now. One
        // that draws something here, or opens something, isn't.
        let drew = decor_len + bc.content().len() + bc.outline.len() > 0;
        let inert = !drew && !bc.opens() && b.draws_nothing(node, style, bc.by_kind());
        index.boxes[i].set(BoxCmds::INERT, inert);
    }
    // A box that only draws something else in its content box keeps the rest of what it drew.
    for &node in redrawn {
        let Some(i) = layout.box_index(node) else { continue };
        let bc = &index.boxes[i];
        if !bc.is_painted() || redraws.iter().any(|r| r.holds(i)) {
            continue;
        }
        let style = styles.get(node).ok_or(Fallback::Unstyled)?;
        let g = if bc.group().is_none() { bc.space } else { i as u32 };
        b.origin = origins.of(layout, g);
        let at = b.cmds.len();
        let inner = b.local(&layout.boxes[i], style);
        // An animation is drawn over what it drew, unchanged commands untouched (a list of spinners).
        if b.lottie_fits(&inner, style, &list.cmds[bc.content().range()]) {
            lotties.push((i, b.origin));
            continue;
        }
        b.content(&inner, style);
        if b.cmds.len() - at != bc.content().len() {
            redraw::queue(redraws, index, layout, i)?;
            continue;
        }
        edits.push(Edit::new(bc.content().range(), at));
    }
    // A text laid out again, and restyled too, is laid out again.
    // They're near their places: a box's own line of text comes after the boxes before it.
    sort_near(texts);
    texts.dedup_by(|later, first| {
        let same = later.0 == first.0;
        first.1 |= same && later.1;
        same
    });
    // With nothing restyled, text drawn as one glyph run takes its new glyphs straight into its command.
    let lane = nodes.is_empty();
    for &mut (t, laid_out) in texts {
        if index.culled(t as usize, true) || redraws.iter().any(|r| r.holds_text(t as usize)) {
            continue;
        }
        // Selected text draws its highlights again with its glyphs.
        let lit = !b.highlights(t as usize).is_empty();
        if lane
            && laid_out
            && !lit
            && !b.animated_stroke(&layout.texts[t as usize])
            && lane_text(b.engine, layout, index, list, t as usize, &mut origins, changed)
        {
            continue;
        }
        // Text that only moved (a row pushed down, in a group whose whole-pixel corner moved by a fraction less
        // or more) moves its glyph runs.
        if laid_out && !lit {
            b.origin = origins.of(layout, index.text_space.get(t as usize).map_or(NO_CMD, |s| s.0));
            if moved_text_in_place(b, index, list, t as usize, changed) {
                continue;
            }
        }
        let range = index.text_cmds(t as usize).ok_or(Fallback::TextNotIndexed)?;
        // Text only restyled is where it was: when its color is all that changed, its runs are recolored.
        if !laid_out && !lit && !b.animated_stroke(&layout.texts[t as usize]) {
            let runs = index.run_ranges.get(t as usize).cloned().unwrap_or(STALE_RUNS);
            let recolored = if runs == STALE_RUNS {
                b.recolor(t as usize, &list.cmds[range.clone()], range.start, recolors)
            } else {
                let runs = &index.text_runs[runs.start as usize..runs.end as usize];
                recolor_runs(styles, runs, range.clone(), |n| b.inline_fades(n), recolors)
            };
            if recolored {
                continue;
            }
        }
        let at = b.cmds.len();
        b.origin = origins.of(layout, index.text_space.get(t as usize).map_or(NO_CMD, |s| s.0));
        b.text(t as usize);
        if b.cmds.len() - at != range.len() {
            // Drawn in another number of commands (text that drew nothing shows up, say): the box it's in is
            // drawn again whole.
            b.cmds.truncate(at);
            let owner = layout.texts[t as usize].owner;
            let i = std::iter::once(owner)
                .chain(b.tree.ancestors(owner))
                .find_map(|n| layout.box_index(n))
                .ok_or(Fallback::TextCommandsChanged)?;
            // In a box that isn't drawn, it isn't either.
            if !index.boxes[i].is_painted() {
                continue;
            }
            redraw::queue(redraws, index, layout, i)?;
            if !redraws.last().is_some_and(|r| r.holds_text(t as usize)) {
                return Err(Fallback::TextCommandsChanged);
            }
            continue;
        }
        // Drawn now from a layout its key may not say (aligned in another width, say): a rebuild makes it again.
        if let Some(k) = index.keys.get_mut(t as usize) {
            *k = NO_KEY;
        }
        // What it draws from now. Fragment bindings must stay available even when the runs change.
        let runs = index.run_ranges.get(t as usize).cloned().unwrap_or(STALE_RUNS);
        if runs != STALE_RUNS && runs.len() == b.text_runs.len() {
            index.text_runs[runs.start as usize..runs.end as usize].copy_from_slice(&b.text_runs);
        } else if b.text_runs.iter().any(|r| match r {
            TextRun::Fragment { .. }
            | TextRun::Area(_)
            | TextRun::TextShadow { .. }
            | TextRun::TextStroke { .. }
            | TextRun::Fade { .. } => true,
            TextRun::Glyphs { node, .. } => b.text_fill_track(*node).is_some(),
            _ => false,
        }) {
            // Command metadata is needed to bind inline and foreground animations. Rebuild when its storage changes,
            // rather than discarding it or accumulating unreachable runs on repeated restyles.
            return Err(Fallback::TextBindings);
        } else if let Some(r) = index.run_ranges.get_mut(t as usize) {
            *r = STALE_RUNS;
        }
        edits.push(Edit::new(range, at));
    }
    // Boxes drawn again whole are placed before anything's written; with them, a box whose decor changed in
    // length is drawn again whole too.
    if !redraws.is_empty() {
        for r in resizes.drain(..) {
            redraw::queue(redraws, index, layout, r.i as usize)?;
        }
        redraw::plan(index, near, holders, layout, styles, redraws)?;
    }
    if let Some(view) = &b.media.view_transition {
        // A box it shows isn't drawn with what holds it but with its picture, so neither is drawn again whole here.
        // Nor does what drew nothing find its place by what holds it.
        let shows = |b: &BoxLayout| view.takes(b.node) || view.pictures.contains_key(&b.node);
        if (redraws.iter()).any(|r| r.drew_nothing() || r.boxes(layout).iter().any(shows))
            || resizes.iter().any(|r| r.was == 0)
        {
            return Err(Fallback::ViewTransition);
        }
    }
    list.canvas = canvas;
    list.size = layout.size;
    for Edit { start, end, from } in edits.drain(..) {
        let from = from as usize;
        for (k, at) in (start as usize..end as usize).enumerate() {
            if let Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                mask,
                origin,
                glyphs: run,
            } = b.cmds[from + k]
            {
                let new = &b.glyphs[run.range()];
                match &mut list.cmds[at] {
                    Cmd::Glyphs {
                        font: f,
                        size: s,
                        color: c,
                        skew: sk,
                        blur: bl,
                        stroke: st,
                        mask: m,
                        origin: o,
                        glyphs,
                    } => {
                        let now = (font, size, color, skew, blur, stroke, mask, origin);
                        if (*f, *s, *c, *sk, *bl, *st, *m, *o) != now || list.glyphs[glyphs.range()] != *new {
                            (*f, *s, *c, *sk, *bl, *st, *m, *o) = now;
                            if glyphs.len() == new.len() {
                                list.glyphs[glyphs.range()].copy_from_slice(new);
                            } else {
                                index.dead += glyphs.len();
                                *glyphs = append_run(&mut list.glyphs, new);
                            }
                            changed.push(at..at + 1);
                        }
                    }
                    old => {
                        let cmd = Cmd::Glyphs {
                            font,
                            size,
                            color,
                            skew,
                            blur,
                            stroke,
                            mask,
                            origin,
                            glyphs: append_run(&mut list.glyphs, new),
                        };
                        // The replaced command goes back to be emptied with the rest.
                        b.cmds[from + k] = std::mem::replace(old, cmd);
                        changed.push(at..at + 1);
                    }
                }
                continue;
            }
            let cmd = &mut b.cmds[from + k];
            if list.cmds[at] != *cmd {
                if let Cmd::Glyphs { glyphs, .. } = &list.cmds[at] {
                    index.dead += glyphs.len();
                }
                // The replaced command goes back to be emptied with the rest.
                std::mem::swap(&mut list.cmds[at], cmd);
                changed.push(at..at + 1);
            }
        }
    }
    for &(i, origin) in lotties.iter() {
        let b_layout = &layout.boxes[i];
        let range = index.boxes[i].content().range();
        let start = range.start;
        b.origin = origin;
        let drawn = styles.get(b_layout.node).is_some_and(|style| {
            let inner = b.local(b_layout, style);
            b.lottie_redraw(&inner, style, &mut list.cmds[range], |k| {
                changed.push(start + k..start + k + 1)
            })
        });
        debug_assert!(drawn, "an animation that fit didn't draw");
    }
    write_decor_colors(&mut list.cmds, decor_colors, changed);
    for &(at, color) in recolors.iter() {
        if let Cmd::Glyphs { color: c, .. } = &mut list.cmds[at]
            && *c != color
        {
            *c = color;
            changed.push(at..at + 1);
        }
    }
    // Decors that changed in length last, everything else having been written where it was.
    if !resizes.is_empty() {
        resize::apply(list, index, near, layout, b.tree, styles, resizes, &mut b.cmds, changed);
    } else if !redraws.is_empty() {
        redraw::apply(b, list, index, near, holders, redraws, changed);
    }
    Ok(merge_changes(changed, marks, &list.cmds, std::mem::take(spare)))
}

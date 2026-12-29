//! Building a display list from a layout: the builder, and what a build keeps for the next.

use super::*;
use ruin_css::sort::Sort as _;

/// No media.
pub(crate) static NO_MEDIA: std::sync::LazyLock<Media> = std::sync::LazyLock::new(Media::default);

pub(crate) struct Builder<'a> {
    pub(crate) tree: &'a Tree,
    pub(crate) atoms: &'a Atoms,
    /// The `canvas` tag.
    pub(crate) canvas_tag: Option<Atom>,
    /// The `svg` tag.
    pub(crate) svg_tag: Option<Atom>,
    pub(crate) media: &'a Media,
    /// The media's running tracks, for boxes and texts to look theirs up in.
    pub(crate) running: Running,
    /// Working memory for drawing animations, with spare paths.
    pub(crate) lottie: lottie::Scratch,
    /// Working memory for laying out svg text.
    pub(crate) svg_text: svg::TextScratch,
    /// Svg elements' parsed attributes.
    pub(crate) svg: FastMap<NodeId, svg::Parsed>,
    /// Which build this is, for dropping what a rebuild didn't use from `svg`.
    pub(crate) svg_gen: u32,
    pub(crate) styles: &'a Styles,
    pub(crate) layout: &'a LayoutResult,
    pub(crate) engine: &'a mut TextEngine,
    pub(crate) viewport: (f32, f32),
    /// The element whose background became the canvas, so it is not painted twice.
    pub(crate) propagated: Option<NodeId>,
    pub(crate) cmds: Vec<Cmd>,
    /// Where each box's and text's commands went, when building a whole list.
    pub(crate) index: Option<PaintIndex>,
    /// Where its glyph runs' glyphs go: the list's when building a whole list; when patching, a buffer of the
    /// patch's, copied into the list's in place where a run's glyphs changed and still fit.
    pub(crate) glyphs: Vec<GlyphPos>,
    /// When building a whole list, the list it replaces, whose text commands are moved rather than made again
    /// when their text only moved.
    pub(crate) prev: Option<Prev>,
    /// What the last text drew from, as `PaintIndex::text_runs` keeps it.
    pub(crate) text_runs: Vec<TextRun>,
    /// Where the last text's lines end in an ellipsis.
    pub(crate) cuts: Vec<Cut>,
    /// Whether the text being drawn holds inline boxes, whose glyphs aren't drawn.
    pub(crate) boxes: bool,
    /// The boxes whose drawing reads an element outside their own svg (a used symbol, a clip path, a gradient).
    pub(crate) readers: Vec<NodeId>,
    /// Each svg's shapes, for hit testing: see [`PaintIndex::svg_shapes`].
    pub(crate) svg_shapes: FastMap<NodeId, Vec<(u32, NodeId)>>,
    /// While an svg draws, where its drawing starts in `cmds`, and the element its shapes are hit as when it's
    /// not themselves (the outermost `use` they're drawn through); `None` while a mask draws, whose shapes aren't
    /// hit.
    pub(crate) svg_hit: Option<(usize, Option<NodeId>)>,
    /// The bounds of svg elements, as they were first asked for.
    pub(crate) svg_boxes: svg::Boxes,
    /// Set when an svg lookup found its element outside the svg it searched first.
    pub(crate) read_outside: std::cell::Cell<bool>,
    /// Where the coordinates being drawn in start, on the page: the origin of the group being drawn (see
    /// [`group_origin`]), or the page's.
    pub(crate) origin: (f32, f32),
    /// The box of the group being drawn, or [`NO_CMD`] outside any.
    pub(crate) space: u32,
    /// The scroll container's child being drawn, in the index's units, or [`NO_CMD`] outside any.
    pub(crate) unit: u32,
    /// What's drawn the short way ([`Builder::plainly_boxed`]).
    pub(crate) plain: Plain,
    /// The box being drawn as a plane of a 3D scene, the scene placing it (see [`Builder::scene`]).
    pub(crate) plane: Option<u32>,
    /// While a view transition draws, the element its picture is being drawn of.
    pub(crate) showing: Option<NodeId>,
}

/// Glyphs a patch may leave in no run before the list is built again instead, at least; or as many as are in
/// runs, when that's more.
pub(crate) const DEAD_GLYPHS: usize = 1 << 14;

/// Empties `cmds`, keeping the paths that nothing else holds in `paths`. Only a path's command is moved out;
/// the rest are dropped where they are.
pub(crate) fn recycle_paths(paths: &mut lottie::Scratch, cmds: &mut Vec<Cmd>) {
    for c in cmds.iter_mut() {
        if matches!(c, Cmd::Path { .. } | Cmd::PushClipPath(_)) {
            paths.recycle_cmd(std::mem::replace(c, Cmd::PopClip));
        }
    }
    cmds.clear();
}

/// Builds the display list of a laid-out page.
pub fn build(
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
) -> DisplayList {
    build_indexed(tree, atoms, styles, layout, engine, viewport, &NO_MEDIA).0
}

/// Builds the display list of a laid-out page, and the index [`patch`] needs to change it in place.
pub fn build_indexed(
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) -> (DisplayList, PaintIndex) {
    profiling::scope!("ruin paint");
    let mut list = DisplayList::default();
    let mut index = PaintIndex::default();
    rebuild(
        &mut list, &mut index, tree, atoms, styles, layout, engine, viewport, media,
    );
    (list, index)
}

/// [`build_indexed`] over a list and its index, reusing their memory: what a change [`patch`] can't take
/// builds again with.
#[allow(clippy::too_many_arguments)]
pub fn rebuild(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    tree: &Tree,
    atoms: &Atoms,
    styles: &Styles,
    layout: &LayoutResult,
    engine: &mut TextEngine,
    viewport: (f32, f32),
    media: &Media,
) {
    profiling::scope!("ruin repaint all");
    let (canvas, propagated) = canvas_background(tree, atoms, styles);
    let lottie = std::mem::take(&mut index.lottie);
    index.builds += 1;
    index.shows_view = media.view_transition.is_some();
    let mut index_now = std::mem::take(index);
    // The old list and where its texts are become the previous build's, and their emptied buffers this one's.
    let mut prev = std::mem::take(&mut index_now.prev);
    let mut cmds = std::mem::replace(&mut prev.cmds, std::mem::take(&mut list.cmds));
    // About as many commands as the last build made, or for a first, up to about two per box (its background and
    // border, or a group's push and pop) and one per text: room made once, not grown into by copying, and what a
    // first build leaves unused given back after (see [`fit`]).
    let made = prev.cmds.len();
    let want = match made {
        0 => 2 * layout.boxes.len() + layout.texts.len(),
        made => with_spare::<Cmd>(made),
    };
    room(&mut cmds, want);
    let mut glyphs = std::mem::replace(&mut prev.glyphs, std::mem::take(&mut list.glyphs));
    glyphs.clear();
    // About as many glyphs as the last build drew, or for a first, as many as the texts have: on a page that culls
    // most of its texts, room the first build leaves unused and gives back after (see [`fit`]). Only the first's:
    // later builds keep what they grew to, not given back and taken again as each draws a few more or fewer.
    let first = index_now.builds == 1;
    let drawn = prev.glyphs.len().saturating_sub(index_now.dead);
    glyphs.reserve(if first {
        layout.texts.iter().map(|t| t.paragraph.glyphs.len()).sum()
    } else {
        drawn
    });
    index_now.dead = 0;
    index_now.moved = 0;
    std::mem::swap(&mut prev.texts, &mut index_now.texts);
    std::mem::swap(&mut prev.run_ranges, &mut index_now.run_ranges);
    std::mem::swap(&mut prev.text_runs, &mut index_now.text_runs);
    std::mem::swap(&mut prev.keys, &mut index_now.keys);
    // Every array parallel to the boxes or texts back to its defaults, from the last build or the one before: only
    // where that build wrote when it's as long, so a build that draws a few of many children costs the few.
    let n = layout.texts.len();
    let mut older = std::mem::replace(&mut prev.drawn_texts, std::mem::take(&mut index_now.drawn_texts));
    if index_now.texts.len() == n && index_now.keys.len() == n && index_now.run_ranges.len() == n {
        for &t in &older {
            let t = t as usize;
            index_now.texts[t] = 0..0;
            index_now.keys[t] = NO_KEY;
            index_now.run_ranges[t] = 0..0;
        }
    } else {
        index_now.texts.clear();
        index_now.texts.resize(n, 0..0);
        index_now.keys.clear();
        index_now.keys.resize(n, NO_KEY);
        index_now.run_ranges.clear();
        index_now.run_ranges.resize(n, 0..0);
    }
    older.clear();
    index_now.drawn_texts = older;
    if index_now.text_space.len() == n && index_now.glyph_room.len() == n {
        for &t in &prev.drawn_texts {
            index_now.text_space[t as usize] = (NO_CMD, false);
            index_now.glyph_room[t as usize] = 0;
        }
    } else {
        index_now.text_space.clear();
        index_now.text_space.resize(n, (NO_CMD, false));
        index_now.glyph_room.clear();
        index_now.glyph_room.resize(n, 0);
    }
    if index_now.boxes.len() == layout.boxes.len() {
        for &i in &index_now.drawn_boxes {
            index_now.boxes[i as usize] = BoxCmds::default();
        }
    } else {
        index_now.boxes.clear();
        index_now.boxes.resize(layout.boxes.len(), BoxCmds::default());
    }
    index_now.drawn_boxes.clear();
    index_now.scenes.clear();
    index_now.scene_boxes.clear();
    index_now.copies.clear();
    let last_nodes = index_now.node_texts.len();
    index_now.node_texts.clear();
    index_now.seamed.clear();
    index_now.scroll_bgs.clear();
    index_now.text_bgs.clear();
    std::mem::swap(&mut prev.windows, &mut index_now.windows);
    std::mem::swap(&mut prev.units, &mut index_now.units);
    // Built again only because a scroll container scrolled into another chunk: the layout is the one the units
    // were marked from, so every box and text keeps its unit, and only the children that may not are marked again
    // (see [`Builder::units`]).
    prev.reaches_hold = std::mem::take(&mut index_now.reaches_hold)
        && index_now.box_units.len() == layout.boxes.len()
        && index_now.text_units.len() == layout.texts.len();
    let carried = prev.reaches_hold;
    index_now.windows.clear();
    index_now.units.clear();
    if !carried {
        index_now.box_units.clear();
        index_now.box_units.resize(layout.boxes.len(), NO_CMD);
        index_now.text_units.clear();
        index_now.text_units.resize(layout.texts.len(), NO_CMD);
    }
    // Each text draws from at least one run and has at least one node: for a first build, one for each text, what
    // it leaves unused given back after as its glyphs' is; for a later one, about as many as the last build drew.
    let (runs, nodes) = match first {
        true => (layout.texts.len(), layout.texts.len()),
        false => (prev.text_runs.len(), last_nodes),
    };
    index_now.text_runs.clear();
    index_now.text_runs.reserve(runs);
    index_now.node_texts.reserve(nodes);
    let text_runs = std::mem::take(&mut index_now.work.text_runs);
    index_now.propagated = propagated;
    let svg_cache = std::mem::take(&mut index_now.svg);
    let svg_text = std::mem::take(&mut index_now.svg_text);
    let svg_gen = index_now.svg_gen.wrapping_add(1);
    let mut readers = std::mem::take(&mut index_now.readers);
    readers.clear();
    // Every svg draws again, and writes its shapes again.
    let mut svg_shapes = std::mem::take(&mut index_now.svg_shapes);
    svg_shapes.clear();
    let mut b = Builder {
        tree,
        atoms,
        canvas_tag: atoms.get("canvas"),
        svg_tag: atoms.get("svg"),
        media,
        running: Running::of(media, std::mem::take(&mut index_now.work.running)),
        glyphs,
        prev: Some(prev),
        text_runs,
        cuts: Vec::new(),
        boxes: false,
        svg: svg_cache,
        svg_gen,
        styles,
        layout,
        engine,
        viewport,
        propagated,
        cmds,
        index: Some(index_now),
        lottie,
        svg_text,
        readers,
        svg_shapes,
        svg_hit: None,
        svg_boxes: Default::default(),
        read_outside: std::cell::Cell::new(false),
        origin: (0.0, 0.0),
        space: NO_CMD,
        unit: NO_CMD,
        plain: Plain::of(media, layout),
        plane: None,
        showing: None,
    };
    b.page();
    page_bar_cmds(&mut b.cmds, root_element(tree), styles, media);
    *index = b.index.take().unwrap_or_default();
    // What wasn't moved from the old list is emptied to fill again, and its buffers kept for the next build.
    let mut prev = b.prev.take().unwrap_or_default();
    recycle_paths(&mut b.lottie, &mut prev.cmds);
    prev.glyphs.clear();
    prev.windows.clear();
    prev.units.clear();
    prev.reaches_hold = false;
    // Its texts, runs and keys stay as they are, at `drawn_texts`, for the next build to reset.
    prev.text_runs.clear();
    index.prev = prev;
    index.work.text_runs = std::mem::take(&mut b.text_runs);
    index.work.running = std::mem::take(&mut b.running.keys);
    sort_near(&mut index.node_texts);
    index.node_texts.dedup();
    index.scenes.order_by_key(|s| s.node);
    index.scene_boxes.sort_unstable();
    index.scene_boxes.dedup();
    index.lottie = b.lottie;
    index.svg_text = b.svg_text;
    index.readers = b.readers;
    index.svg_shapes = b.svg_shapes;
    b.svg.retain(|_, p| p.seen == svg_gen);
    (index.svg, index.svg_gen) = (b.svg, svg_gen);
    list.size = layout.size;
    list.canvas = canvas;
    list.in_world = media.in_world;
    list.text_fields = media.text_fields;
    list.cmds = b.cmds;
    list.glyphs = b.glyphs;
    if first {
        fit_guess(&mut list.cmds);
        fit_guess(&mut list.glyphs);
        fit_guess(&mut index.text_runs);
        fit_guess(&mut index.node_texts);
    } else {
        fit(&mut list.cmds);
    }
    // A new list: every command's tie is new.
    list.animated.clear();
    attach_tracks(list, index, tree, styles, layout, viewport, media, &mut Vec::new());
}

/// CSS propagates the root's background to the canvas, or the body's when the root has none. A page may leave out its
/// `html` tag, which a browser would put around the body. One that isn't displayed gives none.
pub(crate) fn canvas_background(tree: &Tree, atoms: &Atoms, styles: &Styles) -> (Color, Option<NodeId>) {
    let tag = |n: NodeId, name: &str| tree.element(n).is_some_and(|e| Some(e.tag) == atoms.get(name));
    let child = |of: NodeId, name: &str| tree.children(of).find(|&n| tag(n, name));
    let bg = |n: NodeId| {
        styles
            .get(n)
            .map(|s| s.background_color.resolve(s.color))
            .filter(|c| !c.is_transparent())
    };
    let hidden = |n: NodeId| {
        styles
            .get(n)
            .is_some_and(|s| s.display == crate::style::computed::Display::None)
    };
    let html = child(tree.root(), "html");
    if html.is_some_and(hidden) {
        return (Color::TRANSPARENT, None);
    }
    if let Some(html) = html
        && let Some(c) = bg(html)
    {
        return (c, Some(html));
    }
    if let Some(body) = child(html.unwrap_or(tree.root()), "body")
        && !hidden(body)
        && let Some(c) = bg(body)
    {
        return (c, Some(body));
    }
    (Color::TRANSPARENT, None)
}

/// Sorts `items`, most of which are near their places, as they're drawn in close to the order of the document: each
/// out of place is moved back to its own. When that comes to more than a full sort would, the rest is sorted so.
pub(super) fn sort_near<T: Ord + Copy>(items: &mut [T]) {
    let mut moves = 8 * items.len();
    for i in 1..items.len() {
        let item = items[i];
        let mut at = i;
        while at > 0 && item < items[at - 1] {
            items[at] = items[at - 1];
            at -= 1;
            if moves == 0 {
                items[at] = item;
                return items.sort_unstable();
            }
            moves -= 1;
        }
        items[at] = item;
    }
}

#[cfg(test)]
mod tests {
    /// Sorted alike however far from their places the items are.
    #[test]
    fn what_is_near_its_place_is_sorted_as_the_rest_is() {
        let near = |n: u32| (0..n).map(|i| i ^ 3).collect::<Vec<_>>();
        let far = |n: u32| (0..n).map(|i| i.wrapping_mul(2_654_435_761) >> 7).collect::<Vec<_>>();
        let back = |n: u32| (0..n).rev().collect::<Vec<_>>();
        for n in [0, 1, 2, 7, 500] {
            for mut items in [near(n), far(n), back(n)] {
                let mut sorted = items.clone();
                sorted.sort_unstable();
                super::sort_near(&mut items);
                assert_eq!(items, sorted);
            }
        }
    }
}

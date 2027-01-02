//! Why a change wasn't painted in place: every way [`patch`], [`scroll`], [`slide`] and [`splice`] can turn a
//! change down, named, so that a frame that built its display list again whole says why.

use super::*;

/// Why an update drew its display list again whole (or took a slower path than it could have) rather than
/// patching, scrolling or splicing it in place. [`PaintIndex::take_fallback`] hands over the last one paint met; the document
/// adds the reasons it runs the whole pipeline for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Fallback {
    /// The first frame: there was nothing to change.
    FirstFrame,
    /// A style sheet or font was added, or the tree was edited in a way updates don't take in place.
    Restructured,
    /// The viewport changed size and some style depends on it (`vw`, `vh`, a media query, `%` of the root).
    ViewportResized,
    /// The layout changed shape in a way a splice couldn't match to the old one: what came, went or was drawn
    /// again couldn't be told apart from what's around it.
    LayoutReshaped,
    /// Selected text's highlights moved with a layout made again.
    HighlightsMoved,
    /// What a splice cut, added or drew again opens a layer, a mask, a filter or a backdrop, or is a canvas: paint
    /// spliced the list, but a renderer takes it whole.
    LayerSpliced,
    /// The canvas color changed with a layout's new shape: paint spliced the list, but a renderer takes it whole.
    CanvasColorChanged,
    /// A scroll container scrolled into a chunk that draws other children, and something else changed too.
    ScrolledIntoNewChunk,
    /// The element whose background paints the canvas changed (the root's or the body's).
    CanvasOwnerChanged,
    /// The layout has a different number of boxes than the list was drawn from.
    BoxCountChanged,
    /// The layout has a different number of texts than the list was drawn from.
    TextCountChanged,
    /// Earlier patches left too many glyphs no run uses; a build compacts them.
    DeadGlyphs,
    /// A change would draw other children of a scroll container than it does.
    WindowChanged,
    /// A changed element has no computed style.
    Unstyled,
    /// A box to draw again whole is a scroll container's child, which its container's window draws.
    RedrawInScroller,
    /// A box to draw again whole doesn't hold a run of boxes and texts.
    RedrawNotARun,
    /// A box to draw again whole holds a scroll container, or is one.
    RedrawHoldsScroller,
    /// A box to draw again whole drew nothing and its place among the commands couldn't be found.
    RedrawUnplaced,
    /// Two boxes to draw again whole meet in the list.
    RedrawsOverlap,
    /// A running view transition shows what changed: a new layout, the page's color, or a box to draw again whole that
    /// holds one it shows apart.
    ViewTransition,
    /// A 3D transform or a perspective came, went or changed what it holds.
    Projection,
    /// An element became a scroll container or stopped being one.
    ScrollerChanged,
    /// A mask's region or drawing changed shape.
    MaskChanged,
    /// A scroll container's scrollbars came, went or changed in number of commands.
    ScrollbarsChanged,
    /// Text drew a different number of commands (a line, a decoration or a glyph run came or went).
    TextCommandsChanged,
    /// Text whose runs feed animations (fragments, shadows, strokes) changed how many runs it has.
    TextBindings,
    /// A text the change touches isn't in the paint index.
    TextNotIndexed,
    /// A scrolled element isn't a scroll container in the list.
    NotAScroller,
    /// A scroll container's child that came into view is or holds a scroll container that clips.
    NewWindow,
    /// A scroll container is inside another's child: its window would come and go with it.
    NestedWindow,
    /// Texts were laid out again in place before the splice.
    TextsPending,
    /// The page's top-level items changed.
    RootChanged,
    /// A box that's in both layouts moved among its parent's children, or to another parent.
    BoxMoved,
    /// A text that's in both layouts is now styled by other elements.
    TextOwnerChanged,
    /// A scroll container was taken out (hidden or removed) with its window.
    ScrollerRemoved,
    /// A 3D scene (`transform-style: preserve-3d`) couldn't be drawn again in place: a plane changed that's
    /// drawn alone (copied for its pieces), or one scrolled, or a box in one had children added or taken out, or
    /// the list was spliced or slid with a scroll container drawn in one.
    Space3d,
    /// A scroll container scrolled with a background in it that doesn't move with its content (`fixed`), or one
    /// of its own that does (`local`): those boxes are patched as it moves.
    ScrolledBackground,
    /// The host chose other text to draw from distance fields: the list is the same, but a renderer takes it whole.
    TextFieldsChanged,
}

impl Fallback {
    /// Every reason, in order.
    pub const ALL: [Fallback; 38] = [
        Fallback::FirstFrame,
        Fallback::Restructured,
        Fallback::ViewportResized,
        Fallback::LayoutReshaped,
        Fallback::HighlightsMoved,
        Fallback::LayerSpliced,
        Fallback::CanvasColorChanged,
        Fallback::ScrolledIntoNewChunk,
        Fallback::CanvasOwnerChanged,
        Fallback::BoxCountChanged,
        Fallback::TextCountChanged,
        Fallback::DeadGlyphs,
        Fallback::WindowChanged,
        Fallback::Unstyled,
        Fallback::RedrawInScroller,
        Fallback::RedrawNotARun,
        Fallback::RedrawHoldsScroller,
        Fallback::RedrawUnplaced,
        Fallback::RedrawsOverlap,
        Fallback::ViewTransition,
        Fallback::Projection,
        Fallback::ScrollerChanged,
        Fallback::MaskChanged,
        Fallback::ScrollbarsChanged,
        Fallback::TextCommandsChanged,
        Fallback::TextBindings,
        Fallback::TextNotIndexed,
        Fallback::NotAScroller,
        Fallback::NewWindow,
        Fallback::NestedWindow,
        Fallback::TextsPending,
        Fallback::RootChanged,
        Fallback::BoxMoved,
        Fallback::TextOwnerChanged,
        Fallback::ScrollerRemoved,
        Fallback::Space3d,
        Fallback::ScrolledBackground,
        Fallback::TextFieldsChanged,
    ];

    /// A short name, kebab case, for a file or a log line.
    pub fn name(self) -> &'static str {
        self.text().0
    }

    /// What happened, as a sentence.
    pub fn why(self) -> &'static str {
        self.text().1
    }

    /// What to change so the frame takes the fast path, as a sentence; empty when there's nothing to change.
    pub fn fix(self) -> &'static str {
        self.text().2
    }

    /// The reason [`Fallback::name`] names.
    pub fn from_name(name: &str) -> Option<Fallback> {
        Fallback::ALL.into_iter().find(|f| f.name() == name)
    }

    fn text(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Fallback::FirstFrame => ("first-frame", "the first frame builds everything", ""),
            Fallback::Restructured => (
                "restructured",
                "a style sheet or font was added, or the tree was edited in a way updates don't take in place",
                "add style sheets and fonts once, before the page runs, rather than while it does",
            ),
            Fallback::ViewportResized => (
                "viewport-resized",
                "the viewport changed size and styles depend on it (vw, vh, a media query)",
                "",
            ),
            Fallback::TextFieldsChanged => (
                "text-fields-changed",
                "the host chose other text to draw from distance fields, so a renderer takes the list whole",
                "choose it once, before the page runs, rather than while it does",
            ),
            Fallback::LayoutReshaped => (
                "layout-reshaped",
                "the layout changed shape in a way a splice couldn't match to the old one",
                "toggle visibility or opacity rather than display for what comes and goes often",
            ),
            Fallback::HighlightsMoved => (
                "highlights-moved",
                "selected text's highlights moved with a layout made again",
                "",
            ),
            Fallback::LayerSpliced => (
                "layer-spliced",
                "what was drawn again, came or went opens a layer, a mask, a filter or a backdrop, or is a canvas, so \
                 a renderer takes the list whole",
                "show and hide an element with a backdrop filter, filter, mask, blend mode or isolation by an opacity \
                 transition, which keeps it drawn at 0, rather than by display, visibility or an opacity that doesn't \
                 transition",
            ),
            Fallback::CanvasColorChanged => (
                "canvas-color-changed",
                "the canvas color changed with the layout's new shape, so a renderer takes the list whole",
                "",
            ),
            Fallback::ScrolledIntoNewChunk => (
                "scrolled-into-new-chunk",
                "a scroll container scrolled into a chunk that draws other children while something else changed",
                "",
            ),
            Fallback::CanvasOwnerChanged => (
                "canvas-owner-changed",
                "the element whose background paints the canvas (the root's or the body's) changed",
                "keep the root's and the body's backgrounds steady; color a wrapper instead",
            ),
            Fallback::BoxCountChanged => (
                "box-count-changed",
                "the layout has a different number of boxes than the list was drawn from",
                "",
            ),
            Fallback::TextCountChanged => (
                "text-count-changed",
                "the layout has a different number of texts than the list was drawn from",
                "",
            ),
            Fallback::DeadGlyphs => (
                "dead-glyphs",
                "earlier patches left too many unused glyphs behind; the list was compacted",
                "",
            ),
            Fallback::WindowChanged => (
                "window-changed",
                "a change would draw other children of a scroll container than it does",
                "",
            ),
            Fallback::Unstyled => ("unstyled", "a changed element has no computed style", ""),
            Fallback::RedrawInScroller => (
                "redraw-in-scroller",
                "a box drawn again whole is a scroll container's child",
                "",
            ),
            Fallback::RedrawNotARun => (
                "redraw-not-a-run",
                "a box drawn again whole doesn't hold a run of boxes and texts",
                "",
            ),
            Fallback::RedrawHoldsScroller => (
                "redraw-holds-scroller",
                "a box drawn again whole holds a scroll container",
                "",
            ),
            Fallback::RedrawUnplaced => (
                "redraw-unplaced",
                "a box drawn again whole drew nothing before, and its place in the list couldn't be found",
                "",
            ),
            Fallback::ViewTransition => (
                "view-transition",
                "a running view transition shows what changed: a new layout, the page's color or a box around what it shows apart",
                "change the page before the transition's first update, and what else moves with transforms",
            ),
            Fallback::RedrawsOverlap => ("redraws-overlap", "two boxes drawn again whole meet in the list", ""),
            Fallback::Projection => (
                "projection",
                "a 3D transform or a perspective came, went or changed what it holds",
                "keep a 3D transform on the element for good (rotateY(0deg)) rather than adding it",
            ),
            Fallback::ScrollerChanged => (
                "scroller-changed",
                "an element became a scroll container or stopped being one",
                "keep overflow steady; hide the content instead",
            ),
            Fallback::MaskChanged => ("mask-changed", "a mask's region or drawing changed shape", ""),
            Fallback::ScrollbarsChanged => ("scrollbars-changed", "a scroll container's scrollbars came or went", ""),
            Fallback::TextCommandsChanged => (
                "text-commands-changed",
                "text drew a different number of commands (a line, a decoration or a run came or went)",
                "give changing text a fixed width (white-space: nowrap, a min-width) so it keeps its lines",
            ),
            Fallback::TextBindings => (
                "text-bindings",
                "text whose runs feed animations changed how many runs it has",
                "",
            ),
            Fallback::TextNotIndexed => (
                "text-not-indexed",
                "a text the change touches isn't in the paint index",
                "",
            ),
            Fallback::NotAScroller => (
                "not-a-scroller",
                "a scrolled element isn't a scroll container in the list",
                "",
            ),
            Fallback::NewWindow => (
                "new-window",
                "a child that scrolled into view is or holds a scroll container that clips",
                "",
            ),
            Fallback::NestedWindow => ("nested-window", "a scroll container is inside another's child", ""),
            Fallback::TextsPending => (
                "texts-pending",
                "texts were laid out again in place before a splice",
                "",
            ),
            Fallback::RootChanged => ("root-changed", "the page's top-level items changed", ""),
            Fallback::BoxMoved => (
                "box-moved",
                "a box moved among its parent's children or to another parent",
                "",
            ),
            Fallback::TextOwnerChanged => ("text-owner-changed", "a text is now styled by other elements", ""),
            Fallback::ScrollerRemoved => (
                "scroller-removed",
                "a scroll container was taken out with its window",
                "",
            ),
            Fallback::Space3d => (
                "space-3d",
                "a preserve-3d scene couldn't be drawn again in place (a plane drawn alone, a box in one whose \
                 children changed, or a scroll container inside one)",
                "keep scroll containers and lists that grow and shrink out of preserve-3d scenes, or flatten them",
            ),
            Fallback::ScrolledBackground => (
                "scrolled-background",
                "a scroll container scrolled a background attached to the viewport or to its content, which is \
                 patched as it moves",
                "use background-attachment: scroll where a background needn't stay put or move with the content",
            ),
        }
    }
}

impl std::fmt::Display for Fallback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.why())
    }
}

/// Why an index can't take a splice or a slide, from its sizes and the layout's: `None` when they agree.
pub(crate) fn index_mismatch(
    index: &PaintIndex,
    list: &DisplayList,
    boxes: usize,
    texts: usize,
    canvas: DrawnBy,
) -> Option<Fallback> {
    // A 3D scene's planes may be drawn in pieces, copies a window in one doesn't keep up with.
    if index
        .windows
        .iter()
        .any(|w| index.scene_boxes.binary_search(&w.scroller).is_ok())
    {
        return Some(Fallback::Space3d);
    }
    if canvas != index.canvas {
        return Some(Fallback::CanvasOwnerChanged);
    }
    if index.boxes.len() != boxes || index.box_units.len() != boxes {
        return Some(Fallback::BoxCountChanged);
    }
    if [
        index.texts.len(),
        index.text_units.len(),
        index.keys.len(),
        index.run_ranges.len(),
        index.text_space.len(),
    ] != [texts; 5]
    {
        return Some(Fallback::TextCountChanged);
    }
    if index.dead > DEAD_GLYPHS.max(list.glyphs.len().saturating_sub(index.dead)) {
        return Some(Fallback::DeadGlyphs);
    }
    if index
        .windows
        .iter()
        .any(|w| index.box_units[w.scroller as usize] != NO_CMD)
    {
        return Some(Fallback::NestedWindow);
    }
    None
}

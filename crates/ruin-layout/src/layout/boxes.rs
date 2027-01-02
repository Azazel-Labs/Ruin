//! The box tree `ruin::flow` lays out: flat arrays that a rebuild clears and fills again, with every node's children in
//! one shared list, so building and laying out allocate only while the arrays grow. What `ruin::flow` reads most, styles,
//! caches and layouts, each have an array of their own, so going through a box's children reads them close
//! together rather than a whole node apart. Styles are kept once each however many boxes have them (a page of
//! cards has a few, not one per box), so the ones `ruin::flow` reads stay in cache.
mod anchored;
mod anchors;
mod custom;

pub use anchored::Anchored;
pub(crate) use anchors::Area;
mod clamp;
mod fits;
mod tries;
pub(crate) use tries::{Tries, tries_of};
mod float_shapes;
mod frames;
mod inline;
#[cfg(feature = "math")]
mod math;
mod multicol;
mod over;
mod ruby;
mod subgrids;
pub(crate) use custom::CustomBox;
use float_shapes::FloatShapes;
pub(crate) use float_shapes::ShapeSpec;
pub use float_shapes::{ImageRows, OpaqueRows};
#[cfg(feature = "math")]
pub use math::Marks;
#[cfg(feature = "math")]
pub(crate) use math::{MathSpec, Stretched, Token};
pub(crate) use multicol::{Col, Frag, MOST_COLUMNS, Plan};
pub(crate) use over::Scrolled;
pub(crate) use ruby::RubyRole;
mod stretch;
mod table;
pub(crate) use table::{Part, SpanNames, TableBox, part_of};
mod view;

#[cfg(test)]
pub(crate) use inline::KEEP_NOTHING;
pub(crate) use inline::{Measured, Objects};
pub(crate) use view::Measure;

use crate::flow::{
    AlignContentKeyword, AlignItemsKeyword, AvailableSpace, Baselines, BlockContext, Cache, CacheSpill, CacheTree,
    CollapsibleMarginSet, CompactLength, DetailedGridInfo, DetailedLayoutInfo, FlexLines, InheritedTracks, Layout,
    LayoutBlockContainer, LayoutContainingBlock, LayoutFlexboxContainer, LayoutGridContainer, LayoutInput,
    LayoutOutput, LayoutPartialTree, NodeId, Point, RunMode, Size, Style, SubgridTurn, TraversePartialTree,
    TraverseTree,
};

use crate::style::values::{Calc, LengthCtx};

use crate::hash::SlimMap;
use crate::layout::Kind;
use crate::layout::frame::Frame;
use crate::layout::walk::phases::pulls;

/// A box's bookkeeping; its style (in [`Boxes::styles`], by [`Boxes::style_of`]) and layout are at its index in
/// [`Boxes::style_of`] and [`Boxes::layouts`], and its cache, if it has one, at [`Node::cache`] in
/// [`Boxes::caches`].
struct Node {
    kind: Kind,
    parent: Option<NodeId>,
    /// Its children: `len` of them from `at` in [`Boxes::kids`], with room for `room`.
    at: u32,
    len: u32,
    room: u32,
    /// The out-of-flow boxes it's the containing block of: its list in [`Boxes::hoists`], or [`NONE`]. Few boxes
    /// have any, and a list in each would take 24 bytes.
    hoisted: u32,
    detailed: DetailedLayoutInfo,
    /// Whether [`View::uniform_grid`] laid this grid out last, leaving `detailed` as it was.
    uniform: Uniform,
    /// What a leaf was asked since it was last marked dirty, and what it answered: everything laid out since
    /// was laid out from these answers. The first of its [`Asked`] records in [`Boxes::asked`] ([`NONE`] for
    /// none), `asked_len` of them; kept for up to [`ASKED`] different questions, past which `full` is set.
    asked: u32,
    asked_len: u8,
    full: bool,
    /// What new text in it may measure as and still give each of its records' answers as they hold (see
    /// [`Envelope`]); dropped with any record it's asked again.
    envelope: Option<Envelope>,
    /// The narrowest it may be given and lay out as it last did at the width it was given, but for the widths
    /// of the boxes that stretch across it (all of them, see [`Boxes::stretches_from`]), or infinity when that's
    /// not known; dropped with what it measured. For a grid [`View::uniform_grid`] lays out, the fr share from which
    /// all its items surely fit their columns, dropped alike (see [`View::fits_from`]).
    stretch_from: f32,
    /// Its [`Elastic`] record in [`Boxes::elastics`], or [`NONE`]: a block it holds for.
    elastic: u32,
    /// Whether to keep its records: set on a leaf once its content changes, as content that changed once
    /// likely changes again. (Most never do, and needn't pay for them.)
    watched: bool,
    /// Whether each item of the grid it is was laid out once as its rows were sized (see [`View::alike_unstretched`]):
    /// so it is again, until something in the grid changes (see [`Boxes::unstretch`]).
    all_alike: bool,
    /// The mark of the [`Boxes::kept_answers_all`] or [`Boxes::mark_dirty`] calls that last went up through it.
    kept: u32,
    /// The widths it was given since what it measured was last dropped.
    widths: Widths,
    /// What it was last laid out with, for laying a box of a fixed size out again on its own (see
    /// [`fixed_size`]): its place in [`Boxes::inputs`], or `NONE`. Only boxes of a fixed size keep one.
    input: u32,
    /// Its `ruin::flow` cache in [`Boxes::caches`], or [`NONE`]: taken the first time it keeps something there, which
    /// a leaf doesn't (see [`View::child_layout`]), so only the boxes holding others pay for one.
    cache: u32,
    /// The frame it lays its content out in (its writing mode's), and the one it's laid out in (the box holding
    /// it's): see [`Boxes::set_frames`].
    frame: Frame,
    outer: Frame,
    /// Its style on the page, which `style_of` has in `outer`, once it's in a page with vertical writing (else
    /// [`NONE`], and `style_of`'s is the page's); and when `frame` isn't `outer`, its style in `frame`, which it
    /// lays its content out by.
    page: u32,
    inner: u32,
}

/// Whether a box is as big and where it is whatever it holds: an absolutely positioned box whose width and
/// height are each set, or fixed by both insets. The boxes holding it don't lay out what it holds, so a change
/// inside it lays out it alone (see [`Boxes::mark_dirty`]).
fn fixed_size(style: &Style) -> bool {
    let auto = crate::flow::LengthPercentageAuto::auto();
    let set = |size: crate::flow::Dimension, a, b| size != crate::flow::Dimension::auto() || (a != auto && b != auto);
    style.position.is_out_of_flow()
        && style.display != crate::flow::Display::None
        && set(style.size.width, style.inset.left, style.inset.right)
        && set(style.size.height, style.inset.top, style.inset.bottom)
}

/// How a grid was laid out last, when [`View::uniform_grid`] did it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Uniform {
    /// Not by it: by `ruin::flow`, or not as a grid.
    #[default]
    No,
    /// Its columns were fr shares this wide.
    Shares(f32),
    /// Its columns had a fixed width.
    Fixed,
}

/// The width of the columns of a grid [`View::uniform_grid`] can lay out: all `minmax(auto, Nfr)` with `N` at
/// least 1 (`1fr` and the like), or all one fixed width.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Columns {
    Fr(f32),
    Px(f32),
}

/// The most columns [`View::uniform_grid`] lays out.
const UNIFORM_COLUMNS: usize = 1000;

/// A grid's columns, and how many, when they're all the same and [`View::uniform_grid`] can lay them out.
fn uniform_columns(style: &Style) -> Option<(Columns, usize)> {
    let mut first = None;
    let mut same = |t: &crate::flow::TrackSizingFunction| *first.get_or_insert(*t) == *t;
    let mut count = 0;
    for c in &style.grid_template_columns {
        match c {
            crate::flow::GridTemplateComponent::Single(t) => {
                if !same(t) {
                    return None;
                }
                count += 1;
            }
            crate::flow::GridTemplateComponent::Repeat(r) => {
                let crate::flow::RepetitionCount::Count(n) = r.count else {
                    return None;
                };
                if !r.tracks.iter().all(&mut same) {
                    return None;
                }
                count += n as usize * r.tracks.len();
            }
            crate::flow::GridTemplateComponent::Subgrid(_) => return None,
        }
    }
    let t = first?;
    let (min, max) = (t.min.into_raw(), t.max.into_raw());
    let columns = if t.min.is_auto() && t.max.is_fr() && max.value() >= 1.0 {
        Columns::Fr(max.value())
    } else if min.tag() == CompactLength::LENGTH_TAG && max.tag() == CompactLength::LENGTH_TAG && min == max {
        Columns::Px(min.value())
    } else {
        return None;
    };
    (1..=UNIFORM_COLUMNS).contains(&count).then_some((columns, count))
}

/// Whether a length is plain pixels, and how many.
fn pixels(l: crate::flow::LengthPercentage) -> Option<f32> {
    let raw = l.into_raw();
    (raw.tag() == CompactLength::LENGTH_TAG).then(|| raw.value())
}

/// Whether a grid's own style is one [`View::uniform_grid`] lays out (its columns aside): rows made as needed,
/// `auto` high, items placed row by row and stretched, the tracks from the start, no size limits and no
/// scrollbar room.
fn uniform_container(style: &Style) -> bool {
    let stretch =
        |a: crate::flow::AlignItems| matches!(a.keyword, AlignItemsKeyword::Normal | AlignItemsKeyword::Stretch);
    let start = |a: crate::flow::AlignContent| {
        use AlignContentKeyword::{FlexStart, Normal, Start, Stretch};
        matches!(a.keyword, Normal | Start | Stretch | FlexStart)
    };
    let auto = crate::flow::LengthPercentageAuto::auto();
    style.grid_template_rows.is_empty()
        && style.grid_auto_rows.iter().all(|t| t.min.is_auto() && t.max.is_auto())
        && style.grid_template_areas.is_none()
        && style.grid_auto_flow == crate::flow::GridAutoFlow::Row
        && style.direction == crate::flow::Direction::Ltr
        && style.overflow.x != crate::flow::Overflow::Scroll
        && style.overflow.y != crate::flow::Overflow::Scroll
        && style.size.height.is_auto()
        && style.min_size.width == auto
        && style.min_size.height == auto
        && style.max_size.width == auto
        && style.max_size.height == auto
        && style.aspect_ratio.is_none()
        && stretch(style.align_items)
        && stretch(style.justify_items)
        && start(style.align_content)
        && start(style.justify_content)
        && pixels(style.gap.width).is_some()
        && pixels(style.gap.height).is_some()
}

/// Whether a grid item is one [`View::uniform_grid`] lays out: placed and sized by the grid alone, without
/// margins, and not a scroll container (whose least size is its own).
fn uniform_item(style: &Style) -> bool {
    let stretch = |a: Option<crate::flow::AlignSelf>| {
        a.is_none_or(|a| matches!(a.keyword, AlignItemsKeyword::Normal | AlignItemsKeyword::Stretch))
    };
    let auto = crate::flow::LengthPercentageAuto::auto();
    let zero = crate::flow::LengthPercentageAuto::length(0.0);
    let placed = |p: &crate::flow::Line<crate::flow::GridPlacement<String>>| {
        matches!(
            (&p.start, &p.end),
            (crate::flow::GridPlacement::Auto, crate::flow::GridPlacement::Auto)
        )
    };
    let m = style.margin;
    let i = style.inset;
    style.display != crate::flow::Display::None
        && !style.position.is_out_of_flow()
        && !style.is_subgrid()
        && placed(&style.grid_row)
        && placed(&style.grid_column)
        && [m.left, m.right, m.top, m.bottom].iter().all(|&m| m == zero)
        && [i.left, i.right, i.top, i.bottom].iter().all(|&i| i == auto)
        && style.size.width.is_auto()
        && style.size.height.is_auto()
        && style.min_size.width == auto
        && style.min_size.height == auto
        && style.max_size.width == auto
        && style.max_size.height == auto
        && style.aspect_ratio.is_none()
        && stretch(style.align_self)
        && stretch(style.justify_self)
        && !matches!(
            style.item,
            crate::flow::ItemKind::Replaced | crate::flow::ItemKind::Table
        )
        && style.overflow.x == crate::flow::Overflow::Visible
        && style.overflow.y == crate::flow::Overflow::Visible
}

/// A grid item laid out at its column's width with its height left to its content, as the grid sized its row:
/// that height, its first and last baselines, and whether nothing in it is positioned by the grid.
#[derive(Clone, Copy, Debug)]
struct Once {
    height: f32,
    baselines: Baselines,
    in_flow: bool,
}

/// The widths a box was laid out at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Widths {
    #[default]
    None,
    /// Always this one.
    One(f32),
    /// Different ones, or one of its own choosing.
    Many,
}

impl Widths {
    fn see(&mut self, width: Option<f32>) {
        *self = match (*self, width) {
            (Widths::None, Some(w)) => Widths::One(w),
            (Widths::One(v), Some(w)) if v == w => Widths::One(v),
            _ => Widths::Many,
        };
    }
}

/// How many different questions a leaf's answers are kept for.
const ASKED: u8 = 8;

/// No record.
const NONE: u32 = u32::MAX;

/// What a grid [`View::uniform_grid`] laid out tells of its tracks: nothing.
static NO_DETAIL: DetailedLayoutInfo = DetailedLayoutInfo::None;

/// What a text leaf's records answer, as long as its text stays on one line: the line's height, at widths of
/// at least `width`, and widths within `column` where they're its column's (see [`crate::layout::Built::neutral`]). Text
/// laid out unwrapped that fits it answers what's laid out from those records as they did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Envelope {
    pub height: f32,
    pub width: f32,
    pub column: Option<f32>,
}

/// How a block laid out at a width it was given ([`Node::stretch_from`] or wider) lays out at another, and the
/// width the boxes inside it are laid out at now.
struct Elastic {
    input: LayoutInput,
    output: LayoutOutput,
    width: f32,
}

/// Nearly the same, for widths worked out two ways.
pub(crate) const SAME: f32 = 1e-3;

/// One question a leaf was asked and its answer, and the next of the leaf's records (or of the free ones).
struct Asked {
    input: LayoutInput,
    output: Answer,
    next: u32,
}

/// A leaf's answer, as [`Asked`] keeps it: its size, baselines and whether margins collapse through it, without
/// the margins and out-of-flow boxes a leaf never has (under half the room a [`LayoutOutput`] takes, in a record
/// kept for each question every text that changes is asked).
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Answer {
    size: Size<f32>,
    baselines: Baselines,
    through: bool,
}

impl Answer {
    /// `output` as an answer, if it has nothing an answer leaves out.
    pub(crate) fn of(output: &LayoutOutput) -> Option<Self> {
        (output.top_margin == CollapsibleMarginSet::ZERO
            && output.bottom_margin == CollapsibleMarginSet::ZERO
            && output.oof_candidates.is_empty()
            && output.oof_positioning_area.is_none())
        .then_some(Self {
            size: output.size,
            baselines: output.baselines,
            through: output.margins_can_collapse_through,
        })
    }

    /// The layout output it was made from.
    pub(crate) fn output(self) -> LayoutOutput {
        LayoutOutput {
            size: self.size,
            baselines: self.baselines,
            margins_can_collapse_through: self.through,
            ..LayoutOutput::HIDDEN
        }
    }
}

/// Makes room in `list`, when it's full, for a quarter more than it has, where a push would double it: what
/// [`Boxes::reserve`] set aside for a page is nearly enough, and a big page's boxes are megabytes.
#[inline]
pub(crate) fn grow<T>(list: &mut Vec<T>) {
    if list.len() == list.capacity() {
        list.reserve_exact((list.len() / 4).max(64));
    }
}

/// The tree of boxes for `ruin::flow`, by index.
pub(crate) struct Boxes {
    nodes: Vec<Node>,
    /// Each style boxes have, once, with how many boxes have it; those no box has any more are in `free_styles`,
    /// to fill again.
    styles: Vec<Style>,
    style_refs: Vec<u32>,
    free_styles: Vec<u32>,
    /// The styles last given, most recent first ([`NONE`] for none): a new box's style is looked for among them.
    recent_styles: [u32; RECENT_STYLES],
    /// Styles in use with a nonzero `order`. Without one, reading out a grid or flex box needn't check its items.
    pub(super) ordered_styles: usize,
    /// By box: its style in `styles`.
    style_of: Vec<u32>,
    /// How many boxes are floated or clear floats (see [`floats_matter`]). While any are, a block in another's
    /// formatting context is laid out afresh each time it's asked, and no block is laid out from its
    /// [`Elastic`] record.
    floaters: usize,
    /// How many boxes clamp the lines in them. While none does, no leaf asks what cuts its lines.
    clampers: usize,
    /// How many boxes have a margin that may pull them over another (see [`walk::phases::pulls`]).
    pub(crate) pulls: usize,
    /// Where floats narrow a leaf's lines, as it's laid out: grown into once and kept.
    pub(crate) bands: Vec<crate::text::Band>,
    /// The bottoms of a leaf's lines, kept for its room.
    bottoms: Vec<f32>,
    caches: Vec<Cache>,
    /// By inline box with others or a table in it, and by cell with a table in it: what it came out as each way it was
    /// laid out to measure the text or the table it's in, so that measuring that again leaves it, and all in it, as it
    /// is. Without, a few of them in each other would each double how often the next is laid out. Let go of with its
    /// cache.
    measured: SlimMap<usize, Vec<Measured>>,
    /// By cell that was placed as it was known to come out, and not laid out: where its first and last lines are (see
    /// [`Measured::lines`]). What's in it is where another layout put it.
    known_lines: SlimMap<usize, [Option<f32>; 2]>,
    /// How many times a text's inline boxes were sized.
    objects_sized: usize,
    /// How many times a table's cells were laid out or measured for how tall they are.
    tables_sized: usize,
    /// Whether what's laid out now is only measured: it's in an inline box of a text being measured or a cell of a table
    /// being, and is laid out again when that text or table is laid out.
    measuring: bool,
    /// How many inline boxes and cells were given the size they came out as before (see `measured`) in boxes that were
    /// laid out: what's in one is then as it was last laid out, maybe at another size, so those boxes are laid out again
    /// before they're drawn.
    skipped: usize,
    /// The boxes whose `measured` grew past [`MEASURED`], cut back to that as the next layout starts.
    grown: Vec<usize>,
    /// How many boxes have been laid out for real, rather than measured, but for those in the lines of a text being
    /// measured. When it grows as a box is measured, what's in that box isn't as the layouts kept for it say (see
    /// [`Boxes::forget_layouts`]).
    laid_out: usize,
    /// The measure entries past the few each cache holds, for all of them: grown into once and kept.
    spill: CacheSpill,
    layouts: Vec<Layout>,
    kids: Vec<NodeId>,
    /// Nodes cleared away whose grid details are kept to fill again.
    spare: Vec<Node>,
    /// The boxes' lists of the out-of-flow boxes they're the containing block of, `hoists_used` of them taken
    /// (see [`Node::hoisted`]); the rest are kept to fill again.
    hoists: Vec<Vec<NodeId>>,
    hoists_used: u32,
    /// Every leaf's [`Asked`] records, in one list so that recording them doesn't allocate once it has grown;
    /// those a leaf let go of are linked from `free`.
    asked: Vec<Asked>,
    free: u32,
    /// Every block's [`Elastic`] record, those let go of listed in `free_elastics`.
    elastics: Vec<Elastic>,
    free_elastics: Vec<u32>,
    /// What each box of a fixed size was last laid out with (see [`Node::input`]), and whether a box in it was then
    /// placed by one that holds it; those let go of listed in `free_inputs`.
    inputs: Vec<(LayoutInput, bool)>,
    free_inputs: Vec<u32>,
    /// Boxes still to go through, for [`Boxes::shift_widths`].
    walk: Vec<NodeId>,
    /// Inline boxes as [`View::inline_layout`] sizes them, kept to size the next leaf's.
    objects: Objects,
    /// The last mark given to the boxes [`Boxes::kept_answers_all`] or [`Boxes::mark_dirty`] goes up through.
    kept_call: u32,
    /// The mark of the boxes [`Boxes::mark_dirty`] went through since the last layout, or 0 for none yet.
    dirty_call: u32,
    /// By DOM node index: the math functions in the element's style that `ruin::flow` resolves through
    /// [`Boxes::resolve_calc`] by handle (see [`kept`]), and what their relative units are of.
    calcs: Vec<Calcs>,
    /// The boxes with anchor names, and where the boxes placed against them were (see [`anchors::Anchors`]).
    anchors: anchors::Anchors,
    /// By DOM node index: what the element's box is in a ruby's layout (see [`ruby::RubyRole`]).
    rubies: Vec<RubyRole>,
    /// Empty field text boxes, with where the line they'd hold sits: its baseline from the top of the content box
    /// (see [`Boxes::strut_baseline`]). Few pages have any.
    struts: Vec<(NodeId, f32)>,
    /// By DOM node index: the element's box in a formula, if it's in one.
    #[cfg(feature = "math")]
    maths: Vec<Option<Box<math::MathBox>>>,
    /// By DOM node index: what the element's box is to custom layouts (see [`CustomBox`]).
    customs: Vec<CustomBox>,
    /// The tables and their parts (see [`table`]), and whether the borders of those that share them are to be worked
    /// out again.
    tables: SlimMap<NodeId, TableBox>,
    tables_stale: bool,
    /// The borders of the tables whose cells share them.
    collapsed: SlimMap<NodeId, std::sync::Arc<table::Collapsed>>,
    /// What drawing each table and part of one goes by, from its last layout.
    table_marks: SlimMap<NodeId, crate::layout::TableMark>,
    /// How far down a table moved the content of each of its cells from where the cell laid it out.
    shifts: SlimMap<NodeId, f32>,
    /// The tables with cells aligned by their baselines.
    baselines: SlimMap<NodeId, ()>,
    /// By DOM node index: what the element's style has of multi-column layout and breaks (see [`Frag`]).
    frags: Vec<Frag>,
    /// The shapes lines go around beside floats (see [`ShapeSpec`]).
    pub(crate) float_shapes: FloatShapes,
    /// Where each multi-column box laid out put its content (see [`Plan`]).
    plans: Vec<Plan>,
    /// Where the lines and items of each flex box with lines in its gaps went.
    flex_lines: SlimMap<NodeId, FlexLines>,
    /// How far what's in each scroll container goes past its content box.
    overs: over::Overs,
    /// What each subgrid has from the grid it's an item of.
    inherited_tracks: SlimMap<NodeId, subgrids::Given>,
    /// Boxes of a fixed size that something inside changed in, to lay out again on their own.
    relayout: Vec<NodeId>,
    /// While `track` is set, the boxes [`Boxes::compute`] laid out somewhere else or at another size.
    track: bool,
    changed: Vec<NodeId>,
    /// Whether one of those has another bottom margin.
    margin_moved: bool,
    /// How many of those were laid out on their own, and kept their size.
    #[cfg(test)]
    pub(crate) alone: usize,
    /// How many times a box was laid out or measured, past what's kept of it.
    #[cfg(test)]
    pub(crate) runs: usize,
    /// How many blocks were laid out at another width from their [`Elastic`] records.
    #[cfg(test)]
    pub(crate) stretched: usize,
    /// Lays every grid out with `ruin::flow`, as a reference for the tests.
    pub(crate) plain_grid: bool,
    /// Track sizes and column edges, for [`View::uniform_grid`].
    tracks: Vec<f32>,
    edges: Vec<[f32; 2]>,
    /// What [`View::uniform_grid`] laid out of each item as it sized the rows, by item (see [`Once`]).
    once: Vec<Option<Once>>,
    /// How many grids [`View::uniform_grid`] laid out.
    #[cfg(test)]
    pub(crate) uniform_grids: usize,
    /// Whether any box is in a frame other than the page's, or lays out in one (see [`Boxes::set_frames`]).
    vertical: bool,
    /// How many boxes lay their content out in another frame than they're laid out in, and those being laid out,
    /// innermost last: while one is, its style is the one in its own frame (see [`Boxes::style_at`]).
    turns: usize,
    inside: Vec<NodeId>,
    /// The initial containing block's size, the room an orthogonal box's lines have when the box holding it has
    /// no definite size across them.
    pub(crate) icb: Size<f32>,
}

/// An element's math functions, as [`Boxes::set_calcs`] takes them.
struct Calcs {
    ctx: LengthCtx,
    list: Vec<Calc>,
    /// Whether one has an anchor function, and the element's `position-anchor`.
    anchored: bool,
    default: Option<crate::style::anchor::AnchorName>,
}

impl Default for Boxes {
    fn default() -> Boxes {
        Boxes {
            nodes: Vec::new(),
            styles: Vec::new(),
            style_refs: Vec::new(),
            free_styles: Vec::new(),
            recent_styles: [NONE; RECENT_STYLES],
            ordered_styles: 0,
            style_of: Vec::new(),
            floaters: 0,
            clampers: 0,
            pulls: 0,
            bands: Vec::new(),
            bottoms: Vec::new(),
            caches: Vec::new(),
            measured: SlimMap::default(),
            known_lines: SlimMap::default(),
            objects_sized: 0,
            tables_sized: 0,
            measuring: false,
            skipped: 0,
            grown: Vec::new(),
            laid_out: 0,
            spill: CacheSpill::new(),
            layouts: Vec::new(),
            kids: Vec::new(),
            spare: Vec::new(),
            hoists: Vec::new(),
            hoists_used: 0,
            asked: Vec::new(),
            free: NONE,
            elastics: Vec::new(),
            free_elastics: Vec::new(),
            inputs: Vec::new(),
            free_inputs: Vec::new(),
            walk: Vec::new(),
            objects: Objects::default(),
            kept_call: 0,
            dirty_call: 0,
            calcs: Vec::new(),
            anchors: anchors::Anchors::default(),
            rubies: Vec::new(),
            struts: Vec::new(),
            #[cfg(feature = "math")]
            maths: Vec::new(),
            customs: Vec::new(),
            tables: SlimMap::default(),
            tables_stale: false,
            collapsed: SlimMap::default(),
            table_marks: SlimMap::default(),
            shifts: SlimMap::default(),
            baselines: SlimMap::default(),
            frags: Vec::new(),
            float_shapes: FloatShapes::default(),
            plans: Vec::new(),
            flex_lines: SlimMap::default(),
            overs: over::Overs::default(),
            inherited_tracks: SlimMap::default(),
            relayout: Vec::new(),
            track: false,
            changed: Vec::new(),
            margin_moved: false,
            #[cfg(test)]
            alone: 0,
            #[cfg(test)]
            runs: 0,
            #[cfg(test)]
            stretched: 0,
            plain_grid: false,
            tracks: Vec::new(),
            edges: Vec::new(),
            once: Vec::new(),
            #[cfg(test)]
            uniform_grids: 0,
            vertical: false,
            turns: 0,
            inside: Vec::new(),
            icb: Size::ZERO,
        }
    }
}

/// Marks a [`kept`] handle; a [`linear`] one has the bit clear.
const KEPT: u64 = 0b1000;

/// The handle of a linear math function: `px` plus `fraction` of the basis, both in the handle (the fraction's
/// lowest four bits dropped, for `ruin::flow`'s tag and [`KEPT`]). `None` if the fraction is too small to keep.
pub(crate) fn linear(px: f32, fraction: f32) -> Option<crate::flow::CalcHandle> {
    let low = fraction.to_bits() & !0xF;
    (low != 0).then(|| crate::flow::CalcHandle::from_bits((u64::from(px.to_bits()) << 32) | u64::from(low)))
}

/// The handle of the `slot`th math function in the list [`Boxes::set_calcs`] keeps for the element at DOM index
/// `owner`.
pub(crate) fn kept(owner: usize, slot: usize) -> crate::flow::CalcHandle {
    crate::flow::CalcHandle::from_bits(((owner as u64 + 1) << 32) | ((slot as u64 & 0x0FFF_FFFF) << 4) | KEPT)
}

fn index(n: NodeId) -> usize {
    usize::from(n)
}

const LENGTH: usize = CompactLength::LENGTH_TAG;
const AUTO: usize = CompactLength::AUTO_TAG;

fn tag(l: CompactLength) -> usize {
    l.tag()
}

/// A box's padding and border on its left and across, when it has no percentages there or anywhere else in
/// them (vertical ones are of its width too), and nothing else of its own that lays it out by its width: an
/// aspect ratio, or overflow that scrolls.
pub(crate) fn fixed_edges(style: &Style) -> Option<(f32, f32)> {
    let (p, b) = (&style.padding, &style.border);
    let sides = [p.left, p.right, p.top, p.bottom, b.left, b.right, b.top, b.bottom];
    let fixed = sides.iter().all(|s| tag(s.into_raw()) == LENGTH)
        && style.aspect_ratio.is_none()
        && style.overflow.x == crate::flow::Overflow::Visible
        && style.overflow.y == crate::flow::Overflow::Visible;
    let value = |s: crate::flow::LengthPercentage| s.into_raw().value();
    fixed.then(|| {
        (
            value(p.left) + value(b.left),
            value(p.left) + value(p.right) + value(b.left) + value(b.right),
        )
    })
}

/// Whether a box is a leaf as wide as its content however wide the box holding it is, while that has room
/// (`fit-content`, as buttons are in the block flow this asks about) or regardless (`max-content`): so it neither
/// stretches nor moves with it.
fn holds_width(style: &Style, leaf: bool) -> bool {
    leaf && (style.size.width == crate::flow::Dimension::fit_content()
        || style.size.width == crate::flow::Dimension::max_content())
}

impl Boxes {
    /// Whether any box is floated or clears floats.
    pub(crate) fn has_floats(&self) -> bool {
        self.floaters > 0
    }
}

#[cfg(not(feature = "math"))]
impl Boxes {
    pub(crate) fn is_math(&self, _: NodeId) -> bool {
        false
    }

    pub(crate) fn forget_math(&mut self, _: NodeId) {}

    pub(crate) fn math_baseline(&self, _: NodeId) -> Option<f32> {
        None
    }
}

/// Whether a box takes part in float layout: floated, or clearing floats. A block's layout in a formatting context
/// with floats depends on the floats placed before it, which its cached answers don't know.
fn floats_matter(style: &Style) -> bool {
    style.float != crate::flow::Float::None || style.clear != crate::flow::Clear::None
}

/// How many styles a new box's is compared with before it's kept as another: a page's boxes mostly repeat a
/// few in turn (a card, its label, its value, its button).
const RECENT_STYLES: usize = 8;

impl Boxes {
    /// Forgets every node, keeping the memory.
    pub(crate) fn clear(&mut self) {
        // Keep the nodes whose grid details have memory.
        self.spare.extend(
            self.nodes
                .drain(..)
                .filter(|n| matches!(n.detailed, DetailedLayoutInfo::Grid(_))),
        );
        self.hoists_used = 0;
        self.styles.clear();
        self.style_refs.clear();
        self.free_styles.clear();
        self.recent_styles = [NONE; RECENT_STYLES];
        self.ordered_styles = 0;
        self.style_of.clear();
        self.floaters = 0;
        self.clampers = 0;
        self.pulls = 0;
        self.caches.clear();
        self.measured.clear();
        self.known_lines.clear();
        self.grown.clear();
        self.spill.clear();
        self.layouts.clear();
        self.kids.clear();
        self.asked.clear();
        self.elastics.clear();
        self.free_elastics.clear();
        self.inputs.clear();
        self.free_inputs.clear();
        self.relayout.clear();
        self.changed.clear();
        self.free = NONE;
        for c in &mut self.calcs {
            c.list.clear();
            c.anchored = false;
        }
        self.anchors.clear();
        self.vertical = false;
        self.turns = 0;
        self.inside.clear();
        self.rubies.clear();
        self.struts.clear();
        #[cfg(feature = "math")]
        self.maths.clear();
        self.customs.clear();
        self.tables.clear();
        self.tables_stale = false;
        self.collapsed.clear();
        self.table_marks.clear();
        self.shifts.clear();
        self.baselines.clear();
        self.frags.clear();
        self.float_shapes.clear();
        self.plans.clear();
        self.flex_lines.clear();
        self.overs.clear();
        self.inherited_tracks.clear();
    }

    /// How many boxes there are, the document's included.
    pub(crate) fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Makes room for `n` boxes, `holders` of them holding others (and so taking a cache, see [`Node::cache`]), so
    /// a first build fills its arrays without growing them over and over.
    pub(crate) fn reserve(&mut self, n: usize, holders: usize) {
        let more = n.saturating_sub(self.nodes.len());
        self.nodes.reserve(more);
        self.style_of.reserve(more);
        self.caches.reserve(holders.saturating_sub(self.caches.len()));
        self.layouts.reserve(more);
        self.kids.reserve(n.saturating_sub(self.kids.len()));
        // Not the elastic records: how many blocks keep one varies too much with the page (a long list of rows
        // keeps none), so they're grown into, once, and kept with the rest.
    }

    /// Keeps the math functions of the element at DOM index `owner` that its `ruin::flow` style refers to by [`kept`]
    /// handles, with the context their relative units resolve in, in place of any it had, and its
    /// `position-anchor`, for the anchor functions among them.
    pub(crate) fn set_calcs(
        &mut self,
        owner: usize,
        ctx: &LengthCtx,
        calcs: &[Calc],
        default: Option<crate::style::anchor::AnchorName>,
    ) {
        if calcs.is_empty() {
            if let Some(c) = self.calcs.get_mut(owner) {
                c.list.clear();
                c.anchored = false;
            }
            return;
        }
        if self.calcs.len() <= owner {
            self.calcs.resize_with(owner + 1, || Calcs {
                ctx: *ctx,
                list: Vec::new(),
                anchored: false,
                default: None,
            });
        }
        let c = &mut self.calcs[owner];
        c.ctx = *ctx;
        c.list.clear();
        c.list.extend_from_slice(calcs);
        c.anchored = calcs.iter().any(|c| c.has_anchor());
        c.default = default;
    }

    /// The pixels the math function behind `handle` comes to, with percentages of `basis`.
    pub(crate) fn resolve_calc(&self, handle: crate::flow::CalcHandle, basis: f32) -> f32 {
        let bits = handle.to_bits();
        if bits & KEPT == 0 {
            return f32::from_bits((bits >> 32) as u32) + f32::from_bits(bits as u32) * basis;
        }
        let owner = ((bits >> 32) - 1) as usize;
        let slot = ((bits as u32) >> 4) as usize;
        let Some((c, calc)) = self.calcs.get(owner).and_then(|c| Some((c, *c.list.get(slot)?))) else {
            return 0.0;
        };
        if c.anchored && calc.has_anchor() {
            return calc.resolve_anchored(basis, &c.ctx, |a| self.anchor_value(owner, c.default, a));
        }
        calc.resolve(basis, &c.ctx)
    }

    /// A new node without children.
    pub(crate) fn leaf(&mut self, style: Style, kind: Kind) -> NodeId {
        self.floaters += usize::from(floats_matter(&style));
        self.clampers += usize::from(style.clamp.is_some());
        self.pulls += usize::from(pulls(&style));
        let s = self.intern(style);
        self.push_node(kind, s)
    }

    /// A new node with no children, styled as `like` is: no style is made or compared.
    pub(crate) fn leaf_like(&mut self, like: NodeId, kind: Kind) -> NodeId {
        let s = self.style_of[index(like)];
        let style = &self.styles[s as usize];
        self.floaters += usize::from(floats_matter(style));
        self.clampers += usize::from(style.clamp.is_some());
        self.pulls += usize::from(pulls(style));
        self.style_refs[s as usize] += 1;
        self.push_node(kind, s)
    }

    /// A new node with `children`, styled as `like` is.
    pub(crate) fn node_like(&mut self, like: NodeId, kind: Kind, children: &[NodeId]) -> NodeId {
        let id = self.leaf_like(like, kind);
        self.set_children(id, children);
        id
    }

    /// A new node of style `s`, which it already holds.
    fn push_node(&mut self, kind: Kind, s: u32) -> NodeId {
        let id = NodeId::from(self.nodes.len());
        let node = match self.spare.pop() {
            Some(mut n) => {
                n.kind = kind;
                n.parent = None;
                (n.at, n.len, n.room) = (0, 0, 0);
                n.hoisted = NONE;
                (n.asked, n.asked_len) = (NONE, 0);
                n.full = false;
                n.envelope = None;
                n.stretch_from = f32::INFINITY;
                n.elastic = NONE;
                n.watched = false;
                n.all_alike = false;
                n.kept = 0;
                n.widths = Widths::None;
                n.input = NONE;
                n.uniform = Uniform::No;
                n.cache = NONE;
                (n.frame, n.outer) = (Frame::Page, Frame::Page);
                (n.page, n.inner) = (NONE, NONE);
                n
            }
            None => Node {
                kind,
                parent: None,
                at: 0,
                len: 0,
                room: 0,
                hoisted: NONE,
                detailed: DetailedLayoutInfo::None,
                uniform: Uniform::No,
                asked: NONE,
                asked_len: 0,
                full: false,
                envelope: None,
                stretch_from: f32::INFINITY,
                elastic: NONE,
                watched: false,
                all_alike: false,
                kept: 0,
                widths: Widths::None,
                input: NONE,
                cache: NONE,
                frame: Frame::Page,
                outer: Frame::Page,
                page: NONE,
                inner: NONE,
            },
        };
        grow(&mut self.nodes);
        self.nodes.push(node);
        grow(&mut self.style_of);
        self.style_of.push(s);
        grow(&mut self.layouts);
        self.layouts.push(Layout::new());
        id
    }

    /// A new node with `children`.
    pub(crate) fn node(&mut self, style: Style, kind: Kind, children: &[NodeId]) -> NodeId {
        let id = self.leaf(style, kind);
        self.set_children(id, children);
        id
    }

    /// Sets `parent`'s children, in place when they fit where its old ones were.
    pub(crate) fn set_children(&mut self, parent: NodeId, children: &[NodeId]) {
        let node = &self.nodes[index(parent)];
        // Not a child set under another parent since (one moved there by a splice).
        for i in node.at..node.at + node.len {
            let c = self.kids[i as usize];
            let child = &mut self.nodes[index(c)];
            if child.parent == Some(parent) {
                child.parent = None;
            }
        }
        let len = children.len() as u32;
        let node = &self.nodes[index(parent)];
        let at = if len <= node.room {
            node.at
        } else {
            let at = self.kids.len() as u32;
            self.kids.resize(self.kids.len() + children.len(), NodeId::from(0usize));
            self.nodes[index(parent)].room = len;
            at
        };
        self.kids[at as usize..(at + len) as usize].copy_from_slice(children);
        let node = &mut self.nodes[index(parent)];
        (node.at, node.len) = (at, len);
        for &c in children {
            self.nodes[index(c)].parent = Some(parent);
        }
        self.mark_dirty(parent);
    }

    /// How far down the document's box `doc` is filled: to its in-flow children's bottom margin edges. A page that
    /// grows to fit is this tall at least, though its box has the viewport's height for percentages and positioned
    /// boxes, as a browser's initial containing block does: as tall as an automatic height would have made it.
    pub(crate) fn filled_height(&self, doc: NodeId) -> f32 {
        self.kids_of(doc)
            .iter()
            .filter(|&&k| !self.out_of_flow(k))
            .map(|&k| {
                let l = self.layout(k);
                l.location.y + l.size.height + l.margin.bottom
            })
            .fold(0.0, f32::max)
    }

    pub(crate) fn kids_of(&self, n: NodeId) -> &[NodeId] {
        let node = &self.nodes[index(n)];
        &self.kids[node.at as usize..(node.at + node.len) as usize]
    }

    pub(crate) fn set_style(&mut self, n: NodeId, style: Style) {
        self.regrow_tables(n, &style);
        self.floaters -= usize::from(floats_matter(self.style_at(n)));
        self.floaters += usize::from(floats_matter(&style));
        // Kept before the old is let go of, so that the same style stays where it is.
        let s = self.intern(style);
        if self.nodes[index(n)].page != NONE {
            self.restyle_page(n, s);
        } else {
            self.lay_out_as(n, s);
        }
        self.mark_dirty(n);
    }

    /// Has box `n` laid out with style `s`, which may turn which way its margins pull it.
    pub(super) fn lay_out_as(&mut self, n: NodeId, s: u32) {
        let old = std::mem::replace(&mut self.style_of[index(n)], s);
        self.clampers += usize::from(self.styles[s as usize].clamp.is_some());
        self.clampers -= usize::from(self.styles[old as usize].clamp.is_some());
        self.pulls += usize::from(pulls(&self.styles[s as usize]));
        self.pulls -= usize::from(pulls(&self.styles[old as usize]));
        self.release(old);
    }

    /// Has box `n`, which nothing will reach again, no longer count among those that float or clear floats, clamp lines or
    /// are pulled over another: while any does, layout keeps less, or a page is read out in more parts (see [`Boxes::floaters`]).
    pub(crate) fn retire(&mut self, n: NodeId) {
        self.forget_over(n);
        let style = self.style_at(n);
        if floats_matter(style) || style.clamp.is_some() || pulls(style) {
            self.set_style(n, Style::default());
        }
    }

    /// Where `style` is kept, for one more box: where it already is if it's among the recent styles, or in a
    /// new place.
    fn intern(&mut self, style: Style) -> u32 {
        for k in 0..RECENT_STYLES {
            let s = self.recent_styles[k];
            if s != NONE && self.style_refs[s as usize] > 0 && self.styles[s as usize] == style {
                self.recent_styles[..=k].rotate_right(1);
                self.style_refs[s as usize] += 1;
                return s;
            }
        }
        self.ordered_styles += usize::from(style.order != 0);
        let s = match self.free_styles.pop() {
            Some(s) => {
                self.styles[s as usize] = style;
                s
            }
            None => {
                self.styles.push(style);
                self.style_refs.push(0);
                (self.styles.len() - 1) as u32
            }
        };
        self.style_refs[s as usize] = 1;
        self.recent_styles.rotate_right(1);
        self.recent_styles[0] = s;
        s
    }

    /// Lets go of one box's hold on style `s`.
    fn release(&mut self, s: u32) {
        let refs = &mut self.style_refs[s as usize];
        *refs -= 1;
        if *refs == 0 {
            self.ordered_styles -= usize::from(self.styles[s as usize].order != 0);
            self.free_styles.push(s);
        }
    }

    /// Box `n`'s style: in the frame it lays its content out in while it's doing that, else in the one it's laid
    /// out in.
    #[inline]
    fn style_at(&self, n: NodeId) -> &Style {
        if !self.inside.is_empty() {
            return self.style_inside(n);
        }
        &self.styles[self.style_of[index(n)] as usize]
    }

    /// [`Boxes::style_at`] while a box lays its content out in a frame other than its own.
    fn style_inside(&self, n: NodeId) -> &Style {
        let inner = self.nodes[index(n)].inner;
        if inner != NONE && self.inside.contains(&n) {
            return &self.styles[inner as usize];
        }
        &self.styles[self.style_of[index(n)] as usize]
    }

    /// How many `ruin::flow` caches the boxes took, and how many boxes hold others, but for lines of one box alone.
    #[cfg(test)]
    pub(crate) fn caches_taken(&self) -> (usize, usize) {
        let holds = |n: &&Node| n.len > u32::from(matches!(n.kind, Kind::Text(_)));
        (self.caches.len(), self.nodes.iter().filter(holds).count())
    }

    /// How many different styles the boxes have between them.
    #[cfg(test)]
    pub(crate) fn distinct_styles(&self) -> usize {
        self.styles.len() - self.free_styles.len()
    }

    pub(crate) fn kind(&self, n: NodeId) -> Kind {
        self.nodes[index(n)].kind
    }

    /// Box `n`'s style, in the frame it's laid out in.
    pub(crate) fn style(&self, n: NodeId) -> &Style {
        &self.styles[self.style_of[index(n)] as usize]
    }

    pub(crate) fn parent(&self, n: NodeId) -> Option<NodeId> {
        self.nodes[index(n)].parent
    }

    /// Whether what box `n` is in, up to where a width in pixels is given, is a flex or grid container: how wide such
    /// a one's items are at most goes into its layout as it is, not just up to the room there is.
    pub(crate) fn in_flex_or_grid(&self, n: NodeId) -> bool {
        let mut at = n;
        while let Some(up) = self.parent(at) {
            if self.out_of_flow(at) {
                return false;
            }
            let style = self.style(up);
            if matches!(
                style.display,
                crate::flow::Display::Flex | crate::flow::Display::Grid | crate::flow::Display::GridLanes
            ) {
                return true;
            }
            if style.size.width.into_raw().tag() == CompactLength::LENGTH_TAG {
                return false;
            }
            at = up;
        }
        false
    }

    /// The out-of-flow boxes `n` is the containing block of, in document order, as its last layout found them.
    pub(crate) fn hoisted_of(&self, n: NodeId) -> &[NodeId] {
        match self.nodes[index(n)].hoisted {
            NONE => &[],
            h => &self.hoists[h as usize],
        }
    }

    /// Forgets the out-of-flow boxes `n` is the containing block of.
    pub(crate) fn clear_hoisted(&mut self, n: NodeId) {
        let h = self.nodes[index(n)].hoisted;
        if h != NONE {
            self.hoists[h as usize].clear();
        }
    }

    /// Notes `hoisted` as more out-of-flow boxes `n` is the containing block of, giving it a list if it has none.
    pub(crate) fn add_hoisted(&mut self, n: NodeId, hoisted: &[NodeId]) {
        if hoisted.is_empty() {
            return;
        }
        let node = &mut self.nodes[index(n)];
        if node.hoisted == NONE {
            node.hoisted = self.hoists_used;
            self.hoists_used += 1;
            match self.hoists.get_mut(node.hoisted as usize) {
                Some(list) => list.clear(),
                None => self.hoists.push(Vec::new()),
            }
        }
        self.hoists[node.hoisted as usize].extend_from_slice(hoisted);
    }

    /// Whether `n` is out of flow: `position: absolute` or `fixed`.
    pub(crate) fn out_of_flow(&self, n: NodeId) -> bool {
        self.style_at(n).position.is_out_of_flow()
    }

    /// Whether box `n` is in the top layer, which the page alone holds.
    pub(crate) fn top_layer(&self, n: NodeId) -> bool {
        self.style_at(n).contain.intersects(crate::flow::Contain::TOP_LAYER)
    }

    /// Box `n` is an empty field's text box whose line's baseline is `above` from the top of its content box, or
    /// (`None`) isn't.
    pub(crate) fn set_strut(&mut self, n: NodeId, above: Option<f32>) {
        self.struts.retain(|&(s, _)| s != n);
        if let Some(above) = above {
            self.struts.push((n, above));
        }
    }

    /// Where the baseline of empty field text box `n`'s line is, from the top of its content box: it's laid out
    /// with that baseline, as it would be with text in it. `None` for any other box.
    pub(crate) fn strut_baseline(&self, n: NodeId) -> Option<f32> {
        if self.struts.is_empty() {
            return None;
        }
        self.struts.iter().find(|&&(s, _)| s == n).map(|&(_, above)| above)
    }

    /// The box `n` is read out under: its containing block if it's out of flow, its parent otherwise.
    pub(crate) fn holder(&self, n: NodeId) -> Option<NodeId> {
        let parent = self.parent(n)?;
        if !self.out_of_flow(n) {
            return Some(parent);
        }
        let mut up = Some(parent);
        while let Some(p) = up {
            if self.hoisted_of(p).contains(&n) {
                return Some(p);
            }
            up = self.parent(p);
        }
        None
    }

    pub(crate) fn detailed(&self, n: NodeId) -> &DetailedLayoutInfo {
        let node = &self.nodes[index(n)];
        match node.uniform {
            Uniform::No => &node.detailed,
            _ => &NO_DETAIL,
        }
    }

    /// Where flex box `n`'s lines and items went, if it has lines in its gaps.
    pub(crate) fn flex_lines(&self, n: NodeId) -> Option<&FlexLines> {
        self.flex_lines.get(&n)
    }

    /// The width of grid `n`'s columns, when [`View::uniform_grid`] laid it out last and they're fr shares.
    pub(crate) fn uniform_column(&self, n: NodeId) -> Option<f32> {
        match self.nodes[index(n)].uniform {
            Uniform::Shares(w) => Some(w),
            _ => None,
        }
    }

    /// The width `n` was always given since what it measured was last dropped, if it was given one width and
    /// never left to choose its own.
    pub(crate) fn given_width(&self, n: NodeId) -> Option<f32> {
        match self.nodes[index(n)].widths {
            Widths::One(w) => Some(w),
            _ => None,
        }
    }

    /// What leaf `n` was asked since it was last marked dirty, with its answers; `None` when it was asked
    /// nothing, or more than it keeps.
    pub(crate) fn asked(&self, n: NodeId) -> Option<impl Iterator<Item = (&LayoutInput, LayoutOutput)>> {
        let node = &self.nodes[index(n)];
        (!node.full && node.asked != NONE).then(|| self.records(node.asked).map(|r| (&r.input, r.output.output())))
    }

    /// The records from `first` on.
    fn records(&self, first: u32) -> impl Iterator<Item = &Asked> {
        std::iter::successors((first != NONE).then(|| &self.asked[first as usize]), |r| {
            (r.next != NONE).then(|| &self.asked[r.next as usize])
        })
    }

    /// Box `i`'s `ruin::flow` cache, if it has one.
    #[inline]
    fn cache(&self, i: usize) -> Option<&Cache> {
        match self.nodes[i].cache {
            NONE => None,
            c => Some(&self.caches[c as usize]),
        }
    }

    /// What box `i`'s `ruin::flow` cache has for `input`.
    #[inline]
    pub(crate) fn cached(&self, i: usize, input: &LayoutInput) -> Option<LayoutOutput> {
        self.cache(i)
            .and_then(|c| c.get(&self.spill, input, || self.by_parents_height(NodeId::from(i))))
    }

    /// Keeps `output` for `input` in box `i`'s `ruin::flow` cache, which it takes now if it has none.
    #[inline]
    pub(crate) fn store_cache(&mut self, i: usize, input: &LayoutInput, output: LayoutOutput) {
        let mut c = self.nodes[i].cache;
        if c == NONE {
            c = self.caches.len() as u32;
            grow(&mut self.caches);
            self.caches.push(Cache::new());
            self.nodes[i].cache = c;
        }
        self.caches[c as usize].store(&mut self.spill, input, output);
    }

    /// Empties box `i`'s `ruin::flow` cache: one it hasn't taken is empty already.
    #[inline]
    pub(crate) fn clear_cache(&mut self, i: usize) -> crate::flow::ClearState {
        let measured = !self.measured.is_empty() && self.measured.remove(&i).is_some();
        if !self.inherited_tracks.is_empty() {
            self.forget_before(i);
        }
        match self.nodes[i].cache {
            NONE if measured => crate::flow::ClearState::Cleared,
            NONE => crate::flow::ClearState::AlreadyEmpty,
            c => match self.caches[c as usize].clear(&mut self.spill) {
                crate::flow::ClearState::AlreadyEmpty if measured => crate::flow::ClearState::Cleared,
                state => state,
            },
        }
    }

    /// Takes leaf `n`'s new answers to what it was asked, in the order [`Boxes::asked`] gave, where they leave
    /// every box laid out from the old ones as it is: the boxes holding it keep what they measured, and it
    /// measures afresh when next asked.
    pub(crate) fn answered(&mut self, n: NodeId, answers: &mut Vec<LayoutOutput>) {
        let mut at = self.nodes[index(n)].asked;
        let mut kept = true;
        for answer in answers.drain(..) {
            let r = &mut self.asked[at as usize];
            match Answer::of(&answer) {
                Some(a) => r.output = a,
                None => kept = false,
            }
            at = r.next;
        }
        // An answer a record can't keep (which a leaf's layout doesn't give) leaves it nothing to answer from.
        if !kept {
            self.forget_asked(index(n));
            self.nodes[index(n)].full = true;
        }
        self.clear_cache(index(n));
        self.unstretch_up(n);
    }

    /// Whether box `n` is as tall as its style says, however many lines its text has.
    pub(crate) fn height_hides_lines(&self, n: NodeId) -> bool {
        let s = self.style_at(n);
        !s.size.height.is_auto() || !s.min_size.height.is_auto() || !s.max_size.height.is_auto()
    }

    /// Whether box `n` is in a line of text, or in a box that is.
    pub(crate) fn in_line(&self, n: NodeId) -> bool {
        std::iter::successors(self.nodes[index(n)].parent, |&p| self.nodes[index(p)].parent)
            .any(|p| matches!(self.nodes[index(p)].kind, Kind::Text(_) | Kind::TextBox(..)))
    }

    /// What new text in leaf `n` may measure as and leave its records' answers as they are.
    pub(crate) fn envelope(&self, n: NodeId) -> Option<Envelope> {
        self.nodes[index(n)].envelope
    }

    /// Keeps `envelope` for leaf `n`, worked out from the answers it has just taken (see [`Boxes::answered`]).
    pub(crate) fn set_envelope(&mut self, n: NodeId, envelope: Option<Envelope>) {
        self.nodes[index(n)].envelope = envelope;
    }

    /// Lets leaf `n` keep its records' answers as they are, for new text within its [`Envelope`]: it measures
    /// afresh when next asked.
    pub(crate) fn kept_answers(&mut self, n: NodeId) {
        self.clear_cache(index(n));
        self.unstretch_up(n);
    }

    /// A mark no box has: a count that comes round again starts the marks over.
    fn next_call(&mut self) -> u32 {
        self.kept_call = self.kept_call.wrapping_add(1);
        if self.kept_call == 0 {
            for node in &mut self.nodes {
                node.kept = 0;
            }
            (self.kept_call, self.dirty_call) = (1, 0);
        }
        self.kept_call
    }

    /// [`Boxes::kept_answers`] for each of `leaves`, going up from each only as far as a box a leaf before it went
    /// through: the boxes above it were gone through then. (Siblings, such as the cells of a table, share all
    /// but their first few.)
    pub(crate) fn kept_answers_all(&mut self, leaves: impl IntoIterator<Item = NodeId>) {
        // Each box gone through is marked with the call.
        let call = self.next_call();
        for n in leaves {
            self.clear_cache(index(n));
            let mut next = Some(n);
            while let Some(m) = next {
                let node = &mut self.nodes[index(m)];
                if node.kept == call {
                    break;
                }
                node.kept = call;
                next = node.parent;
                self.unstretch(index(m));
            }
        }
    }
}

#[cfg(test)]
mod tests;

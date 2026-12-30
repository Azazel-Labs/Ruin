//! Sizing a box from its style and content, and grid columns its children share.

use super::edged::{Edged, Edges, edged_leaf_layout};
use super::*;
use crate::style::NaturalSize;

/// Lays out a box with no children: a text leaf, measured, or an empty element.
pub(crate) fn measure_box(
    leaves: &mut [Leaf],
    engine: &mut TextEngine,
    inputs: crate::flow::LayoutInput,
    kind: Kind,
    style: &crate::flow::Style,
    bands: &[crate::text::Band],
) -> crate::flow::LayoutOutput {
    let width_only =
        inputs.run_mode == crate::flow::RunMode::ComputeSize && inputs.axis == crate::flow::RequestedAxis::Horizontal;
    let measure = |known, avail: crate::flow::Size<AvailableSpace>| match kind {
        Kind::Text(leaf) | Kind::TextBox(_, leaf) => {
            leaves[leaf as usize].measure(engine, known, avail, width_only, bands)
        }
        _ => crate::flow::Size::ZERO,
    };
    if style.item == crate::flow::ItemKind::Replaced {
        return crate::flow::compute_replaced_layout(&inputs, style, |_, _| 0.0);
    }
    // Its padding and border, where they're known without resolving them.
    let mut edges = Some(Edges::NONE);
    let mut output = if let Kind::Text(_) = kind {
        debug_assert!(
            *style == crate::flow::Style::DEFAULT,
            "a text leaf's style is the default"
        );
        plain_leaf_layout(inputs, false, measure)
    } else {
        // A text box as plain as a text leaf (a number in a table, a label) is laid out as one, without resolving
        // what it doesn't have.
        match plain_style(style) {
            Some(collapsible) => plain_leaf_layout(inputs, collapsible, measure),
            None => match Edged::of(style) {
                Some(edged) => {
                    edges = Some(edged.edges);
                    edged_leaf_layout(&inputs, style, &edged, measure)
                }
                None => {
                    edges = None;
                    crate::flow::compute_leaf_layout(inputs, style, |_, _| 0.0, measure)
                }
            },
        }
    };
    // A line keeps the margins above and below it apart, however low it is.
    output.margins_can_collapse_through &= !matches!(kind, Kind::TextBox(..));
    // Laid out, its first and last baselines are its text's, which a flex or grid container lines it up by.
    if inputs.run_mode == crate::flow::RunMode::PerformLayout
        && let Kind::Text(leaf) | Kind::TextBox(_, leaf) = kind
    {
        let resolve = |r: crate::flow::Rect<crate::flow::LengthPercentage>| {
            crate::flow::util::ResolveOrZero::resolve_or_zero(r, inputs.parent_size.width, |_, _| 0.0)
        };
        let Edges { padding, border } = edges.unwrap_or_else(|| Edges {
            padding: resolve(style.padding),
            border: resolve(style.border),
        });
        let room = crate::flow::Size {
            width: (output.size.width - padding.left - padding.right - border.left - border.right).max(0.0),
            height: output.size.height - padding.top - padding.bottom - border.top - border.bottom,
        };
        let leaf = &mut leaves[leaf as usize];
        if let Some((first, last)) = leaf.baselines(engine, room.width) {
            let top = padding.top + border.top + leaf.lowered(engine, room);
            output.baselines = crate::flow::Baselines {
                first: Some(top + first),
                last: Some(top + last),
            };
        }
    }
    output
}

/// The narrowest a leaf laid out at the width it was given (`inputs`) may be given and lay out alike but for its
/// width: as tall, with its text on the lines it's on now, which holds wherever the text still fits on one line
/// (or doesn't wrap). Infinity when that's not known: for a leaf other than text, or with a style that lays it
/// out by its width.
#[inline(always)]
pub(crate) fn stretch_from(
    leaves: &mut [Leaf],
    engine: &mut TextEngine,
    inputs: &crate::flow::LayoutInput,
    kind: Kind,
    style: &crate::flow::Style,
) -> f32 {
    let (Some(width), Kind::Text(l) | Kind::TextBox(_, l)) = (inputs.known_dimensions.width, kind) else {
        return f32::INFINITY;
    };
    let across = match kind {
        Kind::Text(_) => 0.0,
        _ if plain_style(style).is_some() => 0.0,
        _ => match boxes::fixed_edges(style) {
            Some((_, across)) => across,
            None => return f32::INFINITY,
        },
    };
    let leaf = &mut leaves[l as usize];
    if !leaf.wrap {
        return across;
    }
    match leaf.fitting(engine, Some(width - across)) {
        // A hair over, so that the text fits wherever it's taken to hold.
        Some(p) => p.content_width + across + boxes::SAME,
        None => f32::INFINITY,
    }
}

/// Whether a box's style has nothing [`crate::flow::compute_leaf_layout`] resolves: no padding, border, size, min or
/// max size or aspect ratio, and visible overflow, so it lays out as [`plain_leaf_layout`] has it. Then returns
/// whether it may be collapsed through: when it's a block in flow that doesn't contain its layout or paint.
pub(crate) fn plain_style(style: &crate::flow::Style) -> Option<bool> {
    use crate::flow::CoreStyle;
    let zero = crate::flow::LengthPercentage::length(0.0);
    let auto = crate::flow::Dimension::auto();
    let none = |r: &crate::flow::Rect<crate::flow::LengthPercentage>| [r.left, r.right, r.top, r.bottom] == [zero; 4];
    let auto_size = |s: &crate::flow::Size<crate::flow::Dimension>| [s.width, s.height] == [auto; 2];
    let auto = crate::flow::LengthPercentageAuto::auto();
    let auto_limit = |s: &crate::flow::Size<crate::flow::LengthPercentageAuto>| [s.width, s.height] == [auto; 2];
    let plain = none(&style.padding)
        && none(&style.border)
        && auto_size(&style.size)
        && auto_limit(&style.min_size)
        && auto_limit(&style.max_size)
        && style.aspect_ratio.is_none()
        && style.overflow.x == crate::flow::Overflow::Visible
        && style.overflow.y == crate::flow::Overflow::Visible;
    plain.then(|| {
        style.is_block()
            && !style.position().is_out_of_flow()
            && !style.contain().establishes_independent_formatting_context()
    })
}

/// [`crate::flow::compute_leaf_layout`] for a box with a plain style (see [`plain_style`]), as a text leaf's is: no
/// padding, border or size of its own, so it's as big as it's known to be, or else as it measures. A
/// `collapsible` one (a block) with no height is collapsed through; a text leaf, displayed as flex, never is.
pub(crate) fn plain_leaf_layout(
    inputs: crate::flow::LayoutInput,
    collapsible: bool,
    measure: impl FnOnce(crate::flow::Size<Option<f32>>, crate::flow::Size<AvailableSpace>) -> crate::flow::Size<f32>,
) -> crate::flow::LayoutOutput {
    let known = inputs.known_dimensions;
    let compute = inputs.run_mode == crate::flow::RunMode::ComputeSize;
    let kept_open = !collapsible || known.height.is_some_and(|h| h > 0.0);
    let mut measured_height = None;
    let (width, height) = match (known.width, known.height) {
        (Some(w), Some(h)) if compute && kept_open => (w, h),
        _ => {
            let avail = crate::flow::Size {
                width: known
                    .width
                    .map_or(inputs.available_space.width, AvailableSpace::Definite),
                height: known
                    .height
                    .map_or(inputs.available_space.height, AvailableSpace::Definite),
            };
            // One that may be collapsed through is measured for its height even when it's known, as
            // `compute_leaf_layout` does: text in it keeps it open.
            let m = measure(
                if compute {
                    crate::flow::Size {
                        width: known.width,
                        height: known.height.filter(|_| kept_open),
                    }
                } else {
                    crate::flow::Size::NONE
                },
                avail,
            );
            measured_height = Some(m.height);
            (
                known.width.unwrap_or(m.width + 0.0),
                known.height.unwrap_or(m.height + 0.0).max(0.0),
            )
        }
    };
    let size = crate::flow::Size {
        width: width.max(0.0),
        height: height.max(0.0),
    };
    crate::flow::LayoutOutput {
        size,
        margins_can_collapse_through: !kept_open && size.height == 0.0 && measured_height == Some(0.0),
        ..crate::flow::LayoutOutput::DEFAULT
    }
}

/// Whether a box is asked for its min- or max-content width: a grid item's contribution to its column.
pub(crate) fn intrinsic_width(input: &crate::flow::LayoutInput) -> bool {
    input.run_mode == crate::flow::RunMode::ComputeSize
        && input.axis == crate::flow::RequestedAxis::Horizontal
        && input.known_dimensions.width.is_none()
        && matches!(
            input.available_space.width,
            AvailableSpace::MinContent | AvailableSpace::MaxContent
        )
}

/// How wide grid item `n`'s min- and max-content width may be without moving anything: its column's width, less
/// its margins, when the grid's columns are shared out whatever its items' widths, as long as each fits its
/// column (see [`shared_column`]).
pub(crate) fn grid_column(
    boxes: &Boxes,
    n: crate::flow::NodeId,
    grids: &mut Vec<(crate::flow::NodeId, Option<f32>)>,
) -> Option<f32> {
    let grid = boxes.parent(n)?;
    let width = match grids.iter().find(|g| g.0 == grid) {
        Some(g) => g.1,
        None => {
            let w = shared_column(boxes, grid);
            grids.push((grid, w));
            w
        }
    }?;
    let margin = boxes.layout(n).margin;
    Some(width - margin.left - margin.right)
}

/// How far apart a grid's columns may be, and how far from filling it, as their positions add up, to be taken as
/// its fr shares. (Were every column instead held this little wider than its share by its items, this is about
/// the most that taking them as shares could put one out.)
pub(crate) const COLUMN_SLACK: f32 = 0.01;

/// The width of each of `grid`'s columns, when the columns are shared out whatever its items' widths, as long as
/// each item's minimum contribution fits its column. That's so when the columns are all the same
/// `minmax(auto, Nfr)` (`1fr` and the like), the grid was always given the width it has, and every item spans one
/// column: then the columns take the fr share unless an item's minimum contribution is wider, so if they came
/// out equal and filled the grid, they took it, and do again with any contributions that fit.
pub(crate) fn shared_column(boxes: &Boxes, grid: crate::flow::NodeId) -> Option<f32> {
    let style = boxes.style(grid);
    if style.display != crate::flow::Display::Grid {
        return None;
    }
    let mut first = None;
    let mut shared = |t: &crate::flow::TrackSizingFunction| {
        *first.get_or_insert(*t) == *t && t.min.is_auto() && t.max.is_fr() && t.max.into_raw().value() >= 1.0
    };
    for c in &style.grid_template_columns {
        let ok = match c {
            crate::flow::GridTemplateComponent::Single(t) => shared(t),
            crate::flow::GridTemplateComponent::Repeat(r) => {
                matches!(r.count, crate::flow::RepetitionCount::Count(_)) && r.tracks.iter().all(&mut shared)
            }
            crate::flow::GridTemplateComponent::Subgrid(_) => false,
        };
        if !ok {
            return None;
        }
    }
    let one_column = |p: &crate::flow::Line<crate::flow::GridPlacement>| {
        use crate::flow::GridPlacement::{Auto, Line, Span};
        matches!(
            (&p.start, &p.end),
            (Auto | Line(_) | Span(1), Auto) | (Auto | Line(_), Span(1)) | (Auto, Line(_))
        )
    };
    let in_flow = |s: &crate::flow::Style| !s.position.is_out_of_flow() && s.display != crate::flow::Display::None;
    if !boxes
        .kids_of(grid)
        .iter()
        .map(|&k| boxes.style(k))
        .all(|s| !in_flow(s) || (one_column(&s.grid_column) && !s.is_subgrid()))
    {
        return None;
    }
    // Laid out on the uniform path, whose columns are each the share it worked out.
    if let Some(width) = boxes.uniform_column(grid) {
        let l = boxes.layout(grid);
        return boxes
            .given_width(grid)
            .is_some_and(|w| w == l.size.width)
            .then_some(width);
    }
    let crate::flow::DetailedLayoutInfo::Grid(info) = boxes.detailed(grid) else {
        return None;
    };
    let columns = &info.columns;
    if columns.negative_implicit_tracks != 0
        || columns.positive_implicit_tracks != 0
        || !columns.collapsed_tracks.is_empty()
    {
        return None;
    }
    let (start, end) = (columns.positions.first()?.start, columns.positions.last()?.end);
    let (mut narrowest, mut widest) = (f32::INFINITY, f32::NEG_INFINITY);
    for p in &columns.positions {
        narrowest = narrowest.min(p.end - p.start);
        widest = widest.max(p.end - p.start);
    }
    let l = boxes.layout(grid);
    let content =
        l.size.width - l.border.left - l.border.right - l.padding.left - l.padding.right - l.scrollbar_size.width;
    let given = boxes.given_width(grid).is_some_and(|w| w == l.size.width);
    (given && widest - narrowest <= COLUMN_SLACK && (end - start - content).abs() <= COLUMN_SLACK).then_some(narrowest)
}

/// How big CSS has a replaced element whose content says nothing of it.
const DEFAULT_SIZE: (f32, f32) = (300.0, 150.0);

impl Replaced {
    /// An img's size where CSS leaves it auto (see [`Replaced::style`]).
    pub(crate) fn img_size(
        &self,
        tree: &Tree,
        node: NodeId,
        natural: Option<NaturalSize>,
        auto: bool,
        t: &mut crate::flow::Style,
    ) {
        // Pixels, not percentages, give a ratio.
        let px = |a: Option<Atom>| {
            let v = a.and_then(|a| tree.element(node)?.attr(a)).map(|a| a.value.as_str());
            v.filter(|v| !v.trim().ends_with('%'))
                .and_then(|v| v.trim().trim_end_matches("px").trim().parse::<f32>().ok())
        };
        let natural = natural.unwrap_or_else(|| NaturalSize {
            ratio: px(self.width)
                .zip(px(self.height))
                .and_then(|(w, h)| NaturalSize::of(w, h).ratio),
            ..NaturalSize::of(0.0, 0.0)
        });
        content_size(Some(natural), auto, t);
    }

    /// A canvas's size where CSS leaves it auto (see [`Replaced::style`]).
    pub(crate) fn canvas_size(&self, e: &crate::dom::Element, auto: bool, t: &mut crate::flow::Style) {
        // Its natural size is its bitmap's, `width` by `height`, 300 by 150 unless they say otherwise.
        let attr = |a: Option<Atom>, or: f32| {
            a.and_then(|a| e.attr(a))
                .and_then(|a| a.value.trim().parse::<u32>().ok())
                .map_or(or, |n| n as f32)
        };
        let (w, h) = (attr(self.width, 300.0), attr(self.height, 150.0));
        content_size(Some(NaturalSize::of(w, h)), auto, t);
    }
}

/// The size of a box with an image in its place (`content`), where CSS leaves it auto: as an `img`'s, from the image's
/// `natural` size. An image without one, such as a gradient, is 300 by 150, with no proportions to keep.
pub(crate) fn content_size(natural: Option<NaturalSize>, auto: bool, t: &mut crate::flow::Style) {
    let n = natural.unwrap_or_default();
    let size = match (n.width, n.height, n.ratio) {
        // A shape without a size is as wide as there's room.
        (None, None, Some(_)) => (f32::INFINITY, DEFAULT_SIZE.1),
        (Some(w), None, Some(ratio)) => (w, w / ratio),
        (None, Some(h), Some(ratio)) => (h * ratio, h),
        (w, h, _) => (w.unwrap_or(DEFAULT_SIZE.0), h.unwrap_or(DEFAULT_SIZE.1)),
    };
    replace(size, n.ratio, auto, t);
}

/// Has layout size a box as a replaced element whose content is `width` by `height` in CSS pixels (as wide as there's room
/// for an infinite `width`), and `ratio` as wide as it's tall where its style doesn't say, or says `auto` too.
fn replace((width, height): (f32, f32), ratio: Option<f32>, auto: bool, t: &mut crate::flow::Style) {
    use crate::flow::Contain;
    t.item = crate::flow::ItemKind::Replaced;
    t.contain |= Contain::REPLACED;
    // One sized as if it had no content has no size and no proportions of its own, but those it's given.
    if t.contain.intersects(Contain::INLINE_SIZE.union(Contain::BLOCK_SIZE)) {
        return;
    }
    t.contain_intrinsic = crate::flow::Size { width, height };
    if (auto || t.aspect_ratio.is_none()) && ratio.is_some() && ratio_matters(t.size) {
        t.aspect_ratio = ratio;
        size_content_box(t);
    }
}

/// Has the sizes of `t` be its content box's, which a picture's own proportions are of whatever `box-sizing` says: when
/// they and its edges are in pixels, as only then is it known what's left for the content.
pub(crate) fn size_content_box(t: &mut crate::flow::Style) {
    use crate::flow::{BoxSizing, CompactLength, Dimension, LengthPercentageAuto, Size};
    let px = |l: crate::flow::LengthPercentage| {
        let raw = l.into_raw();
        (raw.tag() == CompactLength::LENGTH_TAG).then(|| raw.value())
    };
    let sum = |sides: [crate::flow::LengthPercentage; 4]| sides.into_iter().map(px).sum::<Option<f32>>();
    let (p, b) = (t.padding, t.border);
    let (Some(across), Some(down)) = (
        sum([p.left, p.right, b.left, b.right]),
        sum([p.top, p.bottom, b.top, b.bottom]),
    ) else {
        return;
    };
    if t.box_sizing == BoxSizing::ContentBox || (across, down) == (0.0, 0.0) {
        return;
    }
    let size = |d: Dimension, around: f32| match d.into_raw().tag() {
        CompactLength::LENGTH_TAG => Some(Dimension::length((d.value() - around).max(0.0))),
        _ if d.is_auto() || d.is_sizing_keyword() => Some(d),
        _ => None,
    };
    let limit = |l: LengthPercentageAuto, around: f32| match l.into_raw().tag() {
        CompactLength::LENGTH_TAG => Some(LengthPercentageAuto::length((l.into_raw().value() - around).max(0.0))),
        _ => l.is_auto().then_some(l),
    };
    let limits = |l: Size<LengthPercentageAuto>| {
        Some(Size {
            width: limit(l.width, across)?,
            height: limit(l.height, down)?,
        })
    };
    let (Some(width), Some(height), Some(min), Some(max)) = (
        size(t.size.width, across),
        size(t.size.height, down),
        limits(t.min_size),
        limits(t.max_size),
    ) else {
        return;
    };
    t.box_sizing = BoxSizing::ContentBox;
    t.size = Size { width, height };
    t.min_size = min;
    t.max_size = max;
}

//! The layout of a box with no children whose edges and sizes are set in pixels, as a button's or a paragraph's are.

use super::*;
use crate::flow::{
    BoxSizing, CompactLength, CoreStyle, LayoutInput, LayoutOutput, Overflow, Rect, RunMode, Size, SizingMode, Style,
};

/// The padding and the border of a box all of whose edges are in pixels.
#[derive(Clone, Copy)]
pub(crate) struct Edges {
    pub(crate) padding: Rect<f32>,
    pub(crate) border: Rect<f32>,
}

impl Edges {
    pub(crate) const NONE: Edges = Edges {
        padding: Rect::ZERO,
        border: Rect::ZERO,
    };

    /// `style`'s, if they're in pixels.
    #[inline]
    fn of(style: &Style) -> Option<Edges> {
        let (p, b) = (style.padding.map(|l| l.into_raw()), style.border.map(|l| l.into_raw()));
        let odd = |r: &Rect<CompactLength>| {
            [r.left, r.right, r.top, r.bottom]
                .iter()
                .fold(0, |odd, l| odd | (l.tag() ^ CompactLength::LENGTH_TAG))
        };
        (odd(&p) | odd(&b) == 0).then(|| Edges {
            padding: p.map(CompactLength::value),
            border: b.map(CompactLength::value),
        })
    }
}

/// `l` in pixels, or `Some(None)` for one that leaves the size to the content; `None` for one that takes its
/// container's.
#[inline(always)]
fn pixels(l: CompactLength) -> Option<Option<f32>> {
    match l.tag() {
        CompactLength::AUTO_TAG => Some(None),
        CompactLength::LENGTH_TAG => Some(Some(l.value())),
        _ if l.is_sizing_keyword() => Some(None),
        _ => None,
    }
}

/// `v` held between a least and a most, the least winning.
#[inline(always)]
fn held(v: f32, min: Option<f32>, max: Option<f32>) -> f32 {
    let v = max.map_or(v, |max| v.min(max));
    min.map_or(v, |min| v.max(min))
}

/// A box's edges, and its size with the least and the most it may be, where each is in pixels or left to its content.
#[derive(Clone, Copy)]
pub(crate) struct Edged {
    pub(crate) edges: Edges,
    size: Size<Option<f32>>,
    min: Size<Option<f32>>,
    max: Size<Option<f32>>,
}

impl Edged {
    /// `style`'s, if they're so, and it has no aspect ratio and hides nothing, nor is an image that a limit cuts.
    #[inline(always)]
    pub(crate) fn of(style: &Style) -> Option<Edged> {
        if style.aspect_ratio.is_some()
            || style.overflow.x != Overflow::Visible
            || style.overflow.y != Overflow::Visible
        {
            return None;
        }
        let set = |w: CompactLength, h: CompactLength| {
            Some(Size {
                width: pixels(w)?,
                height: pixels(h)?,
            })
        };
        let edged = Edged {
            edges: Edges::of(style)?,
            size: set(style.size.width.into_raw(), style.size.height.into_raw())?,
            min: set(style.min_size.width.into_raw(), style.min_size.height.into_raw())?,
            max: set(style.max_size.width.into_raw(), style.max_size.height.into_raw())?,
        };
        // An image that a limit scales both sides of isn't sized a side at a time.
        let limited = style.item_is_natural_size && (edged.min, edged.max) != (Size::NONE, Size::NONE);
        (!limited).then_some(edged)
    }
}

/// [`crate::flow::compute_leaf_layout`] for a box whose style is `edged`: the same, without resolving each length for
/// what it might be.
#[inline(always)]
pub(crate) fn edged_leaf_layout(
    inputs: &LayoutInput,
    style: &Style,
    edged: &Edged,
    measure: impl FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> Size<f32>,
) -> LayoutOutput {
    let edges = &edged.edges;
    let around = (edges.padding + edges.border).sum_axes();
    let (mut size, mut min, mut max) = (Size::NONE, Size::NONE, Size::NONE);
    if inputs.sizing_mode == SizingMode::InherentSize {
        let adds = match style.box_sizing() {
            BoxSizing::ContentBox => around,
            BoxSizing::BorderBox => Size::ZERO,
        };
        let set = |s: Size<Option<f32>>| Size {
            width: s.width.map(|w| w + adds.width),
            height: s.height.map(|h| h + adds.height),
        };
        (size, min, max) = (set(edged.size), set(edged.min), set(edged.max));
    }
    let known = inputs.known_dimensions;
    let set = Size {
        width: known.width.or(size.width),
        height: known.height.or(size.height),
    };
    let above = |v: Option<f32>| v.is_some_and(|v| v > 0.0);
    let kept_open = !style.is_block()
        || style.position().is_out_of_flow()
        || style.contain().establishes_independent_formatting_context()
        || edges.padding.top > 0.0
        || edges.padding.bottom > 0.0
        || edges.border.top > 0.0
        || edges.border.bottom > 0.0
        || above(set.height)
        || above(min.height);
    let compute = inputs.run_mode == RunMode::ComputeSize;
    let width = |w: f32| held(w, min.width, max.width);
    let height = |h: f32| held(h, min.height, max.height);
    let sized = |w: f32, h: f32| Size {
        width: width(w).max(around.width),
        height: height(h).max(around.height),
    };
    if compute
        && kept_open
        && let (Some(w), Some(h)) = (set.width, set.height)
    {
        return LayoutOutput {
            size: sized(w, h),
            ..LayoutOutput::DEFAULT
        };
    }
    let room = |set: Option<f32>, avail: AvailableSpace| match (set, avail) {
        (Some(v), _) | (None, AvailableSpace::Definite(v)) => Some(v),
        _ => None,
    };
    let avail = Size {
        width: room(set.width, inputs.available_space.width).map_or(inputs.available_space.width, |v| {
            AvailableSpace::Definite(width(v) - around.width)
        }),
        height: room(set.height, inputs.available_space.height).map_or(inputs.available_space.height, |v| {
            AvailableSpace::Definite(height(v) - around.height)
        }),
    };
    let measured = measure(
        if compute {
            Size {
                width: known.width.map(|w| w - around.width),
                // One that might be collapsed through is measured for its own height even when it's known.
                height: known.height.filter(|_| kept_open).map(|h| h - around.height),
            }
        } else {
            Size::NONE
        },
        avail,
    );
    let size = sized(
        set.width.unwrap_or(measured.width + around.width),
        set.height.unwrap_or(measured.height + around.height),
    );
    let size = Size {
        width: size.width,
        height: size.height.max(0.0),
    };
    LayoutOutput {
        size,
        margins_can_collapse_through: !kept_open && size.height == 0.0 && measured.height == 0.0,
        ..LayoutOutput::DEFAULT
    }
}

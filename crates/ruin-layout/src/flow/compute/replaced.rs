//! The size of a replaced element, such as an image: its own where its style leaves it `auto`, in its proportions, and
//! still in them when a minimum or a maximum changes it (<https://www.w3.org/TR/CSS22/visudet.html#min-max-widths>).

use crate::flow::geometry::Size;
use crate::flow::style::{AvailableSpace, CalcHandle};
use crate::flow::tree::{
    Baselines, CollapsibleMarginSet, LayoutInput, LayoutOutput, OofCandidates, RequestedAxis, SizingMode,
};
use crate::flow::util::{MaybeMath, MaybeResolve, ResolveOrZero};
use crate::flow::{BoxSizing, CoreStyle};

/// Lays out a replaced element whose content is as big as its style's `contain_intrinsic` says, in the proportions of
/// its `aspect_ratio`, if it has any.
pub fn compute_replaced_layout(
    inputs: &LayoutInput,
    style: &impl CoreStyle,
    calc: impl Fn(CalcHandle, f32) -> f32,
) -> LayoutOutput {
    let parent = inputs.parent_size;
    let padding = style.padding().resolve_or_zero(parent.width, &calc);
    let border = style.border().resolve_or_zero(parent.width, &calc);
    let around = (padding + border).sum_axes();
    // Sizes below are those of the box its style sizes, which its ratio is of too: what's added to one for its border
    // box, and to its content for the box that's sized.
    let (outside, inside) = match style.box_sizing() {
        BoxSizing::ContentBox => (around, Size::ZERO),
        BoxSizing::BorderBox => (Size::ZERO, around),
    };
    let known = inputs.known_dimensions.maybe_sub(outside);
    let (size, min, max) = match inputs.sizing_mode {
        // Its own size along the axis it's asked for has the limits across it, in its proportions
        // (<https://drafts.csswg.org/css-flexbox/#content-size-suggestion>).
        SizingMode::ContentSize => {
            let across = |limit: Size<Option<f32>>| match inputs.axis {
                RequestedAxis::Horizontal => Size { width: None, ..limit },
                RequestedAxis::Vertical => Size { height: None, ..limit },
                RequestedAxis::Both => Size::NONE,
            };
            (
                known,
                across(style.min_size().maybe_resolve(parent, &calc)),
                across(style.max_size().maybe_resolve(parent, &calc)),
            )
        }
        SizingMode::InherentSize => {
            // How narrow it can be, its percentages are of nothing
            // (<https://drafts.csswg.org/css-sizing-3/#replaced-percentage-min-contribution>).
            let narrow = parent.width.is_none() && inputs.available_space.width == AvailableSpace::MinContent;
            let of = Size {
                width: if narrow { Some(0.0) } else { parent.width },
                height: parent.height,
            };
            (
                known.or(style.size().maybe_resolve(of, &calc)),
                style.min_size().maybe_resolve(parent, &calc),
                style.max_size().maybe_resolve(of, &calc),
            )
        }
    };
    let ratio = style.aspect_ratio().filter(|r| *r > 0.0);
    let mut natural = style.contain_intrinsic();
    if natural.width.is_infinite() {
        let room = match (inputs.available_space.width, parent.width) {
            (AvailableSpace::MinContent, _) => Some(0.0),
            (_, Some(width)) | (AvailableSpace::Definite(width), None) => {
                let margin = style.margin().resolve_or_zero(parent.width, &calc);
                Some((width - margin.horizontal_axis_sum() - around.width).max(0.0))
            }
            (AvailableSpace::MaxContent, None) => None,
        };
        // As wide as CSS has a picture that says nothing of its size, where nothing says how much room there is.
        natural.width = room.unwrap_or(300.0);
    }
    let sized = used_size(size, min, max, natural + inside, ratio);
    LayoutOutput {
        size: (sized + outside).zip_map(around, f32::max),
        baselines: Baselines::NONE,
        top_margin: CollapsibleMarginSet::ZERO,
        bottom_margin: CollapsibleMarginSet::ZERO,
        margins_can_collapse_through: false,
        oof_candidates: OofCandidates::NONE,
        oof_positioning_area: None,
    }
}

/// The size of a box `natural` big, `ratio` as wide as it's tall, given `size` and held between `min` and `max`: a side
/// that isn't given follows the other.
fn used_size(
    size: Size<Option<f32>>,
    min: Size<Option<f32>>,
    max: Size<Option<f32>>,
    natural: Size<f32>,
    ratio: Option<f32>,
) -> Size<f32> {
    let wide = |w: f32| w.maybe_clamp(min.width, max.width);
    let tall = |h: f32| h.maybe_clamp(min.height, max.height);
    let (width, height) = match (size.width, size.height, ratio) {
        (Some(w), Some(h), _) => (wide(w), tall(h)),
        (Some(w), None, Some(r)) => (wide(w), tall(wide(w) / r)),
        (None, Some(h), Some(r)) => (wide(tall(h) * r), tall(h)),
        (None, None, Some(r)) => {
            let w = natural.width;
            // Its own height to the last bit, unless its style gives it other proportions.
            let own = (w / natural.height - r).abs() <= r * 1e-5;
            let h = if own { natural.height } else { w / r };
            // A minimum wins over the maximum.
            let (least_w, least_h) = (min.width.unwrap_or(0.0), min.height.unwrap_or(0.0));
            let most_w = max.width.map_or(f32::INFINITY, |m| m.max(least_w));
            let most_h = max.height.map_or(f32::INFINITY, |m| m.max(least_h));
            // As large as the limits have it in its proportions, where they can be kept.
            match (w > most_w || h > most_h, w < least_w || h < least_h) {
                (true, false) => {
                    let w = most_w.min(most_h * r);
                    (w.max(least_w), (w / r).max(least_h))
                }
                (false, true) => {
                    let w = least_w.max(least_h * r);
                    (w.min(most_w), (w / r).min(most_h))
                }
                _ => (wide(w), tall(h)),
            }
        }
        (w, h, None) => (wide(w.unwrap_or(natural.width)), tall(h.unwrap_or(natural.height))),
    };
    Size { width, height }
}

#[cfg(test)]
mod tests;

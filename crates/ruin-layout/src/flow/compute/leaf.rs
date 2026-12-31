//! Computes size using styles and measure functions

use super::proportions::{Proportions, limits};
use crate::flow::geometry::Size;
use crate::flow::style::AvailableSpace;
use crate::flow::style::CalcHandle;
use crate::flow::tree::{Baselines, CollapsibleMarginSet, RunMode};
use crate::flow::tree::{LayoutInput, LayoutOutput, SizingMode};
use crate::flow::util::MaybeMath;
use crate::flow::util::debug::debug_log;
use crate::flow::util::{MaybeResolve, ResolveOrZero};
use crate::flow::{BoxSizing, CoreStyle};
use core::unreachable;

/// Compute the size of a leaf node (node with no children)
///
/// A definite `inputs.available_space` is treated as the space available to the node's border box:
/// the caller is expected to have already subtracted the node's margins from it.
pub fn compute_leaf_layout<MeasureFunction>(
    inputs: LayoutInput,
    style: &impl CoreStyle,
    resolve_calc_value: impl Fn(CalcHandle, f32) -> f32,
    measure_function: MeasureFunction,
) -> LayoutOutput
where
    MeasureFunction: FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> Size<f32>,
{
    let LayoutInput {
        known_dimensions,
        parent_size,
        available_space,
        sizing_mode,
        run_mode,
        ..
    } = inputs;

    // Note: both horizontal and vertical percentage padding/borders are resolved against the container's inline size (i.e. width).
    // This is not a bug, but is how CSS is specified (see: https://developer.mozilla.org/en-US/docs/Web/CSS/padding#values)
    let padding = style.padding().resolve_or_zero(parent_size.width, &resolve_calc_value);
    let border = style.border().resolve_or_zero(parent_size.width, &resolve_calc_value);
    let padding_border = padding + border;
    let pb_sum = padding_border.sum_axes();
    let box_sizing_adjustment = if style.box_sizing() == BoxSizing::ContentBox {
        pb_sum
    } else {
        Size::ZERO
    };

    // Resolve node's preferred/min/max sizes (width/heights) against the available space (percentages resolve to pixel values)
    // For ContentSize mode, we pretend that the node has no size styles as these should be ignored.
    let (node_size, node_min_size, node_max_size, proportions) = match sizing_mode {
        SizingMode::ContentSize => {
            let node_size = known_dimensions;
            let node_min_size = Size::NONE;
            let node_max_size = Size::NONE;
            (node_size, node_min_size, node_max_size, None)
        }
        SizingMode::InherentSize => {
            let style_size = style
                .size()
                .maybe_resolve(parent_size, &resolve_calc_value)
                .maybe_add(box_sizing_adjustment);
            let [style_min_size, style_max_size] =
                limits(style, box_sizing_adjustment, parent_size, &resolve_calc_value);

            let proportions = Proportions::of(style, box_sizing_adjustment, parent_size, &resolve_calc_value);
            let mut node_size = known_dimensions.or(style_size);
            if let (Some(proportions), None, Some(height)) = (proportions, node_size.width, node_size.height) {
                node_size.width = Some(proportions.width(height));
            }
            (node_size, style_min_size, style_max_size, proportions)
        }
    };

    let content_box_inset = padding_border + style.scrollbar_gutter();

    let has_styles_preventing_being_collapsed_through = !style.is_block()
        || style.overflow().x.is_scroll_container()
        || style.overflow().y.is_scroll_container()
        || style.position().is_out_of_flow()
        || style.contain().establishes_independent_formatting_context()
        || padding.top > 0.0
        || padding.bottom > 0.0
        || border.top > 0.0
        || border.bottom > 0.0
        || proportions.is_some()
        || matches!(node_size.height, Some(h) if h > 0.0)
        || matches!(node_min_size.height, Some(h) if h > 0.0);

    debug_log!("LEAF");
    debug_log!("node_size", dbg:node_size);
    debug_log!("min_size ", dbg:node_min_size);
    debug_log!("max_size ", dbg:node_max_size);

    // Return early if both width and height are known
    if run_mode == RunMode::ComputeSize
        && has_styles_preventing_being_collapsed_through
        && let Size {
            width: Some(width),
            height: Some(height),
        } = node_size
    {
        let size = Size { width, height }
            .maybe_clamp(node_min_size, node_max_size)
            .maybe_max(padding_border.sum_axes().map(Some));
        return LayoutOutput {
            size,
            baselines: Baselines::NONE,
            top_margin: CollapsibleMarginSet::ZERO,
            bottom_margin: CollapsibleMarginSet::ZERO,
            margins_can_collapse_through: false,
            oof_candidates: crate::flow::tree::OofCandidates::NONE,
            oof_positioning_area: None,
        };
    };

    // Compute available space
    let available_space = Size {
        width: known_dimensions
            .width
            .map(AvailableSpace::from)
            .unwrap_or(available_space.width)
            .maybe_set(known_dimensions.width)
            .maybe_set(node_size.width)
            .map_definite_value(|size| {
                size.maybe_clamp(node_min_size.width, node_max_size.width) - content_box_inset.horizontal_axis_sum()
            }),
        height: known_dimensions
            .height
            .map(AvailableSpace::from)
            .unwrap_or(available_space.height)
            .maybe_set(known_dimensions.height)
            .maybe_set(node_size.height)
            .map_definite_value(|size| {
                size.maybe_clamp(node_min_size.height, node_max_size.height) - content_box_inset.vertical_axis_sum()
            }),
    };

    // Measure node. What's known of its size is of its border box; the measure function sizes its content, so it's
    // given what that leaves for the content box, as the room it has is.
    let inset = content_box_inset.sum_axes();
    // A box that might be collapsed through is measured for its own height even when it's known, as whether it has
    // line boxes to stop that (`height: 0` with text in it) is up to its content.
    let measured_size = measure_function(
        match run_mode {
            RunMode::ComputeSize => Size {
                width: known_dimensions.width.map(|w| w - inset.width),
                height: known_dimensions
                    .height
                    .filter(|_| has_styles_preventing_being_collapsed_through)
                    .map(|h| h - inset.height),
            },
            RunMode::PerformLayout => Size::NONE,
            RunMode::PerformHiddenLayout => unreachable!(),
        },
        available_space,
    );
    let clamped_size = known_dimensions
        .or(node_size)
        .unwrap_or(measured_size + content_box_inset.sum_axes())
        .maybe_clamp(node_min_size, node_max_size);
    let size = Size {
        width: clamped_size.width,
        height: match proportions {
            // As tall as its proportions make it, and its limits let it be, or its content where that's taller.
            Some(proportions) if node_size.height.is_none() => {
                let height = proportions
                    .height(clamped_size.width)
                    .maybe_clamp(node_min_size.height, node_max_size.height);
                proportions.stretched_height(height, measured_size.height + content_box_inset.sum_axes().height)
            }
            _ => clamped_size.height,
        },
    };
    let size = size.maybe_max(padding_border.sum_axes().map(Some));

    // A scroll container's own padding at the end of the content is part of its scrollable
    // overflow region, so it is included in the overflow rect. Boxes that are not scroll
    // containers do not extend their overflow region by their own padding.

    LayoutOutput {
        size,
        baselines: Baselines::NONE,
        top_margin: CollapsibleMarginSet::ZERO,
        bottom_margin: CollapsibleMarginSet::ZERO,
        margins_can_collapse_through: !has_styles_preventing_being_collapsed_through
            && size.height == 0.0
            && measured_size.height == 0.0,
        oof_candidates: crate::flow::tree::OofCandidates::NONE,
        oof_positioning_area: None,
    }
}

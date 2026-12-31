//! Size containment: a box sized as if it had no content.
//!
//! In each axis it's contained in, a box whose size isn't already given is sized as if it were empty: its own
//! size if its style gives one, else its padding and border around the content size its style has it taken for
//! (`contain-intrinsic-size`, nothing by default), clamped by its minimum and maximum. Its content is
//! then laid out in that size, so nothing inside it changes the box's size in that axis
//! (<https://drafts.csswg.org/css-contain-2/#containment-size>).

use super::proportions::{Proportions, limits};
use crate::flow::geometry::Size;
use crate::flow::style::CalcHandle;
use crate::flow::tree::{LayoutInput, SizingMode};
use crate::flow::util::MaybeMath;
use crate::flow::util::{MaybeResolve, ResolveOrZero};
use crate::flow::{BoxSizing, Contain, CoreStyle};

/// The known dimensions to lay a box out with: `inputs.known_dimensions`, with the sizes size containment gives
/// in the axes where `style` has it and none was known.
pub fn size_contained(
    inputs: &LayoutInput,
    style: &impl CoreStyle,
    resolve_calc_value: impl Fn(CalcHandle, f32) -> f32,
) -> Size<Option<f32>> {
    let contain = style.contain();
    let known = inputs.known_dimensions;
    let axes = Size {
        width: contain.contains(Contain::INLINE_SIZE) && known.width.is_none(),
        height: contain.contains(Contain::BLOCK_SIZE) && known.height.is_none(),
    };
    if !axes.width && !axes.height {
        return known;
    }
    let parent = inputs.parent_size;
    let padding = style.padding().resolve_or_zero(parent.width, &resolve_calc_value);
    let border = style.border().resolve_or_zero(parent.width, &resolve_calc_value);
    let pb = (padding + border).sum_axes();
    // An empty box still has room for its scrollbars, beside its padding: across for the one that scrolls down.
    let gutter = style.scrollbar_gutter().sum_axes();
    // Its content is taken to be as big as `contain-intrinsic-size` says, nothing by default.
    let bare = pb + gutter + style.contain_intrinsic();
    let empty = match inputs.sizing_mode {
        // Asked for its content's size, a box with no content has only its padding, border and gutters.
        SizingMode::ContentSize => bare,
        SizingMode::InherentSize => {
            let adjust = if style.box_sizing() == BoxSizing::ContentBox {
                pb
            } else {
                Size::ZERO
            };
            let ratio = style.aspect_ratio();
            let size = style
                .size()
                .maybe_resolve(parent, &resolve_calc_value)
                .maybe_apply_aspect_ratio(ratio)
                .maybe_add(adjust);
            let [min, max] = limits(style, adjust, parent, &resolve_calc_value);
            let mut empty = Size {
                width: size.width.unwrap_or(bare.width),
                height: size.height.unwrap_or(bare.height),
            }
            .maybe_clamp(min, max)
            .zip_map(pb, f32::max);
            // As tall as its width makes it, or as the content it's taken to have.
            if let Some(proportions) = Proportions::of(style, adjust, parent, &resolve_calc_value)
                && style.size().maybe_resolve(parent, &resolve_calc_value).height.is_none()
                && let Some(width) = known
                    .width
                    .or((axes.width || size.width.is_some()).then_some(empty.width))
            {
                let height = proportions.height(width).maybe_clamp(min.height, max.height);
                empty.height = proportions.stretched_height(height, bare.height).max(pb.height);
            }
            empty
        }
    };
    Size {
        width: if axes.width { Some(empty.width) } else { known.width },
        height: if axes.height { Some(empty.height) } else { known.height },
    }
}

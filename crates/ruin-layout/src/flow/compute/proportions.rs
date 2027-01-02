//! Boxes with proportions (`aspect-ratio`): the side that follows from the other, and how far their content stretches it.
//!
//! A box that isn't a picture and doesn't scroll is at least as tall as its content, or as wide as the narrowest its
//! content goes, where its proportions would have it smaller, up to its own maximum: that's its automatic minimum
//! size (<https://drafts.csswg.org/css-sizing-4/#aspect-ratio-minimum>).

use crate::flow::BoxSizing;
use crate::flow::geometry::{AbsoluteAxis, Line, Size};
use crate::flow::style::{AvailableSpace, CalcHandle, CoreStyle};
use crate::flow::style_helpers::TaffyMinContent;
use crate::flow::tree::{
    LayoutInput, LayoutPartialTree, LayoutPartialTreeExt, NodeId, RequestedAxis, RunMode, SizingMode,
};
use crate::flow::util::{MaybeMath, MaybeResolve, ResolveOrZero};

/// The smallest and largest border box of a box of `style` in a parent of `parent_size`, `around` added to its lengths.
/// Each limit passes on through its proportions (see [`passed_on`]).
#[inline(always)]
pub(crate) fn limits(
    style: &impl CoreStyle,
    around: Size<f32>,
    parent_size: Size<Option<f32>>,
    calc: impl Fn(CalcHandle, f32) -> f32 + Copy,
) -> [Size<Option<f32>>; 2] {
    let min = style.min_size().maybe_resolve(parent_size, calc);
    let max = style.max_size().maybe_resolve(parent_size, calc);
    let ratio = style.aspect_ratio();
    let limits = if ratio.is_some() {
        passed_on(min, max, ratio, || style.size().maybe_resolve(parent_size, calc))
    } else {
        [min, max]
    };
    limits.map(|limit| limit.maybe_add(around))
}

/// [`limits`] of a box asked for its size in this `mode`, given the sides that are `known`. For its content's size alone,
/// its proportions have nothing to do with it. And with both sides known they've had their say, and its content too, which
/// may have stretched it past a limit that one side passes on to the other.
#[inline(always)]
pub(crate) fn limits_in(
    mode: SizingMode,
    known: Size<Option<f32>>,
    style: &impl CoreStyle,
    around: Size<f32>,
    parent_size: Size<Option<f32>>,
    calc: impl Fn(CalcHandle, f32) -> f32 + Copy,
) -> [Size<Option<f32>>; 2] {
    let settled = mode == SizingMode::ContentSize || (known.width.is_some() && known.height.is_some());
    if settled && style.aspect_ratio().is_some() {
        let own = |limit: Size<Option<f32>>| limit.maybe_add(around);
        return [
            own(style.min_size().maybe_resolve(parent_size, calc)),
            own(style.max_size().maybe_resolve(parent_size, calc)),
        ];
    }
    limits(style, around, parent_size, calc)
}

/// A box's minimum and maximum, each passed on through its proportions to a side it's not `given` a size for: a minimum
/// up to that side's own maximum, and a maximum down to its minimum
/// (<https://drafts.csswg.org/css-sizing-4/#aspect-ratio-size-transfers>).
#[inline(never)]
pub(crate) fn passed_on(
    min: Size<Option<f32>>,
    max: Size<Option<f32>>,
    ratio: Option<f32>,
    given: impl Fn() -> Size<Option<f32>>,
) -> [Size<Option<f32>>; 2] {
    let passed = |limit: Size<Option<f32>>| limit.transferred(ratio, &given);
    let least = min.zip_map(passed(min).maybe_min(max), |own, passed| own.or(passed));
    [
        least,
        max.zip_map(passed(max).maybe_max(least), |own, passed| own.or(passed)),
    ]
}

/// How one side of a box follows from the other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Proportions {
    /// Its width over its height.
    ratio: f32,
    /// What its padding and border add to the sides that are in proportion, those of its content box.
    around: Size<f32>,
    /// The sides its content stretches.
    pub(crate) grows: Size<bool>,
    /// How far: its own maximum, not one that the other side passes on.
    most: Size<Option<f32>>,
    /// Whether it's a picture, which sizes itself.
    pub(crate) is_picture: bool,
}

impl Proportions {
    /// Those of a box of `style` in a parent of `parent_size`, whose `box-sizing` has `around` added to its lengths.
    #[inline]
    pub(crate) fn of(
        style: &impl CoreStyle,
        around: Size<f32>,
        parent_size: Size<Option<f32>>,
        calc: impl Fn(CalcHandle, f32) -> f32,
    ) -> Option<Self> {
        style.aspect_ratio().map(|ratio| Proportions {
            ratio,
            around,
            grows: style.grows_past_proportions(),
            most: style.max_size().maybe_resolve(parent_size, calc).maybe_add(around),
            is_picture: style.is_replaced(),
        })
    }

    /// Those of a grid item, of `ratio`, that isn't a picture's.
    pub(crate) fn new(ratio: f32, around: Size<f32>, grows: Size<bool>, most: Size<Option<f32>>) -> Self {
        Proportions {
            ratio,
            around,
            grows,
            most,
            is_picture: false,
        }
    }

    /// Its limits, `min` and `max` being border boxes, each passed on to the other side (see [`passed_on`]).
    pub(crate) fn passed_on(
        &self,
        min: Size<Option<f32>>,
        max: Size<Option<f32>>,
        given: impl Fn() -> Size<Option<f32>>,
    ) -> [Size<Option<f32>>; 2] {
        // It's the content box that's in proportion.
        let [min, max] = [min, max].map(|limit| limit.maybe_sub(self.around));
        passed_on(min, max, Some(self.ratio), given).map(|limit| limit.maybe_add(self.around))
    }

    /// How tall it is when it's this wide.
    pub(crate) fn height(&self, width: f32) -> f32 {
        (width - self.around.width).max(0.0) / self.ratio + self.around.height
    }

    /// How wide it is when it's this tall.
    pub(crate) fn width(&self, height: f32) -> f32 {
        (height - self.around.height).max(0.0) * self.ratio + self.around.width
    }

    /// `height`, one in proportion, as far as content of `content`'s height stretches it.
    pub(crate) fn stretched_height(&self, height: f32, content: f32) -> f32 {
        if self.grows.height {
            height.max(content.maybe_min(self.most.height))
        } else {
            height
        }
    }

    /// `width`, one in proportion, as far as content that goes no narrower than `content` stretches it.
    pub(crate) fn stretched_width(&self, width: f32, content: f32) -> f32 {
        if self.grows.width {
            width.max(content.maybe_min(self.most.width))
        } else {
            width
        }
    }

    /// The maximum that holds its sides once they're worked out, where `max` held those they were worked out from.
    pub(crate) fn settled(&self, max: Size<Option<f32>>) -> Size<Option<f32>> {
        Size {
            width: if self.grows.width { self.most.width } else { max.width },
            height: if self.grows.height {
                self.most.height
            } else {
                max.height
            },
        }
    }

    /// `size`, a border box within `min` and `max`, with the side that's missing worked out from the other and from the
    /// content of `node`. With both sides known, or neither, it's as it was.
    #[inline(never)]
    pub(crate) fn complete(
        &self,
        tree: &mut impl LayoutPartialTree,
        node: NodeId,
        size: Size<Option<f32>>,
        [min, max]: [Size<Option<f32>>; 2],
        parent_size: Size<Option<f32>>,
    ) -> Size<Option<f32>> {
        if size.width.is_some() == size.height.is_some() {
            return size;
        }
        let size = size.maybe_clamp(min, max);
        let mut content = |room, axis| {
            tree.measure_child_size(
                node,
                size,
                parent_size,
                room,
                SizingMode::ContentSize,
                axis,
                Line::FALSE,
            )
        };
        if let Some(width) = size.width {
            let mut height = self.height(width).maybe_clamp(min.height, max.height);
            if self.grows.height && self.most.height.is_none_or(|most| height < most) {
                // As tall as a column that wraps gets at its shortest.
                let room = Size::MIN_CONTENT.map_width(|_| AvailableSpace::Definite(width));
                height = self.stretched_height(height, content(room, AbsoluteAxis::Vertical));
            }
            return size.map_height(|_| Some(height));
        }
        let height = size.height.unwrap_or_default();
        let mut width = self.width(height).maybe_clamp(min.width, max.width);
        if self.grows.width && self.most.width.is_none_or(|most| width < most) {
            width = self.stretched_width(width, content(Size::MIN_CONTENT, AbsoluteAxis::Horizontal));
        }
        size.map_width(|_| Some(width))
    }
}

/// `inputs` for the layout of `node`, a container with proportions, with both its sides known as far as its style and what
/// it's given tell them. Asked for its content's size, which has nothing to do with its proportions, they stay as they were.
pub(crate) fn in_proportion(tree: &mut impl LayoutPartialTree, node: NodeId, inputs: LayoutInput) -> LayoutInput {
    let given = inputs.known_dimensions;
    if inputs.sizing_mode == SizingMode::ContentSize || (given.width.is_some() && given.height.is_some()) {
        return inputs;
    }
    let parent = inputs.parent_size;
    let style = tree.get_core_container_style(node);
    let calc = |val, basis| tree.calc(val, basis);
    let edges =
        style.padding().resolve_or_zero(parent.width, calc) + style.border().resolve_or_zero(parent.width, calc);
    let edges = edges.sum_axes();
    let around = if style.box_sizing() == BoxSizing::ContentBox {
        edges
    } else {
        Size::ZERO
    };
    let Some(proportions) = Proportions::of(&style, around, parent, calc) else {
        return inputs;
    };
    let own = style.size().maybe_resolve(parent, calc);
    let [min, max] = limits(&style, around, parent, calc);
    drop(style);

    let mut known = given.or(own.maybe_add(around).maybe_clamp(min, max).maybe_max(edges));
    let across_alone = inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal;
    if across_alone && (known.width.is_some() || known.height.is_none()) {
        return inputs;
    }
    if known.width.is_none() && known.height.is_none() {
        // As wide as its content makes it in the room it has, then as tall as that.
        let width = tree.measure_child_size(
            node,
            known,
            parent,
            inputs.available_space,
            SizingMode::InherentSize,
            AbsoluteAxis::Horizontal,
            inputs.vertical_margins_are_collapsible,
        );
        known.width = Some(width);
    }
    let known = proportions
        .complete(tree, node, known, [min, max], parent)
        .maybe_max(edges);
    LayoutInput {
        known_dimensions: known,
        known_dimensions_are_definite: inputs
            .known_dimensions_are_definite
            .zip_map(given, |definite, given| definite || given.is_none()),
        ..inputs
    }
}

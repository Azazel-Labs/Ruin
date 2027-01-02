//! The block's items: generating them, and the sizes they're known to have.

use super::*;

/// Create a `Vec` of `BlockItem` structs where each item in the `Vec` represents a child of the current node
#[inline]
pub(crate) fn generate_item_list(
    tree: &impl LayoutBlockContainer,
    node: NodeId,
    node_inner_size: Size<Option<f32>>,
    items: &mut Vec<BlockItem>,
) {
    items.reserve(tree.child_count(node));
    let start = items.len();
    // The last child an item was made for, and where its item is: a child styled the same takes a copy.
    let mut like: Option<(NodeId, usize)> = None;
    for child_node_id in tree.child_ids(node) {
        let order = (items.len() - start) as u32;
        if let Some((prev, i)) = like
            && tree.same_block_child_style(prev, child_node_id)
        {
            let item = &items[i];
            let item = BlockItem {
                node_id: child_node_id,
                order,
                computed_size: Size::zero(),
                static_position: Point::zero(),
                can_be_collapsed_through: false,
                final_layout: None,
                oof_candidates: OofCandidates::new(),
                ..*item
            };
            like = Some((child_node_id, items.len()));
            items.push(item);
            continue;
        }
        let child_style = tree.get_block_child_style(child_node_id);
        if child_style.box_generation_mode() == BoxGenerationMode::None {
            continue;
        }
        like = Some((child_node_id, items.len()));
        items.push({
            let padding = child_style
                .padding()
                .resolve_or_zero(node_inner_size.width, |val, basis| tree.calc(val, basis));
            let border = child_style
                .border()
                .resolve_or_zero(node_inner_size.width, |val, basis| tree.calc(val, basis));
            let pb_sum = (padding + border).sum_axes();
            let box_sizing_adjustment = if child_style.box_sizing() == BoxSizing::ContentBox {
                pb_sum
            } else {
                Size::ZERO
            };

            let position = child_style.position();
            let overflow = child_style.overflow();

            let float = child_style.float();
            let is_not_floated = float == Float::None;

            let is_block = child_style.is_block();
            let is_table = child_style.is_table();
            let is_compressible_replaced = child_style.is_compressible_replaced();
            let min_content_width_cap = if is_compressible_replaced {
                let calc = |val, basis| tree.calc(val, basis);
                let width = child_style.size().width.maybe_resolve(Some(0.0), calc);
                let max_width = child_style.max_size().width.maybe_resolve(Some(0.0), calc);
                width
                    .map_or(max_width, |width| Some(width.maybe_min(max_width)))
                    .maybe_add(box_sizing_adjustment.width)
            } else {
                None
            };
            let is_scroll_container = overflow.x.is_scroll_container() || overflow.y.is_scroll_container();
            let contain = child_style.contain();

            let is_in_same_bfc: bool = is_block
                && !is_table
                && !position.is_out_of_flow()
                && is_not_floated
                && !is_scroll_container
                && !contain.establishes_independent_formatting_context()
                && child_style.align_content().keyword == AlignContentKeyword::Normal;

            let [min_size, max_size] = limits(&child_style, box_sizing_adjustment, node_inner_size, |val, basis| {
                tree.calc(val, basis)
            });
            BlockItem {
                node_id: child_node_id,
                order,
                is_table,
                is_compressible_replaced,
                min_content_width_cap,
                is_in_same_bfc,
                float,
                clear: child_style.clear(),
                size_style: child_style.size(),
                size: child_style
                    .size()
                    .maybe_resolve(node_inner_size, |val, basis| tree.calc(val, basis))
                    .maybe_add(box_sizing_adjustment),
                proportions: Proportions::of(&child_style, box_sizing_adjustment, node_inner_size, |val, basis| {
                    tree.calc(val, basis)
                }),
                min_size,
                max_size,
                overflow,
                scrollbar_size: child_style.scrollbar_gutter().sum_axes(),
                position,
                top_layer: contain.intersects(Contain::TOP_LAYER),
                inline_static: contain.contains(Contain::INLINE_STATIC).then(|| {
                    let parent = tree.get_block_container_style(node);
                    let line = parent.contain();
                    if line.contains(Contain::LINE_CENTER) {
                        AxisStaticEdge::Center
                    } else if line.contains(Contain::LINE_END) != parent.direction().is_rtl() {
                        AxisStaticEdge::End
                    } else {
                        AxisStaticEdge::Start
                    }
                }),
                direction: child_style.direction(),
                align_self: child_style.align_self(),
                justify_self: child_style.justify_self(),
                inset: child_style.inset(),
                margin: child_style.margin(),
                padding,
                border,
                padding_border_sum: pb_sum,

                // Fields to be computed later (for now we initialise with dummy values)
                computed_size: Size::zero(),
                static_position: Point::zero(),
                can_be_collapsed_through: false,
                final_layout: None,
                oof_candidates: OofCandidates::new(),
            }
        });
    }
}

/// Resolve the `stretch` sizing keyword for an item's height style. In the block axis the
/// intrinsic sizing keywords (`min-content`, `max-content`, `fit-content`, `fit-content(...)`)
/// are all equal to the content size, which is what an auto height already resolves to, so
/// only `stretch` requires explicit resolution.
///
/// Each of the item's block-axis margins is subtracted from the stretch size unless it is
/// flagged in `margins_treated_as_zero`: when stretching a block-level box, a margin that
/// could collapse through the corresponding edge of the containing block (which has neither
/// border nor padding on that side and does not establish a new BFC) is treated as zero.
/// <https://github.com/w3c/csswg-drafts/issues/11044#issuecomment-2599101601>
/// <https://github.com/w3c/csswg-drafts/issues/13260>
#[inline]
pub(crate) fn resolve_stretch_height(
    height_style: Dimension,
    container_inner_height: Option<f32>,
    item_margin: Rect<f32>,
    margins_treated_as_zero: Line<bool>,
) -> Option<f32> {
    if !height_style.is_stretch() {
        return None;
    }
    let mut height = container_inner_height?;
    if !margins_treated_as_zero.start {
        height -= item_margin.top;
    }
    if !margins_treated_as_zero.end {
        height -= item_margin.bottom;
    }
    Some(height)
}

/// Compute the offset applied to a box by its `inset` if it is `position: relative` (CSS2.2 9.4.3).
///
/// Percentages resolve against the containing block's content box (`parent_size`); a percentage
/// that cannot be resolved behaves as `auto`. If both insets in an axis are non-auto, `top` wins
/// over `bottom`, and `left` wins over `right` in LTR (`right` over `left` in RTL).
#[inline]
pub(crate) fn resolve_relative_offset(
    item: &BlockItem,
    parent_size: Size<Option<f32>>,
    direction: Direction,
    tree: &impl LayoutPartialTree,
) -> Point<f32> {
    if item.position != Position::Relative {
        return Point::ZERO;
    }
    let inset = item.inset.zip_size(parent_size, |p, s| {
        p.maybe_resolve(s, |val, basis| tree.calc(val, basis))
    });
    let x = if direction.is_rtl() {
        inset.right.map(|x| -x).or(inset.left)
    } else {
        inset.left.or(inset.right.map(|x| -x))
    };
    Point {
        x: x.unwrap_or(0.0),
        y: inset.top.or(inset.bottom.map(|x| -x)).unwrap_or(0.0),
    }
}

/// Compute the content-based width in the case that the width of the container is not known
///
/// An item in it may be as wide as its height makes it, and that a percentage of the container's height, if it's known.
#[inline]
pub(crate) fn determine_content_based_container_width(
    tree: &mut impl LayoutPartialTree,
    items: &[BlockItem],
    available_width: AvailableSpace,
    container_percentage_resolution_height: Option<f32>,
) -> f32 {
    let available_space = Size {
        width: available_width,
        height: AvailableSpace::MinContent,
    };

    let mut max_child_width = 0.0;
    let mut float_contribution = FloatIntrinsicWidthCalculator::new(available_width);
    for item in items.iter().filter(|item| !item.position.is_out_of_flow()) {
        let mut known_dimensions = item.size.maybe_clamp(item.min_size, item.max_size);

        // Percentage margins resolve against the width being found, so they count as zero toward it (the
        // percentages in a `calc()` do, its lengths still count): https://drafts.csswg.org/css-sizing-3/#min-percentage-contribution
        let item_x_margin_sum = item
            .margin
            .resolve_or_zero(Some(0.0), |val, basis| tree.calc(val, basis))
            .horizontal_axis_sum();
        // A table is as wide as its columns need whatever width it has, which it works out itself, as a picture does by
        // its limits and proportions.
        let known_dimensions = if item.is_table || item.is_compressible_replaced {
            Size::NONE
        } else {
            if let Some(proportions) = item.proportions.filter(|_| known_dimensions.width.is_none()) {
                let parent_size = Size {
                    width: None,
                    height: container_percentage_resolution_height,
                };
                let limits = [item.min_size, item.max_size];
                known_dimensions = proportions.complete(tree, item.node_id, known_dimensions, limits, parent_size);
            }
            known_dimensions
        };
        let width = known_dimensions.width.unwrap_or_else(|| {
            let item_available_width =
                match resolve_sizing_keyword(item.size_style.width, None, None, item_x_margin_sum, |val, basis| {
                    tree.calc(val, basis)
                }) {
                    Some(SizingKeywordResolution::Measure(available_width)) => available_width,
                    Some(SizingKeywordResolution::Exact(width)) => AvailableSpace::Definite(width),
                    None => available_space.width.maybe_sub(item_x_margin_sum),
                };
            let width = tree.measure_child_size(
                item.node_id,
                known_dimensions,
                Size {
                    width: None,
                    height: container_percentage_resolution_height,
                },
                Size {
                    width: item_available_width,
                    height: available_space.height,
                },
                SizingMode::InherentSize,
                crate::flow::AbsoluteAxis::Horizontal,
                // Must match the value passed when laying the item out (see `Cache`)
                if item.is_in_same_bfc { Line::TRUE } else { Line::FALSE },
            );
            // The cap is the item's min-content contribution, so its fit-content contribution is
            // min(max-content, max(cap, available))
            match (item.min_content_width_cap, item_available_width) {
                (Some(cap), AvailableSpace::MinContent) => width.min(cap).maybe_max(item.min_size.width),
                (Some(cap), AvailableSpace::Definite(available)) => {
                    width.min(cap.max(available)).maybe_max(item.min_size.width)
                }
                _ => width,
            }
        });

        let width = f32_max(width, item.padding_border_sum.width) + item_x_margin_sum;

        if let Some(direction) = item.float.float_direction() {
            float_contribution.add_float(width, direction, item.clear);
            continue;
        }

        // A plain block with a width of its own goes behind the floats rather than beside them.
        let behind = item.is_in_same_bfc && known_dimensions.width.is_some();
        let clear = if behind { Clear::Both } else { item.clear };
        max_child_width = f32_max(max_child_width, float_contribution.beside_floats(width, clear));
    }

    max_child_width.max(float_contribution.result())
}

/// Resolve the known dimensions an in-flow block-level item is laid out with
#[allow(clippy::too_many_arguments)]
pub(crate) fn block_item_known_dimensions(
    tree: &mut impl LayoutBlockContainer,
    item: &BlockItem,
    stretch_width: f32,
    container_inner_width: f32,
    container_percentage_resolution_height: Option<f32>,
    item_non_auto_margin: Rect<f32>,
    children_margins_adjoin_own_edges: Line<bool>,
    parent_size: Size<Option<f32>>,
    is_stretch: bool,
    is_fit_content: bool,
) -> Size<Option<f32>> {
    // Unless stretched, tables and compressible replaced elements resolve their own width
    // <https://www.w3.org/TR/CSS22/visudet.html#block-replaced-width>
    if (item.is_table || item.is_compressible_replaced) && !is_stretch {
        Size::NONE
    } else {
        // The automatic width of a block-level box whose `justify-self` is neither `normal` nor `stretch`
        // is equivalent to `fit-content` rather than `stretch`
        let width_style = if is_fit_content && item.size_style.width.is_auto() {
            Dimension::fit_content()
        } else {
            item.size_style.width
        };

        // Items with a sizing keyword width (min-content, max-content, fit-content,
        // fit-content(...), stretch) resolve their width either directly or by measuring
        // the item under the corresponding available space constraint
        let keyword_width = resolve_sizing_keyword(
            width_style,
            Some(stretch_width),
            Some(container_inner_width),
            item_non_auto_margin.horizontal_axis_sum(),
            |val, basis| tree.calc(val, basis),
        )
        .map(|resolution| match resolution {
            SizingKeywordResolution::Exact(width) => width,
            SizingKeywordResolution::Measure(item_available_width) => tree.measure_child_size(
                item.node_id,
                Size::NONE,
                parent_size,
                Size {
                    width: item_available_width,
                    height: AvailableSpace::MaxContent,
                },
                SizingMode::InherentSize,
                crate::flow::AbsoluteAxis::Horizontal,
                // Must match the value passed when laying the item out (see `Cache`)
                if item.is_in_same_bfc { Line::TRUE } else { Line::FALSE },
            ),
        });

        let keyword_height = resolve_stretch_height(
            item.size_style.height,
            container_percentage_resolution_height,
            item_non_auto_margin,
            children_margins_adjoin_own_edges,
        );

        let (mut size, mut max_size) = (item.size, item.max_size);
        if size.width.is_none() && item.proportions.is_some() {
            (size, max_size) = size_in_proportion(tree, item, parent_size);
        }
        size.map_width(|width| {
            Some(
                width
                    .or(keyword_width)
                    .unwrap_or(stretch_width)
                    .maybe_clamp(item.min_size.width, max_size.width),
            )
        })
        .map_height(|height| height.or(keyword_height))
        .maybe_clamp(item.min_size, max_size)
    }
}

/// The size of `item`, which its style gives no width, by its proportions, and the maximum that holds it then: apart, as
/// few boxes have any.
#[cold]
#[inline(never)]
fn size_in_proportion(
    tree: &mut impl LayoutBlockContainer,
    item: &BlockItem,
    parent_size: Size<Option<f32>>,
) -> (Size<Option<f32>>, Size<Option<f32>>) {
    let (size, max) = (item.size, item.max_size);
    let Some(proportions) = item.proportions else {
        return (size, max);
    };
    let limits = [item.min_size, max];
    let held = if size.height.is_some() {
        proportions.settled(max)
    } else {
        max
    };
    (
        proportions.complete(tree, item.node_id, size, limits, parent_size),
        held,
    )
}

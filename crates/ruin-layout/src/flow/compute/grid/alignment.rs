//! Alignment of tracks and final positioning of items
use super::types::GridTrack;
use crate::flow::compute::common::alignment::{
    apply_alignment_fallback, child_baselines, compute_alignment_offset, resolve_self_alignment_safety,
};
use crate::flow::compute::proportions::{Proportions, limits};
use crate::flow::geometry::{AbstractAxis, InBothAbsAxis, Line, Point, Rect, Size};
use crate::flow::style::{
    AlignContent, AlignItems, AlignItemsKeyword, AlignSelf, AvailableSpace, CoreStyle, Dimension, GridItemStyle,
    Position,
};
use crate::flow::tree::{
    Baselines, Layout, LayoutInput, LayoutPartialTreeExt, NodeId, OofCandidates, RequestedAxis, RunMode, SizingMode,
};
use crate::flow::util::sys::f32_max;
use crate::flow::util::{MaybeMath, MaybeResolve, ResolveOrZero};

use crate::flow::compute::common::sizing_keyword::{SizingKeywordResolution, resolve_sizing_keyword};
use crate::flow::{AbsoluteAxis, BoxSizing, Direction, LayoutGridContainer};

/// Align the grid tracks within the grid according to the align-content (rows) or
/// justify-content (columns) property. This only does anything if the size of the
/// grid is not equal to the size of the grid container in the axis being aligned.
pub(super) fn align_tracks(
    grid_container_content_box_size: f32,
    padding: Line<f32>,
    border: Line<f32>,
    tracks: &mut [GridTrack],
    track_alignment_style: AlignContent,
    axis_is_reversed: bool,
) {
    let used_size: f32 = tracks.iter().map(|track| track.base_size).sum();
    let free_space = grid_container_content_box_size - used_size;
    let origin = padding.start + border.start;

    // Count the number of non-collapsed tracks (not counting gutters)
    let num_tracks = tracks
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|track| !track.is_collapsed)
        .count();

    // Grid layout treats gaps as full tracks rather than applying them at alignment so we
    // simply pass zero here. Grid layout is never reversed.
    let gap = 0.0;
    let layout_is_reversed = false;
    let track_alignment = apply_alignment_fallback(free_space, num_tracks, track_alignment_style);
    let track_alignment = if axis_is_reversed {
        track_alignment.reversed()
    } else {
        track_alignment
    };

    // If every track is collapsed then no track receives the alignment offset below, but the
    // grid's lines should still be aligned within the container (e.g. at the inline-start edge
    // for RTL), so apply the offset to the origin instead.
    let empty_grid_offset = if num_tracks == 0 {
        compute_alignment_offset(free_space, num_tracks, gap, track_alignment, layout_is_reversed, true)
    } else {
        0.0
    };

    // Compute offsets. Tracks are stored in logical order; when the axis is reversed (RTL)
    // physical offsets are assigned right-to-left by iterating the tracks in reverse.
    let mut total_offset = origin + empty_grid_offset;
    let mut seen_non_collapsed_track = false;
    let mut position_track = |i: usize, track: &mut GridTrack| {
        // Odd tracks are gutters (but slices are zero-indexed, so odd tracks have even indices)
        let is_gutter = i.is_multiple_of(2);
        let is_non_collapsed_track = !is_gutter && !track.is_collapsed;

        // Alignment offsets should be applied only to non-collapsed tracks.
        let is_first = is_non_collapsed_track && !seen_non_collapsed_track;

        let offset = if is_non_collapsed_track {
            compute_alignment_offset(
                free_space,
                num_tracks,
                gap,
                track_alignment,
                layout_is_reversed,
                is_first,
            )
        } else {
            0.0
        };

        track.offset = total_offset + offset;
        total_offset = total_offset + offset + track.base_size;
        if is_non_collapsed_track {
            seen_non_collapsed_track = true;
        }
    };
    if axis_is_reversed {
        tracks
            .iter_mut()
            .rev()
            .enumerate()
            .for_each(|(i, track)| position_track(i, track));
    } else {
        tracks
            .iter_mut()
            .enumerate()
            .for_each(|(i, track)| position_track(i, track));
    }
}

/// How an item in lanes takes the axis they stack in, where it isn't by its own alignment in its own area: there it's
/// aligned in the room up to the next item, and as big as its content unless it's asked to stretch.
#[derive(Clone, Copy)]
pub(super) struct Stacked {
    /// The axis the lanes stack in
    pub axis: AbstractAxis,
    /// How it's aligned there
    pub alignment: AlignSelf,
    /// Whether that's filled from its end, and whether the lanes are
    pub reversed: [bool; 2],
}

impl Stacked {
    /// How an item is aligned across and down, where it would be by `own` in an area of its own. `natural` is whether its
    /// width is its content's.
    fn align(
        self,
        own: [AlignSelf; 2],
        item_direction: Direction,
        direction: Direction,
        baseline_shim: f32,
        natural: bool,
    ) -> [AlignSelf; 2] {
        let inline = self.axis == AbstractAxis::Inline;
        let alignment = self.alignment.resolve_self_relative(item_direction, direction, inline);
        let [fill_reverse, track_reverse] = self.reversed;
        let alignment = match alignment.keyword {
            AlignItemsKeyword::Normal | AlignItemsKeyword::Baseline => AlignSelf::FLEX_START,
            AlignItemsKeyword::LastBaseline => AlignSelf::SAFE_FLEX_END,
            _ => alignment,
        }
        .follow(fill_reverse);
        // `normal` isn't by the lanes' order. Sharing its last baseline with its row's others, it's at the end, even if it
        // doesn't fit.
        let [justify_self, align_self] = own.map(|own| match own.keyword {
            AlignItemsKeyword::Normal => own,
            AlignItemsKeyword::LastBaseline if baseline_shim == 0.0 && inline => AlignSelf::END,
            _ => own.follow(track_reverse),
        });
        match self.axis {
            // With nothing else to say how big it is, it's as tall as its tracks, whatever its proportions.
            AbstractAxis::Inline if align_self.keyword == AlignItemsKeyword::Normal && natural => {
                [alignment, AlignSelf::STRETCH]
            }
            AbstractAxis::Inline => [alignment, align_self],
            AbstractAxis::Block => [justify_self, alignment],
        }
    }
}

/// Where an item is in its container once it's aligned, but for the offset of `position: relative`.
pub(super) struct AlignedItem {
    /// The top of its border box
    pub y: f32,
    /// How tall that is
    pub height: f32,
    /// Its first and last baselines, from its top
    pub baselines: Baselines,
    /// Its margin box, with none for `auto` margins
    pub outer: Rect<f32>,
}

/// Align and size a grid item into it's final position
#[allow(clippy::too_many_arguments)]
pub(super) fn align_and_position_item(
    tree: &mut impl LayoutGridContainer,
    node: NodeId,
    order: u32,
    grid_area: Rect<f32>,
    // Percentage basis for the item's styles. Grid passes the grid area size; grid lanes (css-grid-3) items
    // have the container's content box as their containing block in the stacking axis.
    containing_block_size: Size<Option<f32>>,
    stacked: Option<Stacked>,
    // The axes in which it's a subgrid: it fills its area there, whatever its size, limits and alignment say.
    subgridded: Size<bool>,
    container_alignment_styles: InBothAbsAxis<AlignItems>,
    baseline_shim: f32,
    direction: Direction,
    bubbled_candidates: &mut OofCandidates,
) -> AlignedItem {
    let grid_area_size = Size {
        width: grid_area.right - grid_area.left,
        height: grid_area.bottom - grid_area.top,
    };

    let style = tree.get_grid_child_style(node);

    let overflow = style.overflow();
    let scrollbar_size = style.scrollbar_gutter().sum_axes();
    let aspect_ratio = match subgridded {
        Size {
            width: true,
            height: true,
        } => None,
        _ => style.aspect_ratio(),
    };
    let is_replaced = style.is_replaced();
    // Fall back to the container's justify-items/align-items if unset (`None`), and then resolve
    // writing-mode-relative self-start/self-end keywords against the item's own direction.
    // The horizontal axis is the inline axis (vertical writing modes are transposed); the vertical
    // (block) axis resolves them to plain start/end.
    let item_direction = style.direction();
    let justify_self = style
        .justify_self()
        .unwrap_or(container_alignment_styles.horizontal)
        .resolve_self_relative(item_direction, direction, true);
    let align_self = style
        .align_self()
        .unwrap_or(container_alignment_styles.vertical)
        .resolve_self_relative(item_direction, direction, false);
    let [justify_self, align_self] = match stacked {
        None => [justify_self, align_self],
        Some(stacked) => {
            let natural = !is_replaced && style.size().width.is_auto();
            let own = [justify_self, align_self];
            stacked.align(own, item_direction, direction, baseline_shim, natural)
        }
    };

    let justify_self = if subgridded.width {
        AlignSelf::STRETCH
    } else {
        justify_self
    };
    let align_self = if subgridded.height {
        AlignSelf::STRETCH
    } else {
        align_self
    };

    let position = style.position();
    let inset_horizontal = style
        .inset()
        .horizontal_components()
        .map(|size| size.maybe_resolve(containing_block_size.width, |val, basis| tree.calc(val, basis)));
    let inset_vertical = style
        .inset()
        .vertical_components()
        .map(|size| size.maybe_resolve(containing_block_size.height, |val, basis| tree.calc(val, basis)));
    let padding = style
        .padding()
        .map(|p| p.resolve_or_zero(containing_block_size.width, |val, basis| tree.calc(val, basis)));
    let border = style
        .border()
        .map(|p| p.resolve_or_zero(containing_block_size.width, |val, basis| tree.calc(val, basis)));
    let padding_border_size = (padding + border).sum_axes();

    let box_sizing_adjustment = if style.box_sizing() == BoxSizing::ContentBox {
        padding_border_size
    } else {
        Size::ZERO
    };

    let mut size_style = style.size();
    if subgridded.width {
        size_style.width = Dimension::auto();
    }
    if subgridded.height {
        size_style.height = Dimension::auto();
    }
    let own_size = size_style
        .maybe_resolve(containing_block_size, |val, basis| tree.calc(val, basis))
        .maybe_add(box_sizing_adjustment);
    let mut inherent_size = size_style
        .maybe_resolve(containing_block_size, |val, basis| tree.calc(val, basis))
        .maybe_apply_aspect_ratio(aspect_ratio)
        .maybe_add(box_sizing_adjustment);
    // A form control's own width stands in for `auto`: it gives way to stretching as `auto` would.
    if style.stretches_auto_width()
        && !position.is_out_of_flow()
        && matches!(
            justify_self.keyword,
            AlignItemsKeyword::Normal | AlignItemsKeyword::Stretch
        )
        && !style.margin().left.is_auto()
        && !style.margin().right.is_auto()
    {
        inherent_size.width = None;
        size_style.width = Dimension::auto();
    }
    let unlimited = |limit: Size<Option<f32>>| Size {
        width: limit.width.filter(|_| !subgridded.width),
        height: limit.height.filter(|_| !subgridded.height),
    };
    let [min_size, max_size] = limits(&style, box_sizing_adjustment, containing_block_size, |val, basis| {
        tree.calc(val, basis)
    })
    .map(unlimited);
    let min_size = min_size
        .or(padding_border_size.map(Some))
        .maybe_max(padding_border_size);

    // Resolve `normal` alignment (the default if alignment is set on neither the parent or the node itself)
    // Note: if the child has a preferred aspect ratio but neither width or height are set, then the width is stretched
    // and the then height is calculated from the width according the aspect ratio
    // Replaced elements are not stretched: they are sized as for `start`.
    // See: https://www.w3.org/TR/css-grid-1/#grid-item-sizing
    // Asked in so many words to fill its area, it does, whatever its proportions; then its other side follows.
    let fills = |alignment: AlignSelf, size: Dimension, margins: Line<crate::flow::style::LengthPercentageAuto>| {
        aspect_ratio.is_some()
            && !position.is_out_of_flow()
            && alignment.keyword == AlignItemsKeyword::Stretch
            && size.is_auto()
            && !margins.start.is_auto()
            && !margins.end.is_auto()
    };
    let fills = Size {
        width: fills(justify_self, size_style.width, style.margin().horizontal_components()),
        height: fills(align_self, size_style.height, style.margin().vertical_components()),
    };
    let alignment_styles = InBothAbsAxis {
        horizontal: match justify_self.keyword {
            AlignItemsKeyword::Normal => {
                if inherent_size.width.is_some() || size_style.width.is_sizing_keyword() || is_replaced || fills.height
                {
                    AlignSelf::START
                } else {
                    AlignSelf::STRETCH
                }
            }
            _ => justify_self,
        },
        vertical: match align_self.keyword {
            AlignItemsKeyword::Normal => {
                if inherent_size.height.is_some()
                    || size_style.height.is_sizing_keyword()
                    || aspect_ratio.is_some()
                    || is_replaced
                {
                    AlignSelf::START
                } else {
                    AlignSelf::STRETCH
                }
            }
            _ => align_self,
        },
    };

    // Note: This is not a bug. It is part of the CSS spec that both horizontal and vertical margins
    // resolve against the WIDTH of the grid area.
    let mut margin = style.margin().map(|margin| {
        margin.resolve_to_option(containing_block_size.width.unwrap_or(0.0), |val, basis| {
            tree.calc(val, basis)
        })
    });
    if subgridded.width {
        margin.left = margin.left.or(Some(0.0));
        margin.right = margin.right.or(Some(0.0));
    }
    if subgridded.height {
        margin.top = margin.top.or(Some(0.0));
        margin.bottom = margin.bottom.or(Some(0.0));
    }

    let proportions = Proportions::of(&style, box_sizing_adjustment, containing_block_size, |val, basis| {
        tree.calc(val, basis)
    })
    .filter(|_| aspect_ratio.is_some());
    drop(style);
    let in_proportion = |tree: &mut _, size: Size<Option<f32>>| match proportions {
        Some(proportions) => proportions.complete(tree, node, size, [min_size, max_size], containing_block_size),
        None => size,
    };
    let grid_area_minus_item_margins_size = Size {
        width: grid_area_size
            .width
            .maybe_sub(margin.left)
            .maybe_sub(margin.right)
            .max(0.0),
        height: (grid_area_size.height.maybe_sub(margin.top).maybe_sub(margin.bottom) - baseline_shim).max(0.0),
    };

    // What it has to fit in: its area, but for lanes' items the whole container in the axis they stack in.
    let mut room = grid_area_minus_item_margins_size.map(Some);
    if let Some(Stacked { axis, .. }) = stacked {
        let margins = Size {
            width: margin.left.unwrap_or(0.0) + margin.right.unwrap_or(0.0),
            height: margin.top.unwrap_or(0.0) + margin.bottom.unwrap_or(0.0),
        };
        let whole = containing_block_size.get(axis);
        room.set(axis, whole.map(|whole| f32_max(whole - margins.get(axis), 0.0)));
    }
    let available = room.map(|room| room.map_or(AvailableSpace::MaxContent, AvailableSpace::Definite));

    if proportions.is_some() {
        let gives_way = own_size.width.is_some() && inherent_size.width.is_none();
        let mut size = own_size;
        if fills.width {
            size.width = Some(grid_area_minus_item_margins_size.width);
        }
        if fills.height {
            size.height = Some(grid_area_minus_item_margins_size.height);
        }
        inherent_size = in_proportion(tree, size);
        if gives_way {
            inherent_size.width = None;
        }
    }

    // A sizing keyword resolves to an exact size or to the space to measure in.
    let keyword_width = inherent_size.width.is_none().then(|| {
        resolve_sizing_keyword(
            size_style.width,
            room.width,
            containing_block_size.width,
            margin.left.unwrap_or_default() + margin.right.unwrap_or_default(),
            |val, basis| tree.calc(val, basis),
        )
    });
    let keyword_height = inherent_size.height.is_none().then(|| {
        resolve_sizing_keyword(
            size_style.height,
            room.height,
            containing_block_size.height,
            margin.top.unwrap_or_default() + margin.bottom.unwrap_or_default(),
            |val, basis| tree.calc(val, basis),
        )
    });

    // If both axes need to be measured then resolve them with a single measure call
    let keyword_measured_size: Size<Option<f32>> = match (&keyword_width, &keyword_height) {
        (
            Some(Some(SizingKeywordResolution::Measure(available_width))),
            Some(Some(SizingKeywordResolution::Measure(available_height))),
        ) if !position.is_out_of_flow() => tree
            .measure_child_size_both(
                node,
                Size::NONE,
                containing_block_size,
                Size {
                    width: *available_width,
                    height: *available_height,
                },
                SizingMode::InherentSize,
                Line::FALSE,
            )
            .map(Some),
        _ => Size::NONE,
    };

    // If node is absolutely positioned and width is not set explicitly, then deduce it
    // from left, right and container_content_box if both are set.
    let width = inherent_size.width.or_else(|| {
        // Apply width derived from both the left and right properties of an absolutely
        // positioned element being set
        if position.is_out_of_flow()
            && let (Some(left), Some(right)) = (inset_horizontal.start, inset_horizontal.end)
        {
            return Some(f32_max(grid_area_minus_item_margins_size.width - left - right, 0.0));
        }

        if let Some(Some(resolution)) = keyword_width {
            return Some(match resolution {
                SizingKeywordResolution::Exact(width) => width,
                SizingKeywordResolution::Measure(available_width) => keyword_measured_size.width.unwrap_or_else(|| {
                    tree.measure_child_size(
                        node,
                        Size::NONE,
                        containing_block_size,
                        Size {
                            width: available_width,
                            height: available.height,
                        },
                        SizingMode::InherentSize,
                        AbsoluteAxis::Horizontal,
                        Line::FALSE,
                    )
                }),
            });
        }

        // Apply width based on stretch alignment if:
        //  - Alignment style is "stretch"
        //  - The node is not absolutely positioned
        //  - The node does not have auto margins in this axis.
        if margin.left.is_some()
            && margin.right.is_some()
            && alignment_styles.horizontal == AlignSelf::STRETCH
            && !position.is_out_of_flow()
        {
            return Some(grid_area_minus_item_margins_size.width);
        }

        None
    });

    // Reapply aspect ratio after stretch and absolute position width adjustments
    let height = inherent_size.height;
    let Size { width, height } = in_proportion(tree, Size { width, height });

    // A height measured from the item's contents is not definite, so percentages within the item
    // must not resolve against it.
    let mut height_is_definite = true;
    let height = height.or_else(|| {
        if position.is_out_of_flow()
            && let (Some(top), Some(bottom)) = (inset_vertical.start, inset_vertical.end)
        {
            return Some(f32_max(grid_area_minus_item_margins_size.height - top - bottom, 0.0));
        }

        if let Some(Some(resolution)) = keyword_height {
            return Some(match resolution {
                SizingKeywordResolution::Exact(height) => height,
                SizingKeywordResolution::Measure(available_height) => {
                    height_is_definite = false;
                    keyword_measured_size.height.unwrap_or_else(|| {
                        tree.measure_child_size(
                            node,
                            Size { width, height: None },
                            containing_block_size,
                            Size {
                                width: width.map(AvailableSpace::Definite).unwrap_or(available.width),
                                height: available_height,
                            },
                            SizingMode::InherentSize,
                            AbsoluteAxis::Vertical,
                            Line::FALSE,
                        )
                    })
                }
            });
        }

        // Apply height based on stretch alignment if:
        //  - Alignment style is "stretch"
        //  - The node is not absolutely positioned
        //  - The node does not have auto margins in this axis.
        if margin.top.is_some()
            && margin.bottom.is_some()
            && alignment_styles.vertical == AlignSelf::STRETCH
            && !position.is_out_of_flow()
        {
            return Some(grid_area_minus_item_margins_size.height);
        }

        None
    });
    // Reapply aspect ratio after stretch and absolute position height adjustments
    let Size { width, height } = in_proportion(tree, Size { width, height });

    // Clamp size by min and max width/height
    let max_size = proportions.map_or(max_size, |proportions| proportions.settled(max_size));
    let Size { width, height } = Size { width, height }.maybe_clamp(min_size, max_size);

    // Layout node
    let size = if position.is_out_of_flow() && (width.is_none() || height.is_none()) {
        height_is_definite &= height.is_some();
        tree.measure_child_size_both(
            node,
            Size { width, height },
            containing_block_size,
            available,
            SizingMode::InherentSize,
            Line::FALSE,
        )
        .map(Some)
    } else {
        Size { width, height }
    };

    let mut layout_output = tree.compute_child_layout(
        node,
        LayoutInput {
            run_mode: RunMode::PerformLayout,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Both,
            known_dimensions: size,
            known_dimensions_are_definite: Size {
                width: true,
                height: height_is_definite,
            },
            parent_size: containing_block_size,
            available_space: available,
            vertical_margins_are_collapsible: Line::FALSE,
        },
    );

    // Resolve final size
    let Size { width, height } = size.unwrap_or(layout_output.size).maybe_clamp(min_size, max_size);

    let (x_without_relative_offset, x_margin) = align_item_within_area(
        Line {
            start: grid_area.left,
            end: grid_area.right,
        },
        alignment_styles.horizontal,
        width,
        position,
        inset_horizontal,
        margin.horizontal_components(),
        0.0,
        direction,
    );
    let (y_without_relative_offset, y_margin) = align_item_within_area(
        Line {
            start: grid_area.top,
            end: grid_area.bottom,
        },
        alignment_styles.vertical,
        height,
        position,
        inset_vertical,
        margin.vertical_components(),
        baseline_shim,
        Direction::Ltr,
    );
    // A relative offset moves the item, but does not affect the container's baseline (which is computed from the
    // returned y position, without the offset)
    let x = x_without_relative_offset + relative_offset(position, inset_horizontal, direction);
    let y = y_without_relative_offset + relative_offset(position, inset_vertical, Direction::Ltr);

    let resolved_margin = Rect {
        left: x_margin.start,
        right: x_margin.end,
        top: y_margin.start,
        bottom: y_margin.end,
    };

    // Bubble out-of-flow candidates from the item's subtree, translating anchors from
    // item-relative to container-relative coordinates
    let mut item_candidates = layout_output.oof_candidates.take();
    if !item_candidates.is_empty() {
        item_candidates.translate(Point { x, y });
        bubbled_candidates.append(&mut item_candidates);
    }

    tree.set_unrounded_layout(
        node,
        &Layout {
            order,
            location: Point { x, y },
            size: Size { width, height },
            scrollbar_size,
            padding,
            border,
            margin: resolved_margin,
        },
    );

    AlignedItem {
        y: y_without_relative_offset,
        height,
        baselines: child_baselines(layout_output.baselines, height, overflow.y),
        outer: Rect {
            left: x_without_relative_offset - margin.left.unwrap_or(0.0),
            right: x_without_relative_offset + width + margin.right.unwrap_or(0.0),
            top: y_without_relative_offset - margin.top.unwrap_or(0.0),
            bottom: y_without_relative_offset + height + margin.bottom.unwrap_or(0.0),
        },
    }
}

/// Align and size a grid item along a single axis
#[allow(clippy::too_many_arguments)]
pub(super) fn align_item_within_area(
    grid_area: Line<f32>,
    alignment_style: AlignSelf,
    resolved_size: f32,
    position: Position,
    inset: Line<Option<f32>>,
    margin: Line<Option<f32>>,
    baseline_shim: f32,
    direction: Direction,
) -> (f32, Line<f32>) {
    // Calculate grid area dimension in the axis
    // An item that shares its last baseline is lined up from the end.
    let shim = if alignment_style.keyword == AlignItemsKeyword::LastBaseline {
        Line {
            start: 0.0,
            end: baseline_shim,
        }
    } else {
        Line {
            start: baseline_shim,
            end: 0.0,
        }
    };
    let non_auto_margin = Line {
        start: margin.start.unwrap_or(0.0) + shim.start,
        end: margin.end.unwrap_or(0.0) + shim.end,
    };
    let grid_area_size = f32_max(grid_area.end - grid_area.start, 0.0);
    let free_space = f32_max(grid_area_size - resolved_size - non_auto_margin.sum(), 0.0);

    // Expand auto margins to fill available space
    let auto_margin_count = margin.start.is_none() as u8 + margin.end.is_none() as u8;
    let auto_margin_size = if auto_margin_count > 0 {
        free_space / auto_margin_count as f32
    } else {
        0.0
    };
    let resolved_margin = Line {
        start: margin.start.unwrap_or(auto_margin_size) + shim.start,
        end: margin.end.unwrap_or(auto_margin_size) + shim.end,
    };

    let overflows = resolved_size + non_auto_margin.sum() > grid_area_size;
    let alignment_keyword = match alignment_style.keyword {
        // Aligned with nothing, it's `safe end`.
        AlignItemsKeyword::LastBaseline if overflows && baseline_shim == 0.0 => AlignItemsKeyword::Start,
        _ => resolve_self_alignment_safety(alignment_style, overflows),
    };

    // Compute offset in the axis
    let alignment_based_offset = match alignment_keyword {
        // `resolved_margin` has the baseline shim, so baseline aligns as `start` does, and last baseline as `end`.
        AlignItemsKeyword::Start
        | AlignItemsKeyword::FlexStart
        | AlignItemsKeyword::Baseline
        | AlignItemsKeyword::Stretch => {
            if direction.is_rtl() {
                grid_area_size - resolved_size - resolved_margin.end
            } else {
                resolved_margin.start
            }
        }
        AlignItemsKeyword::End | AlignItemsKeyword::FlexEnd | AlignItemsKeyword::LastBaseline => {
            if direction.is_rtl() {
                resolved_margin.start
            } else {
                grid_area_size - resolved_size - resolved_margin.end
            }
        }
        AlignItemsKeyword::Center => {
            (grid_area_size - resolved_size + resolved_margin.start - resolved_margin.end) / 2.0
        }
        // Normal is resolved, and SelfStart/SelfEnd are resolved to Start/End against
        // the item's own direction, in `align_and_position_item`.
        AlignItemsKeyword::Normal | AlignItemsKeyword::SelfStart | AlignItemsKeyword::SelfEnd => unreachable!(),
    };

    let offset_within_area = if position.is_out_of_flow() {
        match (inset.start, inset.end) {
            (Some(start), Some(end)) => {
                if direction.is_rtl() {
                    grid_area_size - end - resolved_size - non_auto_margin.end
                } else {
                    start + non_auto_margin.start
                }
            }
            (Some(start), None) => start + non_auto_margin.start,
            (None, Some(end)) => grid_area_size - end - resolved_size - non_auto_margin.end,
            (None, None) => alignment_based_offset,
        }
    } else {
        alignment_based_offset
    };

    (grid_area.start + offset_within_area, resolved_margin)
}

/// The offset applied to an item in a single axis by its `inset` if it is `position: relative`
fn relative_offset(position: Position, inset: Line<Option<f32>>, direction: Direction) -> f32 {
    if position != Position::Relative {
        return 0.0;
    }
    let relative_inset = if direction.is_rtl() {
        inset.end.map(|pos| -pos).or(inset.start)
    } else {
        inset.start.or(inset.end.map(|pos| -pos))
    };
    relative_inset.unwrap_or(0.0)
}

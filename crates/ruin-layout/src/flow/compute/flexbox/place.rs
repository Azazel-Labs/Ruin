//! Placing the items, and the out-of-flow boxes the container holds.

use super::*;

/// Calculates the layout for a flex-item
#[allow(clippy::too_many_arguments)]
pub(crate) fn calculate_flex_item(
    tree: &mut impl LayoutFlexboxContainer,
    item: &mut FlexItem,
    total_offset_main: &mut f32,
    total_offset_cross: f32,
    line_offset_cross: f32,
    constants: &AlgoConstants<impl LayoutPartialTree>,
    noted: Option<&mut FlexLines>,
) {
    let container_size = constants.container_size;
    let node_inner_size = constants.node_inner_size;
    let direction = constants.dir;
    let item_known_dimension_definiteness = item_known_dimension_definiteness(constants, item);
    let mut layout_output = tree.compute_child_layout(
        item.node,
        LayoutInput {
            run_mode: RunMode::PerformLayout,
            sizing_mode: SizingMode::ContentSize,
            axis: RequestedAxis::Both,
            known_dimensions: item.target_size.map(|s| s.into()),
            known_dimensions_are_definite: item_known_dimension_definiteness,
            parent_size: node_inner_size,
            // The available space passed to the child excludes the child's margins
            available_space: (container_size - item.margin.sum_axes()).map(|s| s.max(0.0).into()),
            vertical_margins_are_collapsible: Line::FALSE,
        },
    );
    let LayoutOutput { size, .. } = layout_output;

    let is_rtl_row = direction.is_row() && constants.is_rtl();
    let is_rtl_column = direction.is_column() && constants.is_rtl();
    let relative_inset = item.relative_inset.unwrap_or(Size::ZERO);
    let main_relative_inset = relative_inset.main(direction);
    let cross_relative_inset = relative_inset.cross(direction);
    let effective_line_offset_cross = if is_rtl_column { 0.0 } else { line_offset_cross };

    let offset_main = if is_rtl_row {
        *total_offset_main - item.offset_main - item.margin.main_end(direction) - main_relative_inset - size.width
    } else {
        *total_offset_main + item.offset_main + item.margin.main_start(direction) + main_relative_inset
    };

    let offset_cross = total_offset_cross
        + item.offset_cross
        + effective_line_offset_cross
        + item.margin.cross_start(direction)
        + cross_relative_inset;

    let back = if is_rtl_row {
        -main_relative_inset
    } else {
        main_relative_inset
    };
    let moved = if direction.is_row() {
        Point {
            x: back,
            y: cross_relative_inset,
        }
    } else {
        Point {
            x: cross_relative_inset,
            y: back,
        }
    };
    if item.relative_inset.is_some() {
        tree.note_relative_offset(item.node, moved);
    }

    let inner = child_baselines(layout_output.baselines, size.height, item.overflow.y);
    let top = if direction.is_row() {
        total_offset_cross + item.offset_cross + effective_line_offset_cross + item.margin.cross_start(direction)
    } else {
        *total_offset_main + item.offset_main + item.margin.main_start(direction)
    };
    item.baseline = top + inner.first.unwrap_or(size.height);
    item.last_baseline = top + inner.last.unwrap_or(size.height);

    let location = if direction.is_row() {
        Point {
            x: offset_main,
            y: offset_cross,
        }
    } else {
        Point {
            x: offset_cross,
            y: offset_main,
        }
    };

    tree.set_unrounded_layout(
        item.node,
        &Layout {
            order: item.order,
            size,
            scrollbar_size: item.scrollbar_size,
            location,
            padding: item.padding,
            border: item.border,
            margin: item.margin,
        },
    );

    // Keep out-of-flow candidates from the item's subtree, translating anchors from
    // item-relative to container-relative coordinates
    if constants.has_out_of_flow() {
        item.oof_candidates = layout_output.oof_candidates.take();
        if !item.oof_candidates.is_empty() {
            item.oof_candidates.translate(location);
        }
    }

    // The margin edge nearer where the line starts.
    let near = if is_rtl_row {
        *total_offset_main - item.offset_main
    } else {
        *total_offset_main + item.offset_main
    };
    if is_rtl_row {
        *total_offset_main -= item.offset_main + item.margin.main_axis_sum(direction) + size.main(direction);
    } else {
        *total_offset_main += item.offset_main + item.margin.main_axis_sum(direction) + size.main(direction);
    }
    if let Some(noted) = noted {
        noted.item(near, *total_offset_main);
    }
}

/// Calculates the layout line
#[allow(clippy::too_many_arguments)]
pub(crate) fn calculate_layout_line(
    tree: &mut impl LayoutFlexboxContainer,
    line: &mut FlexLine<'_>,
    total_offset_cross: &mut f32,
    constants: &AlgoConstants<impl LayoutPartialTree>,
    mut noted: Option<&mut FlexLines>,
) {
    let container_size = constants.container_size;
    let padding_border = constants.content_box_inset;
    let direction = constants.dir;
    let mut total_offset_main = if constants.is_rtl() && direction.is_row() {
        container_size.width - padding_border.main_end(direction)
    } else {
        padding_border.main_start(direction)
    };
    let line_offset_cross = line.offset_cross;

    let is_rtl_column = constants.is_rtl() && direction.is_column();
    if is_rtl_column {
        *total_offset_cross -= line_offset_cross + line.cross_size;
    }
    if let Some(noted) = noted.as_deref_mut() {
        let start = if is_rtl_column {
            *total_offset_cross
        } else {
            *total_offset_cross + line_offset_cross
        };
        noted.start(
            Line {
                start,
                end: start + line.cross_size,
            },
            line.items.len(),
        );
    }

    if constants.is_reversed() {
        for item in line.items.iter_mut().rev() {
            calculate_flex_item(
                tree,
                item,
                &mut total_offset_main,
                *total_offset_cross,
                line_offset_cross,
                constants,
                noted.as_deref_mut(),
            );
        }
    } else {
        for item in line.items.iter_mut() {
            calculate_flex_item(
                tree,
                item,
                &mut total_offset_main,
                *total_offset_cross,
                line_offset_cross,
                constants,
                noted.as_deref_mut(),
            );
        }
    }

    if !is_rtl_column {
        *total_offset_cross += line_offset_cross + line.cross_size;
    }
}

/// Do a final layout pass and collect the resulting layouts.
#[inline]
pub(crate) fn final_layout_pass(
    tree: &mut impl LayoutFlexboxContainer,
    flex_lines: &mut [FlexLine<'_>],
    constants: &AlgoConstants<impl LayoutPartialTree>,
    mut noted: Option<&mut FlexLines>,
) {
    let mut total_offset_cross = if constants.is_column && constants.is_rtl() {
        constants.container_size.width - constants.content_box_inset.cross_end(constants.dir)
    } else {
        constants.content_box_inset.cross_start(constants.dir)
    };

    if constants.wraps_backwards() {
        for line in flex_lines.iter_mut().rev() {
            calculate_layout_line(tree, line, &mut total_offset_cross, constants, noted.as_deref_mut());
        }
    } else {
        for line in flex_lines.iter_mut() {
            calculate_layout_line(tree, line, &mut total_offset_cross, constants, noted.as_deref_mut());
        }
    }
}

/// Collect out-of-flow candidates in document order: direct out-of-flow children (computing their
/// static positions per the flexbox alignment rules) interleaved with the candidates bubbled out
/// of each in-flow item's subtree. Final sizing and positioning happens in the shared
/// out-of-flow positioning pass at the containing block.
#[inline]
pub(crate) fn collect_oof_candidates(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    constants: &AlgoConstants<impl LayoutPartialTree>,
    flex_lines: &mut [FlexLine<'_>],
    candidates: &mut OofCandidates,
) {
    // Lines are contiguous slices of the items in document order (reversal is applied to
    // positions, not storage), so walking the lines yields items sorted by `order`
    let mut items = flex_lines
        .iter_mut()
        .flat_map(|line| line.items.iter_mut())
        .filter(|item| !item.oof_candidates.is_empty())
        .peekable();

    let dir = constants.dir;
    let container_size = constants.container_size;
    let content_box_inset = constants.content_box_inset;

    let main_axis_is_horizontal = constants.is_row;
    let cross_axis_is_horizontal = !constants.is_row;
    let main_is_rtl = main_axis_is_horizontal && constants.is_rtl();
    let cross_is_rtl = cross_axis_is_horizontal && constants.is_rtl();
    let main_axis_flex_start_reversed = constants.is_reversed() ^ main_is_rtl;
    let cross_axis_flex_start_reversed = constants.wraps_backwards() ^ cross_is_rtl;

    // The static-position area in each axis is the container's content box
    let main_area = Line {
        start: content_box_inset.main_start(dir),
        end: container_size.main(dir) - content_box_inset.main_end(dir),
    };
    let cross_area = Line {
        start: content_box_inset.cross_start(dir),
        end: container_size.cross(dir) - content_box_inset.cross_end(dir),
    };

    for order in 0..tree.child_count(node) {
        let child = tree.get_child_id(node, order);
        let child_style = tree.get_flexbox_child_style(child);
        let position = child_style.position();

        if child_style.box_generation_mode() == BoxGenerationMode::None {
            continue;
        }
        // In-flow item: merge the candidates bubbled out of its subtree
        if !position.is_out_of_flow() {
            drop(child_style);
            if let Some(item) = items.next_if(|item| item.order == order as u32) {
                candidates.append(&mut item.oof_candidates);
            }
            continue;
        }

        let align_self = resolve_normal_alignment(child_style.align_self().unwrap_or(constants.align_items))
            .resolve_self_relative(child_style.direction(), constants.layout_direction, constants.is_column);
        let top_layer = child_style.contain().intersects(crate::flow::style::Contain::TOP_LAYER);
        drop(child_style);

        // Main-axis static position (justify-content).
        //
        // Stretch is an invalid value for justify_content in the flexbox algorithm, so we
        // treat it as if it wasn't set (and thus we default to FlexStart behaviour).
        // Normal has already been resolved to FlexStart.
        //
        // The `safe` overflow-position keyword is intentionally NOT applied here, even when
        // the abs-positioned item would overflow the main axis: Chrome does not apply safe
        // fallback to `justify-content` on absolutely-positioned flex items (only the
        // cross-axis `align-self` does so). Matching the layout authority over a strict
        // spec read keeps gentest fixtures green; reconsider if Chromium changes behavior.
        //
        // `start`/`end` are writing-mode relative (they flip for RTL but not for
        // reversed flex-directions), whereas `flex-start`/`flex-end` and the
        // distributed keywords' fallbacks are flex-relative.
        let main_keyword = constants.justify_content.keyword();
        let main_start_position = match main_keyword {
            AlignContentKeyword::Start => !main_is_rtl,
            AlignContentKeyword::End => main_is_rtl,
            _ => true,
        };
        let main_edge = match (main_keyword, main_axis_flex_start_reversed) {
            (AlignContentKeyword::SpaceBetween, false)
            | (AlignContentKeyword::Normal | AlignContentKeyword::Stretch, false)
            | (AlignContentKeyword::FlexStart, false)
            | (AlignContentKeyword::FlexEnd, true) => AxisStaticEdge::Start,
            (AlignContentKeyword::Start | AlignContentKeyword::End, _) => {
                if main_start_position {
                    AxisStaticEdge::Start
                } else {
                    AxisStaticEdge::End
                }
            }
            (AlignContentKeyword::FlexEnd, false)
            | (AlignContentKeyword::FlexStart, true)
            | (AlignContentKeyword::Normal | AlignContentKeyword::Stretch, true)
            | (AlignContentKeyword::SpaceBetween, true) => AxisStaticEdge::End,
            (AlignContentKeyword::SpaceEvenly, _)
            | (AlignContentKeyword::SpaceAround, _)
            | (AlignContentKeyword::Center, _) => AxisStaticEdge::Center,
        };

        // Cross-axis static position (align-self).
        //
        // `start`/`end` (and `baseline`, whose static-position fallback is `start`, and `last baseline`,
        // whose is `end`) are writing-mode relative: they flip for RTL but not for `wrap-reverse`.
        // `flex-start`/`flex-end` and the `stretch` fallback are flex-relative.
        let cross_edge_for = |keyword: AlignItemsKeyword| {
            let start_position = match keyword {
                AlignItemsKeyword::Start | AlignItemsKeyword::Baseline => !cross_is_rtl,
                AlignItemsKeyword::End | AlignItemsKeyword::LastBaseline => cross_is_rtl,
                _ => true,
            };
            match (keyword, cross_axis_flex_start_reversed) {
                // Stretch alignment does not apply to absolutely positioned items
                // See "Example 3" at https://www.w3.org/TR/css-flexbox-1/#abspos-items
                // Note: Stretch should be FlexStart not Start when we support both
                (
                    AlignItemsKeyword::Start
                    | AlignItemsKeyword::End
                    | AlignItemsKeyword::Baseline
                    | AlignItemsKeyword::LastBaseline,
                    _,
                ) => {
                    if start_position {
                        AxisStaticEdge::Start
                    } else {
                        AxisStaticEdge::End
                    }
                }
                (AlignItemsKeyword::Stretch | AlignItemsKeyword::FlexStart, false)
                | (AlignItemsKeyword::FlexEnd, true) => AxisStaticEdge::Start,
                (AlignItemsKeyword::Stretch | AlignItemsKeyword::FlexStart, true)
                | (AlignItemsKeyword::FlexEnd, false) => AxisStaticEdge::End,
                (AlignItemsKeyword::Center, _) => AxisStaticEdge::Center,
                // Normal is resolved to Stretch, and SelfStart/SelfEnd are resolved to Start/End
                // against the item's own direction where `align_self` is read above.
                (AlignItemsKeyword::Normal | AlignItemsKeyword::SelfStart | AlignItemsKeyword::SelfEnd, _) => {
                    unreachable!()
                }
            }
        };

        let cross = AxisStaticPosition {
            area: cross_area,
            align: AxisStaticAlign {
                keyword: cross_edge_for(align_self.keyword),
                safety: align_self.safety,
                fallback: cross_edge_for(resolve_self_alignment_safety(align_self, true)),
            },
        };
        let main = AxisStaticPosition {
            area: main_area,
            align: AxisStaticAlign::from_keyword(main_edge),
        };

        let static_position = if constants.is_row {
            Point { x: main, y: cross }
        } else {
            Point { x: cross, y: main }
        };
        candidates.push(OofCandidate {
            node: child,
            order: order as u32,
            position,
            top_layer,
            static_position,
        });
    }
}

/// Computes the total space taken up by gaps in an axis given:
///   - The size of each gap
///   - The number of items (children or flex-lines) between which there are gaps
#[inline(always)]
pub(crate) fn sum_axis_gaps(gap: f32, num_items: usize) -> f32 {
    // Gaps only exist between items, so...
    if num_items <= 1 {
        // ...if there are less than 2 items then there are no gaps
        0.0
    } else {
        // ...otherwise there are (num_items - 1) gaps
        gap * (num_items - 1) as f32
    }
}

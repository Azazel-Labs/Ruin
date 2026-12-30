//! Grid lanes layout ("masonry"): tracks in one axis, as a grid has, and items stacked in each of them in the other.
//! <https://drafts.csswg.org/css-grid-3/#grid-lanes-layout>
//!
//! The tracks are sized and aligned by the grid's own code. What's here is which track each item goes into, how far
//! along it, and the room it's aligned in there.

use super::alignment::{Stacked, align_and_position_item, align_tracks};
use super::explicit_grid::explicit_grid_size;
use super::track_sizing::size_tracks_to_items;
use super::*;
use crate::flow::{
    AlignContentKeyword, GenericGridTemplateComponent, GenericRepetition, GridAutoFlow, LayoutPartialTree,
    LengthPercentage, MaxTrackSizingFunction, MinTrackSizingFunction, RepetitionCount,
};

/// The two axes: the one with the tracks, and the one the items stack in.
#[derive(Clone, Copy)]
struct Axes {
    /// The one with the tracks: columns are across.
    tracks: AbstractAxis,
    /// The one the items stack in.
    stack: AbstractAxis,
}

impl Axes {
    /// The tracks are rows where the flow says so (`grid-auto-flow: column`), or only rows have a template.
    fn of(style: &impl GridContainerStyle) -> Axes {
        let columns = style.grid_template_columns().map_or(0, |tracks| tracks.len());
        let rows = style.grid_template_rows().map_or(0, |tracks| tracks.len());
        let flows_down = matches!(style.grid_auto_flow(), GridAutoFlow::Column | GridAutoFlow::ColumnDense);
        let tracks = if flows_down || (rows > 0 && columns == 0) {
            AbstractAxis::Block
        } else {
            AbstractAxis::Inline
        };
        Axes {
            tracks,
            stack: tracks.other(),
        }
    }

    /// What's the tracks' and what's the stacking axis', as columns and rows.
    fn columns_and_rows<T>(self, tracks: T, stack: T) -> (T, T) {
        match self.tracks {
            AbstractAxis::Inline => (tracks, stack),
            AbstractAxis::Block => (stack, tracks),
        }
    }
}

/// Where an item asks to be among the tracks.
#[derive(Clone, Copy, PartialEq)]
struct Asked {
    /// The first of its tracks, counted from the first of all, unless it's for the layout to find.
    start: Option<usize>,
    /// How many it's in.
    span: usize,
}

/// Lays out a grid lanes container and its children.
pub fn compute_grid_lanes_layout<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    inputs: LayoutInput,
) -> LayoutOutput {
    let inputs = if tree.get_grid_container_style(node).aspect_ratio().is_some() {
        crate::flow::compute::in_proportion(tree, node, inputs)
    } else {
        inputs
    };
    let style = tree.get_grid_container_style(node);
    let constants = compute_container_constants(tree, &style, inputs);
    let GridContainerConstants {
        direction,
        padding,
        border,
        padding_border_size,
        min_size,
        max_size,
        outer_node_size,
        scrollbar_gutter,
        content_box_inset,
        available_grid_space,
        ..
    } = constants;
    let compute_size = inputs.run_mode == RunMode::ComputeSize;
    if compute_size {
        if let Size {
            width: Some(width),
            height: Some(height),
        } = outer_node_size
        {
            return LayoutOutput::from_outer_size(Size { width, height });
        }
        if inputs.axis == RequestedAxis::Horizontal
            && let Some(width) = outer_node_size.width
        {
            return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
        }
    }

    let axes = Axes::of(&style);
    let across = axes.tracks;
    let down = axes.stack;
    let dense = style.grid_auto_flow().is_dense();
    let gap_down = style.gap().get(down);
    let tolerance = style.fit_tolerance();

    // The explicit tracks. The stacking axis has none: it's one track as long as what's in it.
    let fits_in = outer_node_size
        .or(max_size)
        .or(min_size)
        .maybe_clamp(min_size, max_size)
        .maybe_max(padding_border_size)
        .maybe_sub(content_box_inset.sum_axes());
    // How much room there is in the axis the items stack in.
    let content = |inner: Size<Option<f32>>| {
        inner.get(down).map_or_else(
            || match (available_grid_space.get(down), down) {
                (AvailableSpace::MinContent, AbstractAxis::Block) => AvailableSpace::MaxContent,
                (room, _) => room,
            },
            AvailableSpace::Definite,
        )
    };
    let (style, as_big_as) = match Repeated::new(&style, across) {
        None => (style, None),
        Some(repeated) => {
            drop(style);
            let sizes = repeated.sizes(tree, node, &constants, axes, content(constants.inner_node_size));
            (tree.get_grid_container_style(node), Some(sizes))
        }
    };
    let (repetitions, template_count) = explicit_grid_size(
        &style,
        fits_in.get(across),
        match outer_node_size.or(max_size).get(across) {
            Some(_) => AutoRepeatStrategy::MaxRepetitionsThatDoNotOverflow,
            None => AutoRepeatStrategy::MinRepetitionsThatDoOverflow,
        },
        as_big_as.as_deref(),
        |val, basis| tree.calc(val, basis),
        across.as_abs_naive(),
    );
    let (column_repetitions, row_repetitions) = axes.columns_and_rows(repetitions, 1);
    let mut name_resolver = NamedLineResolver::new(&style, column_repetitions, row_repetitions);
    let area_count = match across {
        AbstractAxis::Inline => name_resolver.area_column_count(),
        AbstractAxis::Block => name_resolver.area_row_count(),
    };
    let explicit = template_count.max(area_count).min(MAX_GRID_TRACKS);
    let (explicit_columns, explicit_rows) = axes.columns_and_rows(explicit, 1);
    name_resolver.set_explicit_column_count(explicit_columns);
    name_resolver.set_explicit_row_count(explicit_rows);

    let (mut items, placements) = gather_items(
        tree,
        node,
        &name_resolver,
        Size {
            width: explicit_columns,
            height: explicit_rows,
        },
        constants.align_items,
        constants.justify_items,
    );
    // An item is as long as its content in the axis it stacks in; how it's aligned there comes after.
    let alignments: Vec<AlignItems> = items
        .iter_mut()
        .map(|item| {
            let own = match down {
                AbstractAxis::Inline => &mut item.justify_self,
                AbstractAxis::Block => &mut item.align_self,
            };
            core::mem::replace(own, AlignItems::START)
        })
        .collect();

    // How many tracks there are, with those the items add.
    let placements: Vec<ItemPlacement> = placements
        .into_iter()
        .map(|placement| {
            let auto = Line {
                start: crate::flow::style::OriginZeroGridPlacement::Auto,
                end: crate::flow::style::OriginZeroGridPlacement::Auto,
            };
            match across {
                AbstractAxis::Inline => InBothAbsAxis {
                    vertical: auto,
                    ..placement
                },
                AbstractAxis::Block => InBothAbsAxis {
                    horizontal: auto,
                    ..placement
                },
            }
        })
        .collect();
    let (column_counts, row_counts) = compute_grid_size_estimate(explicit_columns, explicit_rows, &placements);
    let (counts, _) = axes.columns_and_rows(column_counts, row_counts);
    let count = counts.len();
    let asked: Vec<Asked> = placements
        .iter()
        .map(|placement| {
            let placement = placement.get(across.as_abs_naive());
            if !placement.is_definite() {
                return Asked {
                    start: None,
                    span: usize::from(placement.indefinite_span()).min(count),
                };
            }
            let lines = placement.resolve_definite_grid_lines();
            let at = |line| counts.oz_line_to_next_track(line).clamp(0, count as i16) as usize;
            let start = at(lines.start).min(count - 1);
            Asked {
                start: Some(start),
                span: at(lines.end).saturating_sub(start).max(1),
            }
        })
        .collect();

    // Which tracks have something in them, for `auto-fit`: those items ask for, and as many of the first as the rest of
    // the items could take.
    let mut occupied = alloc_flags(count);
    let mut unplaced = 0;
    for asked in &asked {
        match asked.start {
            Some(start) => occupied[start..start + asked.span].fill(true),
            None => unplaced += asked.span,
        }
    }
    let unplaced = unplaced.min(count);
    occupied[..unplaced].fill(true);
    let mut tracks = GridTrackVec::new();
    initialize_grid_tracks(
        &mut tracks,
        counts,
        &style,
        across.as_abs_naive(),
        repetitions,
        |track| occupied[track],
    );
    drop(style);
    let collapsed: Vec<bool> = tracks
        .iter()
        .skip(1)
        .step_by(2)
        .map(|track| track.is_collapsed)
        .collect();
    let mut stack = stack_track();

    // The tracks' sizes.
    let mut sizing = Sizing {
        axes,
        constants: &constants,
        asked: &asked,
        collapsed: &collapsed,
        inner: constants.inner_node_size,
        room: content(constants.inner_node_size),
    };
    sizing.size_tracks(tree, &mut tracks, &mut stack, &mut items);
    let container_size = |axis: AbstractAxis, content: f32| {
        outer_node_size
            .get(axis)
            .unwrap_or_else(|| content + content_box_inset.sum_axes().get(axis))
            .maybe_clamp(min_size.get(axis), max_size.get(axis))
            .max(padding_border_size.get(axis))
    };
    let sum = |tracks: &[GridTrack]| tracks.iter().map(|track| track.base_size).sum::<f32>();
    let mut container = Size::ZERO;
    container.set(across, container_size(across, sum(&tracks)));
    if compute_size && inputs.axis == RequestedAxis::Horizontal && across == AbstractAxis::Inline {
        return LayoutOutput::from_outer_size(container);
    }
    let inside = |outer: f32, axis: AbstractAxis| f32_max(0.0, outer - content_box_inset.sum_axes().get(axis));
    if sizing.inner.get(across).is_none() {
        sizing.inner.set(across, Some(inside(container.get(across), across)));
        // Percentages of a size that came from the content are of that size, and so are shares of it.
        let shares = |track: &GridTrack| track.uses_percentage() || track.is_flexible();
        if !compute_size && tracks.iter().any(shares) {
            sizing.size_tracks(tree, &mut tracks, &mut stack, &mut items);
        }
    }
    let align = |axis: AbstractAxis, container: f32, tracks: &mut [GridTrack]| {
        let room = f32_max(container - padding_border_size.get(axis), 0.0);
        let (padding, border, alignment, reversed) = match axis {
            AbstractAxis::Inline => {
                let left = f32_min(scrollbar_gutter.left, room);
                let right = f32_min(scrollbar_gutter.right, room - left);
                (
                    Line {
                        start: padding.left + left,
                        end: padding.right + right,
                    },
                    border.horizontal_components(),
                    constants.justify_content,
                    direction.is_rtl(),
                )
            }
            AbstractAxis::Block => (
                padding.vertical_components(),
                border.vertical_components(),
                constants.align_content,
                false,
            ),
        };
        align_tracks(inside(container, axis), padding, border, tracks, alignment, reversed);
    };
    align(across, container.get(across), &mut tracks);

    // Which track each item goes in, and how far along it.
    let tolerance = tolerance
        .maybe_resolve(sizing.inner.get(across), |val, basis| tree.calc(val, basis))
        .unwrap_or(0.0);
    let place = |tree: &mut Tree, sizing: &Sizing<'_>, items: &mut [GridItem]| {
        let gap = gap_down.resolve_or_zero(sizing.inner.get(down), |val, basis| tree.calc(val, basis));
        let mut lanes = Lanes::new(&collapsed, gap, tolerance);
        for (item, asked) in items.iter_mut().zip(&asked) {
            let start = match asked.start {
                Some(start) => start,
                None => lanes.find(asked.span),
            };
            let area = sizing.lane(&tracks, start, asked.span, direction);
            let size = sizing.length(tree, item, area.end - area.start);
            lanes.put(start, asked, size, dense, |a, b| {
                let wide = |start| {
                    let area = sizing.lane(&tracks, start, asked.span, direction);
                    area.end - area.start
                };
                wide(a) == wide(b)
            });
        }
        lanes
    };
    let mut lanes = place(tree, &sizing, &mut items);
    container.set(down, container_size(down, lanes.length()));
    if compute_size {
        return LayoutOutput::from_outer_size(container);
    }
    let containing = {
        let mut size = Size::NONE;
        // A percentage of a height that comes from the content is no size, as in a block.
        let definite = sizing.inner.get(down);
        let known = inside(container.get(down), down);
        size.set(
            down,
            if down == AbstractAxis::Inline {
                Some(known)
            } else {
                definite
            },
        );
        if definite.is_none() {
            sizing.inner.set(down, size.get(down));
            if gap_down.into_raw().uses_percentage() || down == AbstractAxis::Inline {
                sizing.inner.set(down, Some(known));
                sizing.room = AvailableSpace::Definite(known);
                lanes = place(tree, &sizing, &mut items);
            }
        }
        size
    };
    stack[1].base_size = lanes.length();
    align(down, container.get(down), &mut stack);

    // Baselines line up across items in the same row, now that it's known which are.
    for (item, placed) in items.iter_mut().zip(&lanes.placed) {
        set_tracks(item, across, placed.start, placed.span);
    }
    if across == AbstractAxis::Block {
        sizing.line_up_baselines(tree, &tracks, &mut stack, &mut items);
    }

    // Everything goes in its place, aligned in the room up to the next item.
    let last = match constants_alignment(&constants, down).keyword() {
        AlignContentKeyword::Normal | AlignContentKeyword::Stretch => {
            f32_max(lanes.length(), inside(container.get(down), down))
        }
        _ => lanes.length(),
    };
    let rooms = lanes.rooms(last);
    let turned = down == AbstractAxis::Inline && direction.is_rtl();
    let along = |line: Line<f32>| {
        if turned {
            let end = stack[0].offset;
            Line {
                start: end - line.end,
                end: end - line.start,
            }
        } else {
            let start = stack[1].offset;
            line.map(|at| start + at)
        }
    };
    let container_alignment_styles = InBothAbsAxis {
        horizontal: constants.justify_items,
        vertical: constants.align_items,
    };
    let extent = along(Line { start: 0.0, end: last });
    let mut stacks = Vec::with_capacity(items.len());
    for (index, item) in items.iter_mut().enumerate() {
        let placed = lanes.placed[index];
        let lane = sizing.lane(&tracks, placed.start, placed.span, direction);
        let room = along(Line {
            start: placed.at,
            end: f32_max(rooms[index], placed.at + placed.size),
        });
        let (columns, rows) = axes.columns_and_rows(lane, room);
        let containing = containing.with(across, Some(lane.end - lane.start));
        let aligned = align_and_position_item(
            tree,
            item.node,
            index as u32,
            Rect {
                left: columns.start,
                right: columns.end,
                top: rows.start,
                bottom: rows.end,
            },
            containing,
            Some(Stacked {
                axis: down,
                alignment: alignments[index],
            }),
            container_alignment_styles,
            item.baseline_shim,
            direction,
            &mut item.oof_candidates,
        );
        item.y_position = aligned.y;
        item.height = aligned.height;
        item.baseline = aligned.baseline;
        stacks.push(DetailedStackedItem {
            placed: along(Line {
                start: placed.at,
                end: placed.at + placed.size,
            }),
            aligned: aligned.outer,
        });
    }
    let baseline = if constants.contain.suppresses_baseline() {
        None
    } else {
        first_baseline(across, &items, &lanes)
    };

    let stack_counts = TrackCounts::from_raw(0, 1, 0);
    let stack = Vec::from(stack);
    let tracks = tracks.into_iter().collect::<Vec<_>>();
    let (columns, rows) = axes.columns_and_rows((counts, tracks), (stack_counts, stack));
    let oof_candidates = position_other_children(
        tree,
        node,
        &constants,
        &name_resolver,
        &mut items,
        [(columns.0, &columns.1), (rows.0, &rows.1)],
        container,
    );
    let mut column_names = name_resolver.detailed_line_names(AbsoluteAxis::Horizontal);
    let mut row_names = name_resolver.detailed_line_names(AbsoluteAxis::Vertical);
    let areas = name_resolver.populate_detailed_line_resolvers(&mut row_names, &mut column_names);
    tree.set_detailed_grid_info(
        node,
        DetailedGridInfo {
            rows: DetailedGridTracksInfo::from_grid_tracks_and_track_count(rows.0, rows.1, row_names),
            columns: DetailedGridTracksInfo::from_grid_tracks_and_track_count(columns.0, columns.1, column_names),
            items: items.iter().map(DetailedGridItemsInfo::from_grid_item).collect(),
            stacks: Some(Box::new(DetailedStacks {
                axis: down,
                gap: lanes.gap,
                extent,
                items: stacks,
            })),
            areas,
        },
    );
    let mut output = LayoutOutput::from_sizes_and_baselines(container, Baselines::from_first(baseline));
    let inset = border + scrollbar_gutter;
    output.oof_candidates = oof_candidates;
    output.oof_positioning_area = Some(OofPositioningArea {
        size: container - inset.sum_axes(),
        offset: Point {
            x: inset.left,
            y: inset.top,
        },
    });
    output
}

/// The tracks a template repeats as often as they fit, where some are sized to their content alone.
struct Repeated {
    /// How many of the template's tracks come before them.
    before: usize,
    /// How many there are.
    count: usize,
    /// How many of the template's tracks come after them.
    after: usize,
}

impl Repeated {
    /// Those of a container's template in `axis`.
    fn new(style: &impl GridContainerStyle, axis: AbstractAxis) -> Option<Self> {
        let template = match axis {
            AbstractAxis::Inline => style.grid_template_columns(),
            AbstractAxis::Block => style.grid_template_rows(),
        }?;
        let (mut before, mut count, mut after) = (0, None, 0);
        for component in template {
            let tracks = match component {
                GenericGridTemplateComponent::Single(_) => 1,
                GenericGridTemplateComponent::Repeat(repeat) => match repeat.count() {
                    RepetitionCount::Count(times) => usize::from(times) * usize::from(repeat.track_count()),
                    RepetitionCount::AutoFit | RepetitionCount::AutoFill => {
                        if repeat.tracks().all(|track| track.has_fixed_component()) {
                            return None;
                        }
                        count = Some(usize::from(repeat.track_count()));
                        continue;
                    }
                },
            };
            *(if count.is_some() { &mut after } else { &mut before }) += tracks;
        }
        count.map(|count| Self { before, count, after })
    }

    /// How big each would be, so that it's known how often they fit: each item could be in any track of the template,
    /// whatever it asks for, as which that is depends on how many there are.
    fn sizes<Tree: LayoutGridContainer>(
        &self,
        tree: &mut Tree,
        node: NodeId,
        constants: &GridContainerConstants,
        axes: Axes,
        room: AvailableSpace,
    ) -> Vec<f32> {
        let axis = axes.tracks.as_abs_naive();
        let style = tree.get_grid_container_style(node);
        let name_resolver = NamedLineResolver::new(&style, 1, 1);
        let (mut items, placements) = gather_items(
            tree,
            node,
            &name_resolver,
            Size { width: 1, height: 1 },
            constants.align_items,
            constants.justify_items,
        );
        let spans = || {
            placements.iter().map(|placement| {
                let placement = placement.get(axis);
                if placement.is_definite() {
                    let lines = placement.resolve_definite_grid_lines();
                    usize::from(lines.end.0.saturating_sub(lines.start.0).max(1) as u16)
                } else {
                    usize::from(placement.indefinite_span())
                }
            })
        };
        // Often enough for the longest of them to start in any.
        let times = match spans().max().unwrap_or(1) {
            0 | 1 => 1,
            longest => 2 + (longest - 2) / self.count,
        };
        let limit = usize::from(MAX_GRID_TRACKS);
        let times = times
            .min(limit.saturating_sub(self.before + self.after) / self.count)
            .max(1);
        let count = (self.before + times * self.count + self.after).min(limit);
        let asked: Vec<Asked> = spans()
            .map(|span| Asked {
                start: None,
                span: span.min(count),
            })
            .collect();
        let mut tracks = Vec::new();
        initialize_grid_tracks(
            &mut tracks,
            TrackCounts::from_raw(0, count as u16, 0),
            &style,
            axis,
            times as u16,
            |_| true,
        );
        drop(style);
        let sizing = Sizing {
            axes,
            constants,
            asked: &asked,
            collapsed: &alloc_flags(count),
            inner: constants.inner_node_size,
            room,
        };
        sizing.fit_tracks(tree, &mut tracks, &mut stack_track(), &mut items, false);
        let mut sizes: Vec<f32> = core::iter::repeat_n(0.0, self.count).collect();
        let repeated = tracks
            .iter()
            .skip(1)
            .step_by(2)
            .skip(self.before)
            .take(times * self.count);
        for (index, track) in repeated.enumerate() {
            let limit = track.fit_content_limited_growth_limit();
            let big = if limit.is_finite() {
                f32_max(limit, track.base_size)
            } else {
                track.base_size
            };
            let size = &mut sizes[index % self.count];
            *size = f32_max(*size, big);
        }
        sizes
    }
}

/// The one track of the axis the items stack in.
fn stack_track() -> [GridTrack; 3] {
    [
        GridTrack::gutter(LengthPercentage::length(0.0)),
        GridTrack::new(MinTrackSizingFunction::auto(), MaxTrackSizingFunction::auto()),
        GridTrack::gutter(LengthPercentage::length(0.0)),
    ]
}

/// As many flags as there are tracks, none of them up.
fn alloc_flags(count: usize) -> Vec<bool> {
    core::iter::repeat_n(false, count).collect()
}

/// How the content as a whole is aligned in `axis`.
fn constants_alignment(constants: &GridContainerConstants, axis: AbstractAxis) -> AlignContent {
    match axis {
        AbstractAxis::Inline => constants.justify_content,
        AbstractAxis::Block => constants.align_content,
    }
}

/// Puts `item` in `span` tracks from `start`, and in the one track of the axis it stacks in.
fn set_tracks(item: &mut GridItem, across: AbstractAxis, start: usize, span: usize) {
    let lines = |start: usize, span: usize| Line {
        start: OriginZeroLine(start as i16),
        end: OriginZeroLine((start + span) as i16),
    };
    let indexes = |start: usize, span: usize| Line {
        start: 2 * start as u16,
        end: 2 * (start + span) as u16,
    };
    let [column, row] = match across {
        AbstractAxis::Inline => [(start, span), (0, 1)],
        AbstractAxis::Block => [(0, 1), (start, span)],
    };
    item.column = lines(column.0, column.1);
    item.column_indexes = indexes(column.0, column.1);
    item.row = lines(row.0, row.1);
    item.row_indexes = indexes(row.0, row.1);
}

/// What sizes the tracks, and the items along them.
struct Sizing<'a> {
    /// Which way the tracks go.
    axes: Axes,
    /// The container's own.
    constants: &'a GridContainerConstants,
    /// Where each item asks to be.
    asked: &'a [Asked],
    /// The tracks that `auto-fit` leaves out.
    collapsed: &'a [bool],
    /// The container's content box, as far as it's known.
    inner: Size<Option<f32>>,
    /// The room there is in the axis the items stack in.
    room: AvailableSpace,
}

impl Sizing<'_> {
    /// The room an item in `span` tracks from `start` has across them.
    fn lane(&self, tracks: &[GridTrack], start: usize, span: usize, direction: Direction) -> Line<f32> {
        let (first, end) = (2 * start, 2 * (start + span));
        if self.axes.tracks == AbstractAxis::Inline && direction.is_rtl() {
            Line {
                start: tracks[end - 1].offset,
                end: tracks[first].offset,
            }
        } else {
            Line {
                start: tracks[first + 1].offset,
                end: tracks[end].offset,
            }
        }
    }

    /// How long `item` is in the axis it stacks in, with its margins, in tracks `across` wide: less than nothing where
    /// they're negative enough.
    fn length(&self, tree: &mut impl LayoutPartialTree, item: &mut GridItem, across: f32) -> f32 {
        let area = self.inner.with(self.axes.tracks, Some(across));
        let margin = item
            .margin
            .resolve_or_zero(area.width, |val, basis| tree.calc(val, basis))
            .sum_axes();
        self.contribution(tree, item, self.axes.stack, area, self.room) + margin.get(self.axes.stack)
    }

    /// How big `item` is in `axis` with `room` in the axis it stacks in, without its margins.
    fn contribution(
        &self,
        tree: &mut impl LayoutPartialTree,
        item: &mut GridItem,
        axis: AbstractAxis,
        area: Size<Option<f32>>,
        room: AvailableSpace,
    ) -> f32 {
        let down = self.axes.stack;
        match room {
            AvailableSpace::Definite(room) => {
                item.max_content_contribution(axis, tree, area, area.with(down, Some(room)))
            }
            AvailableSpace::MaxContent => item.max_content_contribution(axis, tree, area, area.with(down, None)),
            AvailableSpace::MinContent => item.min_content_contribution(axis, tree, area, area.with(down, None)),
        }
    }

    /// Sizes the tracks to their items: an item goes by the tracks it asks for, and one that asks for none by all it
    /// could be in.
    fn size_tracks(
        &self,
        tree: &mut impl LayoutPartialTree,
        tracks: &mut [GridTrack],
        stack: &mut [GridTrack; 3],
        items: &mut [GridItem],
    ) {
        self.fit_tracks(tree, tracks, stack, items, true);
    }

    /// [`Sizing::size_tracks`], or without giving out room their items don't need (`fill`).
    fn fit_tracks(
        &self,
        tree: &mut impl LayoutPartialTree,
        tracks: &mut [GridTrack],
        stack: &mut [GridTrack; 3],
        items: &mut [GridItem],
        fill: bool,
    ) {
        let across = self.axes.tracks;
        stack[1].base_size = self.inner.get(self.axes.stack).unwrap_or(0.0);
        let definite = self.inner.get(across).is_some();
        // Whether any item's size tells on a track's.
        let matters = tracks.iter().any(|track| {
            track.has_intrinsic_sizing_function() || (!definite && (track.is_flexible() || track.uses_percentage()))
        });
        let mut groups = if matters {
            self.groups(tree, tracks, stack, items)
        } else {
            Vec::new()
        };
        let constants = self.constants;
        let (columns, rows) = self.axes.columns_and_rows(&*tracks, &stack[..]);
        determine_if_item_crosses_flexible_or_intrinsic_tracks(&mut groups, columns, rows);
        if !fill {
            size_tracks_to_items(
                tree,
                across,
                self.inner.get(across).or(constants.inner_min_size.get(across)),
                constants.available_grid_space.get(across),
                self.inner,
                tracks,
                stack,
                &mut groups,
                |track, _, _| Some(track.base_size),
            );
            return;
        }
        track_sizing_algorithm(
            tree,
            across,
            constants.inner_min_size.get(across),
            constants.inner_max_size.get(across),
            constants_alignment(constants, across),
            constants_alignment(constants, self.axes.stack),
            constants.available_grid_space,
            self.inner,
            tracks,
            stack,
            &mut groups,
            |track, _, _| Some(track.base_size),
        );
    }

    /// The items as the tracks' sizes go by them: one for all that would ask the same tracks for room, as big as the
    /// biggest of them.
    fn groups(
        &self,
        tree: &mut impl LayoutPartialTree,
        tracks: &[GridTrack],
        stack: &mut [GridTrack; 3],
        items: &mut [GridItem],
    ) -> Vec<GridItem> {
        let across = self.axes.tracks;
        let count = self.collapsed.len();
        let alike = tracks.iter().skip(1).step_by(2).all(|track| {
            track.min_track_sizing_function == tracks[1].min_track_sizing_function
                && track.max_track_sizing_function == tracks[1].max_track_sizing_function
        });
        for (item, asked) in items.iter_mut().zip(self.asked) {
            set_tracks(item, across, asked.start.unwrap_or(0), asked.span);
            item.baseline_shim = 0.0;
            item.known_dimensions_cache = None;
            if asked.start.is_none() {
                // Those that could be in any row line up with each other, and not with those that ask for one.
                item.row.start = OriginZeroLine(if across == AbstractAxis::Block { i16::MIN } else { 0 });
            }
        }
        if across == AbstractAxis::Block {
            self.line_up_baselines(tree, tracks, stack, items);
        }

        /// The groups of one kind of item: `len` of them from `first`, one for each of `starts`.
        struct Kind {
            asked: Asked,
            scrolls: bool,
            groups: Range<usize>,
        }
        let mut kinds: Vec<Kind> = Vec::new();
        let mut groups: Vec<GridItem> = Vec::new();
        let mut starts: Vec<usize> = Vec::new();
        for (item, &asked) in items.iter_mut().zip(self.asked) {
            let area = self.inner.with(across, None);
            let margin = item.margins_axis_sums_with_baseline_shims(area.width, tree).get(across);
            let (least, most) = match across {
                AbstractAxis::Inline => (
                    item.min_content_contribution(across, tree, area, area),
                    item.max_content_contribution(across, tree, area, area),
                ),
                AbstractAxis::Block => {
                    let height = self.contribution(tree, item, across, area, self.room);
                    (height, height)
                }
            };
            item.min_content_contribution_cache.set(across, Some(least));
            let scrolls = item.overflow.get(across).is_scroll_container();
            let kind = kinds
                .iter()
                .position(|kind| kind.asked == asked && kind.scrolls == scrolls)
                .unwrap_or_else(|| {
                    let first = groups.len();
                    for start in self.starts(asked, count) {
                        let mut group = item.standing_for_others(area);
                        set_tracks(&mut group, across, start, asked.span);
                        groups.push(group);
                    }
                    kinds.push(Kind {
                        asked,
                        scrolls,
                        groups: first..groups.len(),
                    });
                    kinds.len() - 1
                });
            starts.clear();
            starts.extend(self.starts(asked, count));
            let mut minimum = None;
            for (group, &start) in groups[kinds[kind].groups.clone()].iter_mut().zip(&starts) {
                let minimum = match minimum {
                    Some(minimum) if alike => minimum,
                    _ => {
                        set_tracks(item, across, start, asked.span);
                        *minimum.insert(item.minimum_contribution(tree, across, tracks, area, self.inner))
                    }
                };
                let raise = |most: &mut Size<Option<f32>>, size: f32| {
                    let size = size + margin;
                    most.set(across, Some(most.get(across).map_or(size, |most| f32_max(most, size))));
                };
                raise(&mut group.min_content_contribution_cache, least);
                raise(&mut group.max_content_contribution_cache, most);
                raise(&mut group.minimum_contribution_cache, minimum);
            }
        }
        groups
    }

    /// The tracks an item could start in.
    fn starts(&self, asked: Asked, count: usize) -> impl Iterator<Item = usize> {
        let range = match asked.start {
            Some(start) => start..start + 1,
            None => 0..(count + 1).saturating_sub(asked.span),
        };
        let placed = asked.start.is_some();
        range.filter(move |&start| placed || !self.collapsed[start..start + asked.span].contains(&true))
    }

    /// Lines up the baselines of the items that start in the same row.
    fn line_up_baselines(
        &self,
        tree: &mut impl LayoutPartialTree,
        rows: &[GridTrack],
        columns: &mut [GridTrack; 3],
        items: &mut [GridItem],
    ) {
        for item in items.iter_mut() {
            item.baseline_shim = 0.0;
            item.known_dimensions_cache = None;
        }
        if !items.iter().any(|item| item.participates_in_baseline_alignment()) {
            return;
        }
        let width = core::mem::replace(
            &mut columns[1].base_size,
            match self.room {
                AvailableSpace::Definite(room) => room,
                _ => f32::INFINITY,
            },
        );
        resolve_item_baselines(tree, self.constants.justify_content, columns, rows, items, self.inner);
        columns[1].base_size = width;
    }
}

/// An item's place.
#[derive(Clone, Copy)]
struct Placed {
    /// The first of its tracks.
    start: usize,
    /// How many it's in.
    span: usize,
    /// Where it starts in the axis it stacks in.
    at: f32,
    /// How long it is there, with its margins.
    size: f32,
}

/// The tracks as items are put in them.
struct Lanes<'a> {
    /// The tracks that `auto-fit` leaves out.
    collapsed: &'a [bool],
    /// The room between an item and the next.
    gap: f32,
    /// How much further along than the emptiest a track can be and still be as good.
    tolerance: f32,
    /// How far along each track the next item goes.
    next: Vec<f32>,
    /// The room left behind in each track, as the next items skipped it.
    skipped: Vec<Vec<Line<f32>>>,
    /// The track that comes after the last item's that asked for none.
    cursor: usize,
    /// Where each item went, in the order they were put in.
    placed: Vec<Placed>,
}

impl<'a> Lanes<'a> {
    /// Empty tracks, one for each of `collapsed`.
    fn new(collapsed: &'a [bool], gap: f32, tolerance: f32) -> Lanes<'a> {
        Lanes {
            collapsed,
            gap,
            tolerance,
            next: core::iter::repeat_n(0.0, collapsed.len()).collect(),
            skipped: core::iter::repeat_with(Vec::new).take(collapsed.len()).collect(),
            cursor: 0,
            placed: Vec::new(),
        }
    }

    /// How long the longest of them is.
    fn length(&self) -> f32 {
        self.placed
            .iter()
            .fold(0.0, |length, placed| f32_max(length, placed.at + placed.size))
    }

    /// Where an item in `span` tracks from `start` would go.
    fn at(&self, start: usize, span: usize) -> f32 {
        self.next[start..start + span]
            .iter()
            .fold(0.0, |most, &next| f32_max(most, next))
    }

    /// The tracks an item that spans `span` could start in.
    fn starts(&self, span: usize) -> impl Iterator<Item = usize> {
        (0..(self.next.len() + 1).saturating_sub(span))
            .filter(move |&start| !self.collapsed[start..start + span].contains(&true))
    }

    /// The first of the tracks for an item that spans `span`: the emptiest, or one close enough to it that comes after
    /// the last item's.
    fn find(&self, span: usize) -> usize {
        let least = self
            .starts(span)
            .fold(f32::INFINITY, |least, start| f32_min(least, self.at(start, span)));
        let close = |&start: &usize| self.at(start, span) <= least + self.tolerance;
        self.starts(span)
            .filter(close)
            .find(|&start| start >= self.cursor)
            .or_else(|| self.starts(span).find(close))
            .unwrap_or(0)
    }

    /// Puts an item `size` long in the tracks from `start`, or, if `dense`, in the first room left behind that it fits
    /// in: in the tracks it asks for, or in any that are as wide by `as_wide`.
    fn put(&mut self, start: usize, asked: &Asked, size: f32, dense: bool, as_wide: impl Fn(usize, usize) -> bool) {
        let span = asked.span;
        let at = self.at(start, span);
        // The room an item takes of what was left behind, with the gap after it: one shorter than nothing takes some of
        // the gap away.
        let taken = f32_max(size + self.gap, 0.0);
        let size = f32_max(size, 0.0);
        if dense && let Some((start, at)) = self.left_behind(start, at, asked, taken, as_wide) {
            for track in start..start + span {
                self.take(track, at, taken);
            }
            self.placed.push(Placed { start, span, at, size });
            return;
        }
        for track in start..start + span {
            if self.next[track] < at {
                self.skipped[track].push(Line {
                    start: self.next[track],
                    end: at,
                });
            }
            self.next[track] = at + size + self.gap;
        }
        if asked.start.is_none() {
            self.cursor = start + span;
        }
        self.placed.push(Placed { start, span, at, size });
    }

    /// The first room left behind, before `at`, or as far along in an earlier track than `start`, that an
    /// item fits in that takes `taken` of it.
    fn left_behind(
        &self,
        start: usize,
        at: f32,
        asked: &Asked,
        taken: f32,
        as_wide: impl Fn(usize, usize) -> bool,
    ) -> Option<(usize, f32)> {
        let span = asked.span;
        let fits = |track: usize, from: f32| {
            from >= self.next[track]
                || self.skipped[track]
                    .iter()
                    .any(|room| room.start <= from && from + taken <= room.end + SLACK)
        };
        let first = |start: usize| {
            let tracks = start..start + span;
            tracks
                .clone()
                .flat_map(|track| {
                    let rooms = self.skipped[track].iter().map(|room| room.start);
                    rooms.chain(core::iter::once(self.next[track]))
                })
                .filter(|&from| {
                    // Past all that's in its tracks is no room left behind: it could have gone there anyway.
                    let behind = from < self.at(start, span);
                    from <= at && behind && tracks.clone().all(|track| fits(track, from))
                })
                .fold(f32::INFINITY, f32_min)
        };
        if asked.start.is_some() {
            let from = first(start);
            return (from < at).then_some((start, from));
        }
        let found: Vec<(usize, f32)> = self
            .starts(span)
            .filter(|&other| as_wide(start, other))
            .map(|start| (start, first(start)))
            .filter(|&(other, from)| from < at || (from == at && other < start))
            .collect();
        let least = found
            .iter()
            .fold(f32::INFINITY, |least, &(_, from)| f32_min(least, from));
        found.into_iter().find(|&(_, from)| from <= least + self.tolerance)
    }

    /// Takes `taken` of the room from `at` on out of what was left behind in `track`.
    fn take(&mut self, track: usize, at: f32, taken: f32) {
        let end = at + taken;
        let next = self.next[track];
        if at >= next {
            if at > next {
                self.skipped[track].push(Line { start: next, end: at });
            }
            self.next[track] = end;
            return;
        }
        let rooms = &mut self.skipped[track];
        let Some(index) = rooms
            .iter()
            .position(|room| room.start <= at && end <= room.end + SLACK)
        else {
            return;
        };
        let room = rooms.remove(index);
        if end < room.end {
            rooms.insert(
                index,
                Line {
                    start: end,
                    end: room.end,
                },
            );
        }
        if room.start < at {
            rooms.insert(
                index,
                Line {
                    start: room.start,
                    end: at,
                },
            );
        }
    }

    /// How far each item can reach: to the gap before the next one in any of its tracks, or to `last` after which
    /// there's none.
    fn rooms(&self, last: f32) -> Vec<f32> {
        let mut rooms: Vec<f32> = core::iter::repeat_n(last, self.placed.len()).collect();
        let mut tracks: Vec<Vec<usize>> = core::iter::repeat_with(Vec::new).take(self.next.len()).collect();
        for (index, placed) in self.placed.iter().enumerate() {
            for track in &mut tracks[placed.start..placed.start + placed.span] {
                track.push(index);
            }
        }
        for track in &mut tracks {
            // Only an item put in room left behind is out of order.
            track.sort_by(|&a, &b| self.placed[a].at.total_cmp(&self.placed[b].at));
            for pair in track.windows(2) {
                let before = self.placed[pair[1]].at - self.gap;
                rooms[pair[0]] = f32_min(rooms[pair[0]], before);
            }
        }
        rooms
    }
}

/// How much too long for a room an item can be and still go in it, as lengths that add up aren't exact.
const SLACK: f32 = 0.001;

/// Where the container's first line is: in its first row, or, with columns, the highest of the first in each.
fn first_baseline(across: AbstractAxis, items: &[GridItem], lanes: &Lanes<'_>) -> Option<f32> {
    let of = |item: &GridItem| item.y_position + item.baseline.unwrap_or(item.height);
    if across == AbstractAxis::Block {
        let first = items.iter().map(|item| item.row_indexes.start).min()?;
        let mut in_first = items.iter().filter(|item| item.row_indexes.start == first);
        let any = in_first.clone().next()?;
        let lined_up = in_first.find(|item| item.participates_in_baseline_alignment());
        return Some(of(lined_up.unwrap_or(any)));
    }
    let mut firsts: Vec<Option<usize>> = core::iter::repeat_n(None, lanes.next.len()).collect();
    for (index, placed) in lanes.placed.iter().enumerate() {
        for first in &mut firsts[placed.start..placed.start + placed.span] {
            if first.is_none_or(|first| placed.at < lanes.placed[first].at) {
                *first = Some(index);
            }
        }
    }
    firsts
        .into_iter()
        .flatten()
        .map(|index| of(&items[index]))
        .reduce(f32_min)
}

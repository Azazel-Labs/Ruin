//! Grid lanes layout ("masonry"): tracks in one axis, as a grid has, and items stacked in each of them in the other.
//! <https://drafts.csswg.org/css-grid-3/#grid-lanes-layout>
//!
//! The tracks are sized and aligned by the grid's own code. What's here is which track each item goes into, how far
//! along it, and the room it's aligned in there.

use super::alignment::{Stacked, align_and_position_item, align_tracks};
use super::explicit_grid::explicit_grid_size;
use super::subgrid::not_baseline;
use super::track_sizing::size_tracks_to_items;
use super::*;
use crate::flow::{
    AlignContentKeyword, GenericGridTemplateComponent, GenericRepetition, LayoutPartialTree, LengthPercentage,
    MaxTrackSizingFunction, MinTrackSizingFunction, RepetitionCount,
};

/// The two axes: the one with the tracks, and the one the items stack in.
#[derive(Clone, Copy)]
struct Axes {
    /// The one with the tracks: columns are across.
    tracks: AbstractAxis,
    /// The one the items stack in.
    stack: AbstractAxis,
    /// Whether they stack from its end.
    fill_reverse: bool,
    /// Whether the last track is taken first.
    track_reverse: bool,
}

impl Axes {
    /// Those of a container.
    fn of(style: &impl GridContainerStyle) -> Axes {
        let tracks = match style.lanes_axis() {
            AbsoluteAxis::Horizontal => AbstractAxis::Inline,
            AbsoluteAxis::Vertical => AbstractAxis::Block,
        };
        let direction = style.lanes_direction();
        Axes {
            tracks,
            stack: tracks.other(),
            fill_reverse: direction.fill_reverse(),
            track_reverse: direction.track_reverse(),
        }
    }

    /// What's the tracks' and what's the stacking axis', as columns and rows.
    fn columns_and_rows<T>(self, tracks: T, stack: T) -> (T, T) {
        match self.tracks {
            AbstractAxis::Inline => (tracks, stack),
            AbstractAxis::Block => (stack, tracks),
        }
    }

    /// How `axis` is aligned if it's to be by `alignment`, and laid out from its end if it's the one the items stack in and
    /// they do so from there: `start` is where it was, and `flex-start` where the first item is, as is `normal` if the
    /// tracks don't fit.
    fn content_alignment(self, axis: AbstractAxis, alignment: AlignContent, fits: bool) -> AlignContent {
        use AlignContentKeyword::{End, FlexEnd, FlexStart, Normal, Start, Stretch};
        let keyword = match alignment.keyword {
            Start if axis == self.stack && self.fill_reverse => End,
            End if axis == self.stack && self.fill_reverse => Start,
            Normal | Stretch if axis == self.stack && self.fill_reverse => FlexStart,
            Normal | Stretch if axis == self.tracks && self.track_reverse && !fits => End,
            FlexStart if axis == self.tracks && self.track_reverse => End,
            FlexEnd if axis == self.tracks && self.track_reverse => Start,
            keyword => keyword,
        };
        AlignContent { keyword, ..alignment }
    }
}

/// Where an item asks to be among the tracks.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Asked {
    /// The first of its tracks, counted from the first of all, unless it's for the layout to find.
    pub start: Option<usize>,
    /// How many it's in.
    pub span: usize,
    /// If the layout has yet to find them and it's an item of a subgrid, how many of the subgrid's come before it.
    pub offset: usize,
    /// How many tracks the layout has to find: the subgrid's, or its own.
    pub needs: usize,
    /// Whether any tracks count as those it could be in, though it's an item of a subgrid with a place in that.
    pub anywhere: bool,
}

impl Asked {
    /// Where an item asks to be that spans `span` tracks, from `start` on if it says so.
    fn new(start: Option<usize>, span: usize) -> Self {
        Asked {
            start,
            span,
            offset: 0,
            needs: span,
            anywhere: false,
        }
    }

    /// Where an item asks to be that's in a subgrid which asks for this, and is between `lines` when that's in the tracks it
    /// asks for, or the first.
    pub fn inside(self, lines: Line<u16>) -> Self {
        let start = lines.start as usize / 2;
        let span = (lines.end - lines.start) as usize / 2;
        match self.start {
            Some(_) => Asked::new(Some(start), span),
            None => Asked {
                start: None,
                span,
                offset: start,
                needs: self.span,
                anywhere: false,
            },
        }
    }

    /// The first tracks it could be in, of as many as there are flags in `collapsed`, which says which are left out.
    fn starts(self, collapsed: &[bool]) -> impl Iterator<Item = usize> {
        let (needs, offset) = if self.anywhere {
            (self.span, 0)
        } else {
            (self.needs, self.offset)
        };
        let range = match self.start {
            Some(start) => start..start + 1,
            None => 0..(collapsed.len() + 1).saturating_sub(needs),
        };
        range
            .filter(move |&start| self.start.is_some() || !collapsed[start..start + needs].contains(&true))
            .map(move |start| start + offset)
    }
}

/// A container's items, and its tracks before they're sized.
struct Gathered<S: CheapCloneStr> {
    /// What its lines are called.
    names: NamedLineResolver<S>,
    /// Its items. Each is as long as its content where they stack.
    items: Vec<GridItem>,
    /// How each is aligned there.
    alignments: Vec<AlignItems>,
    /// Where each asks to be.
    asked: Vec<Asked>,
    /// How many tracks there are.
    counts: TrackCounts,
    /// The tracks.
    tracks: GridTrackVec<GridTrack>,
}

/// Finds a container's items and makes its tracks: those of the grid it's a subgrid of, if it is.
fn gather<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    constants: &GridContainerConstants,
    axes: Axes,
    inherited: Option<&InheritedTracks<Tree::CustomIdent>>,
) -> Gathered<Tree::CustomIdent> {
    let across = axes.tracks;
    let down = axes.stack;
    let given = inherited.and_then(|inherited| inherited.axis(across));
    take_back_tracks(tree, node, across);
    let GridContainerConstants {
        outer_node_size,
        max_size,
        min_size,
        ..
    } = *constants;
    let fits_in = outer_node_size
        .or(max_size)
        .or(min_size)
        .maybe_clamp(min_size, max_size)
        .maybe_max(constants.padding_border_size)
        .maybe_sub(constants.content_box_inset.sum_axes());
    // The explicit tracks. The stacking axis has none: it's one track as long as what's in it.
    let repeated = Repeated::new(&tree.get_grid_container_style(node), across);
    let as_big_as = repeated.map(|repeated| {
        let room = constants.room(down, constants.inner_node_size);
        repeated.sizes(tree, node, constants, axes, room)
    });
    let style = tree.get_grid_container_style(node);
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
    let mut names = NamedLineResolver::new(&style, column_repetitions, row_repetitions);
    if let (Some(given), Some(own)) = (given, style.subgrid_lines(across.as_abs_naive())) {
        let axis = match across {
            AbstractAxis::Inline => GridAreaAxis::Column,
            AbstractAxis::Block => GridAreaAxis::Row,
        };
        names.name_subgrid(axis, own.lines(given.names.len()), &given.names);
    }
    let area_count = match across {
        AbstractAxis::Inline => names.area_column_count(),
        AbstractAxis::Block => names.area_row_count(),
    };
    let explicit = match given {
        Some(given) => given.count(),
        None => template_count.max(area_count).min(MAX_GRID_TRACKS),
    };
    let (explicit_columns, explicit_rows) = axes.columns_and_rows(explicit, 1);
    names.set_explicit_column_count(explicit_columns);
    names.set_explicit_row_count(explicit_rows);

    let (mut items, placements) = gather_items(
        tree,
        node,
        &names,
        Size {
            width: explicit_columns,
            height: explicit_rows,
        },
        constants.align_items,
        constants.justify_items,
        // Where they stack there are no tracks to have.
        Size {
            width: across == AbstractAxis::Inline,
            height: across == AbstractAxis::Block,
        },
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
        .map(|mut placement| {
            let auto = Line {
                start: crate::flow::style::OriginZeroGridPlacement::Auto,
                end: crate::flow::style::OriginZeroGridPlacement::Auto,
            };
            let (tracks, stack) = match across {
                AbstractAxis::Inline => (&mut placement.horizontal, &mut placement.vertical),
                AbstractAxis::Block => (&mut placement.vertical, &mut placement.horizontal),
            };
            *stack = auto;
            if let Some(given) = given {
                given.keep_placement(tracks);
            }
            placement
        })
        .collect();
    let counts = match given {
        Some(given) => TrackCounts::from_raw(0, given.count(), 0),
        None => {
            let (columns, rows) = compute_grid_size_estimate(explicit_columns, explicit_rows, &placements);
            axes.columns_and_rows(columns, rows).0
        }
    };
    let count = counts.len();
    let asked: Vec<Asked> = placements
        .iter()
        .map(|placement| {
            let placement = placement.get(across.as_abs_naive());
            if !placement.is_definite() {
                return Asked::new(None, usize::from(placement.indefinite_span()).min(count));
            }
            let lines = placement.resolve_definite_grid_lines();
            let at = |line| counts.oz_line_to_next_track(line).clamp(0, count as i16) as usize;
            let start = at(lines.start).min(count - 1);
            Asked::new(Some(start), at(lines.end).saturating_sub(start).max(1))
        })
        .collect();
    for (item, asked) in items.iter_mut().zip(&asked) {
        set_tracks(item, across, asked.start.unwrap_or(0), asked.span);
    }

    let mut tracks = GridTrackVec::new();
    if let Some(given) = given {
        let gap = used_gap(tree, node, inherited, constants.inner_node_size).get(across);
        let reversed = across == AbstractAxis::Inline && constants.direction.is_rtl();
        given.make_tracks(&mut tracks, gap, reversed);
    } else {
        // Which tracks have something in them, for `auto-fit`: those items ask for, and as many of the first as the rest
        // of the items could take.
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
        initialize_grid_tracks(
            &mut tracks,
            counts,
            &style,
            across.as_abs_naive(),
            repetitions,
            |track| occupied[track],
        );
    }
    Gathered {
        names,
        items,
        alignments,
        asked,
        counts,
        tracks,
    }
}

impl GridContainerConstants {
    /// The padding, with the room for scrollbars, and the border of a box that's `container` long in `axis`.
    fn insets(&self, axis: AbstractAxis, container: f32) -> [Line<f32>; 2] {
        let mut padding = match axis {
            AbstractAxis::Inline => self.padding.horizontal_components(),
            AbstractAxis::Block => self.padding.vertical_components(),
        };
        if axis == AbstractAxis::Block {
            return [padding, self.border.vertical_components()];
        }
        let room = f32_max(container - self.padding_border_size.width, 0.0);
        let left = f32_min(self.scrollbar_gutter.left, room);
        padding.start += left;
        padding.end += f32_min(self.scrollbar_gutter.right, room - left);
        [padding, self.border.horizontal_components()]
    }

    /// How much room there is in the axis the items stack in, `down`. `inner` is the content box, as far as it's known.
    fn room(&self, down: AbstractAxis, inner: Size<Option<f32>>) -> AvailableSpace {
        inner.get(down).map_or_else(
            || match (self.available_grid_space.get(down), down) {
                (AvailableSpace::MinContent, AbstractAxis::Block) => AvailableSpace::MaxContent,
                (room, _) => room,
            },
            AvailableSpace::Definite,
        )
    }
}

/// How many places all items of a subgrid can have together, of those they could go in. No page gets near; past it, they count
/// in the first ones alone.
const MOST_PLACES: usize = 1 << 16;

/// The items of a container that's a subgrid, for the grid whose tracks it has: each in every track it could go in.
pub(super) fn items_for<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    constants: &GridContainerConstants,
    inherited: Option<&InheritedTracks<Tree::CustomIdent>>,
) -> Vec<GridItem> {
    let axes = Axes::of(&tree.get_grid_container_style(node));
    let across = axes.tracks;
    let Gathered {
        names,
        mut items,
        mut asked,
        counts,
        ..
    } = gather(tree, node, constants, axes, inherited);
    let area = constants.inner_node_size.with(across, None);
    let room = constants.room(axes.stack, constants.inner_node_size);
    if across == AbstractAxis::Block {
        // How wide an item is says how tall.
        for item in &mut items {
            let width = area.width.unwrap_or_else(|| {
                let margin = item.margin.resolve_or_zero(None, |val, basis| tree.calc(val, basis));
                contribution(tree, item, AbstractAxis::Inline, axes.stack, area, room) + margin.horizontal_axis_sum()
            });
            item.area = Some(width);
            // Which others are in its row isn't known.
            item.align_self = not_baseline(item.align_self);
        }
    }
    let mut subgrids = Subgrids::find_in_lanes(tree, &names, &items, &asked, constants.direction.is_rtl());
    if !subgrids.is_empty() {
        let gap = used_gap(tree, node, inherited, constants.inner_node_size);
        let room = Size::MAX_CONTENT.with(axes.stack, room);
        subgrids.add_to_lanes(tree, &mut items, &mut asked, gap, across, area, room);
    }
    let count = counts.len();
    let each = (MOST_PLACES / items.len().max(1)).max(1);
    let collapsed = alloc_flags(count);
    let mut placed = Vec::with_capacity(items.len());
    for (item, asked) in items.iter().zip(&asked) {
        for start in asked.starts(&collapsed).take(each) {
            let mut item = item.again();
            set_tracks(&mut item, across, start, asked.span);
            if asked.start.is_none() && asked.needs < count {
                item.could_reach = Some(Line {
                    start: asked.offset == 0,
                    end: asked.offset + asked.span == asked.needs,
                });
            }
            placed.push(item);
        }
    }
    placed
}

/// Takes back what the container's items were given before, where they're subgrids in the axis they stack in alone: there are
/// no tracks there for them, and they're grids of their own.
fn take_back_tracks<Tree: LayoutGridContainer>(tree: &mut Tree, node: NodeId, across: AbstractAxis) {
    for index in 0..tree.child_count(node) {
        let child = tree.get_child_id(node, index);
        let style = tree.get_grid_child_style(child);
        let asks = |axis| style.subgrid_span(axis).is_some();
        if (asks(AbsoluteAxis::Horizontal) || asks(AbsoluteAxis::Vertical))
            && !tree
                .subgrid_turn(child)
                .is_some_and(|turn| asks(turn.own_axis(across).as_abs_naive()))
        {
            drop(style);
            tree.take_inherited_tracks(child);
        }
    }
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
    let axes = Axes::of(&style);
    let is_subgrid = style.subgrid_lines(axes.tracks.as_abs_naive()).is_some();
    let inherited = if is_subgrid { tree.inherited_tracks(node) } else { None };
    let inherited = inherited.as_deref();
    let constants = compute_container_constants(tree, &style, inputs, inherited);
    let GridContainerConstants {
        direction,
        border,
        padding_border_size,
        min_size,
        max_size,
        outer_node_size,
        scrollbar_gutter,
        content_box_inset,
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

    let across = axes.tracks;
    let down = axes.stack;
    let dense = style.grid_auto_flow().is_dense();
    let gap_down = style.gap().get(down);
    let tolerance = style.fit_tolerance();
    drop(style);
    let Gathered {
        names: name_resolver,
        mut items,
        alignments,
        mut asked,
        counts,
        mut tracks,
    } = gather(tree, node, &constants, axes, inherited);
    let collapsed: Vec<bool> = tracks
        .iter()
        .skip(1)
        .step_by(2)
        .map(|track| track.is_collapsed)
        .collect();
    let own = items.len();
    let mut subgrids = Subgrids::find_in_lanes(tree, &name_resolver, &items, &asked, direction.is_rtl());
    if !subgrids.is_empty() && !inherited.is_some_and(|inherited| inherited.is_sized(across)) {
        let gap = used_gap(tree, node, inherited, constants.inner_node_size);
        let area = constants.inner_node_size.with(across, None);
        let room = Size::MAX_CONTENT.with(down, constants.room(down, constants.inner_node_size));
        subgrids.add_to_lanes(tree, &mut items, &mut asked, gap, across, area, room);
        // What's in one that could be in any tracks counts in all of them, wherever it is in there.
        // <https://drafts.csswg.org/css-grid-3/#subgrid-item-contribution>
        for (item, asked) in items[own..].iter_mut().zip(&mut asked[own..]) {
            asked.anywhere = asked.start.is_none();
            if asked.anywhere {
                item.extra = item.extra + item.extra_in_lanes;
            }
        }
    }
    let mut stack = stack_track();

    // The tracks' sizes.
    let mut sizing = Sizing {
        axes,
        constants: &constants,
        asked: &asked,
        collapsed: &collapsed,
        inner: constants.inner_node_size,
        room: constants.room(down, constants.inner_node_size),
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
        let given = inherited.and_then(|inherited| inherited.axis(axis));
        let reversed = axis == AbstractAxis::Inline && direction.is_rtl();
        if given.is_some_and(|given| given.place_tracks(tracks, reversed)) {
            return;
        }
        let [padding, border] = constants.insets(axis, container);
        let alignment = constants_alignment(&constants, axis);
        let room = inside(container, axis);
        let fits = tracks.iter().map(|track| track.base_size).sum::<f32>() <= room + SLACK;
        let alignment = axes.content_alignment(axis, alignment, fits);
        let reversed = reversed ^ (axis == down && axes.fill_reverse);
        align_tracks(room, padding, border, tracks, alignment, reversed);
    };
    align(across, container.get(across), &mut tracks);

    // Which track each item goes in, and how far along it.
    let tolerance = tolerance
        .maybe_resolve(sizing.inner.get(across), |val, basis| tree.calc(val, basis))
        .unwrap_or(0.0);
    let place = |tree: &mut Tree, sizing: &Sizing<'_>, items: &mut [GridItem]| {
        let gap = gap_down.resolve_or_zero(sizing.inner.get(down), |val, basis| tree.calc(val, basis));
        let between = used_gap(tree, node, inherited, sizing.inner);
        let mut lanes = Lanes::new(&collapsed, gap, tolerance, axes.track_reverse);
        for (index, (item, asked)) in items[..own].iter_mut().zip(&asked).enumerate() {
            let start = match asked.start {
                Some(start) => start,
                None => lanes.find(asked.span),
            };
            let area = sizing.lane(&tracks, start, asked.span, direction);
            let is_subgrid = item.is_subgrid();
            if is_subgrid {
                set_tracks(item, across, start, asked.span);
                subgrids.tell_in_lanes(tree, index, item, between, across, &tracks, sizing.inner.get(down));
            }
            let size = sizing.length(tree, item, f32_max(area.end - area.start, 0.0));
            lanes.put(start, asked, size, dense, |a, b| {
                if is_subgrid {
                    let size = |start: usize, i: usize| tracks[2 * (start + i) + 1].base_size;
                    return (0..asked.span).all(|i| size(a, i) == size(b, i));
                }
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
    subgrids.follow_in_lanes(&mut items, &asked, across);
    if across == AbstractAxis::Block {
        sizing.line_up_baselines(tree, &tracks, &mut stack, &mut items);
    }
    if !subgrids.is_empty() {
        let gap = used_gap(tree, node, inherited, sizing.inner);
        subgrids.finish_in_lanes(tree, &mut items, gap, across, &tracks, sizing.inner.get(down));
    }

    // Everything goes in its place, aligned in the room up to the next item.
    let last = match constants_alignment(&constants, down).keyword() {
        AlignContentKeyword::Normal | AlignContentKeyword::Stretch => {
            f32_max(lanes.length(), inside(container.get(down), down))
        }
        _ => lanes.length(),
    };
    let rooms = lanes.rooms(last);
    let turned = (down == AbstractAxis::Inline && direction.is_rtl()) ^ axes.fill_reverse;
    let along = |line: Line<f32>| {
        if !turned {
            return line.map(|at| stack[1].offset + at);
        }
        let end = stack[0].offset;
        Line {
            start: end - line.end,
            end: end - line.start,
        }
    };
    let container_alignment_styles = InBothAbsAxis {
        horizontal: constants.justify_items,
        vertical: constants.align_items,
    };
    let up_to = |end: f32| along(Line { start: 0.0, end });
    let extent = up_to(last);
    note_end(tree, node, across, [tracks_end(&tracks), up_to(lanes.length()).end]);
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
                reversed: [axes.fill_reverse, axes.track_reverse],
            }),
            item.subgridded.map(|size| size.is_some()),
            container_alignment_styles,
            item.baseline_shim,
            direction,
            &mut item.oof_candidates,
        );
        item.y_position = aligned.y;
        item.height = aligned.height;
        (item.baseline, item.last_baseline) = (aligned.baselines.first, aligned.baselines.last);
        stacks.push(DetailedStackedItem {
            placed: along(Line {
                start: placed.at,
                end: placed.at + placed.size,
            }),
            aligned: aligned.outer,
        });
    }
    let baselines = if constants.contain.suppresses_baseline() {
        Baselines::NONE
    } else {
        baselines(across, &items, &lanes)
    };

    let stack_counts = TrackCounts::from_raw(0, 1, 0);
    let stack = Vec::from(stack);
    let tracks = tracks.into_iter().collect::<Vec<_>>();
    let (columns, rows) = axes.columns_and_rows((counts, tracks), (stack_counts, stack));
    let (turned_columns, turned_rows) = axes.columns_and_rows(axes.track_reverse, axes.fill_reverse);
    let oof_candidates = position_other_children(
        tree,
        node,
        &constants,
        &name_resolver,
        &mut items,
        [(columns.0, &columns.1, turned_columns), (rows.0, &rows.1, turned_rows)],
        container,
    );
    let mut column_names = name_resolver.detailed_line_names(AbsoluteAxis::Horizontal);
    let mut row_names = name_resolver.detailed_line_names(AbsoluteAxis::Vertical);
    let areas = name_resolver.populate_detailed_line_resolvers(&mut row_names, &mut column_names);
    let mut rows = DetailedGridTracksInfo::from_grid_tracks_and_track_count(rows.0, rows.1, row_names);
    let mut columns = DetailedGridTracksInfo::from_grid_tracks_and_track_count(columns.0, columns.1, column_names);
    if let Some(inherited) = inherited {
        inherited.describe(AbstractAxis::Inline, &mut columns);
        inherited.describe(AbstractAxis::Block, &mut rows);
    }
    tree.set_detailed_grid_info(
        node,
        DetailedGridInfo {
            rows,
            columns,
            items: items.iter().map(DetailedGridItemsInfo::from_grid_item).collect(),
            stacks: Some(Box::new(DetailedStacks {
                axis: down,
                gap: lanes.gap,
                extent,
                fill_reverse: axes.fill_reverse,
                track_reverse: axes.track_reverse,
                items: stacks,
            })),
            areas,
        },
    );
    let mut output = LayoutOutput::from_sizes_and_baselines(container, baselines);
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
            Size {
                width: false,
                height: false,
            },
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
        let asked: Vec<Asked> = spans().map(|span| Asked::new(None, span.min(count))).collect();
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
pub(super) fn set_tracks(item: &mut GridItem, across: AbstractAxis, start: usize, span: usize) {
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

/// How big `item` is in `axis` with `room` in the axis it stacks in, `down`, without its margins.
fn contribution(
    tree: &mut impl LayoutPartialTree,
    item: &mut GridItem,
    axis: AbstractAxis,
    down: AbstractAxis,
    area: Size<Option<f32>>,
    room: AvailableSpace,
) -> f32 {
    match room {
        AvailableSpace::Definite(room) => {
            let size = item.max_content_contribution(axis, tree, area, area.with(down, Some(room)));
            if axis == AbstractAxis::Inline && down == axis && size + SLACK >= room - item.margin_across(tree, area) {
                // It fills the room there is, which its content may not fit in.
                return f32_max(
                    size,
                    item.min_content_contribution(axis, tree, area, area.with(down, None)),
                );
            }
            size
        }
        AvailableSpace::MaxContent => item.max_content_contribution(axis, tree, area, area.with(down, None)),
        AvailableSpace::MinContent => item.min_content_contribution(axis, tree, area, area.with(down, None)),
    }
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
        let down = self.axes.stack;
        contribution(tree, item, down, down, area, self.room) + margin.get(down)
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
        let alike = tracks.iter().skip(1).step_by(2).all(|track| {
            track.min_track_sizing_function == tracks[1].min_track_sizing_function
                && track.max_track_sizing_function == tracks[1].max_track_sizing_function
        });
        for (item, asked) in items.iter_mut().zip(self.asked) {
            set_tracks(item, across, asked.start.unwrap_or(asked.offset), asked.span);
            item.baseline_shim = 0.0;
            item.known_dimensions_cache = None;
            if asked.start.is_none() && across == AbstractAxis::Block {
                // Those that could be in any row line up with each other, and not with those that ask for one.
                item.row.start = OriginZeroLine(i16::MIN + asked.offset as i16);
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
            let mut area = self.inner.with(across, None);
            // What the axis is to an item of a subgrid may be the other.
            let own = item.own_axis(across);
            let mut around = 0.0;
            if let Some(apart) = item.apart {
                area = item.area_in_subgrid(area, apart);
                around = item.extra.get(own);
            }
            let margin = item.margins_axis_sums_with_baseline_shims(area.width, tree).get(own) + around;
            let (least, most) = match across {
                _ if item.apart.is_some() => (
                    item.min_content_contribution(own, tree, area, area),
                    item.max_content_contribution(own, tree, area, area),
                ),
                AbstractAxis::Inline => (
                    item.min_content_contribution(across, tree, area, area),
                    item.max_content_contribution(across, tree, area, area),
                ),
                AbstractAxis::Block => {
                    let height = contribution(tree, item, across, self.axes.stack, area, self.room);
                    // One whose lines run down is shorter with more of them.
                    let least = match self.room {
                        AvailableSpace::Definite(room) => {
                            let room = area.with(self.axes.stack, Some(room));
                            item.min_content_contribution(across, tree, area, room)
                        }
                        _ => height,
                    };
                    (least, height)
                }
            };
            item.min_content_contribution_cache.set(own, Some(least));
            let scrolls = item.overflow.get(own).is_scroll_container();
            let kind = kinds
                .iter()
                .position(|kind| kind.asked == asked && kind.scrolls == scrolls)
                .unwrap_or_else(|| {
                    let first = groups.len();
                    for start in asked.starts(self.collapsed) {
                        let mut group = GridItem {
                            subgridded: Size::NONE,
                            apart: None,
                            across: false,
                            ..item.standing_for_others(area)
                        };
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
            starts.extend(asked.starts(self.collapsed));
            let mut minimum = None;
            for (group, &start) in groups[kinds[kind].groups.clone()].iter_mut().zip(&starts) {
                let minimum = match minimum {
                    Some(minimum) if alike => minimum,
                    _ => {
                        set_tracks(item, across, start, asked.span);
                        *minimum.insert(item.minimum_contribution(tree, own, tracks, area, self.inner))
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
    /// Whether the last track is taken first.
    reversed: bool,
    /// How far along each track the next item goes.
    next: Vec<f32>,
    /// The room left behind in each track, as the next items skipped it.
    skipped: Vec<Vec<Line<f32>>>,
    /// The track that comes after the last item's that asked for none, as [`Self::turn`] counts them.
    cursor: usize,
    /// Where each item went, in the order they were put in.
    placed: Vec<Placed>,
}

impl<'a> Lanes<'a> {
    /// Empty tracks, one for each of `collapsed`.
    fn new(collapsed: &'a [bool], gap: f32, tolerance: f32, reversed: bool) -> Lanes<'a> {
        Lanes {
            collapsed,
            gap,
            tolerance,
            reversed,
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
        self.starts(span)
            .filter(|&start| self.at(start, span) <= least + self.tolerance)
            .min_by_key(|&start| {
                let turn = self.turn(start, span);
                (turn < self.cursor, turn)
            })
            .unwrap_or(0)
    }

    /// How many tracks come before the `span` from `start`, in the order they're taken.
    fn turn(&self, start: usize, span: usize) -> usize {
        if self.reversed {
            self.next.len().saturating_sub(start + span)
        } else {
            start
        }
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
            self.next[track] = at + taken;
        }
        if asked.start.is_none() {
            self.cursor = self.turn(start, span) + span;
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
            .filter(|&(other, from)| from < at || (from == at && self.turn(other, span) < self.turn(start, span)))
            .collect();
        let least = found
            .iter()
            .fold(f32::INFINITY, |least, &(_, from)| f32_min(least, from));
        let close = found.into_iter().filter(|&(_, from)| from <= least + self.tolerance);
        close.min_by_key(|&(start, _)| self.turn(start, span))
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
            track.order_by(|&a, &b| self.placed[a].at.total_cmp(&self.placed[b].at));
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

/// Where the container's first and last lines are: in its first and last rows, or, with columns, the highest of the lines of
/// the first item in each and the lowest of those of the last. If none of these has a line, their bottoms are in place of
/// them.
fn baselines(across: AbstractAxis, items: &[GridItem], lanes: &Lanes<'_>) -> Baselines {
    if across == AbstractAxis::Block {
        return container_baselines(items);
    }
    // The first and last item along each lane.
    let mut ends: Vec<Option<[usize; 2]>> = core::iter::repeat_n(None, lanes.next.len()).collect();
    for (index, placed) in lanes.placed.iter().enumerate() {
        for ends in &mut ends[placed.start..placed.start + placed.span] {
            let [first, last] = ends.get_or_insert([index; 2]);
            if placed.at < lanes.placed[*first].at {
                *first = index;
            }
            if placed.at >= lanes.placed[*last].at {
                *last = index;
            }
        }
    }
    let of = |last: usize, reduce: fn(f32, f32) -> f32| {
        let items = || ends.iter().flatten().map(|ends| &items[ends[last]]);
        let lines = items().filter_map(|item| {
            let own = if last == 0 { item.baseline } else { item.last_baseline };
            own.map(|own| item.y_position + own)
        });
        let bottoms = || items().map(|item| item.y_position + item.height).reduce(reduce);
        lines.reduce(reduce).or_else(bottoms)
    };
    Baselines {
        first: of(0, f32_min),
        last: of(1, f32_max),
    }
}

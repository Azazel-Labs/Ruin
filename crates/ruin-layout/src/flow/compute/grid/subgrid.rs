//! Grids that take their tracks from the grid they're an item of: `subgrid`.
//! <https://drafts.csswg.org/css-grid-2/#subgrids>
//!
//! A grid with such items does more in three places, and nothing where it has none:
//!
//!   - Before its tracks are sized, it places the items of each subgrid as the subgrid will, and has them among its own for
//!     the sizing: they take part in the axes in which the subgrid is one, with what the subgrid has around them. A
//!     subgrid's own subgrids do the same first. The columns come first, with what's a subgrid in the columns; then, with
//!     the columns known, what's one in the rows.
//!   - It tells each subgrid what its lines are called and where its tracks are, as soon as that's known, and again when
//!     it changes ([`LayoutGridContainer::set_inherited_tracks`]).
//!   - It leaves the items that aren't its own out of what comes after the sizing.
//!
//! A subgrid lays itself out as any grid, from what it was told.
//!
//! Lanes ([`super::lanes`]) do the same in the axis their tracks are in. A subgrid that asks for no lane counts as if it were
//! in each it could be in, as its items do, and is told where it is before it's put there. A subgrid of lanes gives each of
//! its own items that asks for none in every lane of its it could go in.

use super::lanes::{self, Asked};
use super::*;
use crate::flow::style::{
    AlignItemsKeyword, AlignSelf, LengthPercentage, OriginZeroGridPlacement, TrackSizingFunction,
};
use crate::flow::util::sys::Shared;

/// What a subgrid has from the grid it's an item of: how many tracks it spans, what their lines are called, and once they're
/// sized, where they are.
#[derive(Debug, Clone, PartialEq)]
pub struct InheritedTracks<S: CheapCloneStr = DefaultCheapStr> {
    /// The columns, where they're the other grid's
    pub(super) columns: Option<InheritedAxis<S>>,
    /// The rows, where they're the other grid's
    pub(super) rows: Option<InheritedAxis<S>>,
    /// How far down its items are shifted to line up with others' in their rows
    shims: Shims,
}

/// How the axes of a subgrid lie to those of the grid it's an item of. Each is laid out as if its lines ran from left to
/// right, whichever way they do.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubgridTurn {
    /// Whether its lines run across the other's: its columns are the other's rows
    pub across: bool,
    /// Whether its left is the other's right (or the other's bottom, where they run across), and its top the other's bottom
    /// (or right)
    pub flipped: Size<bool>,
}

impl SubgridTurn {
    /// What `axis` is to the other of the two
    pub(super) fn own_axis(self, axis: AbstractAxis) -> AbstractAxis {
        if self.across { axis.other() } else { axis }
    }
}

/// What a subgrid has from the grid it's an item of, in one axis.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct InheritedAxis<S: CheapCloneStr> {
    /// The names of each line: one more than there are tracks
    pub names: Shared<[Vec<S>]>,
    /// The gap between the other grid's tracks
    pub gap: f32,
    /// Where each track is from the start of the subgrid's border box, once they're sized. One at an edge may end before it
    /// starts, where what the subgrid has around it takes more than the whole of it
    pub tracks: Option<Vec<Line<f32>>>,
}

/// How far down the items of a subgrid are shifted, and those of the subgrids in it, each in the order it has them.
#[derive(Debug, Clone, Default, PartialEq)]
struct Shims {
    /// Its own items: none if none is shifted
    own: Vec<f32>,
    /// Those of its items that are subgrids in the rows
    nested: Vec<Shims>,
}

/// Which of the items that a subgrid gives the rows of the grid it's in are whose, in the order it gives them.
#[derive(Debug, Default)]
pub(super) struct Given {
    /// How many are its own
    pub own: usize,
    /// Then come those of its items that are subgrids in the rows
    nested: Vec<Given>,
    /// The last are stand-ins at its edges
    stand_ins: usize,
}

impl<S: CheapCloneStr> InheritedAxis<S> {
    /// How many tracks there are
    pub fn count(&self) -> u16 {
        (self.names.len() - 1) as u16
    }

    /// The area an item asks for, as far as there are tracks: a subgrid makes none of its own.
    fn clamp(&self, lines: Line<OriginZeroLine>) -> Line<OriginZeroLine> {
        let count = self.count() as i16;
        let start = lines.start.0.clamp(0, count - 1);
        Line {
            start: OriginZeroLine(start),
            end: OriginZeroLine(lines.end.0.clamp(start + 1, count)),
        }
    }

    /// Keeps the items to the tracks there are, by where they are in the axis.
    pub fn keep_in<'a>(&self, areas: impl Iterator<Item = &'a mut Line<OriginZeroLine>>) {
        areas.for_each(|area| *area = self.clamp(*area));
    }

    /// The same for where an item asks to be: it's kept to the tracks before those after it find a place.
    pub fn keep_placement(&self, placement: &mut Line<OriginZeroGridPlacement>) {
        *placement = if placement.is_definite() {
            self.clamp(placement.resolve_definite_grid_lines())
                .map(OriginZeroGridPlacement::Line)
        } else {
            Line {
                start: OriginZeroGridPlacement::Span(placement.indefinite_span().min(self.count())),
                end: OriginZeroGridPlacement::Auto,
            }
        };
    }

    /// Makes the tracks: as wide as they are once that's known, and as wide as their items until then. `gap` is the
    /// subgrid's own.
    pub fn make_tracks(&self, tracks: &mut GridTrackVec<GridTrack>, gap: f32, reversed: bool) {
        let length = |length: f32| {
            let length = LengthPercentage::length(length);
            GridTrack::new(length.into(), length.into())
        };
        let gutter = |gap: f32| GridTrack::gutter(LengthPercentage::length(gap));
        let count = self.count() as usize;
        tracks.clear();
        tracks.reserve(2 * count + 1);
        tracks.push(gutter(0.0));
        for i in 0..count {
            match &self.tracks {
                Some(sized) => {
                    let track = sized[i];
                    tracks.push(length(f32_max(track.end - track.start, 0.0)));
                    tracks.push(gutter(match sized.get(i + 1) {
                        Some(next) if reversed => track.start - next.end,
                        Some(next) => next.start - track.end,
                        None => 0.0,
                    }));
                }
                None => {
                    let auto = TrackSizingFunction::AUTO;
                    tracks.push(GridTrack::new(auto.min_sizing_function(), auto.max_sizing_function()));
                    tracks.push(gutter(if i + 1 < count { gap } else { 0.0 }));
                }
            }
        }
        tracks[0].collapse();
        tracks[2 * count].collapse();
    }

    /// Puts the tracks where they are in the other grid. Returns whether that's known.
    pub fn place_tracks(&self, tracks: &mut [GridTrack], reversed: bool) -> bool {
        let Some(sized) = &self.tracks else {
            return false;
        };
        for (i, at) in sized.iter().enumerate() {
            tracks[2 * i + 1].offset = at.start;
            tracks[2 * i + 1].base_size = f32_max(at.end - at.start, 0.0);
            // A gutter is where the track before it ends, whichever way they go.
            let gutter = if reversed { 2 * i } else { 2 * i + 2 };
            tracks[gutter].offset = at.end;
        }
        if reversed {
            tracks[2 * sized.len()].offset = sized[sized.len() - 1].start;
        } else {
            tracks[0].offset = sized[0].start;
        }
        true
    }
}

impl<S: CheapCloneStr> InheritedTracks<S> {
    /// What it has in the axis
    pub(super) fn axis(&self, axis: AbstractAxis) -> Option<&InheritedAxis<S>> {
        match axis {
            AbstractAxis::Inline => self.columns.as_ref(),
            AbstractAxis::Block => self.rows.as_ref(),
        }
    }

    /// Whether where its tracks are in the axis is known
    pub(super) fn is_sized(&self, axis: AbstractAxis) -> bool {
        self.axis(axis).is_some_and(|axis| axis.tracks.is_some())
    }

    /// Whether where its tracks are is known, in either axis
    pub fn is_placed(&self) -> bool {
        self.is_sized(AbstractAxis::Inline) || self.is_sized(AbstractAxis::Block)
    }

    /// Says of the subgrid's tracks in the axis whose they are, if they're the other grid's, and where.
    pub(super) fn describe(&self, axis: AbstractAxis, info: &mut DetailedGridTracksInfo<S>) {
        if let Some(given) = self.axis(axis) {
            info.subgrid = true;
            if let Some(tracks) = &given.tracks {
                info.positions.clone_from(tracks);
            }
        }
    }

    /// Shifts the subgrid's own items down as far as they were in the other grid's rows.
    pub(super) fn shift(&self, items: &mut [GridItem]) {
        for (item, shim) in items.iter_mut().zip(&self.shims.own) {
            item.baseline_shim = *shim;
        }
    }
}

/// The gaps a grid uses: its own, or those of the grid it's a subgrid of where they're `normal`. A percentage of a size not
/// known yet is nothing.
pub(super) fn used_gap<Tree: LayoutGridContainer>(
    tree: &Tree,
    node: NodeId,
    inherited: Option<&InheritedTracks<Tree::CustomIdent>>,
    inner_node_size: Size<Option<f32>>,
) -> Size<f32> {
    let style = tree.get_grid_container_style(node);
    let mut gap = style
        .gap()
        .resolve_or_zero(inner_node_size, |val, basis| tree.calc(val, basis));
    for axis in [AbstractAxis::Inline, AbstractAxis::Block] {
        if let Some(given) = inherited.and_then(|inherited| inherited.axis(axis))
            && style
                .subgrid_lines(axis.as_abs_naive())
                .is_some_and(|own| own.inherits_gap)
        {
            gap.set(axis, given.gap);
        }
    }
    gap
}

/// A grid's items, with where its explicit lines are called what, and its tracks.
pub(super) struct Placed<S: CheapCloneStr> {
    /// The lines' names
    pub names: NamedLineResolver<S>,
    /// Its items, where they are
    pub items: Vec<GridItem>,
    /// Its columns, none of them sized
    pub columns: GridTrackVec<GridTrack>,
    /// Its rows, none of them sized
    pub rows: GridTrackVec<GridTrack>,
    /// How many columns it has
    pub column_counts: TrackCounts,
    /// How many rows it has
    pub row_counts: TrackCounts,
}

/// One of a grid's items that is a subgrid.
struct Subgrid<S: CheapCloneStr> {
    /// Which of the items
    item: usize,
    /// Whether its columns go from right to left
    rtl: bool,
    /// How its axes lie to the grid's
    turn: SubgridTurn,
    /// The names of its lines, if the grid's columns are its too (or its rows)
    columns: Option<Shared<[Vec<S>]>>,
    /// The same for the grid's rows
    rows: Option<Shared<[Vec<S>]>>,
    /// What its rows were given of its items
    given: Given,
}

/// Those of a grid's items that are subgrids.
pub(super) struct Subgrids<S: CheapCloneStr> {
    /// Each of them, in the items' order
    list: Vec<Subgrid<S>>,
    /// How many items the grid has itself
    own: usize,
    /// How many there are with those of its subgrids that its columns have to hold
    with_columns: usize,
    /// Whether the grid's columns go from right to left
    rtl: bool,
}

/// What a subgrid has around its items in an axis of the grid's: at its sides, from left to right or from top to bottom.
#[derive(Clone, Copy)]
struct Around {
    /// Its margin, border, padding and scroll bar
    edges: Line<f32>,
    /// Its margin alone
    margin: Line<f32>,
    /// Half of what its gaps are wider by than those of the grid it's in
    gap: f32,
}

/// How a subgrid's tracks lie along an axis of the grid it's in.
struct Span {
    /// The grid's axis
    axis: AbstractAxis,
    /// What that is to the subgrid
    own_axis: AbstractAxis,
    /// The subgrid's lines, as indexes into the grid's tracks
    lines: Line<u16>,
    /// The line it starts at
    start: OriginZeroLine,
    /// Whether its first track is the last from the grid's left or top
    reversed: bool,
    /// Whether its tracks are counted the other way than the grid's
    turned: bool,
    /// Whether its left or top is the grid's right or bottom
    flipped: bool,
}

impl Span {
    /// The span in `axis` of `item`, a subgrid that's `rtl` in a grid that's `grid_rtl`.
    fn of(axis: AbstractAxis, item: &GridItem, turn: SubgridTurn, rtl: bool, grid_rtl: bool) -> Self {
        let own_axis = turn.own_axis(axis);
        let flipped = turn.flipped.get(own_axis);
        let reversed = (own_axis == AbstractAxis::Inline && rtl) != flipped;
        Span {
            axis,
            own_axis,
            lines: item.placement_indexes(axis),
            start: item.placement(axis).start,
            reversed,
            turned: reversed != (axis == AbstractAxis::Inline && grid_rtl),
            flipped,
        }
    }

    /// One of the subgrid's items as an item of the grid, for the sizing of its tracks.
    fn item(&self, item: GridItem, around: Around) -> GridItem {
        let last = self.lines.end - self.lines.start;
        let lines = item.placement_indexes(self.own_axis);
        let (mut at_low, mut at_high) = (lines.start == 0, lines.end == last);
        if self.reversed {
            core::mem::swap(&mut at_low, &mut at_high);
        }
        let mut low = if at_low { around.edges.start } else { around.gap };
        let mut high = if at_high { around.edges.end } else { around.gap };
        if let Some(could) = item.could_reach {
            // It has the most it could have, wherever it's going to be.
            let (at_low, at_high) = match self.reversed {
                true => (could.end, could.start),
                false => (could.start, could.end),
            };
            let of = |reaches, edge: f32| if reaches { edge + around.gap } else { 2.0 * around.gap };
            let most = f32_max(of(at_low, around.edges.start), of(at_high, around.edges.end));
            if at_low {
                high = most - low;
            } else {
                low = most - high;
            }
        }
        let within = if self.turned {
            Line {
                start: last - lines.end,
                end: last - lines.start,
            }
        } else {
            lines
        };
        let indexes = within.map(|line| self.lines.start + line);
        let place = within.map(|line| self.start + line / 2);
        // No track is between these.
        let (nowhere, no_line) = (
            Line { start: 0, end: 1 },
            Line {
                start: OriginZeroLine(0),
                end: OriginZeroLine(0),
            },
        );
        let mut item = item.again();
        let in_item = item.own_axis(self.own_axis);
        item.extra.set(in_item, item.extra.get(in_item) + low + high);
        if self.own_axis == AbstractAxis::Block {
            item.extra_top += if self.flipped { high } else { low };
        }
        if self.axis != self.own_axis {
            item.across = !item.across;
        }
        if self.flipped {
            // Its lines are none of those in its row.
            item.align_self = not_baseline(item.align_self);
        }
        item.apart = Some(self.axis.other());
        item.could_reach = None;
        match self.axis {
            AbstractAxis::Inline => {
                (item.column, item.column_indexes) = (place, indexes);
                (item.row, item.row_indexes) = (no_line, nowhere);
            }
            AbstractAxis::Block => {
                (item.row, item.row_indexes) = (place, indexes);
                (item.column, item.column_indexes) = (no_line, nowhere);
            }
        }
        item
    }

    /// Where the subgrid's tracks are from the start of its border box, as it counts them and in its own frame.
    fn tracks(&self, tracks: &[GridTrack], around: Around) -> Vec<Line<f32>> {
        let count = (self.lines.end - self.lines.start) as usize / 2;
        let at = |i: usize| {
            let index = if self.turned {
                self.lines.end as usize - 2 * i - 1
            } else {
                self.lines.start as usize + 2 * i + 1
            };
            let track = &tracks[index];
            Line {
                start: track.offset,
                end: track.offset + track.base_size,
            }
        };
        let (low, high) = if self.reversed { (count - 1, 0) } else { (0, count - 1) };
        let origin = at(low).start + around.margin.start;
        let length = at(high).end - around.margin.end - origin;
        (0..count)
            .map(|i| {
                let track = at(i);
                let start = track.start - origin + if i == low { around.edges.start } else { around.gap };
                let end = track.end - origin - if i == high { around.edges.end } else { around.gap };
                if self.flipped {
                    Line {
                        start: length - end,
                        end: length - start,
                    }
                } else {
                    Line { start, end }
                }
            })
            .collect()
    }
}

/// How an item that lines up with no other is aligned.
pub(super) fn not_baseline(alignment: AlignSelf) -> AlignSelf {
    match alignment.keyword {
        AlignItemsKeyword::Baseline => AlignItems::START,
        AlignItemsKeyword::LastBaseline => AlignItems::SAFE_END,
        _ => alignment,
    }
}

/// Adds stand-ins to the items of `subgrid` for one axis of the grid it's in: where no item is at an edge, what the subgrid has
/// around it is still to fit. One with nothing but that is in the track there; and the items nearest to it count as if they
/// reached there, each with the half of the `gap` it has on that side, so that it fits in the tracks between if that one can't
/// grow. Returns how many.
///
/// Lanes that the subgrid could be in any of count the gaps beside such a track too, and those of one in the middle.
fn add_stand_ins(items: &mut Vec<GridItem>, subgrid: &GridItem, span: &Span, gap: f32) -> usize {
    let own = items.len();
    let last = span.lines.end - span.lines.start;
    let lines = |item: &GridItem| item.placement_indexes(span.own_axis);
    let first_line = items.iter().map(|item| lines(item).start).min().unwrap_or(last);
    let last_line = items.iter().map(|item| lines(item).end).max().unwrap_or(0);
    for i in 0..own {
        let Line { start, end } = lines(&items[i]);
        let to_first = (first_line > 0 && start == first_line).then_some(Line { start: 0, end });
        let to_last = (last_line < last && end == last_line).then_some(Line { start, end: last });
        for reach in [to_first, to_last].into_iter().flatten() {
            let mut item = items[i].again();
            match span.own_axis {
                AbstractAxis::Inline => item.column_indexes = reach,
                AbstractAxis::Block => item.row_indexes = reach,
            }
            let in_item = item.own_axis(span.own_axis);
            item.extra.set(in_item, item.extra.get(in_item) + gap);
            // It lines up with none of those it's now in a row with.
            item.align_self = not_baseline(item.align_self);
            items.push(item);
        }
    }
    let at_first = (first_line > 0).then_some(Line { start: 0, end: 2 });
    let at_last = (last_line < last).then_some(Line {
        start: last - 2,
        end: last,
    });
    let is_empty = own == 0 && last > 4;
    let in_middle = is_empty.then_some(Line { start: 2, end: 4 });
    for edge in [at_first, at_last, in_middle].into_iter().flatten() {
        let mut item = GridItem {
            subgridded: Size::ZERO.map(Some),
            grid_area_size_cache: None,
            ..subgrid.standing_for_others(Size::NONE)
        };
        match span.own_axis {
            AbstractAxis::Inline => item.column_indexes = edge,
            AbstractAxis::Block => item.row_indexes = edge,
        }
        let in_item = item.own_axis(span.own_axis);
        let gaps = [edge.start > 0, edge.end < last].into_iter().filter(|gap| *gap).count() as f32 * gap;
        item.extra.set(in_item, -gaps);
        item.extra_in_lanes.set(in_item, gaps);
        item.align_self = AlignItems::START;
        items.push(item);
    }
    items.len() - own
}

impl Given {
    /// How many there are
    fn count(&self) -> usize {
        self.own + self.nested.iter().map(Given::count).sum::<usize>() + self.stand_ins
    }

    /// How far down each was shifted: `items` are those given, from the first of these on.
    fn shims(&self, items: &mut core::slice::Iter<'_, GridItem>) -> Shims {
        let mut own: Vec<f32> = items.by_ref().take(self.own).map(|item| item.baseline_shim).collect();
        if own.iter().all(|shim| *shim == 0.0) {
            own.clear();
        }
        let nested = self.nested.iter().map(|nested| nested.shims(items)).collect();
        items.by_ref().take(self.stand_ins).for_each(drop);
        Shims { own, nested }
    }
}

/// How an item's area lies along an axis' tracks, once they're placed.
fn area_in(tracks: &[GridTrack], lines: Line<u16>, reversed: bool) -> Line<f32> {
    let (start, end) = (lines.start as usize, lines.end as usize);
    if reversed {
        Line {
            start: tracks[end - 1].offset,
            end: tracks[start].offset,
        }
    } else {
        Line {
            start: tracks[start + 1].offset,
            end: tracks[end].offset,
        }
    }
}

impl<S: CheapCloneStr> Subgrids<S> {
    /// Finds the subgrids among a grid's items, which are placed.
    pub fn find<Tree: LayoutGridContainer<CustomIdent = S>>(
        tree: &Tree,
        names: &NamedLineResolver<S>,
        items: &[GridItem],
        rtl: bool,
    ) -> Self {
        let mut list = Vec::new();
        for (index, item) in items.iter().enumerate() {
            if !item.is_subgrid() {
                continue;
            }
            let Some(turn) = tree.subgrid_turn(item.node) else {
                continue;
            };
            let item_rtl = tree.get_grid_child_style(item.node).direction().is_rtl();
            let turned = |axis| Span::of(axis, item, turn, item_rtl, rtl).turned;
            let shared = |axis: GridAreaAxis, lines: Line<OriginZeroLine>, reversed| {
                Shared::from(names.shared_names(axis, i32::from(lines.start.0) + 1, lines.span(), reversed))
            };
            let (is_columns, is_rows) = (item.subgridded.width.is_some(), item.subgridded.height.is_some());
            list.push(Subgrid {
                item: index,
                rtl: item_rtl,
                turn,
                columns: is_columns.then(|| shared(GridAreaAxis::Column, item.column, turned(AbstractAxis::Inline))),
                rows: is_rows.then(|| shared(GridAreaAxis::Row, item.row, turned(AbstractAxis::Block))),
                given: Given::default(),
            });
        }
        Subgrids {
            list,
            own: items.len(),
            with_columns: items.len(),
            rtl,
        }
    }

    /// Whether there are none
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Adds the items of the subgrids that the grid's columns have to hold. `gap` is what's between its tracks, and `rows`
    /// are its rows, if they're sized and placed already.
    pub fn add_columns<Tree: LayoutGridContainer<CustomIdent = S>>(
        &mut self,
        tree: &mut Tree,
        items: &mut Vec<GridItem>,
        gap: Size<f32>,
        rows: Option<&[GridTrack]>,
    ) {
        self.tell(tree, items, gap, None, rows, &[]);
        for subgrid in self.list.iter().filter(|subgrid| subgrid.columns.is_some()) {
            let item = &items[subgrid.item];
            let area = Size {
                width: None,
                height: rows.map(|rows| length(area_in(rows, item.row_indexes, false))),
            };
            let (mut theirs, _) = items_for(tree, item, subgrid.turn, AbstractAxis::Inline, area, Size::MAX_CONTENT);
            let around = around(tree, item.node, AbstractAxis::Inline, subgrid.turn, area, gap.width);
            let item = &mut items[subgrid.item];
            item.subgridded.width = Some(around.edges.sum() - around.margin.sum());
            let span = Span::of(AbstractAxis::Inline, item, subgrid.turn, subgrid.rtl, self.rtl);
            add_stand_ins(&mut theirs, item, &span, around.gap);
            items.extend(theirs.into_iter().map(|item| span.item(item, around)));
        }
        self.with_columns = items.len();
    }

    /// Adds the items of the subgrids that the grid's rows have to hold, in place of those there were. Its `columns` are
    /// sized and placed, and the subgrids are told so.
    pub fn add_rows<Tree: LayoutGridContainer<CustomIdent = S>>(
        &mut self,
        tree: &mut Tree,
        items: &mut Vec<GridItem>,
        gap: Size<f32>,
        columns: &[GridTrack],
        rows: &[GridTrack],
    ) {
        items.truncate(self.with_columns);
        self.tell(tree, items, gap, Some(columns), None, &[]);
        for subgrid in self.list.iter_mut().filter(|subgrid| subgrid.rows.is_some()) {
            let item = &items[subgrid.item];
            let area = Size {
                width: Some(length(area_in(columns, item.column_indexes, self.rtl))),
                height: None,
            };
            let room = Size::MAX_CONTENT;
            let (mut theirs, mut given) = items_for(tree, item, subgrid.turn, AbstractAxis::Block, area, room);
            let around = around(tree, item.node, AbstractAxis::Block, subgrid.turn, area, gap.height);
            let item = &mut items[subgrid.item];
            item.subgridded.height = Some(around.edges.sum() - around.margin.sum());
            let span = Span::of(AbstractAxis::Block, item, subgrid.turn, subgrid.rtl, self.rtl);
            given.stand_ins = add_stand_ins(&mut theirs, item, &span, around.gap);
            subgrid.given = given;
            items.extend(theirs.into_iter().map(|item| span.item(item, around)));
        }
        determine_if_item_crosses_flexible_or_intrinsic_tracks(&mut items[self.with_columns..], columns, rows);
    }

    /// Tells the subgrids where their tracks are, all being placed, and drops their items. `inherited` is what the grid has
    /// from the one it's a subgrid of itself.
    pub fn finish<Tree: LayoutGridContainer<CustomIdent = S>>(
        &self,
        tree: &mut Tree,
        items: &mut Vec<GridItem>,
        gap: Size<f32>,
        columns: &[GridTrack],
        rows: &[GridTrack],
        inherited: Option<&InheritedTracks<S>>,
    ) {
        let shims = match inherited {
            Some(inherited) if inherited.is_sized(AbstractAxis::Block) => inherited.shims.nested.clone(),
            _ => {
                let mut given = items[self.with_columns..].iter();
                let rows = self.list.iter().filter(|subgrid| subgrid.rows.is_some());
                rows.map(|subgrid| subgrid.given.shims(&mut given)).collect()
            }
        };
        items.truncate(self.own);
        self.tell(tree, items, gap, Some(columns), Some(rows), &shims);
    }

    /// Tells each subgrid what its lines are called and, as far as that's known, where its tracks are.
    fn tell<Tree: LayoutGridContainer<CustomIdent = S>>(
        &self,
        tree: &mut Tree,
        items: &[GridItem],
        gap: Size<f32>,
        columns: Option<&[GridTrack]>,
        rows: Option<&[GridTrack]>,
        shims: &[Shims],
    ) {
        let mut shims = shims.iter();
        for subgrid in &self.list {
            let shims = match subgrid.rows {
                Some(_) => shims.next().cloned().unwrap_or_default(),
                None => Shims::default(),
            };
            let item = &items[subgrid.item];
            let area = Size {
                width: columns.map(|columns| length(area_in(columns, item.column_indexes, self.rtl))),
                height: rows.map(|rows| length(area_in(rows, item.row_indexes, false))),
            };
            self.tell_one(tree, subgrid, item, area, gap, [columns, rows], shims);
        }
    }

    /// The same for one of them, `item`, whose area in the grid is `area` as far as that's known.
    #[allow(clippy::too_many_arguments)]
    fn tell_one<Tree: LayoutGridContainer<CustomIdent = S>>(
        &self,
        tree: &mut Tree,
        subgrid: &Subgrid<S>,
        item: &GridItem,
        area: Size<Option<f32>>,
        gap: Size<f32>,
        [columns, rows]: [Option<&[GridTrack]>; 2],
        shims: Shims,
    ) {
        let of = |tree: &Tree, axis, names: &Option<Shared<[Vec<S>]>>, tracks: Option<&[GridTrack]>| {
            names.as_ref().map(|names| InheritedAxis {
                names: names.clone(),
                gap: gap.get(axis),
                tracks: tracks.map(|tracks| {
                    let around = around(tree, item.node, axis, subgrid.turn, area, gap.get(axis));
                    Span::of(axis, item, subgrid.turn, subgrid.rtl, self.rtl).tracks(tracks, around)
                }),
            })
        };
        let mut inherited = InheritedTracks {
            columns: of(tree, AbstractAxis::Inline, &subgrid.columns, columns),
            rows: of(tree, AbstractAxis::Block, &subgrid.rows, rows),
            shims,
        };
        if subgrid.turn.across {
            core::mem::swap(&mut inherited.columns, &mut inherited.rows);
        }
        tree.set_inherited_tracks(item.node, inherited);
    }

    /// Finds the subgrids among the items of lanes, each in the lanes it asks for, or else in the first. One that asks for none
    /// has no names from them, as which it would have depends on where it goes.
    pub fn find_in_lanes<Tree: LayoutGridContainer<CustomIdent = S>>(
        tree: &Tree,
        names: &NamedLineResolver<S>,
        items: &[GridItem],
        asked: &[Asked],
        rtl: bool,
    ) -> Self {
        let mut found = Self::find(tree, names, items, rtl);
        for subgrid in &mut found.list {
            if asked[subgrid.item].start.is_none() {
                for names in [&mut subgrid.columns, &mut subgrid.rows].into_iter().flatten() {
                    *names = core::iter::repeat_with(Vec::new).take(names.len()).collect();
                }
            }
        }
        found
    }

    /// Adds the items of the subgrids that lanes have to hold, with where each asks to be. The lanes' tracks are in `axis`;
    /// `area` is the area an item has, as far as that's known, and `room` how much there is.
    #[allow(clippy::too_many_arguments)]
    pub fn add_to_lanes<Tree: LayoutGridContainer<CustomIdent = S>>(
        &mut self,
        tree: &mut Tree,
        items: &mut Vec<GridItem>,
        asked: &mut Vec<Asked>,
        gap: Size<f32>,
        axis: AbstractAxis,
        area: Size<Option<f32>>,
        room: Size<AvailableSpace>,
    ) {
        self.tell(tree, items, gap, None, None, &[]);
        for subgrid in &mut self.list {
            let item = &items[subgrid.item];
            let (mut theirs, mut given) = items_for(tree, item, subgrid.turn, axis, area, room);
            let around = around(tree, item.node, axis, subgrid.turn, area, gap.get(axis));
            let item = &mut items[subgrid.item];
            item.subgridded
                .set(axis, Some(around.edges.sum() - around.margin.sum()));
            let span = Span::of(axis, item, subgrid.turn, subgrid.rtl, self.rtl);
            given.stand_ins = add_stand_ins(&mut theirs, item, &span, around.gap);
            subgrid.given = given;
            let place = asked[subgrid.item];
            for item in theirs {
                let item = span.item(item, around);
                asked.push(place.inside(item.placement_indexes(axis)));
                items.push(item);
            }
        }
    }

    /// Tells the subgrid that's item `index` of lanes where it is, in the lanes that `item` is in now: `tracks`, in `axis`.
    /// `along` is how long the lanes are, if that's known.
    #[allow(clippy::too_many_arguments)]
    pub fn tell_in_lanes<Tree: LayoutGridContainer<CustomIdent = S>>(
        &self,
        tree: &mut Tree,
        index: usize,
        item: &GridItem,
        gap: Size<f32>,
        axis: AbstractAxis,
        tracks: &[GridTrack],
        along: Option<f32>,
    ) {
        if let Ok(at) = self.list.binary_search_by_key(&index, |subgrid| subgrid.item) {
            self.tell_one_in_lanes(tree, &self.list[at], item, gap, axis, tracks, along, Shims::default());
        }
    }

    /// The same for one of them that's found.
    #[allow(clippy::too_many_arguments)]
    fn tell_one_in_lanes<Tree: LayoutGridContainer<CustomIdent = S>>(
        &self,
        tree: &mut Tree,
        subgrid: &Subgrid<S>,
        item: &GridItem,
        gap: Size<f32>,
        axis: AbstractAxis,
        tracks: &[GridTrack],
        along: Option<f32>,
        shims: Shims,
    ) {
        let reversed = axis == AbstractAxis::Inline && self.rtl;
        let across = length(area_in(tracks, item.placement_indexes(axis), reversed));
        let area = Size::NONE.with(axis, Some(across)).with(axis.other(), along);
        let tracks = match axis {
            AbstractAxis::Inline => [Some(tracks), None],
            AbstractAxis::Block => [None, Some(tracks)],
        };
        self.tell_one(tree, subgrid, item, area, gap, tracks, shims);
    }

    /// Puts the subgrids' items in the lanes that the subgrids are in now.
    pub fn follow_in_lanes(&self, items: &mut [GridItem], asked: &[Asked], axis: AbstractAxis) {
        let (own, theirs) = items.split_at_mut(self.own);
        let mut theirs = theirs.iter_mut().zip(&asked[self.own..]);
        for subgrid in &self.list {
            let start = own[subgrid.item].placement_indexes(axis).start as usize / 2;
            for (item, asked) in theirs.by_ref().take(subgrid.given.count()) {
                lanes::set_tracks(item, axis, asked.start.unwrap_or(start + asked.offset), asked.span);
            }
        }
    }

    /// Tells the subgrids where they are in lanes that everything is in now, and drops their items. `along` is how long the
    /// lanes are, if that's known.
    #[allow(clippy::too_many_arguments)]
    pub fn finish_in_lanes<Tree: LayoutGridContainer<CustomIdent = S>>(
        &self,
        tree: &mut Tree,
        items: &mut Vec<GridItem>,
        gap: Size<f32>,
        axis: AbstractAxis,
        tracks: &[GridTrack],
        along: Option<f32>,
    ) {
        let mut given = items[self.own..].iter();
        let shims: Vec<Shims> = self
            .list
            .iter()
            .map(|subgrid| subgrid.given.shims(&mut given))
            .collect();
        items.truncate(self.own);
        for (subgrid, shims) in self.list.iter().zip(shims) {
            let item = &items[subgrid.item];
            self.tell_one_in_lanes(tree, subgrid, item, gap, axis, tracks, along, shims);
        }
    }
}

/// Whether how big a track is depends on nothing.
fn is_fixed(track: &GridTrack) -> bool {
    !track.has_intrinsic_sizing_function() && !track.is_flexible() && !track.uses_percentage()
}

/// How long an area is in an axis.
fn length(area: Line<f32>) -> f32 {
    f32_max(area.end - area.start, 0.0)
}

/// What subgrid `node` has around its items in an axis of the grid it's in. `area` is its area there, and the grid's tracks
/// are `gap` apart: a percentage of what isn't known of it is nothing.
fn around<Tree: LayoutGridContainer>(
    tree: &Tree,
    node: NodeId,
    axis: AbstractAxis,
    turn: SubgridTurn,
    area: Size<Option<f32>>,
    gap: f32,
) -> Around {
    let style = tree.get_grid_child_style(node);
    let calc = |val, basis| tree.calc(val, basis);
    let margin = style.margin().resolve_or_zero(area.width, calc);
    let edges = margin
        + style.padding().resolve_or_zero(area.width, calc)
        + style.border().resolve_or_zero(area.width, calc)
        + style.scrollbar_gutter();
    drop(style);
    let sides = |sides: Rect<f32>| match axis {
        AbstractAxis::Inline => sides.horizontal_components(),
        AbstractAxis::Block => sides.vertical_components(),
    };
    let style = tree.get_grid_container_style(node);
    let own_axis = turn.own_axis(axis);
    let inherits = style
        .subgrid_lines(own_axis.as_abs_naive())
        .is_none_or(|own| own.inherits_gap);
    let own = match inherits {
        true => gap,
        false => style
            .gap()
            .get(own_axis)
            .resolve_or_zero(area.maybe_sub(edges.sum_axes()).get(axis), calc),
    };
    Around {
        edges: sides(edges),
        margin: sides(margin),
        gap: (own - gap) / 2.0,
    }
}

/// The items of subgrid `item` that the tracks of the grid it's in have to hold, those of the grid's `axis`, as the subgrid
/// places them itself. `area` is its area in the grid, as far as that's known, and `room` how much there is where it isn't.
fn items_for<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    item: &GridItem,
    turn: SubgridTurn,
    axis: AbstractAxis,
    area: Size<Option<f32>>,
    room: Size<AvailableSpace>,
) -> (Vec<GridItem>, Given) {
    let node = item.node;
    let own_axis = turn.own_axis(axis);
    let margin = item
        .margin
        .resolve_or_zero(area.width, |val, basis| tree.calc(val, basis))
        .sum_axes();
    let left = |axis: AbstractAxis| match area.get(axis) {
        Some(size) => AvailableSpace::Definite(f32_max(size - margin.get(axis), 0.0)),
        None => room
            .get(axis)
            .map_definite_value(|room| f32_max(room - margin.get(axis), 0.0)),
    };
    let available_space = Size {
        width: left(AbstractAxis::Inline),
        height: left(AbstractAxis::Block),
    };
    let mut known = item.known_dimensions(tree, area);
    let across = turn.own_axis(AbstractAxis::Inline);
    if own_axis == AbstractAxis::Block && known.get(across).is_none() {
        let width = tree.measure_child_size(
            node,
            known,
            area,
            available_space,
            SizingMode::InherentSize,
            across.as_abs_naive(),
            Line::FALSE,
        );
        known.set(across, Some(width));
    }
    let mut inputs = LayoutInput {
        run_mode: RunMode::ComputeSize,
        sizing_mode: SizingMode::InherentSize,
        axis: RequestedAxis::Both,
        known_dimensions: known,
        known_dimensions_are_definite: Size {
            width: true,
            height: true,
        },
        parent_size: area,
        available_space,
        vertical_margins_are_collapsible: Line::FALSE,
    };
    if turn.across {
        inputs = inputs.transpose();
    }
    tree.enter_subgrid(node);
    let given = own_items_for(tree, node, own_axis, inputs);
    tree.leave_subgrid(node);
    given
}

/// The items of subgrid `node` that another grid's tracks have to hold, those that are its own in `axis`. All here is as it
/// lays itself out.
fn own_items_for<Tree: LayoutGridContainer>(
    tree: &mut Tree,
    node: NodeId,
    axis: AbstractAxis,
    inputs: LayoutInput,
) -> (Vec<GridItem>, Given) {
    let inherited = tree.inherited_tracks(node);
    let inherited = inherited.as_deref();
    let is_sized = |axis| inherited.is_some_and(|inherited| inherited.is_sized(axis));
    let constants = compute_container_constants(tree, &tree.get_grid_container_style(node), inputs, inherited);
    if tree.get_grid_container_style(node).is_grid_lanes() {
        let items = lanes::items_for(tree, node, &constants, inherited);
        let given = Given {
            own: items.len(),
            ..Given::default()
        };
        return (items, given);
    }
    let Placed {
        names,
        mut items,
        mut columns,
        mut rows,
        ..
    } = place_items(tree, node, &constants, inherited);
    let rtl = constants.direction.is_rtl();
    let gap = used_gap(tree, node, inherited, constants.inner_node_size);
    let mut subgrids = Subgrids::find(tree, &names, &items, rtl);
    let own = items.len();

    if axis == AbstractAxis::Inline {
        // How tall an item's area is says how wide the item is, if its lines run down or it has proportions.
        let height = inputs.known_dimensions.height;
        let rows_known = is_sized(AbstractAxis::Block)
            || (inherited.is_none_or(|inherited| inherited.rows.is_none())
                && (height.is_some() || rows.iter().all(is_fixed)));
        if rows_known {
            if !is_sized(AbstractAxis::Block) {
                determine_if_item_crosses_flexible_or_intrinsic_tracks(&mut items, &columns, &rows);
                size_tracks(
                    tree,
                    AbstractAxis::Block,
                    &constants,
                    &mut columns,
                    &mut rows,
                    &mut items,
                );
            }
            place_rows(&constants, height.unwrap_or(0.0), &mut rows, inherited);
            for item in &mut items {
                *item = item.again();
                item.area = Some(length(area_in(&rows, item.row_indexes, false)));
            }
        }
        if !subgrids.is_empty() {
            subgrids.add_columns(tree, &mut items, gap, rows_known.then_some(&rows[..]));
            items.retain(|item| item.takes_part(AbstractAxis::Inline));
        }
        let given = Given {
            own: items.len(),
            ..Given::default()
        };
        return (items, given);
    }

    if !subgrids.is_empty() && !is_sized(AbstractAxis::Inline) {
        subgrids.add_columns(tree, &mut items, gap, None);
    }
    determine_if_item_crosses_flexible_or_intrinsic_tracks(&mut items, &columns, &rows);
    size_tracks(
        tree,
        AbstractAxis::Inline,
        &constants,
        &mut columns,
        &mut rows,
        &mut items,
    );
    place_columns(
        &constants,
        inputs.known_dimensions.width.unwrap_or(0.0),
        &mut columns,
        inherited,
    );
    for item in &mut items[..own] {
        item.area = Some(length(area_in(&columns, item.column_indexes, rtl)));
    }
    let mut nested = Vec::new();
    if !subgrids.is_empty() {
        subgrids.add_rows(tree, &mut items, gap, &columns, &rows);
        items.retain(|item| item.takes_part(AbstractAxis::Block));
        let rows = subgrids.list.into_iter().filter(|subgrid| subgrid.rows.is_some());
        nested.extend(rows.map(|subgrid| subgrid.given));
    }
    let given = Given {
        own,
        nested,
        stand_ins: 0,
    };
    (items, given)
}

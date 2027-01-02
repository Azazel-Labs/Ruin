//! Contains GridItem used to represent a single grid item during layout
use super::GridTrack;
use crate::flow::compute::common::alignment::child_baselines;
use crate::flow::compute::common::sizing_keyword::{SizingKeywordResolution, resolve_sizing_keyword};
use crate::flow::compute::grid::OriginZeroLine;
use crate::flow::compute::proportions::{Proportions, passed_on};
use crate::flow::geometry::AbstractAxis;
use crate::flow::geometry::{Line, Point, Rect, Size};
use crate::flow::style::CalcHandle;
use crate::flow::style::{AlignItems, AlignSelf, AvailableSpace, Dimension, LengthPercentageAuto, Overflow};
use crate::flow::tree::{LayoutPartialTree, LayoutPartialTreeExt, NodeId, OofCandidates, SizingMode};
use crate::flow::util::sys::f32_max;
use crate::flow::util::{MaybeMath, MaybeResolve, ResolveOrZero};
use crate::flow::{AlignItemsKeyword, BoxSizing, GridItemStyle, LengthPercentage};
use core::ops::Range;

/// The known_dimensions computed for a grid item for a given grid area size
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct KnownDimensionsCacheEntry {
    /// The grid area size that `known_dimensions` was computed for
    grid_area_size: Size<Option<f32>>,
    /// The cached known_dimensions
    known_dimensions: Size<Option<f32>>,
}

/// Represents a single grid item
#[derive(Debug)]
pub(in super::super) struct GridItem {
    /// The id of the node that this item represents
    pub node: NodeId,

    /// The index of the item in the children array
    pub source_order: u16,

    /// The item's definite row-start and row-end, as resolved by the placement algorithm
    /// (in origin-zero coordinates). Set by the placement algorithm.
    pub row: Line<OriginZeroLine>,
    /// The items definite column-start and column-end, as resolved by the placement algorithm
    /// (in origin-zero coordinates). Set by the placement algorithm.
    pub column: Line<OriginZeroLine>,

    /// Is it a compressible replaced element?
    /// <https://drafts.csswg.org/css-sizing-3/#min-content-zero>
    pub is_compressible_replaced: bool,
    /// Whether the item is a replaced element. Such items are not stretched by `normal` alignment.
    pub is_replaced: bool,
    /// Whether its width is a form control's own, stretched as `auto` would be (see
    /// [`CoreStyle::stretches_auto_width`](crate::flow::style::CoreStyle::stretches_auto_width))
    pub stretches_auto_width: bool,
    /// The item's overflow style
    pub overflow: Point<Overflow>,
    /// The item's box_sizing style
    pub box_sizing: BoxSizing,
    /// The item's size style
    pub size: Size<Dimension>,
    /// The item's min_size style
    pub min_size: Size<LengthPercentageAuto>,
    /// The item's max_size style
    pub max_size: Size<LengthPercentageAuto>,
    /// The item's aspect_ratio style
    pub aspect_ratio: Option<f32>,
    /// The sides its content makes longer than its proportions would
    pub grows: Size<bool>,
    /// The item's padding style
    pub padding: Rect<LengthPercentage>,
    /// The item's border style
    pub border: Rect<LengthPercentage>,
    /// The item's margin style
    pub margin: Rect<LengthPercentageAuto>,
    /// The item's align_self property, or the parent's align_items property if it is `None`
    pub align_self: AlignSelf,
    /// The item's justify_self property, or the parent's justify_items property if it is `None`
    pub justify_self: AlignSelf,
    /// The item's first baseline (horizontal), measured from the top of its border box. Set from the item's
    /// intrinsic layout when resolving baseline alignment during track sizing, then from its final layout.
    pub baseline: Option<f32>,
    /// The item's last baseline, measured as `baseline` is. Set from its final layout.
    pub last_baseline: Option<f32>,
    /// Shim for baseline alignment that acts like an extra top margin, or bottom margin with `last baseline`
    /// TODO: Support vertical text baselines
    pub baseline_shim: f32,

    /// The item's definite row-start and row-end (same as `row` field, except in a different coordinate system)
    /// (as indexes into the `Vec<GridTrack>` stored in a grid's AbstractAxisTracks)
    pub row_indexes: Line<u16>,
    /// The items definite column-start and column-end (same as `column` field, except in a different coordinate system)
    /// (as indexes into the `Vec<GridTrack>` stored in a grid's AbstractAxisTracks)
    pub column_indexes: Line<u16>,

    /// Whether the item crosses a flexible row
    pub crosses_flexible_row: bool,
    /// Whether the item crosses a flexible column
    pub crosses_flexible_column: bool,
    /// Whether the item crosses a intrinsic row
    pub crosses_intrinsic_row: bool,
    /// Whether the item crosses a intrinsic column
    pub crosses_intrinsic_column: bool,

    // Caches for intrinsic size computation. These caches are only valid for a single run of the track-sizing algorithm.
    /// Cache for the known_dimensions input to intrinsic sizing computation
    pub grid_area_size_cache: Option<Size<Option<f32>>>,
    /// Cache for the known_dimensions passed to the child when computing its intrinsic contributions, stored along with
    /// the grid area size it was computed for. Must be cleared whenever `baseline_shim` changes.
    pub known_dimensions_cache: Option<KnownDimensionsCacheEntry>,
    /// Cache for the min-content size
    pub min_content_contribution_cache: Size<Option<f32>>,
    /// Cache for the minimum contribution
    pub minimum_contribution_cache: Size<Option<f32>>,
    /// Cache for the max-content size
    pub max_content_contribution_cache: Size<Option<f32>>,

    /// What it needs in an axis in which it's a subgrid: the tracks are sized to its items instead, but for its own padding,
    /// border and scroll bar, which this is. `None` in an axis in which it isn't one.
    pub subgridded: Size<Option<f32>>,
    /// If it's no item of this grid's own but one of a subgrid in it, the axis in which it has nothing to do with this
    /// grid's tracks
    pub apart: Option<AbstractAxis>,
    /// Whether its lines run across this grid's, as an item's of a subgrid may: its columns are this grid's rows then, and
    /// its sizes are the other way round
    pub across: bool,
    /// If it has nothing to do with this grid's tracks in an axis, how big its area is in its own, if that's known
    pub area: Option<f32>,
    /// What lies between it and the edges of the tracks it's in, if it's an item of a subgrid: the subgrid's margin, border
    /// and padding, and what its gaps are wider by
    pub extra: Size<f32>,
    /// How much of that is above it
    pub extra_top: f32,
    /// What there is more of it in lanes that the subgrid could be in any of
    pub extra_in_lanes: Size<f32>,
    /// If it's an item of a subgrid of lanes that hasn't put it in one yet, and this is one of the places it could go: which of
    /// the subgrid's edges it could get to, its first and its last
    pub could_reach: Option<Line<bool>>,

    /// Final y position, excluding any relative offset (which does not affect the container's baseline).
    /// Used to compute baseline alignment for the container.
    pub y_position: f32,
    /// Final height. Used to compute baseline alignment for the container.
    pub height: f32,

    /// Out-of-flow candidates bubbled out of this item's subtree (anchors relative to the
    /// container's border box)
    pub oof_candidates: OofCandidates,
}

impl GridItem {
    /// Create a new item from its style. Its placement (`row`/`column`) is filled in by the placement algorithm.
    pub fn new_with_style_and_order<S: GridItemStyle>(
        node: NodeId,
        style: S,
        parent_align_items: AlignItems,
        parent_justify_items: AlignItems,
        source_order: u16,
    ) -> Self {
        const UNPLACED: Line<OriginZeroLine> = Line {
            start: OriginZeroLine(0),
            end: OriginZeroLine(0),
        };
        GridItem {
            node,
            source_order,
            row: UNPLACED,
            column: UNPLACED,
            is_compressible_replaced: style.is_compressible_replaced(),
            is_replaced: style.is_replaced(),
            stretches_auto_width: style.stretches_auto_width(),
            overflow: style.overflow(),
            box_sizing: style.box_sizing(),
            size: style.size(),
            min_size: style.min_size(),
            max_size: style.max_size(),
            aspect_ratio: style.aspect_ratio(),
            grows: style.grows_past_proportions(),
            padding: style.padding(),
            border: style.border(),
            margin: style.margin(),
            align_self: style.align_self().unwrap_or(parent_align_items),
            justify_self: style.justify_self().unwrap_or(parent_justify_items),
            baseline: None,
            last_baseline: None,
            baseline_shim: 0.0,
            row_indexes: Line { start: 0, end: 0 }, // Properly initialised later
            column_indexes: Line { start: 0, end: 0 }, // Properly initialised later
            crosses_flexible_row: false,            // Properly initialised later
            crosses_flexible_column: false,         // Properly initialised later
            crosses_intrinsic_row: false,           // Properly initialised later
            crosses_intrinsic_column: false,        // Properly initialised later
            grid_area_size_cache: None,
            min_content_contribution_cache: Size::NONE,
            max_content_contribution_cache: Size::NONE,
            known_dimensions_cache: None,
            minimum_contribution_cache: Size::NONE,
            subgridded: Size::NONE,
            apart: None,
            across: false,
            area: None,
            extra: Size::ZERO,
            extra_top: 0.0,
            extra_in_lanes: Size::ZERO,
            could_reach: None,
            y_position: 0.0,
            height: 0.0,
            oof_candidates: OofCandidates::NONE,
        }
    }

    /// An item in this one's place that stands for others too: with no margins and none of its contributions known,
    /// for whoever makes it to say, margins and all. `area` is what they're measured in.
    pub fn standing_for_others(&self, area: Size<Option<f32>>) -> Self {
        GridItem {
            margin: Rect {
                left: LengthPercentageAuto::length(0.0),
                right: LengthPercentageAuto::length(0.0),
                top: LengthPercentageAuto::length(0.0),
                bottom: LengthPercentageAuto::length(0.0),
            },
            baseline_shim: 0.0,
            grid_area_size_cache: Some(area),
            known_dimensions_cache: None,
            min_content_contribution_cache: Size::NONE,
            max_content_contribution_cache: Size::NONE,
            minimum_contribution_cache: Size::NONE,
            oof_candidates: OofCandidates::NONE,
            ..*self
        }
    }

    /// Makes it a subgrid in the axis: its tracks there are this grid's, whatever its size, limits and alignment say. It
    /// fills its area.
    /// <https://drafts.csswg.org/css-grid-2/#subgrid-box-alignment>
    pub fn subgrid(&mut self, axis: AbstractAxis) {
        let zero = |margin: &mut LengthPercentageAuto| {
            if margin.is_auto() {
                *margin = LengthPercentageAuto::length(0.0);
            }
        };
        self.subgridded.set(axis, Some(0.0));
        self.size.set(axis, Dimension::auto());
        self.min_size.set(axis, LengthPercentageAuto::auto());
        self.max_size.set(axis, LengthPercentageAuto::auto());
        self.stretches_auto_width = false;
        match axis {
            AbstractAxis::Inline => {
                zero(&mut self.margin.left);
                zero(&mut self.margin.right);
                self.justify_self = AlignSelf::STRETCH;
            }
            AbstractAxis::Block => {
                zero(&mut self.margin.top);
                zero(&mut self.margin.bottom);
                self.align_self = AlignSelf::STRETCH;
            }
        }
        if self.subgridded.width.is_some() && self.subgridded.height.is_some() {
            self.aspect_ratio = None;
        }
    }

    /// Whether it's a subgrid in either axis
    #[inline(always)]
    pub fn is_subgrid(&self) -> bool {
        self.subgridded.width.is_some() || self.subgridded.height.is_some()
    }

    /// Whether the tracks of the axis have it to hold
    #[inline(always)]
    pub fn takes_part(&self, axis: AbstractAxis) -> bool {
        self.apart != Some(axis)
    }

    /// What the grid's `axis` is to the item
    #[inline(always)]
    pub fn own_axis(&self, axis: AbstractAxis) -> AbstractAxis {
        if self.across { axis.other() } else { axis }
    }

    /// The same item once more, with none of its contributions known.
    pub fn again(&self) -> Self {
        GridItem {
            baseline: None,
            last_baseline: None,
            baseline_shim: 0.0,
            grid_area_size_cache: None,
            known_dimensions_cache: None,
            min_content_contribution_cache: Size::NONE,
            max_content_contribution_cache: Size::NONE,
            minimum_contribution_cache: Size::NONE,
            oof_candidates: OofCandidates::NONE,
            ..*self
        }
    }

    /// Whether the item has an auto margin in the block axis
    #[inline(always)]
    pub fn has_auto_block_margin(&self) -> bool {
        self.margin.top.is_auto() || self.margin.bottom.is_auto()
    }

    /// Whether the item's block size depends on the size of its row(s), creating a cyclic
    /// dependency with baseline alignment (which affects row sizing). Per
    /// <https://www.w3.org/TR/css-grid-1/#row-align> such items do not participate in baseline
    /// alignment and are aligned using their fallback alignment instead.
    #[inline(always)]
    pub fn has_cyclic_block_size_dependency(&self) -> bool {
        self.size.height.0.uses_percentage() && (self.crosses_intrinsic_row || self.crosses_flexible_row)
    }

    /// Returns true if the item participates in baseline alignment: it has `align-self: baseline` or `last baseline`
    /// and neither of its block-axis margins are `auto`.
    /// See <https://www.w3.org/TR/css-align-3/#baseline-align-self>
    #[inline(always)]
    pub fn participates_in_baseline_alignment(&self) -> bool {
        matches!(
            self.align_self.keyword,
            AlignItemsKeyword::Baseline | AlignItemsKeyword::LastBaseline
        ) && !self.across
            && !self.has_auto_block_margin()
            && !self.has_cyclic_block_size_dependency()
    }

    /// Whether it's aligned by its last baseline, with those that end in the same row
    #[inline(always)]
    pub fn shares_last_baseline(&self) -> bool {
        self.align_self.keyword == AlignItemsKeyword::LastBaseline
    }

    /// This item's placement in the specified axis in OriginZero coordinates
    pub fn placement(&self, axis: AbstractAxis) -> Line<OriginZeroLine> {
        match axis {
            AbstractAxis::Block => self.row,
            AbstractAxis::Inline => self.column,
        }
    }

    /// This item's placement in the specified axis as GridTrackVec indices
    pub fn placement_indexes(&self, axis: AbstractAxis) -> Line<u16> {
        match axis {
            AbstractAxis::Block => self.row_indexes,
            AbstractAxis::Inline => self.column_indexes,
        }
    }

    /// Returns a range which can be used as an index into the GridTrackVec in the specified axis
    /// which will produce a sub-slice of covering all the tracks and lines that this item spans
    /// excluding the lines that bound it.
    pub fn track_range_excluding_lines(&self, axis: AbstractAxis) -> Range<usize> {
        let indexes = self.placement_indexes(axis);
        (indexes.start as usize + 1)..(indexes.end as usize)
    }

    /// Whether any track spanned by this item in the specified axis satisfies `predicate`
    pub fn spans_track_matching(
        &self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        predicate: impl Fn(&GridTrack) -> bool,
    ) -> bool {
        axis_tracks[self.track_range_excluding_lines(axis)]
            .iter()
            .any(predicate)
    }

    /// Returns the number of tracks that this item spans in the specified axis
    pub fn span(&self, axis: AbstractAxis) -> u16 {
        match axis {
            AbstractAxis::Block => self.row.span(),
            AbstractAxis::Inline => self.column.span(),
        }
    }

    /// Returns the pre-computed value indicating whether the grid item crosses a flexible track in
    /// the specified axis
    pub fn crosses_flexible_track(&self, axis: AbstractAxis) -> bool {
        match axis {
            AbstractAxis::Inline => self.crosses_flexible_column,
            AbstractAxis::Block => self.crosses_flexible_row,
        }
    }

    /// Returns the pre-computed value indicating whether the grid item crosses an intrinsic track in
    /// the specified axis
    pub fn crosses_intrinsic_track(&self, axis: AbstractAxis) -> bool {
        match axis {
            AbstractAxis::Inline => self.crosses_intrinsic_column,
            AbstractAxis::Block => self.crosses_intrinsic_row,
        }
    }

    /// For an item spanning multiple tracks, the upper limit used to calculate its limited min-/max-content contribution is the
    /// sum of the fixed max track sizing functions of any tracks it spans, and is applied if it only spans such tracks.
    pub fn spanned_track_limit(
        &mut self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        axis_parent_size: Option<f32>,
        resolve_calc_value: &dyn Fn(CalcHandle, f32) -> f32,
    ) -> Option<f32> {
        let spanned_tracks = &axis_tracks[self.track_range_excluding_lines(axis)];
        let tracks_all_fixed = spanned_tracks.iter().all(|track| {
            track
                .max_track_sizing_function
                .definite_limit(axis_parent_size, resolve_calc_value)
                .is_some()
        });
        if tracks_all_fixed {
            let limit: f32 = spanned_tracks
                .iter()
                .map(|track| {
                    track
                        .max_track_sizing_function
                        .definite_limit(axis_parent_size, resolve_calc_value)
                        .unwrap()
                })
                .sum();
            Some(limit)
        } else {
            None
        }
    }

    /// Similar to the spanned_track_limit, but excludes FitContent arguments from the limit.
    /// Used to clamp the automatic minimum contributions of an item
    pub fn spanned_fixed_track_limit(
        &mut self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        axis_parent_size: Option<f32>,
        resolve_calc_value: &dyn Fn(CalcHandle, f32) -> f32,
    ) -> Option<f32> {
        let spanned_tracks = &axis_tracks[self.track_range_excluding_lines(axis)];
        let tracks_all_fixed = spanned_tracks.iter().all(|track| {
            track
                .max_track_sizing_function
                .definite_value(axis_parent_size, resolve_calc_value)
                .is_some()
        });
        if tracks_all_fixed {
            let limit: f32 = spanned_tracks
                .iter()
                .map(|track| {
                    track
                        .max_track_sizing_function
                        .definite_value(axis_parent_size, resolve_calc_value)
                        .unwrap()
                })
                .sum();
            Some(limit)
        } else {
            None
        }
    }

    /// Retrieve the known_dimensions for the given grid area size from the cache or compute them.
    /// The min-content and max-content contributions of an item are both computed from the same known_dimensions.
    #[inline]
    fn known_dimensions_cached(
        &mut self,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
    ) -> Size<Option<f32>> {
        if let Some(entry) = self.known_dimensions_cache
            && entry.grid_area_size == grid_area_size
        {
            return entry.known_dimensions;
        }
        let known_dimensions = self.known_dimensions(tree, grid_area_size);
        self.known_dimensions_cache = Some(KnownDimensionsCacheEntry {
            grid_area_size,
            known_dimensions,
        });
        known_dimensions
    }

    /// Whether the given self-alignment stretches the item: `stretch`, or `normal` unless the item is replaced
    #[inline(always)]
    fn is_stretch_aligned(&self, alignment: AlignSelf) -> bool {
        match alignment.keyword {
            AlignItemsKeyword::Stretch => true,
            AlignItemsKeyword::Normal => !self.is_replaced,
            _ => false,
        }
    }

    /// Compute the known_dimensions to be passed to the child sizing functions
    /// The key thing that is being done here is applying stretch alignment, which is necessary to
    /// allow percentage sizes further down the tree to resolve properly in some cases
    pub fn known_dimensions(
        &self,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
    ) -> Size<Option<f32>> {
        let margins = self.margins_axis_sums_with_baseline_shims(grid_area_size.width, tree);

        let aspect_ratio = self.aspect_ratio;
        // CSS resolves percentage padding and border against the inline size of the containing
        // block. For a grid item under intrinsic measurement, that inline-size basis is the grid
        // area's width when it is definite.
        // Spec:
        // https://www.w3.org/TR/css-grid-1/#item-margins
        // https://www.w3.org/TR/CSS22/box.html#padding-properties
        let padding = self
            .padding
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let border = self
            .border
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let padding_border_size = (padding + border).sum_axes();
        let box_sizing_adjustment = if self.box_sizing == BoxSizing::ContentBox {
            padding_border_size
        } else {
            Size::ZERO
        };
        let inherent_size = self
            .size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis))
            .maybe_add(box_sizing_adjustment);
        let own_size = self
            .size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let own_max = self
            .max_size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis));
        let [min_size, max_size] = passed_on(
            self.min_size
                .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis)),
            own_max,
            aspect_ratio,
            || own_size,
        )
        .map(|limit| limit.maybe_add(box_sizing_adjustment));
        // The size of the item is floored by its padding and border
        let min_size = min_size
            .or(padding_border_size.map(Some))
            .maybe_max(padding_border_size);

        let proportions = aspect_ratio.map(|ratio| {
            Proportions::new(
                ratio,
                box_sizing_adjustment,
                self.grows,
                own_max.maybe_add(box_sizing_adjustment),
            )
        });
        let in_proportion = |tree: &mut _, size: Size<Option<f32>>| match proportions {
            Some(proportions) => proportions.complete(tree, self.node, size, [min_size, max_size], grid_area_size),
            None => size,
        };
        let grid_area_minus_item_margins_size = grid_area_size.maybe_sub(margins).maybe_max(Size::ZERO);
        let mut inherent_size = inherent_size;
        if proportions.is_some() {
            // Asked in so many words to fill its area, it does, whatever its proportions.
            if self.justify_self.keyword == AlignItemsKeyword::Stretch
                && self.size.width.is_auto()
                && !self.margin.left.is_auto()
                && !self.margin.right.is_auto()
            {
                inherent_size.width = grid_area_minus_item_margins_size.width;
            }
            if self.align_self.keyword == AlignItemsKeyword::Stretch
                && self.size.height.is_auto()
                && !self.margin.top.is_auto()
                && !self.margin.bottom.is_auto()
            {
                inherent_size.height = grid_area_minus_item_margins_size.height;
            }
            inherent_size = in_proportion(tree, inherent_size);
        }

        // A form control's own width gives way to its grid area's, where that is known, as an `auto` one would.
        let control_stretch = (self.stretches_auto_width
            && !self.margin.left.is_auto()
            && !self.margin.right.is_auto()
            && self.is_stretch_aligned(self.justify_self))
        .then_some(grid_area_minus_item_margins_size.width)
        .flatten();

        // If node is absolutely positioned and width is not set explicitly, then deduce it
        // from left, right and container_content_box if both are set.
        let width = control_stretch.or(inherent_size.width).or_else(|| {
            // A width that is a sizing keyword is not auto, so it does not stretch. The stretch
            // keyword resolves to an exact width; the others resolve during content measurement.
            if self.size.width.is_sizing_keyword() {
                return match resolve_sizing_keyword(
                    self.size.width,
                    grid_area_minus_item_margins_size.width,
                    grid_area_size.width,
                    margins.width,
                    |val, basis| tree.calc(val, basis),
                ) {
                    Some(SizingKeywordResolution::Exact(width)) => Some(width),
                    _ => None,
                };
            }

            // Apply width based on stretch alignment if:
            //  - Alignment style is "stretch" or "normal". Note that "normal" is treated as "stretch"
            //    here regardless of whether the item has a preferred size or aspect ratio in this axis,
            //    which differs from the rule used when the item is finally aligned (see `align_and_position_item`).
            //    Replaced elements are not stretched by "normal".
            //  - The node is not absolutely positioned
            //  - The node does not have auto margins in this axis.
            if !self.margin.left.is_auto() && !self.margin.right.is_auto() && self.is_stretch_aligned(self.justify_self)
            {
                return grid_area_minus_item_margins_size.width;
            }

            None
        });
        // Reapply aspect ratio after stretch and absolute position width adjustments
        let height = inherent_size.height;
        let Size { width, height } = in_proportion(tree, Size { width, height });

        let height = height.or_else(|| {
            // A height that is a sizing keyword is not auto, so it does not stretch. The stretch
            // keyword resolves to an exact height; the others resolve during content measurement.
            if self.size.height.is_sizing_keyword() {
                return match resolve_sizing_keyword(
                    self.size.height,
                    grid_area_minus_item_margins_size.height,
                    grid_area_size.height,
                    margins.height,
                    |val, basis| tree.calc(val, basis),
                ) {
                    Some(SizingKeywordResolution::Exact(height)) => Some(height),
                    _ => None,
                };
            }

            // Apply height based on stretch alignment if:
            //  - Alignment style is "stretch" or "normal" (see the note on width above)
            //  - The node is not absolutely positioned
            //  - The node does not have auto margins in this axis.
            if !self.margin.top.is_auto() && !self.margin.bottom.is_auto() && self.is_stretch_aligned(self.align_self) {
                return grid_area_minus_item_margins_size.height;
            }

            None
        });
        // Reapply aspect ratio after stretch and absolute position height adjustments
        let Size { width, height } = in_proportion(tree, Size { width, height });

        // Clamp size by min and max width/height
        let max_size = proportions.map_or(max_size, |proportions| proportions.settled(max_size));
        let Size { width, height } = Size { width, height }.maybe_clamp(min_size, max_size);

        Size { width, height }
    }

    /// Returns the grid area's size in the specified axis when every spanned track has a definite fixed size.
    ///
    /// During intrinsic sizing, percentages on grid items resolve against the size of the grid area,
    /// not the grid container. If the spanned tracks in an axis are not all definite yet, the grid
    /// area is still indefinite in that axis and percentage-dependent values must stay unresolved here.
    ///
    /// Spec:
    /// <https://www.w3.org/TR/css-grid-1/#grid-item-sizing>
    /// <https://www.w3.org/TR/css-grid-1/#algo-overview>
    ///
    /// Compute the available_space to be passed to the child sizing functions
    /// These are estimates based on either the max track sizing function or the provisional base size in the opposite
    /// axis to the one currently being sized.
    /// <https://www.w3.org/TR/css-grid-1/#algo-overview>
    pub fn grid_area_size(
        &self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        other_axis_tracks: &[GridTrack],
        available_space: Size<Option<f32>>,
        get_track_size_estimate: impl Fn(&GridTrack, Option<f32>) -> Option<f32>,
        resolve_calc_value: &impl Fn(CalcHandle, f32) -> f32,
    ) -> Size<Option<f32>> {
        let mut size = Size::NONE;
        size.set(
            axis,
            axis_tracks[self.track_range_excluding_lines(axis)]
                .iter()
                .map(|track| {
                    let min_size = track
                        .min_track_sizing_function
                        .definite_value(available_space.get(axis), resolve_calc_value)?;
                    let max_size = track
                        .max_track_sizing_function
                        .definite_value(available_space.get(axis), resolve_calc_value)?;

                    if min_size == max_size {
                        Some(track.base_size)
                    } else {
                        None
                    }
                })
                .sum::<Option<f32>>(),
        );

        size.set(
            axis.other(),
            other_axis_tracks[self.track_range_excluding_lines(axis.other())]
                .iter()
                .map(|track| {
                    get_track_size_estimate(track, available_space.get(axis.other()))
                        .map(|size| size + track.content_alignment_adjustment)
                })
                .sum::<Option<f32>>(),
        );

        match self.apart {
            None => size,
            Some(apart) => self.area_in_subgrid(size, apart),
        }
    }

    /// The area of an item of a subgrid, whose tracks here are `size` in all: less what the subgrid has around it, and as
    /// its own tracks have it in the axis it's apart in.
    pub fn area_in_subgrid(&self, size: Size<Option<f32>>, apart: AbstractAxis) -> Size<Option<f32>> {
        let mut size = if self.across { size.transpose() } else { size };
        size = size.maybe_sub(self.extra).maybe_max(Size::ZERO);
        size.set(self.own_axis(apart), self.area);
        size
    }

    /// Retrieve the available_space from the cache or compute them using the passed parameters
    pub fn grid_area_size_cached(
        &mut self,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        other_axis_tracks: &[GridTrack],
        available_space: Size<Option<f32>>,
        get_track_size_estimate: impl Fn(&GridTrack, Option<f32>) -> Option<f32>,
        resolve_calc_value: &impl Fn(CalcHandle, f32) -> f32,
    ) -> Size<Option<f32>> {
        self.grid_area_size_cache.unwrap_or_else(|| {
            let grid_area_size = self.grid_area_size(
                axis,
                axis_tracks,
                other_axis_tracks,
                available_space,
                get_track_size_estimate,
                resolve_calc_value,
            );
            self.grid_area_size_cache = Some(grid_area_size);
            grid_area_size
        })
    }

    /// Compute the item's resolved margins for size contributions. Horizontal percentage margins always resolve
    /// to zero if the container size is indefinite as otherwise this would introduce a cyclic dependency.
    #[inline]
    pub fn margins_axis_sums_with_baseline_shims(
        &self,
        inner_node_width: Option<f32>,
        tree: &impl LayoutPartialTree,
    ) -> Size<f32> {
        Rect {
            left: self
                .margin
                .left
                .resolve_or_zero(Some(0.0), |val, basis| tree.calc(val, basis)),
            right: self
                .margin
                .right
                .resolve_or_zero(Some(0.0), |val, basis| tree.calc(val, basis)),
            top: self
                .margin
                .top
                .resolve_or_zero(inner_node_width, |val, basis| tree.calc(val, basis))
                + self.baseline_shim,
            bottom: self
                .margin
                .bottom
                .resolve_or_zero(inner_node_width, |val, basis| tree.calc(val, basis)),
        }
        .sum_axes()
    }

    /// How much of its left and right margins there is in an area.
    pub fn margin_across(&self, tree: &impl LayoutPartialTree, area: Size<Option<f32>>) -> f32 {
        let margin = self
            .margin
            .resolve_or_zero(area.width, |val, basis| tree.calc(val, basis));
        margin.horizontal_axis_sum()
    }

    /// Compute the item's min content contribution from the provided parameters
    pub fn min_content_contribution(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        if let Some(size) = self.subgridded.get(axis) {
            return size;
        }
        let known_dimensions = self.known_dimensions_cached(tree, grid_area_size);
        // If the item's size in the axis being measured is already known then that size is its contribution,
        // and we can avoid calling into the child entirely.
        if let Some(size) = known_dimensions.get(axis) {
            return size;
        }
        // The child sees the grid area as its containing block during intrinsic measurement, so
        // percentage box properties resolve against the grid area when that size is definite.
        // Spec:
        // https://www.w3.org/TR/css-grid-1/#grid-item-sizing
        // https://www.w3.org/TR/css-grid-1/#algo-overview
        tree.measure_child_size(
            self.node,
            known_dimensions,
            grid_area_size,
            self.keyword_adjusted_available_space(
                grid_area_size,
                self.available_space_minus_margins(grid_area_size, available_space, tree)
                    .map(|opt| match opt {
                        Some(size) => AvailableSpace::Definite(size),
                        None => AvailableSpace::MinContent,
                    }),
                tree,
            ),
            SizingMode::InherentSize,
            axis.as_abs_naive(),
            Line::FALSE,
        )
    }

    /// Forgets its contributions to the tracks of the grid's `axis`.
    pub fn forget_contributions(&mut self, axis: AbstractAxis) {
        let axis = self.own_axis(axis);
        self.min_content_contribution_cache.set(axis, None);
        self.max_content_contribution_cache.set(axis, None);
        self.minimum_contribution_cache.set(axis, None);
    }

    /// Measures the item again in the grid's `axis`, in an area that may be another than before. Returns whether its min
    /// content contribution is.
    pub fn contributes_anew(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
    ) -> bool {
        let own_axis = self.own_axis(axis);
        let available_space = grid_area_size.with(own_axis, None);
        let new = self.min_content_contribution(own_axis, tree, grid_area_size, available_space);
        let has_changed = Some(new) != self.min_content_contribution_cache.get(own_axis);
        self.forget_contributions(axis);
        self.grid_area_size_cache = Some(grid_area_size);
        self.min_content_contribution_cache.set(own_axis, Some(new));
        has_changed
    }

    /// Retrieve the item's min content contribution from the cache or compute it using the provided parameters
    #[inline]
    pub fn min_content_contribution_cached(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        self.min_content_contribution_cache.get(axis).unwrap_or_else(|| {
            let size = self.min_content_contribution(axis, tree, grid_area_size, available_space);
            self.min_content_contribution_cache.set(axis, Some(size));
            size
        })
    }

    /// Compute the item's max content contribution from the provided parameters
    pub fn max_content_contribution(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        if let Some(size) = self.subgridded.get(axis) {
            return size;
        }
        let known_dimensions = self.known_dimensions_cached(tree, grid_area_size);
        // If the item's size in the axis being measured is already known then that size is its contribution,
        // and we can avoid calling into the child entirely.
        if let Some(size) = known_dimensions.get(axis) {
            return size;
        }
        // See the min-content path above. Max-content measurement uses the same containing-block
        // basis so percentage-dependent item geometry is measured from the grid area rather than
        // from the container.
        tree.measure_child_size(
            self.node,
            known_dimensions,
            grid_area_size,
            self.keyword_adjusted_available_space(
                grid_area_size,
                self.available_space_minus_margins(grid_area_size, available_space, tree)
                    .map(|opt| match opt {
                        Some(size) => AvailableSpace::Definite(size),
                        None => AvailableSpace::MaxContent,
                    }),
                tree,
            ),
            SizingMode::InherentSize,
            axis.as_abs_naive(),
            Line::FALSE,
        )
    }

    /// Subtract the item's margins (and baseline shim) from the definite axes of the space available
    /// to the item's margin box, giving the available space that is passed to the item.
    /// As when the item is laid out into its final position, margins resolve against the width
    /// of the grid area and `auto` margins are treated as zero.
    #[inline]
    fn available_space_minus_margins(
        &self,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
        tree: &impl LayoutPartialTree,
    ) -> Size<Option<f32>> {
        if available_space.width.is_none() && available_space.height.is_none() {
            return available_space;
        }
        let margin = self
            .margin
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        Size {
            width: available_space
                .width
                .map(|width| f32_max(width - margin.horizontal_axis_sum(), 0.0)),
            height: available_space
                .height
                .map(|height| f32_max(height - margin.vertical_axis_sum() - self.baseline_shim, 0.0)),
        }
    }

    /// Override the available space in each axis whose size style is a sizing keyword that
    /// measures the item under a specific available space constraint
    /// (min-content, max-content, fit-content, fit-content(...))
    fn keyword_adjusted_available_space(
        &self,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        tree: &impl LayoutPartialTree,
    ) -> Size<AvailableSpace> {
        if !self.size.width.is_sizing_keyword() && !self.size.height.is_sizing_keyword() {
            return available_space;
        }
        let margins = self.margins_axis_sums_with_baseline_shims(grid_area_size.width, tree);
        let mut adjusted = available_space;
        for axis in [AbstractAxis::Inline, AbstractAxis::Block] {
            let size_style = self.size.get(axis);
            if !size_style.is_sizing_keyword() {
                continue;
            }
            let stretch_size = grid_area_size.get(axis).maybe_sub(margins.get(axis)).maybe_max(0.0);
            if let Some(SizingKeywordResolution::Measure(available)) = resolve_sizing_keyword(
                size_style,
                stretch_size,
                grid_area_size.get(axis),
                margins.get(axis),
                |val, basis| tree.calc(val, basis),
            ) {
                adjusted.set(axis, available);
            }
        }
        adjusted
    }

    /// How far the line that the item is aligned by is, laid out as wide as `columns` have it: its first, from the top of its
    /// border box, or its last, from the bottom. The bottom of the box is in place of one if it has no line.
    pub fn aligned_baseline(
        &self,
        tree: &mut impl LayoutPartialTree,
        columns: &[GridTrack],
        rows: &[GridTrack],
        inner_node_size: Size<Option<f32>>,
    ) -> f32 {
        let width = columns[self.track_range_excluding_lines(AbstractAxis::Inline)]
            .iter()
            .map(|track| track.base_size + track.content_alignment_adjustment)
            .sum::<f32>();
        // The rows aren't sized yet: how tall the item's area is is known where they all have a fixed height.
        let height = rows[self.track_range_excluding_lines(AbstractAxis::Block)]
            .iter()
            .map(|track| {
                let calc = |val, basis| tree.calc(val, basis);
                let least = track
                    .min_track_sizing_function
                    .definite_value(inner_node_size.height, calc)?;
                let most = track
                    .max_track_sizing_function
                    .definite_value(inner_node_size.height, calc)?;
                (least == most).then_some(least)
            })
            .sum::<Option<f32>>();
        let mut area = Size {
            width: Some(width),
            height,
        };
        if let Some(apart) = self.apart {
            area = self.area_in_subgrid(area, apart);
        }
        let known_dimensions = self.known_dimensions(tree, area);
        let room = self
            .available_space_minus_margins(area, area, tree)
            .map(|opt| match opt {
                Some(size) => AvailableSpace::Definite(size),
                None => AvailableSpace::MinContent,
            });
        let room = self.keyword_adjusted_available_space(area, room, tree);
        let laid = tree.perform_child_layout(
            self.node,
            known_dimensions,
            area,
            room,
            SizingMode::InherentSize,
            Line::FALSE,
        );
        let height = laid.size.height;
        let baselines = child_baselines(laid.baselines, height, self.overflow.y);
        if self.shares_last_baseline() {
            height - baselines.last.unwrap_or(height)
        } else {
            baselines.first.unwrap_or(height)
        }
    }

    /// Retrieve the item's max content contribution from the cache or compute it using the provided parameters
    #[inline]
    pub fn max_content_contribution_cached(
        &mut self,
        axis: AbstractAxis,
        tree: &mut impl LayoutPartialTree,
        grid_area_size: Size<Option<f32>>,
        available_space: Size<Option<f32>>,
    ) -> f32 {
        self.max_content_contribution_cache.get(axis).unwrap_or_else(|| {
            let size = self.max_content_contribution(axis, tree, grid_area_size, available_space);
            self.max_content_contribution_cache.set(axis, Some(size));
            size
        })
    }

    /// The minimum contribution of an item is the smallest outer size it can have.
    /// Specifically:
    ///   - If the item’s computed preferred size behaves as auto or depends on the size of its containing block in the relevant axis:
    ///     Its minimum contribution is the outer size that would result from assuming the item’s used minimum size as its preferred size;
    ///   - Else the item’s minimum contribution is its min-content contribution.
    ///
    /// Because the minimum contribution often depends on the size of the item’s content, it is considered a type of intrinsic size contribution.
    /// See: <https://www.w3.org/TR/css-grid-1/#min-size-auto>
    pub fn minimum_contribution(
        &mut self,
        tree: &mut impl LayoutPartialTree,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        grid_area_size: Size<Option<f32>>,
        inner_node_size: Size<Option<f32>>,
    ) -> f32 {
        if let Some(size) = self.subgridded.get(axis) {
            return size;
        }
        let padding = self
            .padding
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let border = self
            .border
            .resolve_or_zero(grid_area_size.width, |val, basis| tree.calc(val, basis));
        let padding_border_size = (padding + border).sum_axes();
        let box_sizing_adjustment = if self.box_sizing == BoxSizing::ContentBox {
            padding_border_size
        } else {
            Size::ZERO
        };
        // A control's own width stands in for `auto`, so a minimum of its own, or clipping its text, lets it be narrower.
        let as_auto = self.stretches_auto_width
            && axis == AbstractAxis::Inline
            && (self.overflow.get(axis).is_scroll_container()
                || self
                    .min_size
                    .get(axis)
                    .maybe_resolve(Some(0.0), |val, basis| tree.calc(val, basis))
                    .is_some());
        self.size
            .maybe_resolve(grid_area_size, |val, basis| tree.calc(val, basis))
            .maybe_add(box_sizing_adjustment)
            .get(axis)
            .filter(|_| !as_auto)
            .map(|size| {
                // A definite preferred size is clamped by the minimum and maximum sizes. For a replaced element (but
                // not a form control), an indefinite percentage maximum size is resolved against zero. The spec also
                // applies this to form controls (https://drafts.csswg.org/css-sizing-3/#min-content-zero) but no
                // browser does (https://github.com/w3c/csswg-drafts/issues/6348).
                let min_size = self.min_size.get(axis);
                let max_size = self.max_size.get(axis);
                if min_size.is_auto() && max_size.is_auto() {
                    return size;
                }
                let basis = grid_area_size.get(axis);
                let max_size_basis = if self.is_replaced { basis.or(Some(0.0)) } else { basis };
                let adjustment = box_sizing_adjustment.get(axis);
                let min_size = min_size.maybe_resolve(basis, |val, basis| tree.calc(val, basis));
                let max_size = max_size.maybe_resolve(max_size_basis, |val, basis| tree.calc(val, basis));
                size.maybe_clamp(min_size.maybe_add(adjustment), max_size.maybe_add(adjustment))
            })
            .or_else(|| {
                // A preferred size that is a sizing keyword other than `stretch` does not behave as auto,
                // so the minimum contribution is the min-content contribution.
                let size = self.size.get(axis);
                (size.is_sizing_keyword() && !size.is_stretch() && !as_auto)
                    .then(|| self.min_content_contribution_cached(axis, tree, grid_area_size, grid_area_size))
            })
            .or_else(|| {
                self.min_size
                    .maybe_resolve(grid_area_size.map(|size| size.unwrap_or(0.0)), |val, basis| {
                        tree.calc(val, basis)
                    })
                    .maybe_apply_aspect_ratio(self.aspect_ratio)
                    .maybe_add(box_sizing_adjustment)
                    .get(axis)
            })
            .or_else(|| self.overflow.get(axis).maybe_into_automatic_min_size())
            .unwrap_or_else(|| {
                // Automatic minimum size. See https://www.w3.org/TR/css-grid-1/#min-size-auto

                // To provide a more reasonable default minimum size for grid items, the used value of its automatic minimum size
                // in a given axis is the content-based minimum size if all of the following are true:
                let grid_axis = self.own_axis(axis);
                let item_axis_tracks = &axis_tracks[self.track_range_excluding_lines(grid_axis)];

                // it is not a scroll container (handled above)

                // it spans at least one track in that axis whose min track sizing function is auto
                let spans_auto_min_track = item_axis_tracks.iter().any(|track| {
                    track
                        .min_track_sizing_function
                        .behaves_as_auto(inner_node_size.get(grid_axis))
                });

                // if it spans more than one track in that axis, none of those tracks are flexible
                let only_span_one_track = item_axis_tracks.len() == 1;
                let use_content_based_minimum = spans_auto_min_track
                    && (only_span_one_track
                        || !item_axis_tracks
                            .iter()
                            .any(|track| track.max_track_sizing_function.is_fr()));

                // Otherwise, the automatic minimum size is zero, as usual.
                if use_content_based_minimum {
                    let mut minimum_contribution =
                        self.min_content_contribution_cached(axis, tree, grid_area_size, grid_area_size);

                    // If the item is a compressible replaced element, and has a definite preferred size or maximum size in the
                    // relevant axis, the size suggestion is capped by those sizes; for this purpose, any indefinite percentages
                    // in these sizes are resolved against zero (and considered definite).
                    if self.is_compressible_replaced {
                        let size = self
                            .size
                            .get(axis)
                            .maybe_resolve(Some(0.0), |val, basis| tree.calc(val, basis));
                        let max_size = self
                            .max_size
                            .get(axis)
                            .maybe_resolve(Some(0.0), |val, basis| tree.calc(val, basis));
                        minimum_contribution = minimum_contribution.maybe_min(size).maybe_min(max_size);
                    }

                    // The content-based minimum size is additionally clamped by the sum of any fixed max track sizing
                    // functions of the tracks the item spans. Note that this clamp does not apply to explicitly specified
                    // preferred or minimum sizes, and that the argument to fit-content() does not clamp the content-based
                    // minimum size in the same way as a fixed max track sizing function. The clamp is a stretch fit of
                    // the item's margin box (including its baseline shim) into the limit, so it does not shrink the
                    // item below its padding + border.
                    let basis = inner_node_size.get(grid_axis);
                    let limit = self.spanned_fixed_track_limit(grid_axis, axis_tracks, basis, &|val, basis| {
                        tree.resolve_calc_value(val, basis)
                    });
                    let mut margins = self.margins_axis_sums_with_baseline_shims(grid_area_size.width, tree);
                    if self.apart.is_some() {
                        margins = margins + self.extra;
                    }
                    minimum_contribution
                        .maybe_min(limit.map(|limit| f32_max(limit - margins.get(axis), padding_border_size.get(axis))))
                } else {
                    0.0
                }
            })
    }

    /// Retrieve the item's minimum contribution from the cache or compute it using the provided parameters
    #[inline]
    pub fn minimum_contribution_cached(
        &mut self,
        tree: &mut impl LayoutPartialTree,
        axis: AbstractAxis,
        axis_tracks: &[GridTrack],
        grid_area_size: Size<Option<f32>>,
        inner_node_size: Size<Option<f32>>,
    ) -> f32 {
        self.minimum_contribution_cache.get(axis).unwrap_or_else(|| {
            let size = self.minimum_contribution(tree, axis, axis_tracks, grid_area_size, inner_node_size);
            self.minimum_contribution_cache.set(axis, Some(size));
            size
        })
    }
}

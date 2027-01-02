//! The traits a caller implements over its own nodes to lay them out
//!
//! Which traits depend on which, and what each is for:
//!
//! ```text
//! TraversePartialTree              - Access a node's children
//! ├──  LayoutPartialTree           - Lay out a node and its direct children
//! │    ├──  LayoutContainingBlock  - Place the absolute and fixed boxes a node contains
//! │    ├──  LayoutFlexboxContainer - Flexbox styles
//! │    ├──  LayoutGridContainer    - CSS Grid styles
//! │    └──  LayoutBlockContainer   - Block styles
//! └──  TraverseTree                - Recursively access a node's descendants
//!      └──  RoundTree              - Round a float-valued layout to integer pixels
//! CacheTree                        - Keep each node's results from one layout to the next
//! ```
//!
//! | Function | Requires |
//! | --- | --- |
//! | [`compute_flexbox_layout`](crate::flow::compute_flexbox_layout) | [`LayoutFlexboxContainer`] |
//! | [`compute_grid_layout`](crate::flow::compute_grid_layout) | [`LayoutGridContainer`] |
//! | [`compute_block_layout`](crate::flow::compute_block_layout) | [`LayoutBlockContainer`] |
//! | [`compute_oof_layout`](crate::flow::compute_oof_layout) | [`LayoutContainingBlock`] |
//! | [`compute_root_layout`](crate::flow::compute_root_layout) | [`LayoutContainingBlock`] and [`CacheTree`] |
//! | [`compute_hidden_layout`](crate::flow::compute_hidden_layout) | [`LayoutPartialTree`] and [`CacheTree`] |
//! | [`compute_cached_layout`](crate::flow::compute_cached_layout) | [`CacheTree`] |
//! | [`round_layout`](crate::flow::round_layout) | [`RoundTree`] |
use super::{DetailedLayoutInfo, Layout, LayoutInput, LayoutOutput, NodeId, RequestedAxis, RunMode, SizingMode};
use crate::flow::CheapCloneStr;
use crate::flow::compute::SharedArea;
use crate::flow::debug::debug_log;
use crate::flow::geometry::{AbsoluteAxis, Line, Point, Rect, Size};
use crate::flow::style::CalcHandle;
use crate::flow::style::{AvailableSpace, CoreStyle, OofItemStyle};
use crate::flow::style::{FlexboxContainerStyle, FlexboxItemStyle};
use crate::flow::style::{GridContainerStyle, GridItemStyle};
use crate::flow::{BlockContainerStyle, BlockContext, BlockItemStyle};

use crate::flow::compute::flexbox::FlexLines;
use crate::flow::compute::grid::{DetailedGridInfo, InheritedTracks, SubgridTurn};
use crate::flow::util::sys::Shared;

/// the abstraction for downward tree traversal.
///
/// However, this trait does *not* require access to any node's other than a single container node's immediate children unless you also intend to implement `TraverseTree`.
pub trait TraversePartialTree {
    /// Type representing an iterator of the children of a node
    type ChildIter<'a>: Iterator<Item = NodeId>
    where
        Self: 'a;

    /// Get the list of children IDs for the given node
    fn child_ids(&self, parent_node_id: NodeId) -> Self::ChildIter<'_>;

    /// Get the number of children for the given node
    fn child_count(&self, parent_node_id: NodeId) -> usize;

    /// Get a specific child of a node, where the index represents the nth child
    fn get_child_id(&self, parent_node_id: NodeId, child_index: usize) -> NodeId;
}

/// A marker trait which extends `TraversePartialTree`
///
/// Implementing this trait implies the additional guarantee that the child/children methods can be used to recurse
/// infinitely down the tree. Is required by the `RoundTree` trait.
pub trait TraverseTree: TraversePartialTree {}

/// Any type that implements [`LayoutPartialTree`] can be laid out using [the layout algorithms](crate::flow::compute)
///
/// Note that this trait extends [`TraversePartialTree`] (not [`TraverseTree`]). The algorithms are designed such that they can be used for laying out a single
/// node that only has access to it's immediate children.
pub trait LayoutPartialTree: TraversePartialTree {
    /// The style type representing the core container styles that all containers should have
    /// Used when laying out the root node of a tree
    type CoreContainerStyle<'a>: CoreStyle<CustomIdent = Self::CustomIdent>
    where
        Self: 'a;

    /// String type for representing "custom identifiers" (for example, named grid lines or areas)
    /// If you are unsure what to use here then consider `Arc<str>`.
    type CustomIdent: CheapCloneStr;

    // What its boxes can have. Where they never have one of these, a program without the code for it is smaller, which
    // small devices need.

    /// Proportions ([`CoreStyle::aspect_ratio`]).
    const HAS_PROPORTIONS: bool = true;
    /// Minimum and maximum sizes ([`CoreStyle::min_size`]).
    const HAS_LIMITS: bool = true;
    /// Sizes that are words, such as `max-content`.
    const HAS_SIZE_KEYWORDS: bool = true;
    /// A position out of flow ([`CoreStyle::position`]).
    const HAS_OUT_OF_FLOW: bool = true;
    /// Several lines in a flexbox ([`FlexboxContainerStyle::flex_wrap`]).
    const CAN_WRAP: bool = true;
    /// Text from right to left, or a flexbox that starts at its end.
    const GOES_BACKWARDS: bool = true;

    /// Get core style
    ///
    /// Only called for the node being laid out, never for its children (those go through the
    /// `get_*_child_style` methods), so it may be expressed in the node's own axes while child
    /// styles are expressed in the axes of the node laying them out.
    fn get_core_container_style(&self, node_id: NodeId) -> Self::CoreContainerStyle<'_>;

    /// Resolve a `calc()` value (identified by the [`CalcHandle`] it was created with) against a percentage basis
    #[inline(always)]
    fn resolve_calc_value(&self, val: CalcHandle, basis: f32) -> f32 {
        let _ = val;
        let _ = basis;
        0.0
    }

    /// Set the node's unrounded layout
    fn set_unrounded_layout(&mut self, node_id: NodeId, layout: &Layout);

    /// Told how far `node_id`, which is relatively positioned, was moved from where the flow it's in put it
    #[inline(always)]
    fn note_relative_offset(&mut self, node_id: NodeId, by: Point<f32>) {
        let _ = (node_id, by);
    }

    /// Told where what's in the flow of `node_id` ends, from its border box's top left, as its layout is done: a grid's
    /// tracks, and down a block container, its last bottom margin. Other layouts leave it out.
    #[inline(always)]
    fn note_content_end(&mut self, node_id: NodeId, end: Size<Option<f32>>) {
        let _ = (node_id, end);
    }

    /// Compute the specified node's size or full layout given the specified constraints
    fn compute_child_layout(&mut self, node_id: NodeId, inputs: LayoutInput) -> LayoutOutput;
}

/// Extends [`LayoutPartialTree`] with the operations needed by the out-of-flow positioning pass
/// ([`compute_oof_layout`](crate::flow::compute_oof_layout)), which lays out the absolute/fixed boxes
/// for which a node acts as the containing block.
///
/// This trait is required by [`compute_oof_layout`](crate::flow::compute_oof_layout) and
/// [`compute_root_layout`](crate::flow::compute_root_layout).
pub trait LayoutContainingBlock: LayoutPartialTree {
    /// The style type representing the styles of an out-of-flow (absolute/fixed) box being
    /// positioned by its containing block
    type OofItemStyle<'a>: OofItemStyle<CustomIdent = Self::CustomIdent>
    where
        Self: 'a;

    /// Get the style of an out-of-flow box being positioned by its containing block
    ///
    /// Interpreted in the containing block's axes (see [`LayoutPartialTree::get_core_container_style`]).
    fn get_oof_item_style(&self, node_id: NodeId) -> Self::OofItemStyle<'_>;

    /// Clear the list of out-of-flow (absolute/fixed) boxes whose containing block is `node_id`.
    ///
    /// This is called (exactly once) for each node laid out with `RunMode::PerformLayout`, before
    /// the boxes it lays out are recorded with [`add_hoisted_children`](Self::add_hoisted_children),
    /// so that lists recorded by previous layout runs do not persist.
    fn clear_hoisted_children(&mut self, node_id: NodeId);

    /// Append to the list of out-of-flow boxes whose containing block is `node_id`.
    ///
    /// This is called by each containing block for the boxes it lays out, and by
    /// [`compute_root_layout`](crate::flow::compute_root_layout) to record boxes (e.g. `position: fixed`
    /// boxes) which are positioned by the final root positioning pass, which runs after the root
    /// node's own layout algorithm has already recorded its list. The recorded lists are consumed
    /// by [`round_layout`](crate::flow::round_layout) (out-of-flow boxes are rounded via their
    /// containing block rather than via their parent), and are also useful for consumers
    /// implementing paint/hit-testing traversals.
    fn add_hoisted_children(&mut self, node_id: NodeId, hoisted: &[NodeId]);

    /// Read back the detailed layout information most recently recorded for `node_id`
    /// (as stored by [`LayoutGridContainer::set_detailed_grid_info`]).
    ///
    /// This is used by the out-of-flow positioning pass to resolve the grid area of absolutely
    /// positioned boxes whose containing block is a grid container. Implementing this method is
    /// optional: the default implementation returns [`DetailedLayoutInfo::None`], in which case
    /// such boxes are positioned relative to the grid container's padding box instead of their
    /// grid area.
    #[inline(always)]
    fn get_detailed_layout_info(&self, node_id: NodeId) -> &DetailedLayoutInfo<Self::CustomIdent> {
        let _ = node_id;
        &DetailedLayoutInfo::None
    }

    /// Called as the out-of-flow box `node_id` is placed in its containing block, whose geometry `owner` holds,
    /// before its insets, sizes and margins are resolved: `area_offset` and `area_size` are the inset-resolution
    /// area, relative to `owner`'s border box, and `rtl` whether the containing block is right-to-left. A host with CSS anchor positioning resolves the box's anchor
    /// functions against it, and returns the area the box is placed in instead, if it has one (see
    /// [`AnchoredArea`](crate::flow::AnchoredArea)). The default does nothing.
    #[inline(always)]
    fn placing_oof_box(
        &self,
        owner: NodeId,
        node_id: NodeId,
        area_offset: Point<f32>,
        area_size: Size<f32>,
        rtl: bool,
    ) -> Option<crate::flow::AnchoredArea> {
        let _ = (owner, node_id, area_offset, area_size, rtl);
        None
    }

    /// How many other places the out-of-flow box `node_id` can go when where its own style puts it overflows
    /// (CSS's `position-try-fallbacks`), and whether to try them by the room they leave across (`Some(true)`),
    /// down (`Some(false)`), or in order (`None`). The default has none.
    #[inline(always)]
    fn oof_fallbacks(&self, node_id: NodeId) -> (usize, Option<bool>) {
        let _ = node_id;
        (0, None)
    }

    /// Makes [`get_oof_item_style`](Self::get_oof_item_style) and [`placing_oof_box`](Self::placing_oof_box) give
    /// fallback `i` of the out-of-flow box `node_id` (from 1; 0 is its own style) from now on, until called again.
    #[inline(always)]
    fn use_oof_fallback(&self, node_id: NodeId, i: usize) {
        let _ = (node_id, i);
    }

    /// Whether [`oof_fit`](Self::oof_fit) should be told whether the out-of-flow box `node_id` fits where it's
    /// placed (CSS's `position-visibility: no-overflow` hides one that doesn't). The default doesn't ask.
    #[inline(always)]
    fn oof_wants_fit(&self, node_id: NodeId) -> bool {
        let _ = node_id;
        false
    }

    /// Whether the out-of-flow box `node_id`'s margin box is inside its inset-modified containing block where
    /// it's placed, after its fallbacks were tried, for one [`oof_wants_fit`](Self::oof_wants_fit) asks of.
    #[inline(always)]
    fn oof_fit(&self, node_id: NodeId, fits: bool) {
        let _ = (node_id, fits);
    }
}

/// Trait used by the `compute_cached_layout` method which allows cached layout results to be stored and retrieved.
///
/// The `Cache` struct implements a per-node cache that is compatible with this trait.
pub trait CacheTree {
    /// Try to retrieve a cached result from the cache
    fn cache_get(&self, node_id: NodeId, input: &LayoutInput) -> Option<LayoutOutput>;

    /// Store a computed size in the cache
    fn cache_store(&mut self, node_id: NodeId, input: &LayoutInput, layout_output: LayoutOutput);

    /// Clear all cache entries for the node
    fn cache_clear(&mut self, node_id: NodeId);
}

/// Trait used by the `round_layout` method which takes a tree of unrounded float-valued layouts and performs
/// rounding to snap the values to the pixel grid.
///
/// As indicated by it's dependence on `TraverseTree`, it required full recursive access to the tree.
pub trait RoundTree: TraverseTree {
    /// Get the node's unrounded layout
    fn get_unrounded_layout(&self, node_id: NodeId) -> Layout;
    /// Get a reference to the node's final layout
    fn set_final_layout(&mut self, node_id: NodeId, layout: &Layout);
    /// Whether the node is an out-of-flow (absolute/fixed) box. Out-of-flow boxes are hoisted to
    /// their containing block, so [`round_layout`](crate::flow::round_layout) skips them when visiting a
    /// node's children and instead visits them via their containing block's hoisted child list.
    ///
    /// This should return `true` for box-generating nodes whose position style is `absolute` or
    /// `fixed`, and `false` otherwise (including for `display: none` nodes).
    fn is_out_of_flow(&self, node_id: NodeId) -> bool;
    /// The number of out-of-flow boxes whose containing block is `node_id`
    /// (as recorded by [`LayoutContainingBlock::add_hoisted_children`])
    fn hoisted_child_count(&self, node_id: NodeId) -> usize;
    /// Get the nth out-of-flow box whose containing block is `node_id`
    /// (as recorded by [`LayoutContainingBlock::add_hoisted_children`])
    fn get_hoisted_child_id(&self, node_id: NodeId, index: usize) -> NodeId;
}

/// Extends [`LayoutPartialTree`] with getters for the styles required for Flexbox layout
pub trait LayoutFlexboxContainer: LayoutPartialTree {
    /// The style type representing the Flexbox container's styles
    type FlexboxContainerStyle<'a>: FlexboxContainerStyle
    where
        Self: 'a;
    /// The style type representing each Flexbox item's styles
    type FlexboxItemStyle<'a>: FlexboxItemStyle
    where
        Self: 'a;

    /// Get the container's styles
    fn get_flexbox_container_style(&self, node_id: NodeId) -> Self::FlexboxContainerStyle<'_>;

    /// Get the child's styles
    ///
    /// Interpreted in the container's axes (see [`LayoutPartialTree::get_core_container_style`]).
    fn get_flexbox_child_style(&self, child_node_id: NodeId) -> Self::FlexboxItemStyle<'_>;

    /// Whether where the node's lines and items went is to be told to [`LayoutFlexboxContainer::set_flex_lines`]
    fn notes_flex_lines(&self, _node_id: NodeId) -> bool {
        false
    }

    /// Set where the node's lines and items went
    ///
    /// Called when a flex container that asks for it is laid out.
    fn set_flex_lines(&mut self, _node_id: NodeId, _lines: FlexLines) {}
}

/// Extends [`LayoutPartialTree`] with getters for the styles required for CSS Grid layout
pub trait LayoutGridContainer: LayoutPartialTree {
    /// The style type representing the CSS Grid container's styles
    type GridContainerStyle<'a>: GridContainerStyle<CustomIdent = Self::CustomIdent>
    where
        Self: 'a;

    /// The style type representing each CSS Grid item's styles
    type GridItemStyle<'a>: GridItemStyle<CustomIdent = Self::CustomIdent>
    where
        Self: 'a;

    /// Get the container's styles
    fn get_grid_container_style(&self, node_id: NodeId) -> Self::GridContainerStyle<'_>;

    /// Get the child's styles
    ///
    /// Interpreted in the container's axes (see [`LayoutPartialTree::get_core_container_style`]).
    fn get_grid_child_style(&self, child_node_id: NodeId) -> Self::GridItemStyle<'_>;

    /// How the axes of the child lie to the grid's, if it's a grid that can have the grid's tracks for its own when it asks
    /// for them (`subgrid`)
    fn subgrid_turn(&self, _child_node_id: NodeId) -> Option<SubgridTurn> {
        Some(SubgridTurn::default())
    }

    /// Called before the grid looks at what's in the subgrid, whose own axes the subgrid's style has to be in until
    /// [`LayoutGridContainer::leave_subgrid`]
    fn enter_subgrid(&mut self, _child_node_id: NodeId) {}

    /// Called once the grid has looked at what's in the subgrid
    fn leave_subgrid(&mut self, _child_node_id: NodeId) {}

    /// Set what a grid has from the one it's an item of: where the tracks it shares with it are, and what their lines are
    /// called
    ///
    /// Called for each item that's a subgrid, whenever that's known better. The node's cache has to be cleared when it's
    /// other than what [`LayoutGridContainer::inherited_tracks`] had. A grid that's told nothing lays out as one that
    /// shares no tracks.
    fn set_inherited_tracks(&mut self, _node_id: NodeId, _tracks: InheritedTracks<Self::CustomIdent>) {}

    /// Take back what the grid was given by [`LayoutGridContainer::set_inherited_tracks`], if anything, and clear its cache
    /// then: the one it's an item of has no tracks for it any more
    fn take_inherited_tracks(&mut self, _node_id: NodeId) {}

    /// What the grid was last given by [`LayoutGridContainer::set_inherited_tracks`], if the node it's in is still a grid
    fn inherited_tracks(&self, _node_id: NodeId) -> Option<Shared<InheritedTracks<Self::CustomIdent>>> {
        None
    }

    /// Set the node's detailed grid information
    ///
    /// Implementing this method is optional. Doing so allows you to access details about the the grid such as
    /// the computed size of each grid track and the computed placement of each grid item.
    fn set_detailed_grid_info(&mut self, _node_id: NodeId, _detailed_grid_info: DetailedGridInfo<Self::CustomIdent>) {
        debug_log!("LayoutGridContainer::set_detailed_grid_info called");
    }
}

/// Extends [`LayoutPartialTree`] with getters for the styles required for CSS Block layout
pub trait LayoutBlockContainer: LayoutPartialTree {
    /// The style type representing the CSS Block container's styles
    type BlockContainerStyle<'a>: BlockContainerStyle
    where
        Self: 'a;
    /// The style type representing each CSS Block item's styles
    type BlockItemStyle<'a>: BlockItemStyle
    where
        Self: 'a;

    /// Get the container's styles
    fn get_block_container_style(&self, node_id: NodeId) -> Self::BlockContainerStyle<'_>;

    /// Get the child's styles
    ///
    /// Interpreted in the container's axes (see [`LayoutPartialTree::get_core_container_style`]).
    fn get_block_child_style(&self, child_node_id: NodeId) -> Self::BlockItemStyle<'_>;

    /// Compute the specified node's size or full layout given the specified constraints
    fn compute_block_child_layout(
        &mut self,
        node_id: NodeId,
        inputs: LayoutInput,
        block_ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        let _ = block_ctx;
        self.compute_child_layout(node_id, inputs)
    }

    /// Whether any box in the tree may be floated or clear floats. A block sized inside another's formatting
    /// context lays its content out even when its own size is known, to place the floats in it, unless this says
    /// there are none.
    fn may_have_floats(&self) -> bool {
        true
    }

    /// Whether `node_id` is an inline element, or stands for the blocks in one: what's in it takes its percentage heights
    /// of the block it's in, not of it.
    fn passes_height(&self, node_id: NodeId) -> bool {
        let _ = node_id;
        false
    }

    /// Leaves `node_id` out, with all that's in it, as it comes after where its container's content is clamped (see
    /// [`BlockContainerStyle::clamp`](crate::flow::BlockContainerStyle::clamp)): it isn't laid out. Or has it back.
    fn suppress(&mut self, node_id: NodeId, suppressed: bool) {
        let _ = (node_id, suppressed);
    }

    /// What lines keep clear of beside floated child `node_id`, when it isn't all of the child's margin box
    /// (`margin_box` big, `margin`, `border` and `padding` in from its edges): CSS's `shape-outside`.
    /// `container_width` is what percentages of the containing block's width are of.
    fn float_area(
        &mut self,
        node_id: NodeId,
        margin_box: Size<f32>,
        margin: Rect<f32>,
        border: Rect<f32>,
        padding: Rect<f32>,
        container_width: f32,
    ) -> Option<SharedArea> {
        let _ = (node_id, margin_box, margin, border, padding, container_width);
        None
    }

    /// Whether children `a` and `b` have the same styles, so that block layout reads what it needs of a run of
    /// children styled alike once. `false` unless the tree knows.
    fn same_block_child_style(&self, a: NodeId, b: NodeId) -> bool {
        let _ = (a, b);
        false
    }
}

// --- PRIVATE TRAITS

/// A private trait which allows us to add extra convenience methods to types which implement
/// LayoutTree without making those methods public.
pub(crate) trait LayoutPartialTreeExt: LayoutPartialTree {
    /// Compute the size of the node given the specified constraints
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn measure_child_size(
        &mut self,
        node_id: NodeId,
        known_dimensions: Size<Option<f32>>,
        parent_size: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        sizing_mode: SizingMode,
        axis: AbsoluteAxis,
        vertical_margins_are_collapsible: Line<bool>,
    ) -> f32 {
        self.compute_child_layout(
            node_id,
            LayoutInput {
                known_dimensions,
                known_dimensions_are_definite: Size {
                    width: true,
                    height: true,
                },
                parent_size,
                available_space,
                sizing_mode,
                axis: axis.into(),
                run_mode: RunMode::ComputeSize,
                vertical_margins_are_collapsible,
            },
        )
        .size
        .get_abs(axis)
    }

    /// Compute the size of the node given the specified constraints
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn measure_child_size_both(
        &mut self,
        node_id: NodeId,
        known_dimensions: Size<Option<f32>>,
        parent_size: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        sizing_mode: SizingMode,
        vertical_margins_are_collapsible: Line<bool>,
    ) -> Size<f32> {
        self.compute_child_layout(
            node_id,
            LayoutInput {
                known_dimensions,
                known_dimensions_are_definite: Size {
                    width: true,
                    height: true,
                },
                parent_size,
                available_space,
                sizing_mode,
                axis: RequestedAxis::Both,
                run_mode: RunMode::ComputeSize,
                vertical_margins_are_collapsible,
            },
        )
        .size
    }

    /// Perform a full layout on the node given the specified constraints
    #[inline(always)]
    fn perform_child_layout(
        &mut self,
        node_id: NodeId,
        known_dimensions: Size<Option<f32>>,
        parent_size: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
        sizing_mode: SizingMode,
        vertical_margins_are_collapsible: Line<bool>,
    ) -> LayoutOutput {
        self.compute_child_layout(
            node_id,
            LayoutInput {
                known_dimensions,
                known_dimensions_are_definite: Size {
                    width: true,
                    height: true,
                },
                parent_size,
                available_space,
                sizing_mode,
                axis: RequestedAxis::Both,
                run_mode: RunMode::PerformLayout,
                vertical_margins_are_collapsible,
            },
        )
    }

    /// Alias to `resolve_calc_value` with a shorter function name
    #[inline(always)]
    fn calc(&self, val: CalcHandle, basis: f32) -> f32 {
        self.resolve_calc_value(val, basis)
    }
}

impl<T: LayoutPartialTree> LayoutPartialTreeExt for T {}

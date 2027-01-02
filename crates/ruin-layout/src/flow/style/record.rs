//! The style record: every property a box has, and the style traits it implements.

use super::*;
use crate::flow::geometry::AbsoluteAxis;

/// A typed representation of the CSS style information for a single node.
///
/// The most important idea in flexbox is the notion of a "main" and "cross" axis, which are always perpendicular to each other.
/// The orientation of these axes are controlled via the [`FlexDirection`] field of this struct.
///
/// This struct follows the [CSS equivalent](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_Flexible_Box_Layout/Basic_Concepts_of_Flexbox) directly;
/// information about the behavior on the web should transfer directly.
///
/// Detailed information about the exact behavior of each of these fields
/// can be found on [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS) by searching for the field name.
/// The distinction between margin, padding and border is explained well in
/// this [introduction to the box model](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_Box_Model/Introduction_to_the_CSS_box_model).
///
/// If the behavior does not match the flexbox layout algorithm on the web, please file a bug!
#[derive(Clone, PartialEq, Debug)]
pub struct Style<S: CheapCloneStr = DefaultCheapStr> {
    /// Always `core::marker::PhantomData`.
    pub dummy: core::marker::PhantomData<S>,
    /// What layout strategy should be used?
    pub display: Display,
    /// What it is to the box that lays it out
    pub item: ItemKind,
    /// Where it sits on a line of text as an inline box
    pub line_baseline: LineBaseline,
    /// Should size styles apply to the content box or the border box of the node
    pub box_sizing: BoxSizing,
    /// Sets the direction of text, table and grid columns, and horizontal overflow.
    pub direction: Direction,

    // Overflow properties
    /// How children overflowing their container should affect layout
    pub overflow: Point<Overflow>,
    /// How much space should be reserved for the scrollbars of `Overflow::Scroll` nodes.
    pub scrollbars: Scrollbars,
    /// The layout-affecting parts of the CSS `contain` property
    pub contain: Contain,
    /// The size size containment takes the box's content for, in the axes it's contained in (CSS
    /// `contain-intrinsic-size`). A replaced element's own size, too ([`ItemKind::Replaced`])
    pub contain_intrinsic: Size<f32>,
    /// What its content is clamped to (CSS `continue`)
    pub clamp: Option<crate::flow::Clamp>,

    // Position properties
    /// What should the `position` value of this struct use as a base offset?
    pub position: Position,
    /// How should the position of this element be tweaked relative to the layout defined?
    pub inset: Rect<LengthPercentageAuto>,

    // Size properties
    /// Sets the initial size of the item
    pub size: Size<Dimension>,
    /// Controls the minimum size of the item
    pub min_size: Size<LengthPercentageAuto>,
    /// Controls the maximum size of the item
    pub max_size: Size<LengthPercentageAuto>,
    /// Sets the preferred aspect ratio for the item
    ///
    /// The ratio is calculated as width divided by height.
    pub aspect_ratio: Option<f32>,

    // Spacing Properties
    /// How large should the margin be on each side?
    pub margin: Rect<LengthPercentageAuto>,
    /// How large should the padding be on each side?
    pub padding: Rect<LengthPercentage>,
    /// How large should the border be on each side?
    pub border: Rect<LengthPercentage>,

    // Alignment properties
    /// How this node's children aligned in the cross/block axis?
    pub align_items: AlignItems,
    /// How this node should be aligned in the cross/block axis
    /// Falls back to the parents [`AlignItems`] if not set
    pub align_self: Option<AlignSelf>,
    /// How this node's children should be aligned in the inline axis
    pub justify_items: AlignItems,
    /// How this node should be aligned in the inline axis
    /// Falls back to the parents [`JustifyItems`] if not set
    pub justify_self: Option<AlignSelf>,
    /// How should content contained within this item be aligned in the cross/block axis
    pub align_content: AlignContent,
    /// How should content contained within this item be aligned in the main/inline axis
    pub justify_content: JustifyContent,
    /// How large should the gaps between items in a grid or flex container be?
    pub gap: Size<LengthPercentage>,

    // Block container properties
    /// How items elements should aligned in the inline axis
    pub text_align: TextAlign,

    // Block item properties
    /// Should the box be floated
    pub float: Float,
    /// Should the box clear floats
    pub clear: Clear,

    // Flexbox container properties
    /// Which direction does the main axis flow in?
    pub flex_direction: FlexDirection,
    /// Should elements wrap, or stay in a single line?
    pub flex_wrap: FlexWrap,
    /// The minimum number of lines a multi-line container's items are divided into
    /// (`flex-line-count`). When items are balanced ([`FlexWrap::Balance`] or
    /// [`FlexWrap::BalanceReverse`]) they are balanced into at least this many lines, and every
    /// multi-line container divides definite cross-axis space between this many lines when
    /// measuring its items. Defaults to 1.
    pub flex_line_count: u16,

    // Flexbox item properties
    /// Sets the initial main axis size of the item
    pub flex_basis: Dimension,
    /// The relative rate at which this item grows when it is expanding to fill space
    ///
    /// 0.0 is the default value, and this value must be positive.
    pub flex_grow: f32,
    /// The relative rate at which this item shrinks when it is contracting to fit into space
    ///
    /// 1.0 is the default value, and this value must be positive.
    pub flex_shrink: f32,
    /// Where it's placed among its siblings in a flex or grid container: lower first, equals in document order.
    pub order: i32,

    // Grid container properies
    /// Defines the track sizing functions (heights) of the grid rows
    pub grid_template_rows: GridTrackVec<GridTemplateComponent<S>>,
    /// Defines the track sizing functions (widths) of the grid columns
    pub grid_template_columns: GridTrackVec<GridTemplateComponent<S>>,
    /// Defines the size of implicitly created rows
    pub grid_auto_rows: GridTrackVec<TrackSizingFunction>,
    /// Defined the size of implicitly created columns
    pub grid_auto_columns: GridTrackVec<TrackSizingFunction>,
    /// Controls how items get placed into the grid for auto-placed items
    pub grid_auto_flow: GridAutoFlow,
    /// How much further along than the emptiest a lane can be and still take the next item in turn, in
    /// [`Display::GridLanes`]
    pub fit_tolerance: LengthPercentage,
    /// Which way the lanes of [`Display::GridLanes`] go, and from which ends they're filled
    pub lanes_direction: LanesDirection,

    // Grid container named properties
    /// Defines the rectangular grid areas
    pub grid_template_areas: Option<GridTemplateAreas<S>>,
    /// The named lines between the columns
    pub grid_template_column_names: GridTrackVec<GridTrackVec<S>>,
    /// The named lines between the rows
    pub grid_template_row_names: GridTrackVec<GridTrackVec<S>>,

    // Grid child properties
    /// Defines which row in the grid the item should start and end at
    pub grid_row: Line<GridPlacement<S>>,
    /// Defines which column in the grid the item should start and end at
    pub grid_column: Line<GridPlacement<S>>,
}

impl<S: CheapCloneStr> Style<S> {
    /// The [`Default`] layout, in a form that can be used in const functions
    pub const DEFAULT: Style<S> = Style {
        dummy: core::marker::PhantomData,
        display: Display::DEFAULT,
        item: ItemKind::Plain,
        line_baseline: LineBaseline::Content,
        box_sizing: BoxSizing::BorderBox,
        direction: Direction::Ltr,
        overflow: Point {
            x: Overflow::Visible,
            y: Overflow::Visible,
        },
        scrollbars: Scrollbars::NONE,
        contain: Contain::NONE,
        contain_intrinsic: Size::ZERO,
        clamp: None,
        position: Position::Static,
        inset: Rect::auto(),
        margin: Rect::zero(),
        padding: Rect::zero(),
        border: Rect::zero(),
        size: Size::auto(),
        min_size: Size::auto(),
        max_size: Size::auto(),
        aspect_ratio: None,
        gap: Size::zero(),
        // Alignment
        align_items: AlignItems::NORMAL,
        align_self: None,
        justify_items: AlignItems::NORMAL,
        justify_self: None,
        align_content: AlignContent::NORMAL,
        justify_content: JustifyContent::NORMAL,
        // Block
        text_align: TextAlign::Auto,
        float: Float::None,
        clear: Clear::None,
        // Flexbox
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::NoWrap,
        flex_line_count: 1,
        flex_grow: 0.0,
        flex_shrink: 1.0,
        order: 0,
        flex_basis: Dimension::AUTO,
        // Grid
        grid_template_rows: GridTrackVec::new(),
        grid_template_columns: GridTrackVec::new(),
        grid_template_areas: None,
        grid_template_column_names: GridTrackVec::new(),
        grid_template_row_names: GridTrackVec::new(),
        grid_auto_rows: GridTrackVec::new(),
        grid_auto_columns: GridTrackVec::new(),
        grid_auto_flow: GridAutoFlow::Row,
        fit_tolerance: LengthPercentage::length(0.0),
        lanes_direction: LanesDirection::DEFAULT,
        grid_row: Line {
            start: GridPlacement::<S>::Auto,
            end: GridPlacement::<S>::Auto,
        },
        grid_column: Line {
            start: GridPlacement::<S>::Auto,
            end: GridPlacement::<S>::Auto,
        },
    };
}

impl<S: CheapCloneStr> Style<S> {
    /// Whether it's a grid that takes its tracks from the one it's an item of (`subgrid`), in either axis, if it is an
    /// item of one. Layout and paint containment keep them apart, as does being out of the flow.
    #[inline]
    pub fn is_subgrid(&self) -> bool {
        (GridTemplateComponent::subgrid(&self.grid_template_columns).is_some()
            || GridTemplateComponent::subgrid(&self.grid_template_rows).is_some())
            && matches!(self.display, Display::Grid | Display::GridLanes)
            && !self.position.is_out_of_flow()
            && !self.contain.intersects(Contain::CONTENT)
    }
}

impl<S: CheapCloneStr> Default for Style<S> {
    fn default() -> Self {
        Style::DEFAULT
    }
}

impl<S: CheapCloneStr> CoreStyle for Style<S> {
    type CustomIdent = S;

    #[inline(always)]
    fn box_generation_mode(&self) -> BoxGenerationMode {
        match self.display {
            Display::None => BoxGenerationMode::None,
            _ => BoxGenerationMode::Normal,
        }
    }
    #[inline(always)]
    fn is_block(&self) -> bool {
        matches!(self.display, Display::Block)
    }
    #[inline(always)]
    fn is_compressible_replaced(&self) -> bool {
        matches!(self.item, ItemKind::Compressible | ItemKind::Replaced)
    }
    #[inline(always)]
    fn is_replaced(&self) -> bool {
        self.item == ItemKind::Replaced
    }
    #[inline(always)]
    fn stretches_auto_width(&self) -> bool {
        self.contain.contains(Contain::STRETCHES_WIDTH)
    }
    #[inline(always)]
    fn box_sizing(&self) -> BoxSizing {
        self.box_sizing
    }
    #[inline(always)]
    fn order(&self) -> i32 {
        self.order
    }
    #[inline(always)]
    fn direction(&self) -> Direction {
        self.direction
    }
    #[inline(always)]
    fn overflow(&self) -> Point<Overflow> {
        self.overflow
    }
    #[inline(always)]
    fn scrollbar_width(&self) -> f32 {
        self.scrollbars.width()
    }
    #[inline(always)]
    fn scrollbar_height(&self) -> f32 {
        self.scrollbars.height()
    }
    #[inline(always)]
    fn position(&self) -> Position {
        self.position
    }
    #[inline(always)]
    fn inset(&self) -> Rect<LengthPercentageAuto> {
        self.inset
    }
    #[inline(always)]
    fn is_containing_block(&self) -> ContainingBlockClaims {
        // Layout and paint containment, a transform or a filter contain fixed boxes as well as absolute ones.
        let all = self
            .contain
            .intersects(Contain::LAYOUT.union(Contain::PAINT).union(Contain::POSITIONED));
        ContainingBlockClaims {
            absolute: all || self.position.is_positioned() || self.contain.intersects(Contain::HOLDS_ABSOLUTE),
            fixed: all,
            top_layer: false,
        }
    }
    #[inline(always)]
    fn size(&self) -> Size<Dimension> {
        self.size
    }
    #[inline(always)]
    fn min_size(&self) -> Size<LengthPercentageAuto> {
        self.min_size
    }
    #[inline(always)]
    fn max_size(&self) -> Size<LengthPercentageAuto> {
        self.max_size
    }
    #[inline(always)]
    fn aspect_ratio(&self) -> Option<f32> {
        self.aspect_ratio
    }
    #[inline(always)]
    fn margin(&self) -> Rect<LengthPercentageAuto> {
        self.margin
    }
    #[inline(always)]
    fn padding(&self) -> Rect<LengthPercentage> {
        self.padding
    }
    #[inline(always)]
    fn border(&self) -> Rect<LengthPercentage> {
        self.border
    }
    #[inline(always)]
    fn contain(&self) -> Contain {
        self.contain
    }
    #[inline(always)]
    fn contain_intrinsic(&self) -> Size<f32> {
        self.contain_intrinsic
    }
}

impl<S: CheapCloneStr> OofItemStyle for Style<S> {
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        self.align_self
    }
    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        self.justify_self
    }
    #[inline(always)]
    fn is_table(&self) -> bool {
        self.item == ItemKind::Table
    }
    #[inline(always)]
    fn grid_row(&self) -> Line<GridPlacement<S>> {
        // TODO: Investigate eliminating clone
        self.grid_row.clone()
    }
    #[inline(always)]
    fn grid_column(&self) -> Line<GridPlacement<S>> {
        // TODO: Investigate eliminating clone
        self.grid_column.clone()
    }
}

impl<T: CoreStyle> CoreStyle for &'_ T {
    type CustomIdent = T::CustomIdent;

    #[inline(always)]
    fn box_generation_mode(&self) -> BoxGenerationMode {
        (*self).box_generation_mode()
    }
    #[inline(always)]
    fn is_block(&self) -> bool {
        (*self).is_block()
    }
    #[inline(always)]
    fn is_compressible_replaced(&self) -> bool {
        (*self).is_compressible_replaced()
    }
    #[inline(always)]
    fn is_replaced(&self) -> bool {
        (*self).is_replaced()
    }
    #[inline(always)]
    fn stretches_auto_width(&self) -> bool {
        (*self).stretches_auto_width()
    }
    #[inline(always)]
    fn box_sizing(&self) -> BoxSizing {
        (*self).box_sizing()
    }
    #[inline(always)]
    fn order(&self) -> i32 {
        (*self).order()
    }
    #[inline(always)]
    fn direction(&self) -> Direction {
        (*self).direction()
    }
    #[inline(always)]
    fn overflow(&self) -> Point<Overflow> {
        (*self).overflow()
    }
    #[inline(always)]
    fn scrollbar_width(&self) -> f32 {
        (*self).scrollbar_width()
    }
    #[inline(always)]
    fn scrollbar_height(&self) -> f32 {
        (*self).scrollbar_height()
    }
    #[inline(always)]
    fn position(&self) -> Position {
        (*self).position()
    }
    #[inline(always)]
    fn inset(&self) -> Rect<LengthPercentageAuto> {
        (*self).inset()
    }
    #[inline(always)]
    fn is_containing_block(&self) -> ContainingBlockClaims {
        (*self).is_containing_block()
    }
    #[inline(always)]
    fn size(&self) -> Size<Dimension> {
        (*self).size()
    }
    #[inline(always)]
    fn min_size(&self) -> Size<LengthPercentageAuto> {
        (*self).min_size()
    }
    #[inline(always)]
    fn max_size(&self) -> Size<LengthPercentageAuto> {
        (*self).max_size()
    }
    #[inline(always)]
    fn aspect_ratio(&self) -> Option<f32> {
        (*self).aspect_ratio()
    }
    #[inline(always)]
    fn margin(&self) -> Rect<LengthPercentageAuto> {
        (*self).margin()
    }
    #[inline(always)]
    fn padding(&self) -> Rect<LengthPercentage> {
        (*self).padding()
    }
    #[inline(always)]
    fn border(&self) -> Rect<LengthPercentage> {
        (*self).border()
    }
    #[inline(always)]
    fn contain(&self) -> Contain {
        (*self).contain()
    }
    #[inline(always)]
    fn contain_intrinsic(&self) -> Size<f32> {
        (*self).contain_intrinsic()
    }
}

impl<T: OofItemStyle> OofItemStyle for &'_ T {
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        (*self).align_self()
    }
    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        (*self).justify_self()
    }
    #[inline(always)]
    fn is_table(&self) -> bool {
        (*self).is_table()
    }
    #[inline(always)]
    fn grid_row(&self) -> Line<GridPlacement<Self::CustomIdent>> {
        (*self).grid_row()
    }
    #[inline(always)]
    fn grid_column(&self) -> Line<GridPlacement<Self::CustomIdent>> {
        (*self).grid_column()
    }
}

impl<S: CheapCloneStr> BlockContainerStyle for Style<S> {
    #[inline(always)]
    fn text_align(&self) -> TextAlign {
        self.text_align
    }

    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        self.align_content
    }

    #[inline(always)]
    fn justify_items(&self) -> AlignItems {
        self.justify_items
    }

    #[inline(always)]
    fn clamp(&self) -> Option<crate::flow::Clamp> {
        self.clamp
    }
}

impl<T: BlockContainerStyle> BlockContainerStyle for &'_ T {
    #[inline(always)]
    fn text_align(&self) -> TextAlign {
        (*self).text_align()
    }

    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        (*self).align_content()
    }

    #[inline(always)]
    fn justify_items(&self) -> AlignItems {
        (*self).justify_items()
    }

    #[inline(always)]
    fn clamp(&self) -> Option<crate::flow::Clamp> {
        (*self).clamp()
    }
}

impl<S: CheapCloneStr> BlockItemStyle for Style<S> {
    #[inline(always)]
    fn is_table(&self) -> bool {
        self.item == ItemKind::Table
    }

    #[inline(always)]
    fn float(&self) -> Float {
        self.float
    }

    #[inline(always)]
    fn clear(&self) -> Clear {
        self.clear
    }

    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        self.align_self
    }

    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        self.justify_self
    }

    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        self.align_content
    }
}

impl<T: BlockItemStyle> BlockItemStyle for &'_ T {
    #[inline(always)]
    fn is_table(&self) -> bool {
        (*self).is_table()
    }

    #[inline(always)]
    fn float(&self) -> Float {
        (*self).float()
    }

    #[inline(always)]
    fn clear(&self) -> Clear {
        (*self).clear()
    }

    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        (*self).align_self()
    }

    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        (*self).justify_self()
    }

    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        (*self).align_content()
    }
}

impl<S: CheapCloneStr> FlexboxContainerStyle for Style<S> {
    #[inline(always)]
    fn flex_direction(&self) -> FlexDirection {
        self.flex_direction
    }
    #[inline(always)]
    fn flex_wrap(&self) -> FlexWrap {
        self.flex_wrap
    }
    #[inline(always)]
    fn flex_line_count(&self) -> u16 {
        self.flex_line_count
    }
    #[inline(always)]
    fn gap(&self) -> Size<LengthPercentage> {
        self.gap
    }
    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        self.align_content
    }
    #[inline(always)]
    fn align_items(&self) -> AlignItems {
        self.align_items
    }
    #[inline(always)]
    fn justify_content(&self) -> JustifyContent {
        self.justify_content
    }
}

impl<T: FlexboxContainerStyle> FlexboxContainerStyle for &'_ T {
    #[inline(always)]
    fn flex_direction(&self) -> FlexDirection {
        (*self).flex_direction()
    }
    #[inline(always)]
    fn flex_wrap(&self) -> FlexWrap {
        (*self).flex_wrap()
    }
    #[inline(always)]
    fn flex_line_count(&self) -> u16 {
        (*self).flex_line_count()
    }
    #[inline(always)]
    fn gap(&self) -> Size<LengthPercentage> {
        (*self).gap()
    }
    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        (*self).align_content()
    }
    #[inline(always)]
    fn align_items(&self) -> AlignItems {
        (*self).align_items()
    }
    #[inline(always)]
    fn justify_content(&self) -> JustifyContent {
        (*self).justify_content()
    }
}

impl<S: CheapCloneStr> FlexboxItemStyle for Style<S> {
    #[inline(always)]
    fn flex_basis(&self) -> Dimension {
        self.flex_basis
    }
    #[inline(always)]
    fn flex_grow(&self) -> f32 {
        self.flex_grow
    }
    #[inline(always)]
    fn flex_shrink(&self) -> f32 {
        self.flex_shrink
    }
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        self.align_self
    }
}

impl<T: FlexboxItemStyle> FlexboxItemStyle for &'_ T {
    #[inline(always)]
    fn flex_basis(&self) -> Dimension {
        (*self).flex_basis()
    }
    #[inline(always)]
    fn flex_grow(&self) -> f32 {
        (*self).flex_grow()
    }
    #[inline(always)]
    fn flex_shrink(&self) -> f32 {
        (*self).flex_shrink()
    }
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        (*self).align_self()
    }
}

impl<S: CheapCloneStr> GridContainerStyle for Style<S> {
    type Repetition<'a>
        = &'a GridTemplateRepetition<S>
    where
        Self: 'a;

    type TemplateTrackList<'a>
        = core::iter::Map<
        core::slice::Iter<'a, GridTemplateComponent<S>>,
        fn(&'a GridTemplateComponent<S>) -> GenericGridTemplateComponent<S, &'a GridTemplateRepetition<S>>,
    >
    where
        Self: 'a;

    type AutoTrackList<'a>
        = core::iter::Copied<core::slice::Iter<'a, TrackSizingFunction>>
    where
        Self: 'a;

    type TemplateLineNames<'a>
        = core::iter::Map<core::slice::Iter<'a, GridTrackVec<S>>, fn(&GridTrackVec<S>) -> core::slice::Iter<'_, S>>
    where
        Self: 'a;
    type GridTemplateAreas<'a>
        = core::iter::Cloned<core::slice::Iter<'a, GridTemplateArea<S>>>
    where
        Self: 'a;

    #[inline(always)]
    fn grid_template_rows(&self) -> Option<Self::TemplateTrackList<'_>> {
        match self.grid_template_rows.first() {
            Some(GridTemplateComponent::Subgrid(_)) => None,
            _ => Some(self.grid_template_rows.iter().map(|c| c.as_component_ref())),
        }
    }
    #[inline(always)]
    fn grid_template_columns(&self) -> Option<Self::TemplateTrackList<'_>> {
        match self.grid_template_columns.first() {
            Some(GridTemplateComponent::Subgrid(_)) => None,
            _ => Some(self.grid_template_columns.iter().map(|c| c.as_component_ref())),
        }
    }
    #[inline(always)]
    fn grid_auto_rows(&self) -> Self::AutoTrackList<'_> {
        self.grid_auto_rows.iter().copied()
    }
    #[inline(always)]
    fn grid_auto_columns(&self) -> Self::AutoTrackList<'_> {
        self.grid_auto_columns.iter().copied()
    }
    #[inline(always)]
    fn grid_auto_flow(&self) -> GridAutoFlow {
        self.grid_auto_flow
    }
    #[inline(always)]
    fn fit_tolerance(&self) -> LengthPercentage {
        self.fit_tolerance
    }
    #[inline(always)]
    fn lanes_direction(&self) -> LanesDirection {
        self.lanes_direction
    }
    #[inline(always)]
    fn gap(&self) -> Size<LengthPercentage> {
        self.gap
    }
    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        self.align_content
    }
    #[inline(always)]
    fn justify_content(&self) -> JustifyContent {
        self.justify_content
    }
    #[inline(always)]
    fn align_items(&self) -> AlignItems {
        self.align_items
    }
    #[inline(always)]
    fn justify_items(&self) -> AlignItems {
        self.justify_items
    }

    #[inline(always)]
    fn grid_template_areas(&self) -> Option<Self::GridTemplateAreas<'_>> {
        self.grid_template_areas
            .as_ref()
            .map(|template| template.areas.iter().cloned())
    }
    #[inline(always)]
    fn grid_template_area_row_count(&self) -> u16 {
        self.grid_template_areas
            .as_ref()
            .map(|template| template.row_count)
            .unwrap_or(0)
    }
    #[inline(always)]
    fn grid_template_area_column_count(&self) -> u16 {
        self.grid_template_areas
            .as_ref()
            .map(|template| template.column_count)
            .unwrap_or(0)
    }

    #[inline(always)]
    fn grid_template_column_names(&self) -> Option<Self::TemplateLineNames<'_>> {
        Some(self.grid_template_column_names.iter().map(|names| names.iter()))
    }

    #[inline(always)]
    fn grid_template_row_names(&self) -> Option<Self::TemplateLineNames<'_>> {
        Some(self.grid_template_row_names.iter().map(|names| names.iter()))
    }

    #[inline(always)]
    fn is_grid_lanes(&self) -> bool {
        self.display == Display::GridLanes
    }

    #[inline(always)]
    fn subgrid_lines(&self, axis: AbsoluteAxis) -> Option<&SubgridLines<S>> {
        GridTemplateComponent::subgrid(match axis {
            AbsoluteAxis::Horizontal => &self.grid_template_columns,
            AbsoluteAxis::Vertical => &self.grid_template_rows,
        })
    }
}

impl<T: GridContainerStyle> GridContainerStyle for &'_ T {
    type Repetition<'a>
        = T::Repetition<'a>
    where
        Self: 'a;

    type TemplateTrackList<'a>
        = T::TemplateTrackList<'a>
    where
        Self: 'a;

    type AutoTrackList<'a>
        = T::AutoTrackList<'a>
    where
        Self: 'a;

    /// The type returned by grid_template_row_names and grid_template_column_names
    type TemplateLineNames<'a>
        = T::TemplateLineNames<'a>
    where
        Self: 'a;
    type GridTemplateAreas<'a>
        = T::GridTemplateAreas<'a>
    where
        Self: 'a;

    #[inline(always)]
    fn grid_template_rows(&self) -> Option<Self::TemplateTrackList<'_>> {
        (*self).grid_template_rows()
    }
    #[inline(always)]
    fn grid_template_columns(&self) -> Option<Self::TemplateTrackList<'_>> {
        (*self).grid_template_columns()
    }
    #[inline(always)]
    fn grid_auto_rows(&self) -> Self::AutoTrackList<'_> {
        (*self).grid_auto_rows()
    }
    #[inline(always)]
    fn grid_auto_columns(&self) -> Self::AutoTrackList<'_> {
        (*self).grid_auto_columns()
    }
    #[inline(always)]
    fn grid_template_areas(&self) -> Option<Self::GridTemplateAreas<'_>> {
        (*self).grid_template_areas()
    }
    #[inline(always)]
    fn grid_template_area_row_count(&self) -> u16 {
        (*self).grid_template_area_row_count()
    }
    #[inline(always)]
    fn grid_template_area_column_count(&self) -> u16 {
        (*self).grid_template_area_column_count()
    }
    #[inline(always)]
    fn grid_template_column_names(&self) -> Option<Self::TemplateLineNames<'_>> {
        (*self).grid_template_column_names()
    }
    #[inline(always)]
    fn grid_template_row_names(&self) -> Option<Self::TemplateLineNames<'_>> {
        (*self).grid_template_row_names()
    }
    #[inline(always)]
    fn subgrid_lines(&self, axis: AbsoluteAxis) -> Option<&SubgridLines<Self::CustomIdent>> {
        (*self).subgrid_lines(axis)
    }
    #[inline(always)]
    fn is_grid_lanes(&self) -> bool {
        (*self).is_grid_lanes()
    }
    #[inline(always)]
    fn grid_auto_flow(&self) -> GridAutoFlow {
        (*self).grid_auto_flow()
    }
    #[inline(always)]
    fn fit_tolerance(&self) -> LengthPercentage {
        (*self).fit_tolerance()
    }
    #[inline(always)]
    fn lanes_direction(&self) -> LanesDirection {
        (*self).lanes_direction()
    }
    #[inline(always)]
    fn gap(&self) -> Size<LengthPercentage> {
        (*self).gap()
    }
    #[inline(always)]
    fn align_content(&self) -> AlignContent {
        (*self).align_content()
    }
    #[inline(always)]
    fn justify_content(&self) -> JustifyContent {
        (*self).justify_content()
    }
    #[inline(always)]
    fn align_items(&self) -> AlignItems {
        (*self).align_items()
    }
    #[inline(always)]
    fn justify_items(&self) -> AlignItems {
        (*self).justify_items()
    }
}

impl<S: CheapCloneStr> GridItemStyle for Style<S> {
    #[inline(always)]
    fn grid_row(&self) -> Line<GridPlacement<S>> {
        // TODO: Investigate eliminating clone
        self.grid_row.clone()
    }
    #[inline(always)]
    fn grid_column(&self) -> Line<GridPlacement<S>> {
        // TODO: Investigate eliminating clone
        self.grid_column.clone()
    }
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        self.align_self
    }
    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        self.justify_self
    }
    #[inline]
    fn subgrid_span(&self, axis: AbsoluteAxis) -> Option<u16> {
        let lines = self.subgrid_lines(axis)?;
        // Where its items stack, a grid lanes container has no tracks.
        let has_tracks = !self.is_grid_lanes() || self.lanes_axis() == axis;
        (has_tracks && self.is_subgrid()).then(|| lines.automatic_span())
    }
}

impl<T: GridItemStyle> GridItemStyle for &'_ T {
    #[inline(always)]
    fn grid_row(&self) -> Line<GridPlacement<Self::CustomIdent>> {
        (*self).grid_row()
    }
    #[inline(always)]
    fn grid_column(&self) -> Line<GridPlacement<Self::CustomIdent>> {
        (*self).grid_column()
    }
    #[inline(always)]
    fn align_self(&self) -> Option<AlignSelf> {
        (*self).align_self()
    }
    #[inline(always)]
    fn justify_self(&self) -> Option<AlignSelf> {
        (*self).justify_self()
    }
    #[inline(always)]
    fn subgrid_span(&self, axis: AbsoluteAxis) -> Option<u16> {
        (*self).subgrid_span(axis)
    }
}

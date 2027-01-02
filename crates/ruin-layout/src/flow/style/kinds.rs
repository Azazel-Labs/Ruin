//! Box kinds and modes: display, box generation, position, box sizing, overflow, containment, direction.

use super::*;

/// Sets the layout used for the children of this node
///
/// The default is [`Display::Flex`].
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Display {
    /// The children will follow the block layout algorithm
    Block,
    /// The children will follow the block layout algorithm and establish a new block formatting context
    FlowRoot,
    /// The children will follow the flexbox layout algorithm
    Flex,
    /// The children will follow the CSS Grid layout algorithm
    Grid,
    /// The children will follow the grid lanes layout algorithm: tracks in one axis, stacks in the other
    GridLanes,
    /// The node is hidden, and it's children will also be hidden
    None,
}

impl Display {
    /// The default Display mode
    pub const DEFAULT: Display = Display::Flex;
}

impl Default for Display {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl core::fmt::Display for Display {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Display::None => write!(f, "NONE"),
            Display::Block => write!(f, "BLOCK"),
            Display::FlowRoot => write!(f, "FLOW-ROOT"),
            Display::Flex => write!(f, "FLEX"),
            Display::Grid => write!(f, "GRID"),
            Display::GridLanes => write!(f, "GRID-LANES"),
        }
    }
}

/// What a box is to the one that lays it out, where that isn't in its other styles.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum ItemKind {
    /// Like most
    #[default]
    Plain,
    /// A table, which a block container doesn't stretch
    Table,
    /// A form control with a size of its own, which can be compressed as a replaced element can but isn't one:
    /// <https://drafts.csswg.org/css-sizing-3/#compressible>
    Compressible,
    /// A replaced element, like an image or a video, as big as `contain_intrinsic` says where its size is `auto`:
    /// <https://html.spec.whatwg.org/multipage/rendering.html#replaced-elements>
    Replaced,
}

/// An abstracted version of the CSS `display` property where any value other than "none" is represented by "normal"
/// See: <https://www.w3.org/TR/css-display-3/#box-generation>
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BoxGenerationMode {
    /// The node generates a box in the regular way
    Normal,
    /// The node and it's descendants generate no boxes (they are hidden)
    None,
}

impl BoxGenerationMode {
    /// The default of BoxGenerationMode
    pub const DEFAULT: BoxGenerationMode = BoxGenerationMode::Normal;
}

impl Default for BoxGenerationMode {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The positioning strategy for this item.
///
/// This controls both how the origin is determined for the [`Style::position`] field,
/// and whether or not the item will be controlled by flexbox's layout algorithm.
///
/// WARNING: this enum follows the behavior of [CSS's `position` property](https://developer.mozilla.org/en-US/docs/Web/CSS/position),
/// which can be unintuitive.
///
/// [`Position::Static`] is the default value, matching the default behavior in CSS.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Position {
    /// The item is laid out in normal flow. `inset` has no effect on statically positioned items,
    /// and they do not act as a containing block for absolutely positioned descendants.
    #[default]
    Static,
    /// The item is laid out in normal flow, then the `inset` offset is applied as a correction factor.
    /// Offsets do not affect the position of any other items.
    /// Relatively positioned items act as a containing block for absolutely positioned descendants.
    Relative,
    /// The item is taken out of normal flow and positioned relative to its closest positioned ancestor
    /// (its containing block), if any. Otherwise, it is placed relative to the root.
    /// No space is created for the item in the page layout, and its size will not be altered.
    ///
    /// WARNING: to opt-out of layouting entirely, you must use [`Display::None`] instead on your [`Style`] object.
    Absolute,
    /// The item is taken out of normal flow and positioned relative to the root (viewport),
    /// unless an ancestor overrides containing-block behavior (e.g. via transforms in a full CSS implementation).
    Fixed,
    /// The item is laid out in normal flow exactly like a statically positioned item: `inset` is *not* applied
    /// as an offset (in CSS, sticky insets are scroll thresholds, which this layout has no knowledge of; applying the
    /// sticky offset is the responsibility of the caller once it knows the scroll position).
    /// Like `Relative`, a sticky item acts as a containing block for absolutely positioned descendants.
    Sticky,
    /// Out of flow as `Absolute` is, with its parent for its containing block, whatever that's `position` is
    Held,
}

impl Position {
    /// Returns true if this position takes the item out of normal flow (`Absolute` or `Fixed`)
    #[inline(always)]
    pub fn is_out_of_flow(self) -> bool {
        matches!(self, Position::Absolute | Position::Fixed | Position::Held)
    }

    /// Returns true if this position causes the item to act as a containing block
    /// for absolutely positioned descendants (any value other than `Static`)
    #[inline(always)]
    pub fn is_positioned(self) -> bool {
        !matches!(self, Position::Static)
    }
}

/// Which out-of-flow positions a node establishes a containing block for.
///
/// Returned by [`CoreStyle::is_containing_block`].
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ContainingBlockClaims {
    /// Whether the node is the containing block for `position: absolute` boxes
    pub absolute: bool,
    /// Whether the node is the containing block for `position: fixed` boxes
    pub fixed: bool,
    /// Whether the node holds the boxes of the top layer, as only the initial containing block does
    pub top_layer: bool,
}

impl ContainingBlockClaims {
    /// Claims nothing
    pub const NONE: Self = Self {
        absolute: false,
        fixed: false,
        top_layer: false,
    };
    /// Claims every out-of-flow box (the initial containing block)
    pub const ALL: Self = Self {
        absolute: true,
        fixed: true,
        top_layer: true,
    };

    /// Whether the node is the containing block for a box with the given `position`
    #[inline(always)]
    pub fn for_position(self, position: Position) -> bool {
        match position {
            Position::Absolute => self.absolute,
            Position::Fixed => self.fixed,
            // The first asked is the box it's in.
            Position::Held => true,
            _ => false,
        }
    }
}

/// How much room a box keeps for its scrollbars where it always has them ([`Overflow::Scroll`]), to a 64th of a pixel and
/// at most 1023 pixels.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Scrollbars {
    /// The vertical bar's, in 64ths of a pixel.
    width: u16,
    /// The horizontal bar's, in the same.
    height: u16,
}

impl Scrollbars {
    /// No room, as for those over the content.
    pub const NONE: Scrollbars = Scrollbars { width: 0, height: 0 };

    /// `width` pixels for the vertical one, and `height` for the horizontal one.
    pub fn new(width: f32, height: f32) -> Scrollbars {
        let [width, height] = [width, height].map(|px| (px * 64.0 + 0.5) as u16);
        Scrollbars { width, height }
    }

    /// How wide the vertical one is, in pixels.
    pub fn width(self) -> f32 {
        f32::from(self.width) / 64.0
    }

    /// How high the horizontal one is, in pixels.
    pub fn height(self) -> f32 {
        f32::from(self.height) / 64.0
    }

    /// The other way round, for a box whose lines run down the page.
    pub fn transpose(self) -> Scrollbars {
        Scrollbars {
            width: self.height,
            height: self.width,
        }
    }
}

/// Specifies whether size styles for this node are assigned to the node's "content box" or "border box"
///
/// - The "content box" is the node's inner size excluding padding, border and margin
/// - The "border box" is the node's outer size including padding and border (but still excluding margin)
///
/// This property modifies the application of the following styles:
///
///   - `size`
///   - `min_size`
///   - `max_size`
///   - `flex_basis`
///
/// See <https://developer.mozilla.org/en-US/docs/Web/CSS/box-sizing>
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum BoxSizing {
    /// Size styles such size, min_size, max_size specify the box's "border box" (the size excluding margin but including padding/border)
    #[default]
    BorderBox,
    /// Size styles such size, min_size, max_size specify the box's "content box" (the size excluding padding/border/margin)
    ContentBox,
}

/// How children overflowing their container should affect layout
///
/// In CSS the primary effect of this property is to control whether contents of a parent container that overflow that container should
/// be displayed anyway, be clipped, or trigger the container to become a scroll container. However it also has secondary effects on layout,
/// the main ones being:
///
///   - The automatic minimum size Flexbox/CSS Grid items with non-`Visible` overflow is `0` rather than being content based
///   - `Overflow::Scroll` nodes have space in the layout reserved for a scrollbar (how much is controlled by the `scrollbars` property)
///
/// Here are only the layout related secondary effects, not drawing. The amount of space reserved for
/// a scrollbar is controlled by the `scrollbars` property. If this is `0` then `Scroll` behaves identically to `Hidden`.
///
/// <https://developer.mozilla.org/en-US/docs/Web/CSS/overflow>
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Overflow {
    /// The automatic minimum size of this node as a flexbox/grid item should be based on the size of its content.
    /// Content that overflows this node *should* contribute to the scroll region of its parent.
    #[default]
    Visible,
    /// The automatic minimum size of this node as a flexbox/grid item should be based on the size of its content.
    /// Content that overflows this node should *not* contribute to the scroll region of its parent.
    Clip,
    /// The automatic minimum size of this node as a flexbox/grid item should be `0`.
    /// Content that overflows this node should *not* contribute to the scroll region of its parent.
    Hidden,
    /// The automatic minimum size of this node as a flexbox/grid item should be `0`. Additionally, space should be reserved
    /// for a scrollbar. The amount of space reserved is controlled by the `scrollbars` property.
    /// Content that overflows this node should *not* contribute to the scroll region of its parent.
    Scroll,
}

impl Overflow {
    /// Returns true for overflow modes that contain their contents (`Overflow::Hidden`, `Overflow::Scroll`, `Overflow::Auto`)
    /// or else false for overflow modes that allow their contains to spill (`Overflow::Visible`).
    #[inline(always)]
    pub fn is_scroll_container(self) -> bool {
        match self {
            Self::Visible | Self::Clip => false,
            Self::Hidden | Self::Scroll => true,
        }
    }

    /// Returns `Some(0.0)` if the overflow mode would cause the automatic minimum size of a Flexbox or CSS Grid item
    /// to be `0`. Else returns None.
    #[inline(always)]
    pub(crate) fn maybe_into_automatic_min_size(self) -> Option<f32> {
        match self.is_scroll_container() {
            true => Some(0.0),
            false => None,
        }
    }
}

/// The layout-affecting parts of the CSS `contain` property.
///
/// Containment limits the ways in which a box's contents can affect layout outside of the box
/// (and vice versa). These are the layout-relevant containment types:
///
///   - [`Contain::LAYOUT`]: the box establishes an independent formatting context, and is treated
///     as having no baseline for baseline-alignment purposes (layout containment).
///   - [`Contain::PAINT`]: the box establishes an independent formatting context. Paint
///     containment's other effects (clipping, containing absolutely-positioned descendants,
///     stacking context) are the caller's.
///
///   - [`Contain::INLINE_SIZE`] and [`Contain::BLOCK_SIZE`]: size containment, in the horizontal
///     and vertical axes. See [`crate::flow::compute::size_contained`].
///
/// The `style` containment type has no effect on layout and is therefore not represented
/// (it is accepted and ignored when parsing).
///
/// <https://developer.mozilla.org/en-US/docs/Web/CSS/contain>
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct Contain(u16);

impl Contain {
    /// No containment (the default)
    pub const NONE: Contain = Contain(0);
    /// Layout containment: the box establishes an independent formatting context and is treated
    /// as having no baseline for baseline-alignment purposes.
    /// <https://drafts.csswg.org/css-contain-2/#containment-layout>
    pub const LAYOUT: Contain = Contain(1 << 0);
    /// Paint containment: the box establishes an independent formatting context. Its other
    /// effects don't affect layout.
    /// <https://drafts.csswg.org/css-contain-2/#containment-paint>
    pub const PAINT: Contain = Contain(1 << 1);
    /// Not containment, but one of its effects without the rest: the box is the containing block for every
    /// out-of-flow descendant, `absolute` and `fixed`, as a transform or a filter makes it
    /// (<https://drafts.csswg.org/css-transforms-1/#containing-block-for-all-descendants>). Layout and paint
    /// containment do this too.
    pub const POSITIONED: Contain = Contain(1 << 2);
    /// Size containment in the horizontal (inline) axis: an automatic width is the box's as if it had no
    /// content. <https://drafts.csswg.org/css-contain-3/#containment-inline-size>
    pub const INLINE_SIZE: Contain = Contain(1 << 3);
    /// Size containment in the vertical (block) axis: an automatic height is the box's as if it had no
    /// content. <https://drafts.csswg.org/css-contain-2/#containment-size>
    pub const BLOCK_SIZE: Contain = Contain(1 << 4);
    /// Not containment either: the box has a formatting context of its own, but its height doesn't grow to hold the
    /// floats in it, as one whose lines are clamped doesn't.
    pub const FLOATS_OUT: Contain = Contain(1 << 5);
    /// Nor this: the box is the containing block of `absolute` boxes, though it isn't positioned itself.
    pub const HOLDS_ABSOLUTE: Contain = Contain(1 << 6);
    /// Nor this: the room a box keeps at the end of its lines for a scrollbar, it keeps at their start too.
    pub const BOTH_GUTTERS: Contain = Contain(1 << 7);
    /// Nor this: the box is in the top layer, so the initial containing block holds it, whatever it's in.
    pub const TOP_LAYER: Contain = Contain(1 << 8);
    /// Nor this: shares of the box's height are of the height its parent gives, as it's an anonymous box in CSS, or an
    /// inline element among the text of its parent.
    pub const SHARES_THROUGH: Contain = Contain(1 << 9);
    /// Nor this: the box is a picture or a drawing of its own (a replaced element), so floats are beside it.
    pub const REPLACED: Contain = Contain(1 << 10);
    /// An out-of-flow box whose original outside display was inline.
    pub(crate) const INLINE_STATIC: Contain = Contain(1 << 11);
    /// A hypothetical empty inline line centers its zero-width insertion point.
    pub(crate) const LINE_CENTER: Contain = Contain(1 << 12);
    /// A hypothetical empty inline line aligns its insertion point at inline-end.
    pub(crate) const LINE_END: Contain = Contain(1 << 13);
    /// Nor this: the box's width is a form control's own, standing in for `auto` (see
    /// [`CoreStyle::stretches_auto_width`](crate::flow::CoreStyle::stretches_auto_width)).
    pub const STRETCHES_WIDTH: Contain = Contain(1 << 14);
    /// The containment implied by `contain: content` (`layout paint`, ignoring style containment)
    pub const CONTENT: Contain = Contain(Contain::LAYOUT.0 | Contain::PAINT.0);

    /// The default containment (no containment)
    pub const DEFAULT: Contain = Contain::NONE;

    /// Returns whether `self` contains all of the containment types in `other`
    #[inline(always)]
    pub const fn contains(self, other: Contain) -> bool {
        self.0 & other.0 == other.0
    }

    /// Returns whether `self` contains any of the containment types in `other`
    #[inline(always)]
    pub const fn intersects(self, other: Contain) -> bool {
        self.0 & other.0 != 0
    }

    /// Returns the union of the containment types in `self` and `other`
    #[inline(always)]
    pub const fn union(self, other: Contain) -> Contain {
        Contain(self.0 | other.0)
    }

    /// Whether this containment causes the box to establish an independent formatting context
    /// (both layout and paint containment do, and a replaced element has nothing in it)
    #[inline(always)]
    pub const fn establishes_independent_formatting_context(self) -> bool {
        self.intersects(Contain::CONTENT.union(Contain::REPLACED))
    }

    /// Whether this containment suppresses the box's baseline for baseline-alignment purposes
    /// (layout containment does, paint containment does not)
    #[inline(always)]
    pub const fn suppresses_baseline(self) -> bool {
        self.contains(Contain::LAYOUT)
    }
}

impl core::ops::BitOr for Contain {
    type Output = Contain;
    #[inline(always)]
    fn bitor(self, rhs: Contain) -> Contain {
        self.union(rhs)
    }
}

impl core::ops::BitOrAssign for Contain {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Contain) {
        *self = self.union(rhs);
    }
}

/// Sets the direction of text, table and grid columns, and horizontal overflow.
/// <https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/direction>
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Direction {
    #[default]
    /// Left-to-right
    Ltr,
    /// Right-to-left
    Rtl,
}

impl Direction {
    /// Returns true if the direction is right-to-left
    #[inline]
    pub fn is_rtl(&self) -> bool {
        matches!(self, Direction::Rtl)
    }
}

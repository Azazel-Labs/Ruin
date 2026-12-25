//! Computed styles: one compact struct per element, every property a typed field.

mod background;
mod blend;
mod changes;
mod color_adjust;
mod custom_layout;
mod decor;
mod float_shape;
mod font_controls;
mod font_features;
mod form_box;
mod highlight;
mod image;
mod look;
mod mask;
mod math;
mod multicol;
mod rebase;
mod ruby;
mod skipping;
mod snap;
mod svg;
mod table;
mod text_box;
mod text_spacing;
mod transforms;
mod user_select;
mod writing;
pub use background::{BackgroundLayers, BgAttachment, BgBox, BgClip};
pub use blend::BlendMode;
pub use changes::{affects_layout, holds_fixed, may_fade, stacks};
pub use color_adjust::{ColorAdjust, ColorSchemes, DEFAULT_ACCENT, ForcedColorAdjust};
pub use custom_layout::CustomLayoutUse;
pub use decor::*;
pub use float_shape::{FloatShape, ShapeBox, ShapeOutside};
pub use font_controls::*;
pub use font_features::*;
pub use form_box::{FieldSizing, Overlay, Resize, ScrollbarGutter};
pub use highlight::{HighlightStyle, Highlights};
pub use image::{ImageOrientation, ImageRendering, ObjectFit};
pub use look::HostLook;
pub use mask::{MaskBox, MaskComposite, MaskLayer, MaskMode};
pub use math::{Math, MathShift, MathStyle};
pub use multicol::{Break, BreakInside, ColumnFill, Columns};
pub use ruby::{Ruby, RubyAlign, RubyMerge, RubyPosition};
pub use skipping::{ContentVisibility, IntrinsicSize, Skipping, Skips};
pub use snap::{MarkerGroup, ScrollSnap, SnapAlign, SnapAxis, scroll_sides};
pub use svg::{
    BasicShape, ClipPathValue, DominantBaseline, FillRule, Geometry, LineCap, LineJoin, MaskType, MaskValue,
    PaintLayer, PaintOrder, ShapeRadius, SvgFill, SvgGeometry, SvgPaint, TextAnchor,
};
pub use table::{CaptionSide, TableStyle};
pub use text_box::{TextBox, TextBoxEdge, TextBoxTrim, TextEdge};
pub use text_spacing::{
    Hyphens, LineBreak, OverflowWrap, TabSize, TextAlignLast, TextJustify, TextSpacing, TextWrapStyle, WhiteSpace,
    WhiteSpaceCollapse, WordBreak,
};
pub use transforms::{
    CoordBox, IndividualTransforms, MotionPath, OffsetPath, OffsetPosition, OffsetRotate, Ray, RaySize, RotateFollow,
    TransformBox,
};
pub use user_select::UserSelect;
pub use writing::{TextCombine, TextOrientation, WritingMode};

use crate::style::anchor::{AnchorName, AnchorScope, PositionArea, PositionVisibility, TryOption, TryOrder};
use crate::style::corner::{self, CornerShape, CornerShapes};
use crate::style::values::{
    BgImage, BgRepeat, BgSize, Color, ColorValue, FilterFn, FontUnits, GridAreas, GridLine, Length, LengthAuto,
    LengthCtx, Root, Shadow, Size, Track, TrackSize, TransformFn,
};
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Display {
    None,
    Block,
    /// A block that starts a formatting context of its own: its children's margins don't collapse through it.
    FlowRoot,
    Flex,
    Grid,
    /// Text run: contributes its text and text styles to the paragraph it's in.
    Inline,
    /// An inline box (`inline-block`): sits in its line as a glyph does, as wide as its content up to the line's
    /// width, and lays out its children as a `flow-root` does.
    InlineBlock,
    /// An inline box that lays out its children as `flex` does.
    InlineFlex,
    /// An inline box that lays out its children as `grid` does.
    InlineGrid,
    /// A block flow box with a native marker and implicit list-item counter.
    ListItem,
    ListItemFlowRoot,
    InlineListItem,
    InlineListItemFlowRoot,
    /// `ruby`: an inline box of ruby columns, each a base (its text) with its annotations (its `ruby-text`
    /// children) over or under it. It sits in its line as one box.
    Ruby,
    /// `ruby-text`: a ruby annotation, laid out as a block of its text over or under the base before it. Outside a
    /// ruby it's a block of its own.
    RubyText,
    /// `block math`: a formula, or an element of one, laid out by MathML's rules as a block of its own, its content
    /// centered in it.
    Math,
    /// `math` or `inline math`: a formula in a line of text, on its baseline.
    InlineMath,
    /// `layout(<name>)`: a block that lays its children out with the layout an app defined as `name` (see
    /// `ruin::layout::custom`), named by [`ComputedStyle::layout_name`]. Each child is an item, as a flex
    /// container's are. Until a layout of that name is defined it lays them out as `flow-root` does.
    Layout,
    /// `table`: a block that lays its rows' cells out in columns, as wide as they need.
    Table,
    /// `inline-table`: a table in a line of text, on its first row's baseline.
    InlineTable,
    TableRow,
    /// `table-cell`: laid out inside as a `flow-root` is.
    TableCell,
    /// `table-row-group`, as `tbody` is.
    TableRowGroup,
    /// `table-header-group`, as `thead` is: the first is the table's first rows wherever it's written.
    TableHeaderGroup,
    /// `table-footer-group`, as `tfoot` is: the first is the table's last rows wherever it's written.
    TableFooterGroup,
    TableColumn,
    TableColumnGroup,
    /// `table-caption`: over or under its table (`caption-side`), laid out inside as a `flow-root` is.
    TableCaption,
}

impl Display {
    /// Whether it's of a ruby or a formula, or a part of one.
    pub fn is_ruby_or_math(self) -> bool {
        matches!(
            self,
            Display::Ruby | Display::RubyText | Display::Math | Display::InlineMath
        )
    }

    pub fn is_list_item(self) -> bool {
        matches!(
            self,
            Self::ListItem | Self::ListItemFlowRoot | Self::InlineListItem | Self::InlineListItemFlowRoot
        )
    }
    pub fn is_inline(self) -> bool {
        matches!(self, Self::Inline | Self::InlineListItem)
    }

    /// Whether it's an inline box (`inline-block`, `inline-flex` or `inline-grid`): one box in a line of text.
    pub fn is_inline_box(self) -> bool {
        matches!(
            self,
            Display::InlineBlock
                | Display::InlineFlex
                | Display::InlineGrid
                | Display::InlineListItemFlowRoot
                | Display::Ruby
                | Display::InlineMath
                | Display::InlineTable
        )
    }

    /// Whether it's a part of a table (`table-row`, `table-cell`, `table-caption` and the rest), and not a table itself.
    pub fn is_table_part(self) -> bool {
        matches!(
            self,
            Display::TableRow
                | Display::TableCell
                | Display::TableRowGroup
                | Display::TableHeaderGroup
                | Display::TableFooterGroup
                | Display::TableColumn
                | Display::TableColumnGroup
                | Display::TableCaption
        )
    }

    /// How it lays out its children: an inline box as the block it's inside (`inline-flex` as `flex`), else itself.
    pub fn inner(self) -> Display {
        match self {
            Display::InlineBlock => Display::FlowRoot,
            Display::InlineFlex => Display::Flex,
            Display::InlineGrid => Display::Grid,
            Display::ListItem => Display::Block,
            Display::ListItemFlowRoot | Display::InlineListItemFlowRoot => Display::FlowRoot,
            Display::InlineListItem => Display::Inline,
            Display::RubyText => Display::FlowRoot,
            Display::InlineMath => Display::Math,
            Display::InlineTable => Display::Table,
            Display::TableCell | Display::TableCaption => Display::FlowRoot,
            d => d,
        }
    }

    /// Whether it's a table, a row or a row group, which hold cells (or what they need for their children to be in one).
    pub fn holds_cells(self) -> bool {
        matches!(
            self.inner(),
            Display::Table
                | Display::TableRow
                | Display::TableRowGroup
                | Display::TableHeaderGroup
                | Display::TableFooterGroup
        )
    }

    /// Whether it lays its children out as lines of text, with its inline children in them: a block (or the
    /// block an inline box is inside), an inline element, a ruby, whose bases are text, an element of a formula,
    /// whose text is an operator's or a word's, or a table, a row or a row group, which puts text in cells.
    pub fn lays_out_text(self) -> bool {
        matches!(
            self.inner(),
            Display::Block | Display::FlowRoot | Display::Inline | Display::Ruby | Display::Math
        ) || self.holds_cells()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    /// In flow, where it falls; its insets do nothing.
    Static,
    /// In flow, moved by its insets; the containing block of absolutely positioned descendants.
    Relative,
    /// Out of flow, placed against its nearest positioned ancestor (or one with a transform, filter or
    /// containment), or the viewport.
    Absolute,
    /// Out of flow, placed against the viewport, unless an ancestor's transform, filter or containment holds it.
    Fixed,
}

impl Position {
    /// Whether the box is taken out of flow: `absolute` or `fixed`.
    pub fn out_of_flow(self) -> bool {
        matches!(self, Position::Absolute | Position::Fixed)
    }

    /// Whether the box is positioned: anything but `static`.
    pub fn positioned(self) -> bool {
        self != Position::Static
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxSizing {
    ContentBox,
    BorderBox,
}

/// `float`. A floated box is block-level: it leaves inline runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Float {
    None,
    Left,
    Right,
}

/// `contain`: the containment a box has. Layout and paint containment each make it a formatting context of its
/// own (it holds its floats, and its margins don't collapse with its children's); layout containment also leaves
/// it without a baseline, and paint containment clips what overflows its padding box. Style containment
/// isolates changes to generated quotation depth inside the subtree. Size containment sizes the box as if it
/// had no content in the axes it holds (`inline-size` the inline axis, `size` both), then lays its content out in
/// that size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contain {
    pub layout: bool,
    pub paint: bool,
    pub style: bool,
    /// Size containment in the inline axis: `inline-size`, or `size`.
    pub inline_size: bool,
    /// Size containment in the block axis: `size`.
    pub block_size: bool,
}

/// `clear`: which earlier floats a block moves below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clear {
    None,
    Left,
    Right,
    Both,
}

/// An axis's `overflow`. `Scroll` and `Auto` both scroll; with classic scrollbars (see
/// `Document::set_scrollbar_width`), `Scroll` keeps room for its bar and `Auto` doesn't (a browser keeps room
/// for an `auto` bar once the content overflows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    /// Cuts what overflows this way, and only this way: the box isn't a scroll container, so beside a `visible`
    /// axis the other isn't cut.
    Clip,
    Hidden,
    /// `hidden` on a box whose style scrolls it: with `scroll-snap-type`, `scroll-marker-group` or scroll buttons. Those
    /// and the app scroll it, but a user's wheel, drag or key doesn't, and it has no scrollbar.
    Held,
    Scroll,
    Auto,
}

impl Overflow {
    /// Whether the axis scrolls: `scroll` or `auto`, or a `hidden` one its style scrolls.
    pub fn scrolls(self) -> bool {
        matches!(self, Overflow::Scroll | Overflow::Auto | Overflow::Held)
    }

    /// Whether a user scrolls the axis by hand, and it has a scrollbar.
    pub fn user_scrolls(self) -> bool {
        matches!(self, Overflow::Scroll | Overflow::Auto)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlexDirection {
    Row,
    RowReverse,
    Column,
    ColumnReverse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlexWrap {
    NoWrap,
    Wrap,
    WrapReverse,
    /// `balance` (or `wrap balance`): wraps, sharing the items out so the longest line is as short as it can be.
    Balance,
    /// `wrap-reverse balance`.
    BalanceReverse,
}

/// `justify-content` and `align-content`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentAlign {
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// `align-items` and `align-self`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemAlign {
    Start,
    End,
    /// The start side in the item's own `direction`, which differs from `Start` in the inline axis when the
    /// item's direction differs from its container's.
    SelfStart,
    /// The end side in the item's own `direction`.
    SelfEnd,
    FlexStart,
    FlexEnd,
    Center,
    Baseline,
    Stretch,
    /// `anchor-center`, in `justify-self` and `align-self`: an absolutely positioned box centered on its default
    /// anchor (see docs/anchor.md); `center` anywhere else.
    AnchorCenter,
}

/// What an item that overflows its container does with a positional alignment (`end`, `center`, ...): `safe`
/// falls back to `start`, so nothing goes past the start edge where it can't be scrolled to; `unsafe` keeps the
/// alignment. Without either, an absolutely positioned box is kept inside its containing block when it fits and
/// anything else keeps its alignment, as in a browser.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlignSafety {
    #[default]
    Default,
    Safe,
    Unsafe,
}

/// An alignment keyword and its [`AlignSafety`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aligned<T> {
    pub keyword: T,
    pub safety: AlignSafety,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridAutoFlow {
    Row,
    Column,
    RowDense,
    ColumnDense,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderStyle {
    None,
    /// As `None`, but in a table whose cells share borders it wins over the other borders on its edge. Only a
    /// declaration has it: a computed style has `None`, and [`TableStyle::hidden_borders`] says which sides
    /// were `hidden`.
    Hidden,
    Solid,
    Dashed,
    /// Round dots as wide as the border, about a dot apart.
    Dotted,
    /// Two lines, each a third of the width, with a third between.
    Double,
    /// Carved in: the outer half shaded as `Inset`, the inner as `Outset`.
    Groove,
    /// Raised: the outer half shaded as `Outset`, the inner as `Inset`.
    Ridge,
    /// The box looks sunk: top and left darker, bottom and right lighter.
    Inset,
    /// The box looks raised: top and left lighter, bottom and right darker.
    Outset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontStyle {
    Normal,
    Italic,
    /// `oblique`, leaning this many whole degrees to the right (14 where it isn't said).
    Oblique(i8),
}

impl FontStyle {
    /// Whether its letters lean: an italic or an oblique of some angle.
    pub fn leans(self) -> bool {
        !matches!(self, FontStyle::Normal | FontStyle::Oblique(0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    Normal,
    /// A multiple of the font size; children inherit the number, not the result.
    Number(f32),
    /// Pixels (lengths are resolved where they're declared).
    Px(f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Start,
    End,
    Left,
    Right,
    Center,
    /// `-webkit-left`, `-webkit-right` and `-webkit-center`: aligned so, and blocks narrower than their container
    /// with auto margins across are pushed the same way.
    LegacyLeft,
    LegacyRight,
    LegacyCenter,
    Justify,
}

/// `direction`: which way inline content runs, and so where a line's start is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

/// `vertical-align`: where an inline element, inline box or image sits up and down in its line, against its
/// parent's baseline and font. Not inherited, but what's in the element moves with it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum VerticalAlign {
    #[default]
    Baseline,
    /// Lowered a fifth of the parent's font size.
    Sub,
    /// Raised a third of the parent's font size.
    Super,
    /// Its top at the top of the parent's font.
    TextTop,
    /// Its bottom at the bottom of the parent's font.
    TextBottom,
    /// Its middle half the parent's x-height above the baseline (an x-height is taken as half an em).
    Middle,
    /// Its top at the top of the line.
    Top,
    /// Its bottom at the bottom of the line.
    Bottom,
    /// Raised this many pixels (lowered if negative).
    Px(f32),
    /// Raised this share (100 is all) of its own line height.
    Percent(f32),
}

/// A part of `content`: a string, an attribute lookup, a quotation instruction, or a counter reference.
#[derive(Clone, Debug, PartialEq)]
pub enum ContentPart {
    /// The `/` in `"→" / "Next"`: the parts after it aren't shown, but what a screen reader says in place of those
    /// before it.
    Alt,
    Quote(crate::style::quotes::Quote),
    Counter(crate::style::counters::Reference),
    Text(Arc<str>),
    /// `attr(name)`: the attribute's value, or nothing without one.
    Attr(Arc<str>),
}

/// `content`: what an element's `::before` or `::after` holds. With `normal` or `none` it isn't made.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Content {
    #[default]
    Normal,
    None,
    /// Its parts, one after the other (`""` is none, an empty box).
    Parts(Arc<[ContentPart]>),
}

/// Generated `::before`, `::after`, `::marker`, `::first-letter`, `::first-line` and `::backdrop` styles. A before/after list item holds its own
/// marker here too. Kept in the originating style so that restyling it updates all generated boxes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Generated {
    pub before: Option<ComputedStyle>,
    pub after: Option<ComputedStyle>,
    pub marker: Option<ComputedStyle>,
    /// The element's `::first-letter`, as a child of the element is styled; what its letter is in may be deeper
    /// ([`ComputedStyle::rebased`]).
    pub first_letter: Option<ComputedStyle>,
    /// The element's `::first-line`, likewise.
    pub first_line: Option<ComputedStyle>,
    pub backdrop: Option<ComputedStyle>,
    /// Its scroll buttons, marker group and scroll marker.
    pub scroll: Option<Box<ScrollParts>>,
}

/// The styles of `::scroll-button()`, `::scroll-marker-group` and `::scroll-marker`: boxes that aren't in their
/// element's, but beside it, or in the group beside the scroll container it's in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrollParts {
    /// The buttons to its block start, inline start, inline end and block end.
    pub buttons: [Option<ComputedStyle>; 4],
    pub group: Option<ComputedStyle>,
    pub marker: Option<ComputedStyle>,
}

impl ScrollParts {
    /// The style of the box that is pseudo-element `pseudo`.
    pub fn of(&self, pseudo: crate::style::selector::PseudoElement) -> Option<&ComputedStyle> {
        use crate::style::selector::PseudoElement;
        match pseudo {
            PseudoElement::ScrollMarkerGroup => self.group.as_ref(),
            PseudoElement::ScrollMarker => self.marker.as_ref(),
            button => {
                let slot = PseudoElement::SCROLL_BUTTONS.iter().position(|b| *b == button)?;
                self.buttons[slot].as_ref()
            }
        }
    }
}

impl Generated {
    /// Whether the boxes in the element itself are styled alike: those beside it are laid out, and change, by
    /// themselves.
    pub(crate) fn same_inside(a: Option<&Self>, b: Option<&Self>) -> bool {
        fn inside(g: Option<&Generated>) -> [Option<&ComputedStyle>; 6] {
            g.map_or([None; 6], |g| {
                [
                    &g.before,
                    &g.after,
                    &g.marker,
                    &g.first_letter,
                    &g.first_line,
                    &g.backdrop,
                ]
                .map(Option::as_ref)
            })
        }
        inside(a) == inside(b)
    }
}

/// `text-fit`: whether a block's lines grow or shrink to fill their width once broken, which, and how far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextFit {
    pub mode: FitMode,
    pub lines: FitLines,
    /// The most a line grows (`grow`), or the least it shrinks to (`shrink`), as a factor: `None` for no limit.
    pub limit: Option<f32>,
}

/// `text-fit`'s first keyword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitMode {
    #[default]
    None,
    Grow,
    Shrink,
}

/// `text-fit`'s second keyword: which lines are scaled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitLines {
    /// Every line by one factor, the smallest any takes.
    #[default]
    Consistent,
    /// Each line by its own, but the last and those ending in a forced break.
    PerLine,
    /// Each line by its own.
    PerLineAll,
    /// The whole text by one factor, wrapped again at each size, the largest that fits the box's width and
    /// height: Ruin's own `box`, not CSS's.
    Box,
}

/// `text-transform`: the case text is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextTransform {
    None,
    Uppercase,
    Lowercase,
    /// The first letter of each word in upper case.
    Capitalize,
    /// A letter alone in its element in math italics, as a variable is: nothing else changes.
    MathAuto,
}

impl TextTransform {
    /// Pushes `c`, which isn't whitespace, to `out` in this case. `in_word` says whether a letter or digit came
    /// since the last whitespace, which `Capitalize` needs; it's updated, and whitespace should clear it.
    pub fn push(self, c: char, in_word: &mut bool, out: &mut String) {
        let first = !*in_word;
        *in_word |= c.is_alphanumeric();
        match self {
            TextTransform::None | TextTransform::MathAuto => out.push(c),
            TextTransform::Uppercase => out.extend(c.to_uppercase()),
            TextTransform::Lowercase => out.extend(c.to_lowercase()),
            TextTransform::Capitalize if first && c.is_alphabetic() => out.extend(c.to_uppercase()),
            TextTransform::Capitalize => out.push(c),
        }
    }
}

/// What a line that overflows its clipping container shows at the end: nothing more (`Clip`), or `…`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextOverflow {
    Clip,
    Ellipsis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Visible,
    Hidden,
    /// As `Hidden`, but a table's row, row group, column or column group takes no room either.
    Collapse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEvents {
    Auto,
    None,
}

/// `isolation`: whether an element with `opacity` below 1 draws into a layer of its own, composited at its opacity
/// (`isolate`, as a browser always does), or multiplies the alpha of everything it draws by its opacity (`auto`,
/// Ruin's default: no offscreen pass, but overlapping parts show through each other).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Isolation {
    #[default]
    Auto,
    Isolate,
}

/// `backface-visibility`: whether an element turned to show its back (by a 3D transform) is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackfaceVisibility {
    #[default]
    Visible,
    Hidden,
}

/// `transform-style`: whether an element's children are drawn flat into its plane (`flat`), or share the 3D space
/// it's in with it (`preserve-3d`), each a plane of its own. See [`ComputedStyle::preserves_3d`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransformStyle {
    #[default]
    Flat,
    Preserve3d,
}

/// `scrollbar-width`: how wide a scroll container's scrollbars are drawn, or that they aren't (it still scrolls).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollbarWidth {
    #[default]
    Auto,
    Thin,
    None,
}

/// `overscroll-behavior`, along one axis: what a scroll container does with a scroll it can't take, being at
/// its edge. `auto` passes it on to the scroll container around it (scroll chaining), and past the page's to the
/// host; `contain` and `none` keep it, so nothing behind moves. Ruin draws no bounce or glow at an edge, so the
/// two differ only for a host that draws its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverscrollBehavior {
    #[default]
    Auto,
    Contain,
    None,
}

impl OverscrollBehavior {
    /// Whether a scroll goes on past it to what's around it.
    pub fn chains(self) -> bool {
        self == OverscrollBehavior::Auto
    }
}

/// `touch-action`: what a touch that starts on the element may do by itself. A drag it doesn't allow (or a
/// pinch) is the page's pointer drag instead, as a game's on-screen stick or a drawing canvas wants. An element's
/// own value narrows what its ancestors allow, up to the scroll container the touch would move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchAction {
    /// A sideways drag scrolls.
    pub pan_x: bool,
    /// An up-and-down drag scrolls.
    pub pan_y: bool,
    /// Two fingers pinch to zoom (the host's to do).
    pub pinch_zoom: bool,
}

impl TouchAction {
    /// `auto`: everything.
    pub const AUTO: TouchAction = TouchAction {
        pan_x: true,
        pan_y: true,
        pinch_zoom: true,
    };
    /// `none`: nothing.
    pub const NONE: TouchAction = TouchAction {
        pan_x: false,
        pan_y: false,
        pinch_zoom: false,
    };

    /// What both allow.
    pub fn and(self, other: TouchAction) -> TouchAction {
        TouchAction {
            pan_x: self.pan_x && other.pan_x,
            pan_y: self.pan_y && other.pan_y,
            pinch_zoom: self.pinch_zoom && other.pinch_zoom,
        }
    }
}

/// Top, right, bottom, left.
pub type Sides<T> = [T; 4];
/// Top-left, top-right, bottom-right, bottom-left.
pub type Corners<T> = [T; 4];

/// The line height `normal` is taken as where the font isn't known: for `lh` and `rlh`.
pub const NORMAL_LINE_HEIGHT: f32 = 1.2;

/// Custom properties (`--name`) and their values as text, in the order they were set: the last of a name wins.
pub type CustomProperties = Arc<[(Arc<str>, Arc<str>)]>;

/// An element's computed style.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedStyle {
    // Box.
    pub display: Display,
    pub position: Position,
    /// `z-index`, `None` being `auto`.
    pub z_index: Option<i32>,
    pub inset: Sides<LengthAuto>,
    pub width: Size,
    pub height: Size,
    pub min_width: Size,
    pub min_height: Size,
    pub max_width: Size,
    pub max_height: Size,
    pub aspect_ratio: Option<f32>,
    pub box_sizing: BoxSizing,
    pub float: Float,
    pub clear: Clear,
    pub contain: Contain,
    /// `container-type` and `container-name`. Not inherited.
    pub container: crate::style::container::Container,
    /// The size container units (`cqw`, `cqh` and so on) are of: the nearest query container's content box on each
    /// axis, from the last layout, or a negative size for an axis with none (then they're the viewport's).
    pub cq: (f32, f32),
    pub overflow_x: Overflow,
    pub overflow_y: Overflow,
    /// Not inherited: it's the container's, for the lines in it.
    pub text_overflow: TextOverflow,
    /// `line-clamp` (and `-webkit-line-clamp`): the most lines of its text a block keeps, the last ending in
    /// `…` when more were cut; `None` for all. Not inherited.
    pub line_clamp: Option<u16>,
    pub margin: Sides<LengthAuto>,
    pub padding: Sides<Length>,
    pub row_gap: Length,
    /// `None` for `normal`: no gap between flex or grid tracks, `1em` between columns.
    pub column_gap: Option<Length>,
    // Flex.
    pub flex_direction: FlexDirection,
    pub flex_wrap: FlexWrap,
    /// `flex-line-count`: the fewest lines a wrapping container divides its items into.
    pub flex_line_count: u16,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub flex_basis: Size,
    /// `order`: where a flex or grid item is placed among its siblings, lower first.
    pub order: i32,
    pub justify_content: Option<Aligned<ContentAlign>>,
    pub align_content: Option<Aligned<ContentAlign>>,
    pub align_items: Option<Aligned<ItemAlign>>,
    pub align_self: Option<Aligned<ItemAlign>>,
    // Grid.
    pub justify_items: Option<Aligned<ItemAlign>>,
    pub justify_self: Option<Aligned<ItemAlign>>,
    pub grid_template_columns: Arc<[Track]>,
    pub grid_template_rows: Arc<[Track]>,
    /// `grid-template-areas`; `None` is `none`.
    pub grid_template_areas: Option<Arc<GridAreas>>,
    /// Implicit tracks' sizes, used in turn; none is `auto`.
    pub grid_auto_columns: Arc<[TrackSize]>,
    pub grid_auto_rows: Arc<[TrackSize]>,
    pub grid_column: (GridLine, GridLine),
    pub grid_row: (GridLine, GridLine),
    pub grid_auto_flow: GridAutoFlow,
    // Paint.
    pub background_color: ColorValue,
    /// The background's image layers, the first on top; `None` for none.
    pub background_image: Option<Arc<[BgImage]>>,
    /// Each image layer's `background-position`, `-size` and `-repeat` (x then y), a list repeated when it's
    /// shorter than the layers; `None` when every layer has the initial value.
    pub background_position: Option<Arc<[(Length, Length)]>>,
    pub background_size: Option<Arc<[BgSize]>>,
    pub background_repeat: Option<Arc<[[BgRepeat; 2]]>>,
    pub background_layers: Option<Arc<BackgroundLayers>>,
    pub border_width: Sides<Length>,
    pub border_style: Sides<BorderStyle>,
    pub border_color: Sides<ColorValue>,
    /// The corners' radii across, a percentage of the box's width; [`ComputedStyle::corner`] has both.
    pub border_radius: Corners<Length>,
    /// Their radii down, a percentage of the box's height, once one was given apart from its radius across (after a
    /// `/`, or as a longhand's second value); `None` while each is as written across.
    pub border_radius_down: Option<Arc<Corners<Length>>>,
    /// `corner-shape`: each corner's curve; `None` while all are `round`. See [`ComputedStyle::corner_shapes`].
    pub corner_shape: Option<Arc<CornerShapes>>,
    pub box_shadow: Arc<[Shadow]>,
    /// The outline: a ring `outline_offset` outside the border box, taking no room. `auto` is solid.
    pub outline_width: Length,
    pub outline_style: BorderStyle,
    pub outline_color: ColorValue,
    pub outline_offset: Length,
    pub opacity: f32,
    pub isolation: Isolation,
    pub mix_blend_mode: BlendMode,
    /// `filter`: what the element and what it holds pass through as a whole, in order; empty for `none`.
    pub filter: Arc<[FilterFn]>,
    /// `backdrop-filter`: what's drawn under the element (in its stacking context's layer, so far) passes
    /// through, in order, inside its border box; empty for `none`.
    pub backdrop_filter: Arc<[FilterFn]>,
    /// `effect`: the registered effects drawn over the element, in order; `None` for none.
    pub effect: Option<Arc<[Arc<str>]>>,
    /// The custom layout of `display: layout(<name>)`, and the one the element is an item of; `None` for
    /// neither (not inherited). See [`ComputedStyle::layout_name`].
    pub custom_layout: Option<Arc<CustomLayoutUse>>,
    /// `appearance: host(<name>)`: the look the app draws the element in; `None` for one Ruin draws (not
    /// inherited). See [`ComputedStyle::look`].
    pub host_look: Option<Arc<HostLook>>,
    /// Empty for `none`.
    pub transform: Arc<[TransformFn]>,
    /// `translate`, `rotate` and `scale`; `None` when all three are `none`. See [`ComputedStyle::transforms`].
    pub individual_transforms: Option<Arc<IndividualTransforms>>,
    /// The `offset-*` properties and `transform-box`; `None` while all are initial. See [`ComputedStyle::motion`].
    pub motion: Option<Arc<MotionPath>>,
    /// CSS Anchor Positioning's properties; `None` when all are initial. See [`Anchoring`].
    pub anchoring: Option<Arc<Anchoring>>,
    /// CSS View Transitions' names; `None` when they're initial. See [`ComputedStyle::view_transition_name`].
    pub view_transition: Option<Arc<crate::style::view_transition::ViewTransitionNames>>,
    /// CSS Scroll Snap's properties; `None` when all are initial. See [`ComputedStyle::snap`].
    pub scroll_snap: Option<Arc<ScrollSnap>>,
    /// `content-visibility`, `contain-intrinsic-size` and `overflow-anchor`; `None` when all are initial. See
    /// [`ComputedStyle::skipping`].
    pub skipping: Option<Arc<Skipping>>,
    /// CSS Scroll-driven Animations' named timelines; `None` when all are initial. See [`ComputedStyle::timelines`].
    pub timelines: Option<Arc<crate::style::animation::Timelines>>,
    /// CSS Multi-column Layout's and CSS Fragmentation's properties; `None` when all are initial. See
    /// [`ComputedStyle::columns`].
    pub multicol: Option<Arc<Columns>>,
    /// CSS Shapes' properties; `None` when all are initial. See [`ComputedStyle::float_shape`].
    pub shape: Option<Arc<FloatShape>>,
    pub transform_origin: (Length, Length),
    /// `perspective`: the length in front of the box its transformed children are seen from; `None` for `none`.
    pub perspective: Option<Length>,
    /// `perspective-origin`: where, over its border box, that eye is.
    pub perspective_origin: (Length, Length),
    pub backface_visibility: BackfaceVisibility,
    pub transform_style: TransformStyle,
    pub clip_path: ClipPathValue,
    pub mask: MaskValue,
    pub mask_type: MaskType,
    /// `mask-position` and the rest: `None` when all are initial (see [`ComputedStyle::mask_layer`]).
    pub mask_layer: Option<Arc<MaskLayer>>,
    /// `border-image-*`; `None` while they're all initial (none is drawn).
    pub border_image: Option<Arc<crate::style::border_image::BorderImage>>,
    /// `transition-*`; `None` while they're all initial (nothing transitions).
    pub transitions: Option<Arc<crate::style::transition::Transitions>>,
    /// `animation-*`; `None` while they're all initial (nothing plays).
    pub animations: Option<Arc<crate::style::animation::Animations>>,
    /// Lower-origin declarations for animation keyframes that use `revert`. Kept only on animated styles;
    /// computed lengths must still use this element's final font and viewport, so these remain declarations.
    pub animation_origin: Option<Arc<[crate::style::props::Decl]>>,
    /// Important longhands that animations cannot override. Not inherited; transitions still run.
    pub important: crate::style::animation::Important,
    // Text (inherited).
    pub color: Color,
    /// Whether the element's own declarations set `color` to a color, rather than it being inherited: a
    /// transition of an ancestor's color reaches the text of descendants that inherit it, as in CSS.
    pub color_set: bool,
    /// Inherited text fill; currentColor resolves against this element's color.
    pub text_fill_color: ColorValue,
    /// An explicit fill declaration stops inherited fill animation (except inherit/unset/revert).
    pub text_fill_set: bool,
    /// Inherited text outline color, independent of the fill.
    pub text_stroke_color: ColorValue,
    pub text_stroke_set: bool,
    /// Computed pixels, inherited without resolving against the child font again.
    pub text_stroke_width: f32,
    /// An explicit width stops inheritance of a live parent width track.
    pub text_stroke_width_set: bool,
    pub font_family: Arc<[Arc<str>]>,
    /// What `ex`, `ch`, `cap` and `ic` are of the font, once it's measured ([`CascadeInput::fonts`]).
    ///
    /// [`CascadeInput::fonts`]: crate::style::CascadeInput::fonts
    pub measured: Option<Arc<FontUnits>>,
    /// Pixels.
    pub font_size: f32,
    /// What it has itself of what a transition or animation gives it for now, where there's one (not inherited; see
    /// [`crate::style::shown`]).
    pub own: Option<Arc<crate::style::shown::Own>>,
    pub font_weight: u16,
    pub font_style: FontStyle,
    pub line_height: LineHeight,
    pub text_align: TextAlign,
    pub direction: TextDirection,
    /// `writing-mode` (inherited): applied before the declarations that resolve against it, as `direction` is.
    pub writing_mode: WritingMode,
    pub text_orientation: TextOrientation,
    /// `text-combine-upright` (inherited).
    pub text_combine: TextCombine,
    pub white_space: WhiteSpace,
    pub overflow_wrap: OverflowWrap,
    pub word_break: WordBreak,
    pub text_transform: TextTransform,
    pub font_feature_settings: FontFeatureSettings,
    pub font_kerning: FontKerning,
    pub font_variant_ligatures: FontVariantLigatures,
    pub font_variant_caps: FontVariantCaps,
    pub font_variant_position: FontVariantPosition,
    pub font_variant_east_asian: FontVariantEastAsian,
    pub font_variant_numeric: FontVariantNumeric,
    /// `font-variation-settings`, `font-width`, `font-optical-sizing`, `font-synthesis-*`, `font-size-adjust`,
    /// `font-palette` and `font-variant-alternates` (inherited; see [`ComputedStyle::font_controls`]): `None` while all are initial.
    pub font_control: Option<Arc<FontControls>>,
    /// `text-fit` (inherited): how the lines of the blocks it applies to are scaled to their width.
    pub text_fit: TextFit,
    /// Shadows under the text, the first on top, their lengths in pixels (inherited as computed).
    pub text_shadow: Arc<[Shadow]>,
    /// Whether this element sets its own shadow rather than inheriting a live ancestor track.
    pub text_shadow_set: bool,
    /// `letter-spacing` in pixels, added after each character; `normal` is 0.
    pub letter_spacing: f32,
    /// `word-spacing`, `tab-size`, `text-indent`, justification, `text-wrap-style`, hyphenation and `line-break`
    /// (inherited; see [`ComputedStyle::text_spacing`]): `None` while all are initial.
    pub spacing: Option<Arc<TextSpacing>>,
    /// Where an inline element sits up and down in its line (not inherited).
    pub vertical_align: VerticalAlign,
    /// The element's own `text-decoration-line` (not inherited; see `decorations`).
    pub text_decoration_line: DecorationLines,
    /// The element's own `text-decoration-color` (not inherited).
    pub text_decoration_color: ColorValue,
    /// The element's own `text-decoration-style` (not inherited).
    pub text_decoration_style: DecorationStyle,
    pub text_decoration_thickness: DecorationThickness,
    /// The lines drawn through the element's text, set by [`ComputedStyle::finish_decorations`].
    pub decorations: Decorations,
    /// The inherited underline placement, ink skipping, emphasis and caret properties, and the text's highlights:
    /// `None` while all are initial (see [`ComputedStyle::decor`]).
    pub text_decor: Option<Arc<TextDecor>>,
    /// How an image fills its content box, and where it goes in it (both not inherited).
    pub object_fit: ObjectFit,
    pub object_position: (Length, Length),
    pub image_rendering: ImageRendering,
    pub image_orientation: ImageOrientation,
    /// `image-tint` (not inherited): the color an element's images (its `img`, background and border images) are
    /// multiplied by; `None` for `none`.
    pub image_tint: Option<ColorValue>,
    // Interaction.
    pub visibility: Visibility,
    pub cursor: Arc<str>,
    pub pointer_events: PointerEvents,
    /// Directional focus targets, in up/right/down/left order; absent means auto.
    pub navigation: crate::style::navigation::Navigation,
    /// Explicit inherit for the otherwise non-inherited directional routes, up/right/down/left.
    pub navigation_inherit: u8,
    pub user_select: UserSelect,
    /// `ruby-position`, `ruby-align` and `ruby-merge` (inherited).
    pub ruby: Ruby,
    /// The table properties, once one is set: [`ComputedStyle::table`] has them.
    pub table_style: Option<Arc<TableStyle>>,
    /// `math-style`, `math-shift` and `math-depth` (inherited).
    pub math: Math,
    /// `text-box-trim` (not inherited) and `text-box-edge` (inherited).
    pub text_box: TextBox,
    /// The element's own `touch-action` (not inherited).
    pub touch_action: TouchAction,
    /// The element's own `scrollbar-width` (not inherited).
    pub scrollbar_width: ScrollbarWidth,
    /// `scrollbar-gutter`, `resize` and `field-sizing` (not inherited).
    pub scrollbar_gutter: ScrollbarGutter,
    pub resize: Resize,
    pub field_sizing: FieldSizing,
    /// Whether it's over the page, and where among what's there (not inherited): see [`Overlay`].
    pub overlay: Overlay,
    /// `overscroll-behavior-x` and `-y` (not inherited; `-inline` and `-block` are whichever the writing mode makes
    /// its inline and block axes).
    pub overscroll: [OverscrollBehavior; 2],
    /// `scrollbar-color`: its scrollbars' thumb and track colors, or `None` (`auto`) for Ruin's own.
    pub scrollbar_color: Option<(ColorValue, ColorValue)>,
    /// `color-scheme`, `accent-color`, `print-color-adjust` and `forced-color-adjust` (inherited; see [`ColorAdjust`]).
    pub color_adjust: Option<Arc<ColorAdjust>>,
    // Svg (inherited).
    pub svg: Arc<SvgPaint>,
    /// An svg shape's `cx`, `cy`, `r`, `rx`, `ry`, `x` and `y`, not inherited; `None` where all are initial.
    pub svg_geometry: Option<Arc<SvgGeometry>>,
    /// Custom properties (`--name`), inherited.
    pub custom: Arc<[(Arc<str>, Arc<str>)]>,
    /// While transitions or animations of custom properties give the element values of the time (in `custom`):
    /// what it has without them, which transitions head for (not inherited).
    pub custom_base: Option<CustomProperties>,
    /// What a `::before` or `::after` holds (not inherited; read only of those).
    pub content: Content,
    pub list_style_type: crate::style::lists::Type,
    pub list_style_position: crate::style::lists::Position,
    pub list_style_image: Option<Arc<BgImage>>,
    /// Image candidate for a normal-content marker, resolved against loaded resources.
    pub marker_image: Option<Arc<BgImage>>,
    /// Internal generated-box role; never inherited from a marker into its text.
    pub marker: Option<crate::style::lists::Position>,
    /// The inherited quotation-mark system.
    pub quotes: crate::style::quotes::Quotes,
    /// Non-inherited counter operations; absent on ordinary elements.
    pub counters: Option<Arc<crate::style::counters::Operations>>,
    /// The element's generated boxes, including a list marker (not inherited).
    pub generated: Option<Arc<Generated>>,
}

impl Default for ComputedStyle {
    fn default() -> Self {
        ComputedStyle::initial()
    }
}

/// CSS Anchor Positioning's properties (see docs/anchor.md).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Anchoring {
    /// `anchor-name`: the names other boxes can position themselves against this one by; empty for `none`.
    pub names: Arc<[AnchorName]>,
    /// `position-anchor`: the anchor an `anchor()` or `anchor-size()` naming none is of; `None` for `none` (and
    /// `auto` and `normal`, but for a popover's, which is what opened it: `Tree::opener`).
    pub default: Option<AnchorName>,
    /// `anchor-scope`: the names in this box's subtree that only boxes in it can be placed against.
    pub scope: AnchorScope,
    /// `position-area`: the cells around its default anchor that are an absolutely positioned box's containing
    /// block; `None` for `none`.
    pub area: Option<PositionArea>,
    /// `position-try-fallbacks`: where else it can go when its own place overflows; empty for `none`.
    pub fallbacks: Arc<[TryOption]>,
    /// `position-try-order`.
    pub try_order: TryOrder,
    /// `position-visibility`.
    pub visibility: PositionVisibility,
    /// What the `@position-try` rules its fallbacks name make of this style, by fallback (see
    /// [`ComputedStyle::tried_style`]); `None` when they name none.
    pub tried: Option<Arc<[Option<Arc<ComputedStyle>>]>>,
}

impl ComputedStyle {
    /// The anchor names it has (`anchor-name`).
    pub fn anchor_names(&self) -> &[AnchorName] {
        self.anchoring.as_deref().map_or(&[], |a| &a.names)
    }

    /// Its default anchor (`position-anchor`).
    pub fn position_anchor(&self) -> Option<AnchorName> {
        self.anchoring.as_deref().and_then(|a| a.default)
    }

    /// Whether where it goes is by its default anchor: it has a `position-area`, is `anchor-center`, or has an anchor
    /// function in its insets, margins or sizes.
    pub(crate) fn placed_by_anchor(&self) -> bool {
        let anchored = |l: Length| matches!(l, Length::Calc(c) if c.has_anchor());
        let auto = |v: &LengthAuto| matches!(*v, LengthAuto::Length(l) if anchored(l));
        let size = |v: Size| matches!(v, Size::Length(l) if anchored(l));
        let center = |a: Option<Aligned<ItemAlign>>| a.is_some_and(|a| a.keyword == ItemAlign::AnchorCenter);
        self.position_area().is_some()
            || center(self.justify_self)
            || center(self.align_self)
            || self.inset.iter().any(auto)
            || self.margin.iter().any(auto)
            || [
                self.width,
                self.height,
                self.min_width,
                self.min_height,
                self.max_width,
                self.max_height,
            ]
            .into_iter()
            .any(size)
    }

    /// The anchor names it scopes to its subtree (`anchor-scope`).
    pub fn anchor_scope(&self) -> &AnchorScope {
        static NONE: AnchorScope = AnchorScope::None;
        self.anchoring.as_deref().map_or(&NONE, |a| &a.scope)
    }

    /// Its `position-area`.
    pub fn position_area(&self) -> Option<PositionArea> {
        self.anchoring.as_deref().and_then(|a| a.area)
    }

    /// Its `position-try-fallbacks`.
    pub fn position_try_fallbacks(&self) -> &[TryOption] {
        self.anchoring.as_deref().map_or(&[], |a| &a.fallbacks)
    }

    /// Its `position-try-order`.
    pub fn position_try_order(&self) -> TryOrder {
        self.anchoring.as_deref().map_or(TryOrder::Normal, |a| a.try_order)
    }

    /// Its `position-visibility`.
    pub fn position_visibility(&self) -> PositionVisibility {
        self.anchoring
            .as_deref()
            .map_or_else(PositionVisibility::default, |a| a.visibility)
    }

    /// The style its fallback `i` makes of it with the `@position-try` rule that names: `None` when it names
    /// none, or one there isn't, and so keeps its own.
    pub fn tried_style(&self, i: usize) -> Option<&ComputedStyle> {
        self.anchoring.as_deref()?.tried.as_deref()?.get(i)?.as_deref()
    }

    pub(crate) fn set_anchoring(&mut self, change: impl FnOnce(&mut Anchoring)) {
        let mut a = self.anchoring.as_deref().cloned().unwrap_or_default();
        change(&mut a);
        self.anchoring = (a != Anchoring::default()).then(|| Arc::new(a));
    }

    /// Sets svg geometry property `g` (`None` is `auto`), dropping the group when all are initial again.
    pub fn set_geometry(&mut self, g: Geometry, v: Option<Length>) {
        self.set_shape(|s| s.set(g, v));
    }

    /// Sets `vector-effect`: whether the stroke doesn't scale.
    pub fn set_non_scaling_stroke(&mut self, on: bool) {
        self.set_shape(|s| s.non_scaling_stroke = on);
    }

    fn set_shape(&mut self, change: impl FnOnce(&mut SvgGeometry)) {
        let mut geometry = self.svg_geometry.as_deref().cloned().unwrap_or_default();
        change(&mut geometry);
        self.svg_geometry = (geometry != SvgGeometry::default()).then(|| Arc::new(geometry));
    }

    /// The svg geometry properties' values.
    pub fn geometry(&self) -> &SvgGeometry {
        static INITIAL: LazyLock<SvgGeometry> = LazyLock::new(SvgGeometry::default);
        self.svg_geometry.as_deref().unwrap_or(&INITIAL)
    }

    /// The foreground color of HTML text, independently of decorations and currentColor consumers.
    pub fn text_color(&self) -> Color {
        self.text_fill_color.resolve(self.color)
    }

    /// Every property at its initial value.
    pub fn initial() -> ComputedStyle {
        // Made once: its lists and names are shared, so every element's style starts without allocating.
        static INITIAL: LazyLock<ComputedStyle> = LazyLock::new(ComputedStyle::make_initial);
        INITIAL.clone()
    }

    fn make_initial() -> ComputedStyle {
        let zero = Length::ZERO;
        ComputedStyle {
            display: Display::Inline,
            position: Position::Static,
            z_index: None,
            inset: [LengthAuto::Auto; 4],
            width: Size::Auto,
            height: Size::Auto,
            min_width: Size::Auto,
            min_height: Size::Auto,
            max_width: Size::None,
            max_height: Size::None,
            aspect_ratio: None,
            box_sizing: BoxSizing::ContentBox,
            float: Float::None,
            clear: Clear::None,
            contain: Contain::default(),
            container: crate::style::container::Container::default(),
            cq: (-1.0, -1.0),
            overflow_x: Overflow::Visible,
            overflow_y: Overflow::Visible,
            text_overflow: TextOverflow::Clip,
            line_clamp: None,
            margin: [LengthAuto::Length(zero); 4],
            padding: [zero; 4],
            row_gap: zero,
            column_gap: None,
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::NoWrap,
            flex_line_count: 1,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            flex_basis: Size::Auto,
            order: 0,
            justify_content: None,
            align_content: None,
            align_items: None,
            align_self: None,
            justify_items: None,
            justify_self: None,
            grid_template_columns: Arc::from([]),
            grid_template_rows: Arc::from([]),
            grid_template_areas: None,
            grid_auto_columns: Arc::from([]),
            grid_auto_rows: Arc::from([]),
            grid_column: (GridLine::Auto, GridLine::Auto),
            grid_row: (GridLine::Auto, GridLine::Auto),
            grid_auto_flow: GridAutoFlow::Row,
            background_color: ColorValue::Color(Color::TRANSPARENT),
            background_image: None,
            background_position: None,
            background_size: None,
            background_repeat: None,
            background_layers: None,
            border_width: [Length::Px(3.0); 4],
            border_style: [BorderStyle::None; 4],
            border_color: [ColorValue::CurrentColor; 4],
            border_radius: [zero; 4],
            border_radius_down: None,
            corner_shape: None,
            box_shadow: Arc::from([]),
            outline_width: Length::Px(3.0),
            outline_style: BorderStyle::None,
            outline_color: ColorValue::CurrentColor,
            outline_offset: zero,
            opacity: 1.0,
            isolation: Isolation::Auto,
            mix_blend_mode: BlendMode::Normal,
            filter: Arc::from([]),
            backdrop_filter: Arc::from([]),
            effect: None,
            custom_layout: None,
            host_look: None,
            transform: Arc::from([]),
            individual_transforms: None,
            motion: None,
            anchoring: None,
            view_transition: None,
            scroll_snap: None,
            skipping: None,
            timelines: None,
            multicol: None,
            shape: None,
            transform_origin: (Length::Percent(50.0), Length::Percent(50.0)),
            perspective: None,
            perspective_origin: (Length::Percent(50.0), Length::Percent(50.0)),
            backface_visibility: BackfaceVisibility::Visible,
            transform_style: TransformStyle::Flat,
            clip_path: ClipPathValue::None,
            mask: MaskValue::None,
            mask_type: MaskType::Luminance,
            mask_layer: None,
            border_image: None,
            transitions: None,
            animations: None,
            animation_origin: None,
            important: crate::style::animation::Important::default(),
            color: Color::BLACK,
            color_set: false,
            text_fill_color: ColorValue::CurrentColor,
            text_fill_set: false,
            text_stroke_color: ColorValue::CurrentColor,
            text_stroke_set: false,
            text_stroke_width: 0.0,
            text_stroke_width_set: false,
            font_family: Arc::from([Arc::from("sans-serif")]),
            measured: None,
            font_size: 16.0,
            own: None,
            font_weight: 400,
            font_style: FontStyle::Normal,
            line_height: LineHeight::Normal,
            text_align: TextAlign::Start,
            direction: TextDirection::Ltr,
            writing_mode: WritingMode::HorizontalTb,
            text_orientation: TextOrientation::Mixed,
            text_combine: TextCombine::None,
            white_space: WhiteSpace::NORMAL,
            overflow_wrap: OverflowWrap::Normal,
            word_break: WordBreak::Normal,
            text_transform: TextTransform::None,
            font_feature_settings: None,
            font_kerning: FontKerning::Auto,
            font_variant_ligatures: FontVariantLigatures(0),
            font_variant_caps: FontVariantCaps(0),
            font_variant_position: FontVariantPosition(0),
            font_variant_east_asian: FontVariantEastAsian(0),
            font_variant_numeric: FontVariantNumeric(0),
            font_control: None,
            text_fit: TextFit::default(),
            text_shadow: Arc::from([]),
            text_shadow_set: false,
            letter_spacing: 0.0,
            vertical_align: VerticalAlign::Baseline,
            text_decoration_line: DecorationLines::default(),
            text_decoration_color: ColorValue::CurrentColor,
            text_decoration_style: DecorationStyle::Solid,
            text_decoration_thickness: DecorationThickness::Auto,
            decorations: Decorations::default(),
            text_decor: None,
            object_fit: ObjectFit::Fill,
            object_position: (Length::Percent(50.0), Length::Percent(50.0)),
            image_rendering: ImageRendering::Auto,
            image_orientation: ImageOrientation::FromImage,
            image_tint: None,
            visibility: Visibility::Visible,
            cursor: Arc::from("auto"),
            pointer_events: PointerEvents::Auto,
            navigation: None,
            navigation_inherit: 0,
            user_select: UserSelect::Text,
            ruby: Ruby::default(),
            table_style: None,
            math: Math::default(),
            spacing: None,
            text_box: TextBox::default(),
            touch_action: TouchAction::AUTO,
            scrollbar_width: ScrollbarWidth::Auto,
            scrollbar_gutter: ScrollbarGutter::Auto,
            resize: Resize::None,
            field_sizing: FieldSizing::Fixed,
            overlay: Overlay::NONE,
            overscroll: [OverscrollBehavior::Auto; 2],
            scrollbar_color: None,
            color_adjust: None,
            svg: Arc::new(SvgPaint::initial()),
            svg_geometry: None,
            custom: Arc::from([]),
            custom_base: None,
            content: Content::Normal,
            list_style_type: crate::style::lists::Type::default(),
            list_style_position: crate::style::lists::Position::Outside,
            list_style_image: None,
            marker_image: None,
            marker: None,
            quotes: crate::style::quotes::Quotes::Auto,
            counters: None,
            generated: None,
        }
    }

    /// A child's starting point: the inherited properties from `parent`, the rest initial.
    pub fn inherit(parent: &ComputedStyle) -> ComputedStyle {
        ComputedStyle {
            color: parent.color,
            text_fill_color: parent.text_fill_color,
            text_stroke_color: parent.text_stroke_color,
            text_stroke_width: parent.text_stroke_width,
            font_family: parent.font_family.clone(),
            measured: parent.measured.clone(),
            font_size: parent.font_size,
            own: None,
            font_weight: parent.font_weight,
            font_style: parent.font_style,
            line_height: parent.line_height,
            text_align: parent.text_align,
            direction: parent.direction,
            writing_mode: parent.writing_mode,
            text_orientation: parent.text_orientation,
            text_combine: parent.text_combine,
            white_space: parent.white_space,
            overflow_wrap: parent.overflow_wrap,
            word_break: parent.word_break,
            text_transform: parent.text_transform,
            font_feature_settings: parent.font_feature_settings.clone(),
            font_kerning: parent.font_kerning,
            font_variant_ligatures: parent.font_variant_ligatures,
            font_variant_caps: parent.font_variant_caps,
            font_variant_position: parent.font_variant_position,
            font_variant_east_asian: parent.font_variant_east_asian,
            font_variant_numeric: parent.font_variant_numeric,
            font_control: parent.font_control.clone(),
            text_fit: parent.text_fit,
            text_shadow: parent.text_shadow.clone(),
            letter_spacing: parent.letter_spacing,
            decorations: parent.decorations.clone(),
            text_decor: parent.text_decor.clone(),
            image_rendering: parent.image_rendering,
            image_orientation: parent.image_orientation,
            visibility: parent.visibility,
            cursor: parent.cursor.clone(),
            pointer_events: parent.pointer_events,
            user_select: parent.user_select,
            ruby: parent.ruby,
            table_style: table::inherited(&parent.table_style),
            math: parent.math.inherited(),
            spacing: parent.spacing.clone(),
            text_box: parent.text_box.inherited(),
            scrollbar_color: parent.scrollbar_color,
            color_adjust: parent.color_adjust.clone(),
            svg: parent.svg.clone(),
            custom: parent.custom.clone(),
            custom_base: None,
            quotes: parent.quotes.clone(),
            list_style_type: parent.list_style_type.clone(),
            list_style_position: parent.list_style_position,
            list_style_image: parent.list_style_image.clone(),
            cq: parent.cq,
            multicol: multicol::inherited(&parent.multicol),
            ..ComputedStyle::initial()
        }
    }

    /// Computes `overflow-x` and `overflow-y` together, as CSS has it: beside an axis that's `hidden` or scrolls,
    /// `visible` is `auto` and `clip` is `hidden`, so a list that scrolls down scrolls sideways too when a row is
    /// too wide.
    pub fn finish_overflow(&mut self) {
        // One inherited is held only if this box's own style scrolls it (see `hold_overflow`).
        for o in [&mut self.overflow_x, &mut self.overflow_y] {
            if *o == Overflow::Held {
                *o = Overflow::Hidden;
            }
        }
        let contains = |o: Overflow| !matches!(o, Overflow::Visible | Overflow::Clip);
        let beside = |o: Overflow| match o {
            Overflow::Visible => Overflow::Auto,
            Overflow::Clip => Overflow::Hidden,
            o => o,
        };
        if contains(self.overflow_x) || contains(self.overflow_y) {
            (self.overflow_x, self.overflow_y) = (beside(self.overflow_x), beside(self.overflow_y));
        }
    }

    /// Makes the axes that are `hidden` scroll for the box's style alone, when that asks for it: by its scroll snap or
    /// marker group, or by its scroll `buttons`. In a browser every `overflow: hidden` box can be scrolled so; here one
    /// that isn't costs only its clip.
    pub(crate) fn hold_overflow(&mut self, buttons: bool) {
        let snap = self.snap();
        if !buttons && snap.markers == MarkerGroup::None && snap.axis == SnapAxis::None {
            return;
        }
        for o in [&mut self.overflow_x, &mut self.overflow_y] {
            if *o == Overflow::Hidden {
                *o = Overflow::Held;
            }
        }
    }

    /// Whether the box clips what overflows its padding box: overflow other than visible, or paint containment (which
    /// `content-visibility` brings).
    pub fn clips(&self) -> bool {
        let [x, y] = self.clip_axes();
        x || y
    }

    /// Whether the box clips what overflows its padding box across, and down: `overflow: clip` can cut one way
    /// alone.
    pub fn clip_axes(&self) -> [bool; 2] {
        let contained = self.contain.paint || self.content_visibility() != ContentVisibility::Visible;
        [self.overflow_x, self.overflow_y].map(|o| o != Overflow::Visible || contained)
    }

    /// The used border width of a side: zero when its style is `none`.
    pub fn border_px(&self, side: usize, ctx: &LengthCtx) -> f32 {
        if self.border_style[side] == BorderStyle::None {
            0.0
        } else {
            self.border_width[side].to_px(ctx).unwrap_or(0.0).max(0.0)
        }
    }

    /// The line height in pixels, as `lh` has it: [`NORMAL_LINE_HEIGHT`] for `normal`, which style doesn't
    /// know the font's own of.
    #[inline]
    pub fn lh(&self) -> f32 {
        self.line_height_px(NORMAL_LINE_HEIGHT)
    }

    /// The line height in pixels, given the font's own line height (in em) for `normal`.
    pub fn line_height_px(&self, font_line_height_em: f32) -> f32 {
        self.line_height_at(font_line_height_em, self.font_size)
    }

    /// [`ComputedStyle::line_height_px`] for text drawn at `size` pixels, which `font-size-adjust` makes other than
    /// its `font_size`: `normal` is of the size drawn, and a number still of the font size.
    pub fn line_height_at(&self, font_line_height_em: f32, size: f32) -> f32 {
        match self.line_height {
            LineHeight::Normal => font_line_height_em * size,
            LineHeight::Number(n) => n * self.font_size,
            LineHeight::Px(px) => px,
        }
    }

    /// Corner `k`'s radii, across and down (from the top left, clockwise).
    pub fn corner(&self, k: usize) -> [Length; 2] {
        let across = self.border_radius[k];
        [across, self.border_radius_down.as_ref().map_or(across, |d| d[k])]
    }

    /// Sets corner `k`'s radii, across and down.
    pub fn set_corner(&mut self, k: usize, [across, down]: [Length; 2]) {
        if self.border_radius_down.is_some() || across != down {
            let mut all = self
                .border_radius_down
                .as_deref()
                .copied()
                .unwrap_or(self.border_radius);
            all[k] = down;
            self.border_radius[k] = across;
            self.border_radius_down = (all != self.border_radius).then(|| Arc::new(all));
        } else {
            self.border_radius[k] = across;
        }
    }

    /// The corners' shapes, clockwise from the top left.
    #[inline]
    pub fn corner_shapes(&self) -> CornerShapes {
        self.corner_shape.as_deref().copied().unwrap_or_default()
    }

    /// Sets corner `k`'s shape.
    pub fn set_corner_shape(&mut self, k: usize, shape: CornerShape) {
        let mut all = self.corner_shapes();
        if all[k] != shape {
            all[k] = shape;
            self.corner_shape = all.iter().any(|s| !s.is_round()).then(|| Arc::new(all));
        }
    }

    /// The corners' radii of a box `w` by `h`, as given: before those that overlap are reduced ([`corner::fit`]).
    #[inline]
    pub fn corners(&self, (w, h): (f32, f32), ctx: &LengthCtx) -> Corners<f32> {
        std::array::from_fn(|k| match (self.border_radius[k], &self.border_radius_down) {
            (Length::Px(v), None) => v.max(0.0),
            _ => {
                let [x, y] = self.corner(k);
                corner::animated([x.resolve(w, ctx), y.resolve(h, ctx)])
            }
        })
    }

    /// The relative-length context of this element.
    pub fn length_ctx(&self, root: Root, viewport: (f32, f32)) -> LengthCtx {
        LengthCtx {
            font_size: self.font_size,
            line_height: self.lh(),
            root_font_size: root.font_size,
            root_line_height: root.line_height,
            viewport,
            container: (
                if self.cq.0 < 0.0 { viewport.0 } else { self.cq.0 },
                if self.cq.1 < 0.0 { viewport.1 } else { self.cq.1 },
            ),
            units: self.font_units(),
            root_units: root.units,
        }
    }

    /// What `ex`, `ch`, `cap` and `ic` are of this element's font, in em.
    #[inline]
    pub fn font_units(&self) -> FontUnits {
        self.measured.as_deref().copied().unwrap_or(FontUnits::DEFAULT)
    }

    pub fn custom_property(&self, name: &str) -> Option<&str> {
        self.custom.iter().rev().find(|(n, _)| &**n == name).map(|(_, v)| &**v)
    }
}

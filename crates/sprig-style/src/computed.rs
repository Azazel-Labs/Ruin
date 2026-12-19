//! Computed styles: one compact struct per element, every property a typed field.

mod blend;
mod font_features;
mod snap;
mod svg;
mod user_select;
mod writing;
pub use blend::BlendMode;
pub use font_features::*;
pub use snap::{ScrollSnap, SnapAlign, SnapAxis};
pub use svg::{
    BasicShape, ClipPathValue, DominantBaseline, FillRule, Geometry, LineCap, LineJoin, MaskType, MaskValue,
    PaintLayer, PaintOrder, ShapeRadius, SvgFill, SvgGeometry, SvgPaint, TextAnchor,
};
pub use user_select::UserSelect;
pub use writing::{TextCombine, TextOrientation, WritingMode};

use crate::anchor::{AnchorName, AnchorScope, PositionArea, PositionVisibility, TryOption, TryOrder};
use std::sync::{Arc, LazyLock};

use crate::values::{
    BgImage, BgRepeat, BgSize, Color, ColorValue, FilterFn, GridAreas, GridLine, Length, LengthAuto, LengthCtx, Root,
    Shadow, Size, Track, TrackSize, TransformFn,
};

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
}

impl Display {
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
            Display::InlineBlock | Display::InlineFlex | Display::InlineGrid | Display::InlineListItemFlowRoot
        )
    }

    /// How it lays out its children: an inline box as the block it is inside (`inline-flex` as `flex`), anything
    /// else as itself.
    pub fn inner(self) -> Display {
        match self {
            Display::InlineBlock => Display::FlowRoot,
            Display::InlineFlex => Display::Flex,
            Display::InlineGrid => Display::Grid,
            Display::ListItem => Display::Block,
            Display::ListItemFlowRoot | Display::InlineListItemFlowRoot => Display::FlowRoot,
            Display::InlineListItem => Display::Inline,
            d => d,
        }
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
    Hidden,
    Scroll,
    Auto,
}

impl Overflow {
    /// Whether the axis scrolls: `scroll` or `auto`.
    pub fn scrolls(self) -> bool {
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
}

/// `direction`: which way inline content runs, and so where a line's start is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

/// The lines `text-decoration-line` draws through text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecorationLines {
    pub underline: bool,
    pub overline: bool,
    pub line_through: bool,
}

/// `text-decoration-style`: how a decoration line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecorationStyle {
    #[default]
    Solid,
    /// Two lines, each as thick as a solid one, a line's thickness apart.
    Double,
    /// Square dots as wide as the line is thick, a dot apart.
    Dotted,
    /// Dashes three times as long as the line is thick, as far apart.
    Dashed,
    Wavy,
}

/// The specified/computed thickness. Relative lengths compute before propagation; percentages remain relative
/// for explicit inheritance and resolve against the font size of the element originating a decoration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DecorationThickness {
    #[default]
    Auto,
    FromFont,
    Length(Length),
}

/// Font selection for `from-font`, captured from the decorating element rather than a descendant glyph.
#[derive(Clone, Debug, PartialEq)]
pub struct DecorationFont {
    pub family: Arc<[Arc<str>]>,
    pub weight: u16,
    pub italic: bool,
    pub size: f32,
}

/// One decoration line, shared by the element that declared it and its decorated descendants.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoration {
    pub color: Color,
    pub style: DecorationStyle,
    /// Explicit used thickness in CSS pixels; `None` uses font metrics.
    pub thickness: Option<f32>,
    /// Only `from-font` captures a particular decorating font. Auto keeps the run-based metric choice.
    pub font: Option<DecorationFont>,
}

/// The decoration lines drawn through an element's text: its own and those its ancestors propagate to it, each
/// in the color and style of the element that declared it (the innermost, when two declare the same line).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decorations {
    pub underline: Option<Arc<Decoration>>,
    pub overline: Option<Arc<Decoration>>,
    pub line_through: Option<Arc<Decoration>>,
}

impl Decorations {
    pub fn is_none(&self) -> bool {
        self.underline.is_none() && self.overline.is_none() && self.line_through.is_none()
    }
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
    Quote(crate::quotes::Quote),
    Counter(crate::counters::Reference),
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

/// Generated `::before`, `::after` and `::marker` styles. A before/after list item holds its own
/// marker here too. Kept in the originating style so that restyling it updates all generated boxes.
#[derive(Clone, Debug, PartialEq)]
pub struct Generated {
    pub before: Option<ComputedStyle>,
    pub after: Option<ComputedStyle>,
    pub marker: Option<ComputedStyle>,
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
    /// height: Sprig's own `box`, not CSS's.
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
}

impl TextTransform {
    /// Pushes `c`, which isn't whitespace, to `out` in this case. `in_word` says whether a letter or digit came
    /// since the last whitespace, which `Capitalize` needs; it's updated, and whitespace should clear it.
    pub fn push(self, c: char, in_word: &mut bool, out: &mut String) {
        let first = !*in_word;
        *in_word |= c.is_alphanumeric();
        match self {
            TextTransform::None => out.push(c),
            TextTransform::Uppercase => out.extend(c.to_uppercase()),
            TextTransform::Lowercase => out.extend(c.to_lowercase()),
            TextTransform::Capitalize if first && c.is_alphabetic() => out.extend(c.to_uppercase()),
            TextTransform::Capitalize => out.push(c),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhiteSpace {
    Normal,
    NoWrap,
    Pre,
    PreWrap,
    PreLine,
    BreakSpaces,
}

/// Where a word too wide for its line may break (CSS `overflow-wrap`): only between words (`Normal`), anywhere in it
/// when it overflows (`BreakWord`), or that too and its clusters count for min-content sizing (`Anywhere`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverflowWrap {
    Normal,
    BreakWord,
    Anywhere,
}

/// Where words break (CSS `word-break`): between them (`Normal`), at any cluster to fill each line (`BreakAll`), or
/// as `overflow-wrap: anywhere` has it (`BreakWord`). `keep-all` reads as `Normal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordBreak {
    Normal,
    BreakAll,
    BreakWord,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEvents {
    Auto,
    None,
}

/// `object-fit`: how an image fills its element's content box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectFit {
    /// Stretched to the box.
    #[default]
    Fill,
    /// As big as fits whole, keeping its shape.
    Contain,
    /// As small as covers the box, keeping its shape; what's past the box is cut.
    Cover,
    /// At its own size.
    None,
    /// At its own size, or as `contain` when that's smaller.
    ScaleDown,
}

/// `image-rendering`: how an image drawn bigger than it is fills the pixels between its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageRendering {
    /// Blended between its pixels.
    #[default]
    Auto,
    /// Each pixel a square of its color (`pixelated`, or `crisp-edges`): for pixel art. Drawn smaller, it's
    /// blended as `auto` is.
    Pixelated,
}

/// `image-orientation` (inherited): whether an image is shown turned upright by the orientation its file records
/// (EXIF's), or as the file stores its pixels. It applies to every image an element shows: its `img`, its
/// background and border images and its list marker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageOrientation {
    /// Turned upright (`from-image`): the image's natural size is the turned one.
    #[default]
    FromImage,
    /// As stored (`none`).
    None,
}

/// `isolation`: whether an element with `opacity` below 1 draws into a layer of its own, composited at its opacity
/// (`isolate`, as a browser always does), or multiplies the alpha of everything it draws by its opacity (`auto`,
/// Sprig's default: no offscreen pass, but overlapping parts show through each other).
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
/// host; `contain` and `none` keep it, so nothing behind moves. Sprig draws no bounce or glow at an edge, so the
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
    pub container: crate::container::Container,
    /// The size container units (`cqw`, `cqh` and so on) are of: the content box of the nearest query container
    /// on each axis, from the last layout, or a negative size for an axis with none, where they're the
    /// viewport's.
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
    pub column_gap: Length,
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
    pub border_width: Sides<Length>,
    pub border_style: Sides<BorderStyle>,
    pub border_color: Sides<ColorValue>,
    pub border_radius: Corners<Length>,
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
    /// Empty for `none`.
    pub transform: Arc<[TransformFn]>,
    /// `translate`, `rotate` and `scale`; `None` when all three are `none`. See [`ComputedStyle::transforms`].
    pub individual_transforms: Option<Arc<IndividualTransforms>>,
    /// CSS Anchor Positioning's properties; `None` when all are initial. See [`Anchoring`].
    pub anchoring: Option<Arc<Anchoring>>,
    /// CSS Scroll Snap's properties; `None` when all are initial. See [`ComputedStyle::snap`].
    pub scroll_snap: Option<Arc<ScrollSnap>>,
    pub transform_origin: (Length, Length),
    /// `perspective`: how far in front of the box the eye its transformed children are seen from is; `None` for
    /// `none`. No percentages.
    pub perspective: Option<Length>,
    /// `perspective-origin`: where, over its border box, that eye is.
    pub perspective_origin: (Length, Length),
    pub backface_visibility: BackfaceVisibility,
    pub transform_style: TransformStyle,
    pub clip_path: ClipPathValue,
    pub mask: MaskValue,
    pub mask_type: MaskType,
    /// `border-image-*`; `None` while they're all initial (none is drawn).
    pub border_image: Option<Arc<crate::border_image::BorderImage>>,
    /// `transition-*`; `None` while they're all initial (nothing transitions).
    pub transitions: Option<Arc<crate::transition::Transitions>>,
    /// `animation-*`; `None` while they're all initial (nothing plays).
    pub animations: Option<Arc<crate::animation::Animations>>,
    /// Lower-origin declarations for animation keyframes that use `revert`. Kept only on animated styles;
    /// computed lengths must still use this element's final font and viewport, so these remain declarations.
    pub animation_origin: Option<Arc<[crate::props::Decl]>>,
    /// Important longhands that animations cannot override. Not inherited; transitions still run.
    pub important: crate::animation::Important,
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
    /// Pixels.
    pub font_size: f32,
    /// While a transition or animation of `font-size` gives the element a size of the time (in `font_size`):
    /// what it has without one, which a transition heads for (not inherited).
    pub font_size_base: Option<f32>,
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
    pub font_variant_alternates: FontVariantAlternates,
    pub font_variant_numeric: FontVariantNumeric,
    /// `text-fit` (inherited): how the lines of the blocks it applies to are scaled to their width.
    pub text_fit: TextFit,
    /// Shadows under the text, the first on top, their lengths in pixels (inherited as computed).
    pub text_shadow: Arc<[Shadow]>,
    /// Whether this element sets its own shadow rather than inheriting a live ancestor track.
    pub text_shadow_set: bool,
    /// `letter-spacing` in pixels, added after each character; `normal` is 0.
    pub letter_spacing: f32,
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
    pub navigation: crate::navigation::Navigation,
    /// Explicit inherit for the otherwise non-inherited directional routes, up/right/down/left.
    pub navigation_inherit: u8,
    pub user_select: UserSelect,
    /// The element's own `touch-action` (not inherited).
    pub touch_action: TouchAction,
    /// The element's own `scrollbar-width` (not inherited).
    pub scrollbar_width: ScrollbarWidth,
    /// `overscroll-behavior-x` and `-y` (not inherited; `-inline` and `-block` are whichever the writing mode makes
    /// its inline and block axes).
    pub overscroll: [OverscrollBehavior; 2],
    /// `scrollbar-color`: its scrollbars' thumb and track colors, or `None` (`auto`) for Sprig's own.
    pub scrollbar_color: Option<(ColorValue, ColorValue)>,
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
    pub list_style_type: crate::lists::Type,
    pub list_style_position: crate::lists::Position,
    pub list_style_image: Option<Arc<BgImage>>,
    /// Image candidate for a normal-content marker, resolved against loaded resources.
    pub marker_image: Option<Arc<BgImage>>,
    /// Internal generated-box role; never inherited from a marker into its text.
    pub marker: Option<crate::lists::Position>,
    /// The inherited quotation-mark system.
    pub quotes: crate::quotes::Quotes,
    /// Non-inherited counter operations; absent on ordinary elements.
    pub counters: Option<Arc<crate::counters::Operations>>,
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
    /// `auto` and `normal`: Sprig has no implicit anchors).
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

/// `translate`, `rotate` and `scale`, each as the transform functions it stands for (empty for `none`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndividualTransforms {
    pub translate: Arc<[TransformFn]>,
    pub rotate: Arc<[TransformFn]>,
    pub scale: Arc<[TransformFn]>,
}

impl ComputedStyle {
    /// Whether the box is transformed: by `transform`, or by `translate`, `rotate` or `scale`.
    pub fn has_transform(&self) -> bool {
        !self.transform.is_empty() || self.individual_transforms.is_some()
    }

    /// The box's whole transform: `translate`, then `rotate`, then `scale`, then `transform`'s functions, as CSS
    /// composes them. Borrowed unless one of the first three is set.
    pub fn transforms(&self) -> std::borrow::Cow<'_, [TransformFn]> {
        match &self.individual_transforms {
            None => std::borrow::Cow::Borrowed(&self.transform),
            Some(i) => std::borrow::Cow::Owned(
                i.translate
                    .iter()
                    .chain(i.rotate.iter())
                    .chain(i.scale.iter())
                    .chain(self.transform.iter())
                    .cloned()
                    .collect(),
            ),
        }
    }

    /// Sets one of `translate`, `rotate` and `scale` (by `part`), dropping the three when all are `none`.
    /// The anchor names it has (`anchor-name`).
    pub fn anchor_names(&self) -> &[AnchorName] {
        self.anchoring.as_deref().map_or(&[], |a| &a.names)
    }

    /// Its default anchor (`position-anchor`).
    pub fn position_anchor(&self) -> Option<AnchorName> {
        self.anchoring.as_deref().and_then(|a| a.default)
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

    /// The scroll snap properties' values.
    pub fn snap(&self) -> &ScrollSnap {
        static INITIAL: LazyLock<ScrollSnap> = LazyLock::new(ScrollSnap::default);
        self.scroll_snap.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_snap(&mut self, change: impl FnOnce(&mut ScrollSnap)) {
        let mut s = self.scroll_snap.as_deref().cloned().unwrap_or_default();
        change(&mut s);
        self.scroll_snap = (s != ScrollSnap::default()).then(|| Arc::new(s));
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

    pub(crate) fn set_individual_transform(
        &mut self,
        part: fn(&mut IndividualTransforms) -> &mut Arc<[TransformFn]>,
        value: Arc<[TransformFn]>,
    ) {
        let mut parts = self.individual_transforms.as_deref().cloned().unwrap_or_default();
        *part(&mut parts) = value;
        self.individual_transforms = (parts != IndividualTransforms::default()).then(|| Arc::new(parts));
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
            container: crate::container::Container::default(),
            cq: (-1.0, -1.0),
            overflow_x: Overflow::Visible,
            overflow_y: Overflow::Visible,
            text_overflow: TextOverflow::Clip,
            line_clamp: None,
            margin: [LengthAuto::Length(zero); 4],
            padding: [zero; 4],
            row_gap: zero,
            column_gap: zero,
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
            border_width: [Length::Px(3.0); 4],
            border_style: [BorderStyle::None; 4],
            border_color: [ColorValue::CurrentColor; 4],
            border_radius: [zero; 4],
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
            transform: Arc::from([]),
            individual_transforms: None,
            anchoring: None,
            scroll_snap: None,
            transform_origin: (Length::Percent(50.0), Length::Percent(50.0)),
            perspective: None,
            perspective_origin: (Length::Percent(50.0), Length::Percent(50.0)),
            backface_visibility: BackfaceVisibility::Visible,
            transform_style: TransformStyle::Flat,
            clip_path: ClipPathValue::None,
            mask: MaskValue::None,
            mask_type: MaskType::Luminance,
            border_image: None,
            transitions: None,
            animations: None,
            animation_origin: None,
            important: crate::animation::Important::default(),
            color: Color::BLACK,
            color_set: false,
            text_fill_color: ColorValue::CurrentColor,
            text_fill_set: false,
            text_stroke_color: ColorValue::CurrentColor,
            text_stroke_set: false,
            text_stroke_width: 0.0,
            text_stroke_width_set: false,
            font_family: Arc::from([Arc::from("sans-serif")]),
            font_size: 16.0,
            font_size_base: None,
            font_weight: 400,
            font_style: FontStyle::Normal,
            line_height: LineHeight::Normal,
            text_align: TextAlign::Start,
            direction: TextDirection::Ltr,
            writing_mode: WritingMode::HorizontalTb,
            text_orientation: TextOrientation::Mixed,
            text_combine: TextCombine::None,
            white_space: WhiteSpace::Normal,
            overflow_wrap: OverflowWrap::Normal,
            word_break: WordBreak::Normal,
            text_transform: TextTransform::None,
            font_feature_settings: None,
            font_kerning: FontKerning::Auto,
            font_variant_ligatures: FontVariantLigatures(0),
            font_variant_caps: FontVariantCaps(0),
            font_variant_position: FontVariantPosition(0),
            font_variant_east_asian: FontVariantEastAsian(0),
            font_variant_alternates: FontVariantAlternates(0),
            font_variant_numeric: FontVariantNumeric(0),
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
            touch_action: TouchAction::AUTO,
            scrollbar_width: ScrollbarWidth::Auto,
            overscroll: [OverscrollBehavior::Auto; 2],
            scrollbar_color: None,
            svg: Arc::new(SvgPaint::initial()),
            svg_geometry: None,
            custom: Arc::from([]),
            custom_base: None,
            content: Content::Normal,
            list_style_type: crate::lists::Type::default(),
            list_style_position: crate::lists::Position::Outside,
            list_style_image: None,
            marker_image: None,
            marker: None,
            quotes: crate::quotes::Quotes::Auto,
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
            font_size: parent.font_size,
            font_size_base: None,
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
            font_variant_alternates: parent.font_variant_alternates,
            font_variant_numeric: parent.font_variant_numeric,
            text_fit: parent.text_fit,
            text_shadow: parent.text_shadow.clone(),
            letter_spacing: parent.letter_spacing,
            decorations: parent.decorations.clone(),
            image_rendering: parent.image_rendering,
            image_orientation: parent.image_orientation,
            visibility: parent.visibility,
            cursor: parent.cursor.clone(),
            pointer_events: parent.pointer_events,
            user_select: parent.user_select,
            scrollbar_color: parent.scrollbar_color,
            svg: parent.svg.clone(),
            custom: parent.custom.clone(),
            custom_base: None,
            quotes: parent.quotes.clone(),
            list_style_type: parent.list_style_type.clone(),
            list_style_position: parent.list_style_position,
            list_style_image: parent.list_style_image.clone(),
            cq: parent.cq,
            ..ComputedStyle::initial()
        }
    }

    /// Adds the element's own decoration lines, in its `text-decoration-color`, to those it inherited, once its
    /// declarations are applied. An absolutely positioned box's text isn't decorated by its ancestors' lines, as
    /// in CSS: they reach only in-flow descendants.
    pub fn finish_decorations(&mut self, root: Root, viewport: (f32, f32)) {
        if self.position.out_of_flow() {
            self.decorations = Decorations::default();
        }
        let lines = self.text_decoration_line;
        if lines == DecorationLines::default() {
            return;
        }
        let color = self.text_decoration_color.resolve(self.color);
        let style = self.text_decoration_style;
        let (thickness, font) = match self.text_decoration_thickness {
            DecorationThickness::Auto => (None, None),
            DecorationThickness::FromFont => (
                None,
                Some(DecorationFont {
                    family: self.font_family.clone(),
                    weight: self.font_weight,
                    italic: self.font_style != FontStyle::Normal,
                    size: self.font_size,
                }),
            ),
            DecorationThickness::Length(length) => (
                Some(length.resolve(self.font_size, &self.length_ctx(root, viewport))),
                None,
            ),
        };
        let decoration = Arc::new(Decoration {
            color,
            style,
            thickness,
            font,
        });
        let d = &mut self.decorations;
        for (on, slot) in [
            (lines.underline, &mut d.underline),
            (lines.overline, &mut d.overline),
            (lines.line_through, &mut d.line_through),
        ] {
            if on {
                *slot = Some(decoration.clone());
            }
        }
    }

    /// Computes `overflow-x` and `overflow-y` together: one that's `visible` is `auto` when the other scrolls, as CSS
    /// has it, so a list that scrolls down scrolls sideways too when a row is too wide. (Beside `hidden` it
    /// stays `visible`, which clips all the same, since `clip` is taken as `hidden`.)
    pub fn finish_overflow(&mut self) {
        match (self.overflow_x, self.overflow_y) {
            (Overflow::Visible, o) if o.scrolls() => self.overflow_x = Overflow::Auto,
            (o, Overflow::Visible) if o.scrolls() => self.overflow_y = Overflow::Auto,
            _ => {}
        }
    }

    /// Whether the box clips what overflows its padding box: its overflow isn't visible, or it has paint
    /// containment.
    pub fn clips(&self) -> bool {
        self.overflow_x != Overflow::Visible || self.overflow_y != Overflow::Visible || self.contain.paint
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
        match self.line_height {
            LineHeight::Normal => font_line_height_em * self.font_size,
            LineHeight::Number(n) => n * self.font_size,
            LineHeight::Px(px) => px,
        }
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
        }
    }

    pub fn custom_property(&self, name: &str) -> Option<&str> {
        self.custom.iter().rev().find(|(n, _)| &**n == name).map(|(_, v)| &**v)
    }
}

/// Whether a box with this style is a stacking context for paint alone, its z-index aside: what it draws is
/// drawn through something it pushes first (a layer, a clip path, a mask, an effect), so a descendant's
/// `z-index` can't lift it out. Layout keeps descendants under such a box (see `sprig-layout`'s paint order).
/// A box that animates is counted, as it may fade or move while its style stays as it is.
pub fn stacks(s: &ComputedStyle) -> bool {
    s.opacity < 1.0
        || s.isolation == Isolation::Isolate
        || s.mix_blend_mode != BlendMode::Normal
        || !s.filter.is_empty()
        || !s.backdrop_filter.is_empty()
        || s.has_transform()
        || s.perspective.is_some()
        || s.transform_style == TransformStyle::Preserve3d
        || s.effect.is_some()
        || s.clip_path != ClipPathValue::None
        || !matches!(s.mask, MaskValue::None)
        || s.animations.is_some()
}

/// Whether a style change can move or resize anything, as opposed to only changing pixels: a box's geometry,
/// how its children flow, or how its text shapes. A change that doesn't can skip layout.
pub fn affects_layout(a: &ComputedStyle, b: &ComputedStyle) -> bool {
    let borders = |s: &ComputedStyle| s.border_style.map(|b| b != BorderStyle::None);
    a.display != b.display
        || a.marker != b.marker
        || a.list_style_type != b.list_style_type
        || a.list_style_position != b.list_style_position
        || a.list_style_image != b.list_style_image
        || a.marker_image != b.marker_image
        || a.position != b.position
        || a.z_index != b.z_index
        || stacks(a) != stacks(b)
        || (a.has_transform() != b.has_transform())
        || (a.effect.is_some() != b.effect.is_some())
        || a.inset != b.inset
        || a.anchoring != b.anchoring
        || a.width != b.width
        || a.height != b.height
        || a.min_width != b.min_width
        || a.min_height != b.min_height
        || a.max_width != b.max_width
        || a.max_height != b.max_height
        || a.aspect_ratio != b.aspect_ratio
        || a.box_sizing != b.box_sizing
        || a.float != b.float
        || a.clear != b.clear
        || a.contain != b.contain
        || a.container != b.container
        || a.cq != b.cq
        || a.overflow_x != b.overflow_x
        || a.text_overflow != b.text_overflow
        || a.line_clamp != b.line_clamp
        || a.overflow_y != b.overflow_y
        || a.margin != b.margin
        || a.padding != b.padding
        || a.row_gap != b.row_gap
        || a.column_gap != b.column_gap
        || a.flex_direction != b.flex_direction
        || a.flex_wrap != b.flex_wrap
        || a.flex_line_count != b.flex_line_count
        || a.flex_grow != b.flex_grow
        || a.flex_shrink != b.flex_shrink
        || a.flex_basis != b.flex_basis
        || a.order != b.order
        || a.justify_content != b.justify_content
        || a.align_content != b.align_content
        || a.align_items != b.align_items
        || a.align_self != b.align_self
        || a.justify_items != b.justify_items
        || a.justify_self != b.justify_self
        || a.grid_template_columns != b.grid_template_columns
        || a.grid_template_rows != b.grid_template_rows
        || a.grid_template_areas != b.grid_template_areas
        || a.grid_auto_columns != b.grid_auto_columns
        || a.grid_auto_rows != b.grid_auto_rows
        || a.grid_column != b.grid_column
        || a.grid_row != b.grid_row
        || a.grid_auto_flow != b.grid_auto_flow
        || a.border_width != b.border_width
        || borders(a) != borders(b)
        || a.font_family != b.font_family
        || a.font_size != b.font_size
        || a.font_weight != b.font_weight
        || a.font_style != b.font_style
        || a.line_height != b.line_height
        || a.text_align != b.text_align
        || a.direction != b.direction
        || a.white_space != b.white_space
        || a.overflow_wrap != b.overflow_wrap
        || a.word_break != b.word_break
        || a.text_transform != b.text_transform
        || a.font_feature_settings != b.font_feature_settings
        || a.font_kerning != b.font_kerning
        || a.font_variant_ligatures != b.font_variant_ligatures
        || a.font_variant_caps != b.font_variant_caps
        || a.font_variant_position != b.font_variant_position
        || a.font_variant_east_asian != b.font_variant_east_asian
        || a.font_variant_alternates != b.font_variant_alternates
        || a.font_variant_numeric != b.font_variant_numeric
        || a.text_fit != b.text_fit
        || a.letter_spacing != b.letter_spacing
        || a.vertical_align != b.vertical_align
        || a.image_orientation != b.image_orientation
        || a.content != b.content
        || a.quotes != b.quotes
        || a.counters != b.counters
        || a.generated != b.generated
}

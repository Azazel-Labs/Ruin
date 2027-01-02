//! Declarations: a parsed property value, and why one failed to parse.

use super::*;

/// Why a declaration wasn't used.
#[derive(Clone, Debug, PartialEq)]
pub enum DeclError {
    Unknown {
        suggestion: Option<&'static str>,
    },
    Unsupported {
        reason: &'static str,
    },
    Planned {
        milestone: &'static str,
    },
    /// The value didn't parse; the property's syntax says what would.
    Invalid {
        syntax: &'static str,
    },
    /// A value Ruin understands but leaves out, with a reason.
    UnsupportedValue {
        reason: &'static str,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FontSizeValue {
    Length(Length),
    Px(f32),
    Smaller,
    Larger,
    /// `math`: by the element's `math-depth`.
    Math,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FontWeightValue {
    Absolute(u16),
    Bolder,
    Lighter,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeightValue {
    Normal,
    Number(f32),
    Length(Length),
}

/// One longhand declaration, parsed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Decl {
    /// A CSS-wide keyword, with shorthands expanded to supported longhand names.
    Wide(&'static str, CssWide),
    /// A flow-relative property (named first), as its physical declaration in a horizontal left-to-right box:
    /// mapped to the sides and axes of the box it applies to by its `writing-mode` and `direction`.
    Logical(&'static str, Box<Decl>),
    /// Explicit OpenType settings; `None` leaves feature selection to the other font properties.
    /// A longhand for how a font's face is picked and drawn, past its weight and style.
    FontDetail(FontDetailDecl),
    FontFeatureSettings(FontFeatureSettings),
    FontLanguageOverride(Option<[u8; 4]>),
    FontKerning(FontKerning),
    FontVariantLigatures(FontVariantLigatures),
    FontVariantCaps(FontVariantCaps),
    FontVariantPosition(FontVariantPosition),
    FontVariantEastAsian(FontVariantEastAsian),
    /// The keyword, and the names in its functions.
    FontVariantAlternates(FontVariantAlternates, AlternateNames),
    FontVariantNumeric(FontVariantNumeric),
    /// `translate`, `rotate` and `scale`, as the transform functions each stands for (empty for `none`).
    Translate(Arc<[TransformFn]>),
    Rotate(Arc<[TransformFn]>),
    Scale(Arc<[TransformFn]>),
    Display(Display),
    /// `display: -ruin-layout(<name>)`: [`Display::Layout`], with the layout's name.
    DisplayLayout(Arc<str>),
    /// `appearance`: the look in its `host(<name>)`, `None` for `auto`.
    Appearance(Option<Arc<str>>),
    /// `-ruin-host-bend`, `None` for `auto`.
    HostBend(Option<crate::style::Bend>),
    Position(Position),
    /// `z-index`: `None` is `auto`.
    ZIndex(Option<i32>),
    Inset(usize, LengthAuto),
    Width(Size),
    Height(Size),
    MinWidth(Size),
    MinHeight(Size),
    MaxWidth(Size),
    MaxHeight(Size),
    AspectRatio(Option<f32>),
    /// `aspect-ratio: auto <ratio>`.
    AutoAspectRatio(f32),
    BoxSizing(BoxSizing),
    Float(Float),
    Clear(Clear),
    Contain(Contain),
    /// The axes it answers size queries of, and whether it answers scroll-state queries.
    ContainerType(crate::style::container::ContainerKind, bool),
    ContainerName(crate::style::container::Names),
    ViewTransitionName(crate::style::view_transition::ViewName),
    ViewTransitionClass(Arc<[Arc<str>]>),
    OverflowX(Overflow),
    OverflowY(Overflow),
    Margin(usize, LengthAuto),
    Padding(usize, Length),
    /// `None` for `normal`.
    RowGap(Option<Length>),
    /// `None` is `normal`.
    ColumnGap(Option<Length>),
    FlexDirection(FlexDirection),
    FlexWrap(FlexWrap),
    FlexLineCount(u16),
    FlexGrow(f32),
    FlexShrink(f32),
    FlexBasis(Size),
    Order(i32),
    JustifyContent(Option<Aligned<ContentAlign>>),
    AlignContent(Option<Aligned<ContentAlign>>),
    AlignItems(Option<Aligned<ItemAlign>>),
    AlignSelf(Option<Aligned<ItemAlign>>),
    JustifyItems(Option<Aligned<ItemAlign>>),
    JustifySelf(Option<Aligned<ItemAlign>>),
    GridTemplateColumns(Arc<[Track]>),
    GridTemplateRows(Arc<[Track]>),
    GridTemplateAreas(Option<Arc<GridAreas>>),
    GridAutoColumns(Arc<[TrackSize]>),
    GridAutoRows(Arc<[TrackSize]>),
    GridColumnStart(GridLine),
    GridColumnEnd(GridLine),
    GridRowStart(GridLine),
    GridRowEnd(GridLine),
    GridAutoFlow(GridAutoFlow),
    /// `None` is `normal`, and an infinite length `infinite`.
    FitTolerance(Option<Length>),
    BackgroundColor(ColorValue),
    BackgroundImage(Option<Arc<[BgImage]>>),
    BackgroundPosition(Option<Arc<[(Length, Length)]>>),
    BackgroundSize(Option<Arc<[BgSize]>>),
    BackgroundRepeat(Option<Arc<[[BgRepeat; 2]]>>),
    /// `background-position-x` and `-y`: one axis of each layer's position, the other kept.
    BackgroundPositionX(Option<Arc<[Length]>>),
    BackgroundPositionY(Option<Arc<[Length]>>),
    BackgroundClip(Option<Arc<[BgClip]>>),
    BackgroundOrigin(Option<Arc<[BgBox]>>),
    BackgroundAttachment(Option<Arc<[BgAttachment]>>),
    BackgroundBlendMode(Option<Arc<[BlendMode]>>),
    BorderWidth(usize, Length),
    BorderStyle(usize, BorderStyle),
    BorderColor(usize, ColorValue),
    OutlineWidth(Length),
    OutlineStyle(BorderStyle),
    OutlineColor(ColorValue),
    OutlineOffset(Length),
    /// A corner's radii, across and down.
    BorderRadius(usize, [Length; 2]),
    CornerShape(usize, CornerShape),
    BoxShadow(Arc<[Shadow]>),
    TextShadow(Arc<[Shadow]>),
    Opacity(f32),
    Isolation(Isolation),
    AnchorName(Arc<[crate::style::anchor::AnchorName]>),
    PositionAnchor(Option<crate::style::anchor::AnchorName>),
    AnchorScope(crate::style::anchor::AnchorScope),
    PositionArea(Option<crate::style::anchor::PositionArea>),
    PositionTryFallbacks(Arc<[crate::style::anchor::TryOption]>),
    PositionTryOrder(crate::style::anchor::TryOrder),
    PositionVisibility(crate::style::anchor::PositionVisibility),
    MixBlendMode(BlendMode),
    Filter(Arc<[FilterFn]>),
    BackdropFilter(Arc<[FilterFn]>),
    Effect(Option<Arc<[Arc<str>]>>),
    TransitionProperty(Arc<[TransitionProperty]>),
    TransitionDuration(Arc<[f32]>),
    TransitionDelay(Arc<[f32]>),
    TransitionTimingFunction(Arc<[Easing]>),
    TransitionBehavior(Arc<[TransitionBehavior]>),
    AnimationName(Arc<[Option<Arc<str>>]>),
    AnimationDuration(Arc<[f32]>),
    AnimationTimingFunction(Arc<[Easing]>),
    AnimationDelay(Arc<[f32]>),
    AnimationIterationCount(Arc<[f32]>),
    AnimationDirection(Arc<[Direction]>),
    AnimationFillMode(Arc<[Fill]>),
    AnimationPlayState(Arc<[bool]>),
    AnimationTimeline(Arc<[crate::style::animation::AnimationTimeline]>),
    AnimationRangeStart(Arc<[crate::style::animation::RangeEdge]>),
    AnimationRangeEnd(Arc<[crate::style::animation::RangeEdge]>),
    AnimationComposition(Arc<[crate::style::animation::Composite]>),
    /// `none` entries are `None`.
    ScrollTimelineName(Arc<[Option<Arc<str>>]>),
    ScrollTimelineAxis(Arc<[crate::style::animation::TimelineAxis]>),
    ViewTimelineName(Arc<[Option<Arc<str>>]>),
    ViewTimelineAxis(Arc<[crate::style::animation::TimelineAxis]>),
    ViewTimelineInset(Arc<[crate::style::animation::Inset]>),
    TimelineScope(crate::style::animation::TimelineScope),
    AnimationTrigger(Arc<[Arc<[crate::style::animation::AnimationTrigger]>]>),
    /// `none` entries are `None`.
    TimelineTriggerName(Arc<[Option<Arc<str>>]>),
    TimelineTriggerSource(Arc<[crate::style::animation::AnimationTimeline]>),
    TimelineTriggerActivationStart(Arc<[crate::style::animation::RangeEdge]>),
    TimelineTriggerActivationEnd(Arc<[crate::style::animation::RangeEdge]>),
    /// `auto` entries are `None`.
    TimelineTriggerActiveStart(Arc<[Option<crate::style::animation::RangeEdge>]>),
    TimelineTriggerActiveEnd(Arc<[Option<crate::style::animation::RangeEdge>]>),
    TriggerScope(crate::style::animation::TimelineScope),
    EventTriggerName(Arc<[Option<Arc<str>>]>),
    EventTriggerSource(Arc<[crate::style::animation::EventSource]>),
    Transform(Arc<[TransformFn]>),
    TransformOrigin(Length, Length),
    Perspective(Option<Length>),
    PerspectiveOrigin(Length, Length),
    /// `-ruin-spatial`: whether it's `page`.
    Spatial(bool),
    BackfaceVisibility(BackfaceVisibility),
    TransformStyle(TransformStyle),
    /// `transform-box`.
    TransformBox(TransformBox),
    /// `offset-path`: its path and its `<coord-box>`.
    OffsetPath(OffsetPath, CoordBox),
    OffsetDistance(Length),
    OffsetRotate(OffsetRotate),
    /// `offset-anchor`; `None` for `auto`.
    OffsetAnchor(Option<(Length, Length)>),
    OffsetPosition(OffsetPosition),
    Color(ColorValue),
    TextFillColor(ColorValue),
    TextStrokeColor(ColorValue),
    TextStrokeWidth(Length),
    FontFamily(Arc<[Arc<str>]>),
    FontSize(FontSizeValue),
    FontWeight(FontWeightValue),
    FontStyle(FontStyle),
    LineHeight(LineHeightValue),
    TextAlign(TextAlign),
    /// A table heading's: centered, unless what it's in is aligned some way.
    TextAlignHeading,
    Direction(TextDirection),
    WritingMode(WritingMode),
    TextOrientation(TextOrientation),
    TextCombine(TextCombine),
    WhiteSpaceCollapse(WhiteSpaceCollapse),
    /// `text-wrap-mode`: whether lines wrap.
    TextWrapMode(bool),
    /// A text spacing, justification, wrapping style or hyphenation property.
    Spacing(Spacing),
    OverflowWrap(OverflowWrap),
    WordBreak(WordBreak),
    TextOverflow(TextOverflow),
    Clamp(ClampDecl),
    TextFit(TextFit),
    TextTransform(TextTransform),
    /// `normal` is 0.
    LetterSpacing(Length),
    Content(Content),
    ListStyleType(crate::style::lists::Type),
    ListStylePosition(crate::style::lists::Position),
    ListStyleImage(Option<Box<BgImage>>),
    Quotes(crate::style::quotes::Quotes),
    CounterSet(Arc<[crate::style::counters::Change]>),
    CounterIncrement(Arc<[crate::style::counters::Change]>),
    CounterReset(Arc<[crate::style::counters::Reset]>),
    /// A keyword; a length or percentage is [`Decl::VerticalAlignLength`].
    VerticalAlign(VerticalAlign),
    /// A percentage is of the element's line height.
    VerticalAlignLength(Length),
    BaselineSource(BaselineSource),
    TextDecorationLine(DecorationLines),
    TextDecorationColor(ColorValue),
    TextDecorationStyle(DecorationStyle),
    TextDecorationThickness(DecorationThickness),
    /// `None` is `auto`.
    TextUnderlineOffset(Option<Length>),
    TextUnderlinePosition(UnderlinePosition),
    TextDecorationSkipInk(SkipInk),
    TextEmphasisStyle(EmphasisStyle),
    TextEmphasisColor(ColorValue),
    TextEmphasisPosition(EmphasisPosition),
    /// `auto` is `currentColor`.
    CaretColor(ColorValue),
    Visibility(Visibility),
    ObjectFit(ObjectFit),
    ObjectPosition((Length, Length)),
    ImageRendering(ImageRendering),
    ImageOrientation(ImageOrientation),
    /// `None` for `none`.
    ImageTint(Option<ColorValue>),
    /// `color-scheme`, `accent-color`, `print-color-adjust` or `forced-color-adjust`.
    ColorAdjust(ColorAdjustDecl),
    /// The user agent sheet's `overlay`: a page can't put an element over the page itself.
    Overlay(bool),
    /// The user agent sheet's accent color for a control's part, or (`true`) the color that stands out on it.
    Accent(AccentTarget, bool),
    /// `None` for `none`.
    BorderImageSource(Option<Box<BgImage>>),
    /// The cuts, and whether the middle is drawn (`fill`).
    BorderImageSlice(Box<[crate::style::border_image::Slice; 4]>, bool),
    BorderImageWidth([crate::style::border_image::ImageWidth; 4]),
    BorderImageOutset([crate::style::border_image::Outset; 4]),
    BorderImageRepeat([crate::style::border_image::ImageRepeat; 2]),
    Cursor(Arc<str>),
    PointerEvents(PointerEvents),
    Navigation(usize, Option<Box<crate::style::navigation::NavigationTarget>>),
    /// `None` for `auto`: the parent's.
    UserSelect(Option<UserSelect>),
    WindowDrag(WindowDrag),
    WillChange(WillChange),
    ScrollbarGutter(ScrollbarGutter),
    /// Whether it's `content`.
    FieldSizing(bool),
    RubyPosition(RubyPosition),
    RubyAlign(RubyAlign),
    RubyMerge(RubyMerge),
    /// `border-collapse: collapse`.
    BorderCollapse(bool),
    /// `border-spacing`, across and down.
    BorderSpacing(Length, Length),
    CaptionSide(CaptionSide),
    /// `empty-cells: hide`.
    EmptyCells(bool),
    /// `table-layout: fixed`.
    TableLayout(bool),
    MathStyle(MathStyle),
    MathShift(MathShift),
    MathDepth(MathDepth),
    TextBoxTrim(TextBoxTrim),
    TextBoxEdge(TextBoxEdge),
    TouchAction(TouchAction),
    /// `-ruin-spatial-navigation-contain`: whether it's `contain`.
    SpatialNavigationContain(bool),
    ScrollbarWidth(ScrollbarWidth),
    /// `overscroll-behavior-x` (0) or `-y` (1).
    Overscroll(usize, OverscrollBehavior),
    ScrollbarColor(Option<Box<(ColorValue, ColorValue)>>),
    Fill(Box<SvgFill>),
    FillRule(FillRule),
    FillOpacity(f32),
    Stroke(Box<SvgFill>),
    StopColor(ColorValue),
    StopOpacity(f32),
    StrokeWidth(Length),
    StrokeLinecap(LineCap),
    TextAnchor(TextAnchor),
    DominantBaseline(DominantBaseline),
    StrokeLinejoin(LineJoin),
    StrokeMiterlimit(f32),
    ClipRule(FillRule),
    ClipPath(ClipPathValue),
    MaskImage(Option<Arc<[MaskImage]>>),
    MaskType(MaskType),
    MaskPosition(Option<Arc<[(Length, Length)]>>),
    MaskSize(Option<Arc<[BgSize]>>),
    MaskRepeat(Option<Arc<[[BgRepeat; 2]]>>),
    MaskOrigin(Option<Arc<[MaskBox]>>),
    MaskClip(Option<Arc<[MaskBox]>>),
    MaskMode(Option<Arc<[MaskMode]>>),
    MaskComposite(Option<Arc<[MaskComposite]>>),
    StrokeDasharray(Arc<[Length]>),
    StrokeDashoffset(Length),
    StrokeOpacity(f32),
    PaintOrder(PaintOrder),
    /// `marker-start` (0), `marker-mid` (1) or `marker-end` (2): the id of the `marker` it draws.
    SvgMarker(usize, Option<Arc<str>>),
    /// An svg geometry property; `None` is `auto` (`rx` and `ry` only).
    Geometry(Geometry, Option<Length>),
    /// `scroll-snap-type`: its axes, and whether it's `mandatory`.
    ScrollSnapType(SnapAxis, bool),
    /// `scroll-snap-align`, along x then y.
    ScrollSnapAlign([SnapAlign; 2]),
    /// `scroll-snap-stop`: whether it's `always`.
    ScrollSnapStop(bool),
    /// `scroll-marker-group`: where the group is, and whether its markers are tabs.
    ScrollMarkerGroup(MarkerGroup, bool),
    /// `scroll-target-group`: whether it's `auto`.
    ScrollTargetGroup(bool),
    /// `scroll-initial-target`: whether it's `nearest`.
    ScrollInitialTarget(bool),
    /// `scroll-behavior`: whether it's `smooth`.
    ScrollBehavior(bool),
    /// A side of `scroll-padding` (top, right, bottom, left): `None` is `auto`.
    ScrollPadding(usize, Option<Length>),
    /// A side of `scroll-margin`.
    ScrollMargin(usize, Length),
    ContentVisibility(ContentVisibility),
    /// `contain-intrinsic-width` (0) or `-height` (1).
    ContainIntrinsic(usize, IntrinsicSize),
    /// `overflow-anchor`: whether it's `none`.
    OverflowAnchor(bool),
    /// A multi-column or break longhand.
    Column(ColumnDecl),
    /// A gap decoration longhand.
    Rule(RuleDecl),
    /// `shape-outside`, `shape-margin` or `shape-image-threshold`.
    FloatShape(ShapeDecl),
    /// `vector-effect`: whether it's `non-scaling-stroke`.
    VectorEffect(bool),
    /// `--name: value`.
    Custom(Arc<str>, Arc<str>),
    /// A CSS-wide keyword on an unregistered custom property.
    CustomWide(Arc<str>, CssWide),
    /// A declaration whose value uses `var()`: parsed once the custom properties are known.
    Pending {
        name: &'static str,
        value: Arc<str>,
    },
    /// `clip`: a `rect()`'s top, right, bottom and left, or `None` for `auto`.
    Clip(Option<Arc<[LengthAuto; 4]>>),
    UnicodeBidi(UnicodeBidi),
    BoxRendering(BoxRendering),
    LanesDirection(LanesDirection),
    /// `grid-lanes-pack`: whether it's `dense`.
    LanesPack(bool),
}

/// A CSS-wide defaulting keyword. The cascade resolves origin and layer rollback before computing values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CssWide {
    Inherit,
    Initial,
    Unset,
    Revert,
    RevertLayer,
    /// As if the rule it's in had no declaration of the property.
    RevertRule,
}

impl CssWide {
    pub fn parse(toks: &[Token<'_>]) -> Option<Self> {
        let mut i = Input::new(toks);
        let value = match lowercase(i.ident()?).as_str() {
            "inherit" => Self::Inherit,
            "initial" => Self::Initial,
            "unset" => Self::Unset,
            "revert" => Self::Revert,
            "revert-layer" => Self::RevertLayer,
            "revert-rule" => Self::RevertRule,
            _ => return None,
        };
        i.at_end().then_some(value)
    }
}

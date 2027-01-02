//! The types a parsed sheet is made of, each with its variants or fields, for [`wire!`]. One with fields its module
//! keeps to itself is listed there, beside it.
//!
//! **To add a variant or a field:** give the type its new variant or field, and put its name in the type's list here (or
//! beside the type), at the same place. `Name(a, b)` is a variant with two values, `Name { x, y }` one with fields, and
//! `struct Name { x, y }` or `struct Name(a)` a struct. A new type gets a line of its own, and so does each type in it.
//! Then run `cargo xtask own-sheets` and commit `cook/own.bin`: Ruin's own style sheets are kept as these lists write
//! them, and `ruins_own_sheets_are_cooked` fails until they're written again.
//!
//! Nothing can be forgotten: Ruin doesn't compile while a list lacks a variant or a field. What isn't from the sheet's
//! text, such as a size that's worked out, isn't written, and an `impl Wire` that leaves it out names it as `_`.

use super::wire::wire;

mod anchor {
    use super::wire;
    use crate::style::anchor::{AnchorFn, AnchorScope, AnchorSide, AnchorSize, AnchorWhat, AreaSpan, PositionArea};

    wire! {
        enum AnchorScope { None, All, Names(a) }
        struct PositionArea { x, y }
        struct AreaSpan { first, last, logical }
        enum AnchorSide {
            Top, Right, Bottom, Left, Start, End, SelfStart, SelfEnd, Inside, Outside, Center, Fraction(a)
        }
        enum AnchorSize { Width, Height, Block, Inline, SelfBlock, SelfInline, Axis }
        enum AnchorWhat { Side(a), Size(a), At { vertical, at, from_end } }
        struct AnchorFn { name, what, fallback }
    }
}

mod anchor_tries {
    use super::wire;
    use crate::style::anchor::{PositionTryRule, Tactic, TryOption, TryOrder};

    wire! {
        struct PositionTryRule { media, layer, name, declarations }
        struct TryOption { rule, tactics, area }
        enum TryOrder { Normal, MostWidth, MostHeight, MostBlockSize, MostInlineSize }
        enum Tactic { Block, Inline, Start, X, Y }
    }
}

mod animation {
    use super::wire;
    use crate::style::animation::{Direction, Fill, Keyframe};

    wire! {
        struct Keyframe { offset, declarations, easing }
        enum Direction { Normal, Reverse, Alternate, AlternateReverse }
        enum Fill { None, Forwards, Backwards, Both }
    }
}

mod keyframes {
    use super::super::wire::{Reader, Wire, Writer};
    use crate::dom::Span;
    use crate::style::animation::Keyframes;

    /// Where the rule is goes along when the build that cooks has the inspector, which alone keeps it. A build that
    /// needs it doesn't read a page from one that hasn't, and parses it.
    impl Wire for Keyframes {
        fn write(&self, w: &mut Writer<'_>) {
            let Keyframes {
                media,
                layer,
                name,
                frames,
                #[cfg(feature = "inspect")]
                source,
            } = self;
            #[cfg(feature = "inspect")]
            let span = Some(source.span);
            #[cfg(not(feature = "inspect"))]
            let span = None::<Span>;
            media.write(w);
            layer.write(w);
            name.write(w);
            frames.write(w);
            span.write(w);
        }

        fn read(r: &mut Reader<'_>) -> Option<Self> {
            let (media, layer, name) = <_>::read(r)?;
            let frames = Vec::read(r)?;
            let _span = Option::<Span>::read(r)?;
            Some(Keyframes {
                media,
                layer,
                name,
                #[cfg(feature = "inspect")]
                source: crate::style::animation::KeyframeSource {
                    source: r.source,
                    span: _span?,
                    frames: frames.clone().into(),
                },
                frames,
            })
        }
    }
}

mod animation_timeline {
    use super::wire;
    use crate::style::animation::{
        AnimationTimeline, AnimationTrigger, Composite, EventSource, RangeEdge, RangeName, Scroller, TimelineAxis,
        TimelineScope, TriggerAction, TriggerEvent,
    };

    wire! {
        enum AnimationTimeline { Auto, None, Named(a), Scroll(a, b), View(a, b) }
        enum RangeEdge { Normal, At(a, b) }
        enum Composite { Replace, Add, Accumulate }
        enum TimelineAxis { Block, Inline, X, Y }
        enum TimelineScope { None, All, Names(a) }
        enum Scroller { Nearest, Root, Own }
        enum RangeName { Cover, Contain, Entry, Exit, EntryCrossing, ExitCrossing }
        struct AnimationTrigger { name, actions }
        enum TriggerAction { None, Play, PlayOnce, PlayForwards, PlayBackwards, Pause, Reset, Replay }
        struct EventSource { enter, exit }
        enum TriggerEvent {
            Click, DoubleClick, PointerEnter, PointerLeave, PointerDown, PointerUp, KeyPress(a), FocusIn, FocusOut,
            Input, Change,
        }
    }
}

mod border_image {
    use super::wire;
    use crate::style::border_image::{ImageRepeat, ImageWidth, Outset, Slice};

    wire! {
        enum Slice { Number(a), Percent(a) }
        enum ImageWidth { Length(a), Number(a), Auto }
        enum Outset { Length(a), Number(a) }
        enum ImageRepeat { Stretch, Repeat, Round, Space }
    }
}

mod computed {
    use super::wire;
    use crate::style::computed::{
        AlignSafety, BackfaceVisibility, BaselineSource, BorderStyle, BoxSizing, Clear, Contain, Content, ContentAlign,
        ContentPart, Display, FitLines, FitMode, FlexDirection, FlexWrap, Float, FontStyle, GridAutoFlow, Isolation,
        ItemAlign, Overflow, OverscrollBehavior, PointerEvents, Position, ScrollbarGutter, ScrollbarWidth, TextAlign,
        TextDirection, TextFit, TextOverflow, TextTransform, TouchAction, TransformStyle, UnicodeBidi, VerticalAlign,
        Visibility,
    };

    wire! {
        enum Display {
            None, Block, FlowRoot, Flex, Grid, Inline, InlineBlock, InlineFlex, InlineGrid, GridLanes, InlineGridLanes, ListItem,
            ListItemFlowRoot, InlineListItem, InlineListItemFlowRoot, Ruby, RubyText, Math, InlineMath, Layout,
            Table, InlineTable, TableRow, TableCell, TableRowGroup, TableHeaderGroup, TableFooterGroup, TableColumn,
            TableColumnGroup, TableCaption, Contents,
        }
        enum Position { Static, Relative, Absolute, Fixed, Held }
        enum BoxSizing { ContentBox, BorderBox }
        enum Float { None, Left, Right }
        enum Clear { None, Left, Right, Both }
        struct Contain { layout, paint, style, inline_size, block_size }
        enum Overflow { Visible, Clip, Hidden, Held, Scroll, Auto }
        enum FlexDirection { Row, RowReverse, Column, ColumnReverse }
        enum FlexWrap { NoWrap, Wrap, WrapReverse, Balance, BalanceReverse }
        enum ContentAlign { Start, End, FlexStart, FlexEnd, Center, Stretch, SpaceBetween, SpaceAround, SpaceEvenly }
        enum ItemAlign { Start, End, SelfStart, SelfEnd, FlexStart, FlexEnd, Center, Baseline, Stretch, AnchorCenter, LastBaseline, Normal }
        enum GridAutoFlow { Row, Column, RowDense, ColumnDense }
        enum BorderStyle { None, Hidden, Solid, Dashed, Dotted, Double, Groove, Ridge, Inset, Outset }
        enum Isolation { Auto, Isolate }
        enum BackfaceVisibility { Visible, Hidden }
        enum TransformStyle { Flat, Preserve3d }
        enum FontStyle { Normal, Italic, Oblique(a) }
        enum TextAlign { Start, End, Left, Right, Center, LegacyLeft, LegacyRight, LegacyCenter, Justify }
        enum TextDirection { Ltr, Rtl }
        enum UnicodeBidi { Normal, Embed, Isolate, BidiOverride, IsolateOverride, Plaintext }
        enum TextOverflow { Clip, Ellipsis }
        struct TextFit { mode, lines, limit }
        enum TextTransform { None, Uppercase, Lowercase, Capitalize, MathAuto }
        enum Content { Normal, None, Parts(a) }
        enum BaselineSource { Auto, First, Last }
        enum VerticalAlign { Baseline, Sub, Super, TextTop, TextBottom, Middle, Top, Bottom, Px(a), Percent(a) }
        enum Visibility { Visible, Hidden, Collapse }
        enum PointerEvents { Auto, None }
        struct TouchAction { pan_x, pan_y, pinch_zoom }
        enum ScrollbarWidth { Auto, Thin, None }
        enum ScrollbarGutter { Auto, Stable, StableBothEdges }
        enum OverscrollBehavior { Auto, Contain, None }
        enum AlignSafety { Default, Safe, Unsafe }
        enum FitMode { None, Grow, Shrink }
        enum FitLines { Consistent, PerLine, PerLineAll, Box }
        enum ContentPart { Alt, Quote(a), Counter(a), Text(a), Image(a), Attr(a) }
    }
}

mod computed_background {
    use super::wire;
    use crate::style::computed::{BgAttachment, BgBox, BgClip};

    wire! {
        enum BgClip { BorderBox, PaddingBox, ContentBox, Text }
        enum BgBox { BorderBox, PaddingBox, ContentBox }
        enum BgAttachment { Scroll, Fixed, Local }
    }
}

mod computed_blend {
    use super::wire;
    use crate::style::computed::BlendMode;

    wire! {
        enum BlendMode {
            Normal, Multiply, Screen, Overlay, Darken, Lighten, ColorDodge, ColorBurn, HardLight, SoftLight,
            Difference, Exclusion, Hue, Saturation, Color, Luminosity, PlusLighter,
        }
    }
}

mod computed_color_adjust {
    use super::wire;
    use crate::style::computed::{ColorSchemes, ForcedColorAdjust};

    wire! {
        struct ColorSchemes(a)
        enum ForcedColorAdjust { Auto, None, PreserveParentColor }
    }
}

mod computed_decor {
    use super::wire;
    use crate::style::computed::{
        DecorationLines, DecorationStyle, DecorationThickness, EmphasisPosition, EmphasisShape, EmphasisStyle, SkipInk,
        UnderlineMetric, UnderlinePosition, UnderlineSide,
    };

    wire! {
        struct DecorationLines { underline, overline, line_through }
        enum DecorationStyle { Solid, Double, Dotted, Dashed, Wavy }
        enum DecorationThickness { Auto, FromFont, Length(a) }
        struct UnderlinePosition { metric, side }
        enum SkipInk { Auto, None, All }
        enum EmphasisStyle { None, Shape { open, shape }, String(a) }
        struct EmphasisPosition { under, left }
        enum UnderlineMetric { Auto, FromFont, Under }
        enum UnderlineSide { Auto, Left, Right }
        enum EmphasisShape { Dot, Circle, DoubleCircle, Triangle, Sesame }
    }
}

mod computed_font_features {
    use super::wire;
    use crate::style::computed::{
        FontKerning, FontVariantAlternates, FontVariantCaps, FontVariantEastAsian, FontVariantLigatures,
        FontVariantNumeric, FontVariantPosition,
    };

    wire! {
        enum FontKerning { Auto, Normal, None }
        struct FontVariantNumeric(a)
        struct FontVariantLigatures(a)
        struct FontVariantCaps(a)
        struct FontVariantPosition(a)
        struct FontVariantEastAsian(a)
        struct FontVariantAlternates(a)
    }
}

mod computed_font_details {
    use super::wire;
    use crate::style::computed::{AdjustMetric, FontPalette, FontSizeAdjust, PaletteMix, StyleSynthesis};

    wire! {
        enum FontPalette { Normal, Light, Dark, Named(a), Mix(a) }
        struct PaletteMix { mixing, parts }
        struct FontSizeAdjust { metric, value }
        enum AdjustMetric { ExHeight, CapHeight, ChWidth, IcWidth, IcHeight }
        enum StyleSynthesis { Auto, None, ObliqueOnly }
    }
}

mod computed_rules {
    use super::super::wire::{Reader, Wire, Writer};
    use super::wire;
    use crate::style::computed::{RuleAxis, RuleBreak, RuleInset, RuleItems, RuleList, RuleRepeat, RuleValues};

    wire! {
        enum RuleAxis { Column, Row }
        enum RuleBreak { Normal, None, Intersection }
        enum RuleItems { Normal, All, Around, Between }
        enum RuleInset { Length(a), OverlapJoin }
    }

    impl<T: Wire> Wire for RuleList<T> {
        fn write(&self, w: &mut Writer<'_>) {
            match self {
                RuleList::One(v) => {
                    false.write(w);
                    v.write(w);
                }
                RuleList::Many(list) => {
                    true.write(w);
                    let RuleValues { before, auto, after } = &**list;
                    before.write(w);
                    auto.write(w);
                    after.write(w);
                }
            }
        }
        fn read(r: &mut Reader<'_>) -> Option<Self> {
            Some(match bool::read(r)? {
                false => RuleList::One(T::read(r)?),
                true => {
                    let (before, auto, after) = <_>::read(r)?;
                    RuleList::Many(RuleValues { before, auto, after }.into())
                }
            })
        }
    }

    impl<T: Wire> Wire for RuleRepeat<T> {
        fn write(&self, w: &mut Writer<'_>) {
            let RuleRepeat { times, values } = self;
            times.write(w);
            values.write(w);
        }
        fn read(r: &mut Reader<'_>) -> Option<Self> {
            let (times, values) = <_>::read(r)?;
            Some(RuleRepeat { times, values })
        }
    }
}

mod computed_table {
    use super::wire;
    use crate::style::computed::{CaptionSide, WindowDrag};

    wire! {
        enum CaptionSide { Top, Bottom }
        enum WindowDrag { None, Move }
    }
}

mod computed_image {
    use super::wire;
    use crate::style::computed::{BoxRendering, ImageOrientation, ImageRendering, ObjectFit};

    wire! {
        enum ObjectFit { Fill, Contain, Cover, None, ScaleDown, CoverScaleDown }
        enum ImageRendering { Auto, CrispEdges, Pixelated }
        enum ImageOrientation { FromImage, None }
        enum BoxRendering { Auto, CrispEdges }
    }
}

mod computed_mask {
    use super::wire;
    use crate::style::computed::{MaskBox, MaskComposite, MaskImage, MaskMode};

    wire! {
        enum MaskBox { Border, Padding, Content, Fill, Stroke, View, NoClip }
        enum MaskImage { None, Element(a), Image(a) }
        enum MaskMode { MatchSource, Alpha, Luminance }
        enum MaskComposite { Add, Subtract, Intersect, Exclude }
    }
}

mod computed_math {
    use super::wire;
    use crate::style::computed::{MathShift, MathStyle};

    wire! {
        enum MathStyle { Normal, Compact }
        enum MathShift { Normal, Compact }
    }
}

mod computed_multicol {
    use super::wire;
    use crate::style::computed::{Break, BreakInside, ColumnFill, LanesDirection};

    wire! {
        enum ColumnFill { Balance, Auto, BalanceAll }
        enum Break { Auto, Avoid, Column, Page }
        enum BreakInside { Auto, Avoid, AvoidPage }
        struct LanesDirection { rows, fill_reverse, track_reverse }
    }
}

mod computed_ruby {
    use super::wire;
    use crate::style::computed::{RubyAlign, RubyMerge, RubyPosition};

    wire! {
        enum RubyPosition { AlternateOver, AlternateUnder, Over, Under }
        enum RubyAlign { Start, Center, SpaceBetween, SpaceAround }
        enum RubyMerge { Separate, Merge, Auto }
    }
}

mod skipping {
    use super::wire;
    use crate::style::computed::{ContentVisibility, IntrinsicSize};

    wire! {
        enum ContentVisibility { Visible, Auto, Hidden }
        struct IntrinsicSize { remembered, length }
    }
}

mod computed_snap {
    use super::wire;
    use crate::style::computed::{MarkerGroup, SnapAlign, SnapAxis};

    wire! {
        enum SnapAxis { None, X, Y, Both }
        enum SnapAlign { None, Start, End, Center }
        enum MarkerGroup { None, Before, After }
    }
}

mod computed_svg {
    use super::wire;
    use crate::style::computed::{
        BasicShape, ClipPathValue, ClipRect, DominantBaseline, FillRule, Geometry, GeometryBox, LineCap, LineJoin,
        MaskType, PaintLayer, PaintOrder, ShapeRadius, SvgFill, TextAnchor,
    };

    wire! {
        enum SvgFill { None, Color(a), Url { id, fallback } }
        enum FillRule { NonZero, EvenOdd }
        enum LineCap { Butt, Round, Square }
        enum TextAnchor { Start, Middle, End }
        enum DominantBaseline { Alphabetic, Middle, Central, Hanging, TextTop, TextBottom }
        enum LineJoin { Miter, Round, Bevel }
        enum ClipPathValue { None, Url(a), Shape(a, b), Box(a), Clipped(a) }
        struct ClipRect { edges, path }
        enum GeometryBox { Margin, Border, HalfBorder, Padding, Content, Fill, Stroke, View }
        enum MaskType { Luminance, Alpha }
        struct PaintOrder(a)
        enum Geometry { Cx, Cy, R, Rx, Ry, X, Y }
        enum BasicShape {
            Inset { insets, radii }, Circle { radius, at }, Ellipse { rx, ry, at }, Polygon { rule, round, points },
            Path { rule, d },
            Shape { rule, path },
        }
        enum PaintLayer { Fill, Stroke, Markers }
        enum ShapeRadius { Length(a), ClosestSide, FarthestSide, ClosestCorner, FarthestCorner }
    }
}

mod computed_text_box {
    use super::wire;
    use crate::style::computed::{TextBoxEdge, TextBoxTrim, TextEdge};

    wire! {
        enum TextBoxTrim { None, TrimStart, TrimEnd, TrimBoth }
        struct TextBoxEdge { over, under }
        enum TextEdge { Text, Cap, Ex, Alphabetic, Ideographic, IdeographicInk, Ink }
    }
}

mod computed_text_spacing {
    use super::wire;
    use crate::style::computed::{
        Hyphens, LineBreak, OverflowWrap, TextAlignLast, TextJustify, TextWrapStyle, WhiteSpaceCollapse, WordBreak,
    };

    wire! {
        enum WhiteSpaceCollapse { Collapse, Discard, Preserve, PreserveBreaks, PreserveSpaces, BreakSpaces }
        enum OverflowWrap { Normal, BreakWord, Anywhere }
        enum WordBreak { Normal, BreakAll, BreakWord, KeepAll, Manual }
        enum TextAlignLast { Auto, Start, End, Left, Right, Center, Justify }
        enum TextJustify { Auto, None, InterWord, InterCharacter }
        enum TextWrapStyle { Auto, Balance, Pretty, Stable }
        enum Hyphens { None, Manual, Auto }
        enum LineBreak { Auto, Loose, Normal, Strict, Anywhere }
    }
}

mod computed_transforms {
    use super::wire;
    use crate::style::computed::{
        CoordBox, OffsetPath, OffsetPosition, OffsetRotate, Ray, RaySize, RotateFollow, TransformBox,
    };

    wire! {
        enum TransformBox { ContentBox, BorderBox, FillBox, StrokeBox, ViewBox }
        enum OffsetPath { None, Path(a), Ray(a), Shape { shape, at }, Box }
        enum CoordBox { ContentBox, PaddingBox, BorderBox, FillBox, StrokeBox, ViewBox }
        struct OffsetRotate { follow, angle }
        enum OffsetPosition { Normal, Auto, At(a, b) }
        struct Ray { angle, size, contain, at }
        enum RotateFollow { Auto, Reverse, Fixed }
        enum RaySize { ClosestSide, ClosestCorner, FarthestSide, FarthestCorner, Sides }
    }
}

mod computed_user_select {
    use super::wire;
    use crate::style::computed::UserSelect;

    wire! {
        enum UserSelect { None, Text, Ui, Prose }
    }
}

mod computed_writing {
    use super::wire;
    use crate::style::computed::{TextCombine, TextOrientation, WritingMode};

    wire! {
        enum WritingMode { HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr }
        enum TextOrientation { Mixed, Upright, Sideways }
        enum TextCombine { None, All }
    }
}

mod container {
    use super::wire;
    use crate::style::container::{ContainerKind, Group};

    wire! {
        struct Group { parent, name, query }
        enum ContainerKind { Normal, Size, InlineSize }
    }
}

mod bend {
    use super::wire;
    use crate::style::Bend;

    wire! { enum Bend { Y(a), X(a), Dome(a) } }
}

mod corner {
    use super::wire;
    use crate::style::corner::CornerShape;

    wire! { struct CornerShape(a) }
}

mod counters {
    use super::wire;
    use crate::style::counters::{Change, Reference, Reset, Start, Style};

    wire! {
        struct Change { name, value }
        struct Reset { name, start }
        enum Start { Value(a), Reversed(a) }
        enum Style {
            Decimal, DecimalLeadingZero, LowerAlpha, UpperAlpha, LowerGreek, LowerRoman, UpperRoman, Disc, Circle,
            Square, None, Symbols(a), Named(a), Custom(a),
        }
        struct Reference { name, separator, style }
    }
}

mod counters_symbols {
    use super::wire;
    use crate::style::counters::SymbolsSystem;

    wire! {
        enum SymbolsSystem { Cyclic, Numeric, Alphabetic, Symbolic, Fixed }
    }
}

mod font_rules {
    use super::wire;
    use crate::style::font_rules::{
        Alternate, BasePalette, FeatureValue, FeatureValuesRule, FontValueRules, PaletteRule,
    };

    wire! {
        struct FontValueRules { palettes, features }
        struct PaletteRule { media, layer, name, families, base, colors }
        enum BasePalette { Light, Dark, Index(a) }
        struct FeatureValuesRule { media, layer, families, values }
        struct FeatureValue { kind, name, numbers }
        enum Alternate { Stylistic, Styleset, CharacterVariant, Swash, Ornaments, Annotation }
    }
}

mod font_face {
    use super::wire;
    use crate::style::font_face::{FaceMetrics, FaceStyle, FontDisplay, FontFaceRule, FontSource};

    wire! {
        enum FaceStyle { Auto, Normal, Italic, Oblique(a, b) }
        struct FaceMetrics { size, ascent, descent, line_gap }
        struct FontFaceRule {
            media, layer, family, sources, weight, style, width, variations, features, metrics, ranges, display, source,
            span,
        }
        enum FontSource { Url(a), Local(a) }
        enum FontDisplay { Auto, Block, Swap, Fallback, Optional }
    }
}

mod lists {
    use super::wire;
    use crate::style::lists::{Position, Type};

    wire! {
        enum Position { Outside, Inside }
        enum Type { Counter(a), String(a) }
    }
}

mod media {
    use super::wire;
    use crate::style::media::Group;

    wire! {
        struct Group { parent, query }
    }
}

mod media_environment {
    use super::wire;
    use crate::style::media::{ColorScheme, PointerAccuracy};

    wire! {
        enum ColorScheme { Light, Dark }
        enum PointerAccuracy { None, Coarse, Fine }
    }
}

mod navigation {
    use super::wire;
    use crate::style::navigation::{NavigationContext, NavigationTarget};

    wire! {
        struct NavigationTarget { id, context }
        enum NavigationContext { Current, Root, Named(a) }
    }
}

mod function {
    use super::wire;
    use crate::style::function::{Function, Local, Parameter};

    wire! {
        struct Function { name, parameters, returns, body, layer, media }
        struct Parameter { name, syntax, default }
        struct Local { name, value, media, container }
    }
}

mod scope {
    use super::wire;
    use crate::style::scope::Scope;

    wire! {
        struct Scope { parent, start, end }
    }
}

mod property {
    use super::wire;
    use crate::style::property::{Registration, Rule};

    wire! {
        struct Rule { registration, layer, media }
        struct Registration { name, syntax, inherits, initial, initial_text }
    }
}

mod property_syntax {
    use super::wire;
    use crate::style::property::{Component, Multiplier, Syntax, Term};

    wire! {
        enum Syntax { Universal, Terms(a) }
        struct Term { component, multiplier }
        enum Multiplier { One, Space, Comma }
        enum Component {
            Length, Number, Percentage, LengthPercentage, Color, Angle, Time, Integer, Resolution, CustomIdent,
            String, Ident(a),
        }
    }
}

mod props_color_adjust {
    use super::wire;
    use crate::style::props::{AccentTarget, ColorAdjustDecl};

    wire! {
        enum ColorAdjustDecl { ColorScheme(a), AccentColor(a), PrintColorAdjust(a), ForcedColorAdjust(a) }
        enum AccentTarget { BackgroundColor, BorderColor(a) }
    }
}

mod props_decl {
    use super::wire;
    use crate::style::props::{CssWide, Decl, FontSizeValue, FontWeightValue, LineHeightValue};

    wire! {
        enum Decl {
            Wide(a, b), Logical(a, b), FontFeatureSettings(a), FontLanguageOverride(a), FontKerning(a), FontVariantLigatures(a),
            FontVariantCaps(a), FontVariantPosition(a), FontVariantEastAsian(a), FontVariantAlternates(a, b),
            FontVariantNumeric(a), Translate(a), Rotate(a), Scale(a), Display(a), DisplayLayout(a), Appearance(a),
            Position(a), ZIndex(a), Inset(a, b), Width(a), Height(a), MinWidth(a), MinHeight(a), MaxWidth(a),
            MaxHeight(a), AspectRatio(a), AutoAspectRatio(a), BoxSizing(a), Float(a), Clear(a), Contain(a), ContainerType(a, b),
            ContainerName(a), OverflowX(a), OverflowY(a), Margin(a, b), Padding(a, b), RowGap(a), ColumnGap(a),
            FlexDirection(a), FlexWrap(a), FlexLineCount(a), FlexGrow(a), FlexShrink(a), FlexBasis(a), Order(a),
            JustifyContent(a), AlignContent(a), AlignItems(a), AlignSelf(a), JustifyItems(a), JustifySelf(a),
            GridTemplateColumns(a), GridTemplateRows(a), GridTemplateAreas(a), GridAutoColumns(a), GridAutoRows(a),
            GridColumnStart(a), GridColumnEnd(a), GridRowStart(a), GridRowEnd(a), GridAutoFlow(a), FitTolerance(a),
            BackgroundColor(a), BackgroundImage(a), BackgroundPosition(a), BackgroundSize(a), BackgroundRepeat(a),
            BackgroundPositionX(a), BackgroundPositionY(a), BackgroundClip(a), BackgroundOrigin(a),
            BackgroundAttachment(a), BackgroundBlendMode(a), BorderWidth(a, b), BorderStyle(a, b), BorderColor(a, b),
            OutlineWidth(a), OutlineStyle(a), OutlineColor(a), OutlineOffset(a), BorderRadius(a, b), CornerShape(a, b), BoxShadow(a),
            TextShadow(a), Opacity(a), Isolation(a), AnchorName(a), PositionAnchor(a), AnchorScope(a),
            PositionArea(a), PositionTryFallbacks(a), PositionTryOrder(a), PositionVisibility(a), MixBlendMode(a),
            Filter(a), BackdropFilter(a), Effect(a), TransitionProperty(a), TransitionDuration(a),
            TransitionDelay(a), TransitionTimingFunction(a), TransitionBehavior(a), AnimationName(a),
            AnimationDuration(a), AnimationTimingFunction(a), AnimationDelay(a), AnimationIterationCount(a),
            AnimationDirection(a), AnimationFillMode(a), AnimationPlayState(a), AnimationTimeline(a),
            AnimationRangeStart(a), AnimationRangeEnd(a), AnimationComposition(a), ScrollTimelineName(a),
            ScrollTimelineAxis(a), ViewTimelineName(a), ViewTimelineAxis(a), ViewTimelineInset(a), TimelineScope(a),
            AnimationTrigger(a), TimelineTriggerName(a), TimelineTriggerSource(a), TimelineTriggerActivationStart(a),
            TimelineTriggerActivationEnd(a), TimelineTriggerActiveStart(a), TimelineTriggerActiveEnd(a),
            TriggerScope(a), EventTriggerName(a), EventTriggerSource(a),
            Transform(a), TransformOrigin(a, b), Perspective(a), PerspectiveOrigin(a, b), BackfaceVisibility(a),
            TransformStyle(a), TransformBox(a), OffsetPath(a, b), OffsetDistance(a), OffsetRotate(a),
            OffsetAnchor(a), OffsetPosition(a), Color(a), TextFillColor(a), TextStrokeColor(a), TextStrokeWidth(a),
            FontFamily(a), FontSize(a), FontWeight(a), FontStyle(a), LineHeight(a), TextAlign(a), Direction(a),
            WritingMode(a), TextOrientation(a), TextCombine(a), WhiteSpaceCollapse(a), TextWrapMode(a), Spacing(a),
            OverflowWrap(a), WordBreak(a), TextOverflow(a), Clamp(a), TextFit(a), TextTransform(a),
            LetterSpacing(a), Content(a), ListStyleType(a), ListStylePosition(a), ListStyleImage(a), Quotes(a),
            CounterSet(a), CounterIncrement(a), CounterReset(a), VerticalAlign(a), VerticalAlignLength(a), BaselineSource(a),
            TextDecorationLine(a), TextDecorationColor(a), TextDecorationStyle(a), TextDecorationThickness(a),
            TextUnderlineOffset(a), TextUnderlinePosition(a), TextDecorationSkipInk(a), TextEmphasisStyle(a),
            TextEmphasisColor(a), TextEmphasisPosition(a), CaretColor(a), Visibility(a), ObjectFit(a),
            ObjectPosition(a), ImageRendering(a), ImageOrientation(a), ImageTint(a), ColorAdjust(a), Accent(a, b),
            BorderImageSource(a), BorderImageSlice(a, b), BorderImageWidth(a), BorderImageOutset(a),
            BorderImageRepeat(a), Cursor(a), PointerEvents(a), Navigation(a, b), UserSelect(a), RubyPosition(a),
            RubyAlign(a), RubyMerge(a), MathStyle(a), MathShift(a), MathDepth(a), TextBoxTrim(a), TextBoxEdge(a),
            TouchAction(a), ScrollbarWidth(a), Overscroll(a, b), ScrollbarColor(a), Fill(a), FillRule(a),
            FillOpacity(a), Stroke(a), StopColor(a), StopOpacity(a), StrokeWidth(a), StrokeLinecap(a), TextAnchor(a),
            DominantBaseline(a), StrokeLinejoin(a), StrokeMiterlimit(a), ClipRule(a), ClipPath(a), MaskImage(a),
            MaskType(a), MaskPosition(a), MaskSize(a), MaskRepeat(a), MaskOrigin(a), MaskClip(a), MaskMode(a),
            MaskComposite(a), StrokeDasharray(a), StrokeDashoffset(a), StrokeOpacity(a), PaintOrder(a),
            SvgMarker(a, b), Geometry(a, b), ScrollSnapType(a, b), ScrollSnapAlign(a), ScrollSnapStop(a),
            ContentVisibility(a), ContainIntrinsic(a, b), OverflowAnchor(a),
            ScrollMarkerGroup(a, b), ScrollTargetGroup(a), ScrollInitialTarget(a),
            ScrollBehavior(a), ScrollPadding(a, b), ScrollMargin(a, b), Column(a), VectorEffect(a), Custom(a, b),
            CustomWide(a, b), FontDetail(a), HostBend(a), Spatial(a), SpatialNavigationContain(a), TextAlignHeading, WindowDrag(a), FloatShape(a), WillChange(a), ScrollbarGutter(a), Overlay(a),
            FieldSizing(a), ViewTransitionName(a), ViewTransitionClass(a), BorderCollapse(a),
            BorderSpacing(a, b), CaptionSide(a), EmptyCells(a), TableLayout(a), Rule(a), Pending { name, value }, Clip(a), UnicodeBidi(a), BoxRendering(a),
            LanesDirection(a), LanesPack(a),
        }
        enum CssWide { Inherit, Initial, Unset, Revert, RevertLayer, RevertRule }
        enum FontSizeValue { Length(a), Px(a), Smaller, Larger, Math }
        enum FontWeightValue { Absolute(a), Bolder, Lighter }
        enum LineHeightValue { Normal, Number(a), Length(a) }
    }
}

mod props_rules {
    use super::wire;
    use crate::style::props::{FontDetailDecl, RuleDecl};

    wire! {
        enum RuleDecl { Width(a, b), Style(a, b), Color(a, b), Break(a, b), Items(a, b), Inset(a, b, c), Overlap(a) }
        enum FontDetailDecl {
            Width(a), OpticalSizing(a), Variations(a), SynthesisWeight(a), SynthesisStyle(a), SynthesisSmallCaps(a),
            SynthesisPosition(a), SizeAdjust(a), Palette(a),
        }
    }
}

mod props_math {
    use super::wire;
    use crate::style::props::MathDepth;

    wire! {
        enum MathDepth { AutoAdd, Add(a), Is(a) }
    }
}

mod props_clamp {
    use super::wire;
    use crate::style::computed::{BlockEllipsis, Continue};
    use crate::style::props::ClampDecl;

    wire! {
        enum ClampDecl { MaxLines(a, b), Continue(a), LegacyBox(a), LegacyOrient(a) }
        enum Continue { Normal, Collapse, Legacy }
        enum BlockEllipsis { No, Ellipsis, Text(a) }
    }
}

mod props_multicol {
    use super::wire;
    use crate::style::props::ColumnDecl;

    wire! {
        enum ColumnDecl {
            Count(a), Width(a), Fill(a), Span(a), BreakBefore(a), BreakAfter(a), BreakInside(a), Orphans(a), Widows(a),
        }
    }
}

mod props_text_spacing {
    use super::wire;
    use crate::style::props::{Spacing, TabSizeValue};

    wire! {
        enum Spacing {
            WordSpacing(a), TabSize(a), TextIndent(a, b), AlignLast(a), Justify(a), WrapStyle(a), Hyphens(a),
            HyphenateCharacter(a), HyphenateLimitChars(a), LineBreak(a), BlockEllipsis(a), Language(a),
        }
        enum TabSizeValue { Spaces(a), Length(a) }
    }
}

mod quotes {
    use super::wire;
    use crate::style::quotes::{Quote, Quotes};

    wire! {
        enum Quotes { Auto, None, Pairs(a) }
        enum Quote { Open, Close, NoOpen, NoClose }
    }
}

mod selector {
    use super::wire;
    use crate::style::selector::{Combinator, Compound, PartTest, Pseudo, PseudoElement, Selector};

    wire! {
        struct Selector { parts, specificity, element, part }
        enum PartTest { Is(a), IsNot(a), By(a, b), Any(a), None(a), Named(a) }
        struct Compound { tag, id, classes, attrs, pseudos, logical, filtered_nth, languages, has, impossible }
        enum Combinator { Descendant, Child, AdjacentSibling, GeneralSibling }
        enum PseudoElement {
            None, Before, After, Marker, BeforeMarker, AfterMarker, Selection, Placeholder, ScrollMarkerGroup,
            ScrollMarker, ScrollButtonUp, ScrollButtonRight, ScrollButtonDown, ScrollButtonLeft,
            ScrollButtonBlockStart, ScrollButtonInlineStart, ScrollButtonInlineEnd, ScrollButtonBlockEnd,
            FirstLetter, FirstLine, TargetText, SpellingError, GrammarError, Highlight, ScrollButtons, ControlPart,
            Backdrop, Scrollbar,
        }
        enum Pseudo {
            Hover, Active, Focus, FocusVisible, FocusWithin, By(a, b), Disabled, Enabled, Checked, Open,
            Modal, PopoverOpen, PlaceholderShown, Dragging, Drop, DropActive, NavBlocked(a), FirstChild, LastChild, OnlyChild,
            Nth { a, b, last, of_type }, OnlyOfType, Root, Scope, ScopeRoot, Empty, AnyLink, Visited, Defined, Required,
            Optional, ReadWrite, ReadOnly, Default, Indeterminate, Valid, Invalid, UserValid, UserInvalid, InRange,
            OutOfRange, Target, TargetPlace(a), State(a),
        }
    }
}

mod selector_attribute {
    use super::wire;
    use crate::style::selector::{AttrCase, AttrOp, AttrSel};

    wire! {
        struct AttrSel { name, op, case }
        enum AttrOp { Exists, Equals(a), Includes(a), DashMatch(a), Prefix(a), Suffix(a), Substring(a) }
        enum AttrCase { Sensitive, AsciiInsensitive, HtmlAsciiInsensitive }
    }
}

mod selector_filtered {
    use super::wire;
    use crate::style::selector::FilteredNth;

    wire! {
        struct FilteredNth { a, b, last, of }
    }
}

mod selector_has {
    use super::wire;
    use crate::style::selector::Has;

    wire! {
        struct Has(a)
    }
}

mod selector_logical {
    use super::wire;
    use crate::style::selector::Logical;

    wire! {
        enum Logical { Not(a), Is(a), Where(a) }
    }
}

mod sheet {
    use super::wire;
    use crate::style::sheet::{Declaration, Layer, LayerDeclaration, Moment, Origin, Rule};

    wire! {
        enum Origin { UserAgent, User, Author }
        enum Moment { Always, Starting, Exit }
        struct Rule { media, container, scope, layer, moment, selectors, declarations, span }
        struct Layer { parent, name }
        struct LayerDeclaration { layer, media }
        struct Declaration { decl, span, important }
    }
}

mod transition {
    use super::wire;
    use crate::style::transition::{Animatable, Easing, StepPosition, TransitionBehavior, TransitionProperty};

    wire! {
        enum Easing { CubicBezier(a), Steps(a, b), Linear(a) }
        enum TransitionProperty { All, One(a), Many(a), Custom(a), FontSize, Display, Visibility, Other(a) }
        enum TransitionBehavior { Normal, AllowDiscrete }
        enum StepPosition { Start, End, None, Both }
        enum Animatable {
            Color, BackgroundColor, BorderTopColor, BorderRightColor, BorderBottomColor, BorderLeftColor, Opacity,
            Transform, BorderTopLeftRadius, BorderTopRightRadius, BorderBottomRightRadius, BorderBottomLeftRadius,
            BoxShadow, TextShadow, Filter, TextFillColor, TextStrokeColor, TextStrokeWidth, NavUp, NavRight, NavDown,
            NavLeft, BackdropFilter, StrokeDashoffset, Cx, Cy, R, Rx, Ry, X, Y, OffsetDistance, OffsetRotate,
            ClipPath, HostBend, BackgroundImage, CornerTopLeftShape, CornerTopRightShape, CornerBottomRightShape,
            CornerBottomLeftShape, BackgroundPositionX, BackgroundPositionY, BackgroundSize, MaskPosition, MaskSize,
            MaskImage, BorderImageSource, Width, Height, MinWidth, MinHeight, MaxWidth, MaxHeight, Top, Right, Bottom, Left, MarginTop,
            MarginRight, MarginBottom, MarginLeft, PaddingTop, PaddingRight, PaddingBottom, PaddingLeft, RowGap,
            ColumnGap, FlexBasis, FlexGrow, FlexShrink, Place,
        }
    }
}

mod view_transition {
    use super::wire;
    use crate::style::view_transition::ViewName;

    wire! {
        enum ViewName { None, Element, Named(a) }
    }
}

mod values {
    use super::wire;
    use crate::style::values::{
        BgImage, BgRepeat, BgSize, Breadth, Color, ColorValue, FilterFn, Gradient, GradientKind, GradientStop,
        GridArea, GridAreas, GridLine, ImageOption, LengthAuto, NamedLine, RadialSize, Repeat, Shadow, Size, Track,
        TrackSize, TransformFn,
    };

    wire! {
        enum TransformFn {
            Translate(a, b), Scale(a, b), Rotate(a), Skew(a, b), Matrix(a), TranslateZ(a), ScaleZ(a),
            Rotate3d(a, b, c, d), Perspective(a), Matrix3d(a),
        }
        enum LengthAuto { Auto, Length(a) }
        enum Size { Auto, None, Length(a), MinContent, MaxContent, FitContent, Stretch, Content, TwoRows, FitContentLimit(a) }
        enum Track { Single(a), Repeat(a, b), Names(a), Subgrid }
        struct GridAreas { rows, columns, areas }
        enum TrackSize { MinMax(a, b), FitContent(a) }
        enum GridLine { Auto, Line(a), Span(a), Named(a) }
        enum ColorValue { Color(a), CurrentColor }
        enum BgImage { Gradient(a), Url(a), Set(a) }
        struct ImageOption { image, density, readable }
        enum BgSize { Size(a, b), Cover, Contain }
        enum BgRepeat { Repeat, NoRepeat, Space, Round }
        struct Shadow { inset, x, y, blur, spread, color }
        enum FilterFn {
            Blur(a), Brightness(a), Contrast(a), Grayscale(a), HueRotate(a), Invert(a), Opacity(a), Saturate(a),
            Sepia(a), DropShadow(a),
        }
        struct Color { r, g, b, a }
        enum Repeat { Count(a), AutoFill, AutoFit }
        struct GridArea { name, row_start, row_end, column_start, column_end }
        enum Breadth { Length(a), Fr(a), Auto, MinContent, MaxContent }
        struct NamedLine { name, index, span }
        struct Gradient { kind, stops, repeating, mixing }
        enum GradientKind { Linear { angle, to_corner, keyword }, Radial { circle, size, center }, Conic { from, center } }
        struct GradientStop { color, position }
        enum RadialSize { ClosestSide, ClosestCorner, FarthestSide, FarthestCorner, Radii(a, b) }
    }
}

mod values_color_fns {
    use super::wire;
    use crate::style::values::{Hue, Mixing};

    wire! {
        enum Hue { Shorter, Longer, Increasing, Decreasing }
        struct Mixing { space, hue }
    }
}

mod values_color_spaces {
    use super::wire;
    use crate::style::values::Space;

    wire! {
        enum Space {
            Srgb, SrgbLinear, DisplayP3, A98Rgb, ProphotoRgb, Rec2020, XyzD50, XyzD65, Lab, Lch, Oklab, Oklch, Hsl,
            Hwb,
        }
    }
}

mod shape {
    use super::wire;
    use crate::style::computed::{ShapeBox, ShapeOutside};
    use crate::style::props::ShapeDecl;
    use crate::style::shape::{ArcRadii, Control, ControlFrom, End, ShapeCommand, ShapePath};

    wire! {
        enum ShapeDecl { Outside(a), Margin(a), Threshold(a) }
        enum ShapeOutside { None, Box(a), Shape(a, b), Image(a) }
        enum ShapeBox { Margin, Border, HalfBorder, Padding, Content }
        struct ShapePath { from, commands }
        struct End { by, at }
        enum ControlFrom { Origin, Start, End }
        struct Control { from, at }
        enum ArcRadii { Circle(a), Ellipse(a) }
        enum ShapeCommand {
            Move(a), Line(a), HLine { by, x }, VLine { by, y }, Curve { end, first, second }, Smooth { end, control },
            Arc { end, radii, clockwise, large, rotate }, Close,
        }
    }
}

mod aligned {
    use super::super::wire::{Reader, Wire, Writer};
    use crate::style::computed::Aligned;

    impl<T: Wire> Wire for Aligned<T> {
        fn write(&self, w: &mut Writer<'_>) {
            let Self { keyword, safety } = self;
            keyword.write(w);
            safety.write(w);
        }
        fn read(r: &mut Reader<'_>) -> Option<Self> {
            let (keyword, safety) = <_>::read(r)?;
            Some(Aligned { keyword, safety })
        }
    }
}

mod property_value {
    use super::wire;
    use crate::style::property::{Item, Value};

    wire! {
        enum Value { Raw(a), One(a), List(a, b) }
        enum Item {
            Length(a), Percentage(a), Mixed(a, b), Number(a), Integer(a), Angle(a), Time(a), Resolution(a), Color(a),
            Ident(a), String(a)
        }
    }
}

//! SVG's presentation properties' computed values: paint, rules, markers' shapes, clips and masks.

use std::sync::Arc;

use crate::values::{Color, ColorValue, Gradient, Length};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

/// Where an svg `text` chunk sits on its `x`: its start, middle or end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAnchor {
    Start,
    Middle,
    End,
}

/// Which line of svg text sits on its `y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DominantBaseline {
    /// The alphabetic baseline (`auto`, `alphabetic`).
    Alphabetic,
    /// Half the x-height above the baseline, taken as a quarter of an em (an x-height of half an em).
    Middle,
    /// Midway between the ascent and the descent.
    Central,
    /// The hanging baseline, taken as 80% of the ascent.
    Hanging,
    /// The top of the ascent (`text-top`, `text-before-edge`).
    TextTop,
    /// The bottom of the descent (`text-bottom`, `text-after-edge`, `ideographic`).
    TextBottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineCap {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

/// How svg shapes are painted: SVG's `fill` and `stroke` properties, all inherited. Shared between elements
/// until one sets them.
/// What an svg shape's `fill` or `stroke` paints with.
#[derive(Clone, Debug, PartialEq)]
pub enum SvgFill {
    None,
    Color(ColorValue),
    /// A gradient by its element's id, and what to paint when there's no such gradient (nothing, without one).
    Url {
        id: Arc<str>,
        fallback: Option<ColorValue>,
    },
}

/// `clip-path`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ClipPathValue {
    #[default]
    None,
    /// `url(#id)`: the `clipPath` element with that id.
    Url(Arc<str>),
    /// A basic shape, in the element's border box (an svg shape's bounding box).
    Shape(Arc<BasicShape>),
}

/// `mask` and `mask-image`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum MaskValue {
    #[default]
    None,
    /// `url(#id)`: the svg `mask` element with that id.
    Url(Arc<str>),
    /// A gradient, whose alpha masks the border box.
    Image(Arc<Gradient>),
}

/// `mask-type`: whether a `mask` element masks by its luminance or its alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskType {
    #[default]
    Luminance,
    Alpha,
}

/// A CSS basic shape. Percentages are of the reference box: x of its width, y of its height, and a circle's radius
/// of its diagonal over the square root of 2.
#[derive(Clone, Debug, PartialEq)]
pub enum BasicShape {
    /// Insets from the top, right, bottom and left, and the corner radii from the top left on.
    Inset {
        insets: [Length; 4],
        radii: [Length; 4],
    },
    Circle {
        radius: ShapeRadius,
        at: (Length, Length),
    },
    Ellipse {
        rx: ShapeRadius,
        ry: ShapeRadius,
        at: (Length, Length),
    },
    Polygon {
        rule: FillRule,
        points: Arc<[(Length, Length)]>,
    },
    /// SVG path data, in pixels from the reference box's corner.
    Path {
        rule: FillRule,
        d: Arc<str>,
    },
}

/// A circle's or ellipse's radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShapeRadius {
    Length(Length),
    ClosestSide,
    FarthestSide,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SvgPaint {
    pub fill: SvgFill,
    pub fill_rule: FillRule,
    /// How a `clipPath`'s shape decides what's inside.
    pub clip_rule: FillRule,
    pub fill_opacity: f32,
    pub stroke: SvgFill,
    /// In user units; a percentage is of the viewport's diagonal over the square root of 2.
    pub stroke_width: Length,
    pub stroke_linecap: LineCap,
    pub stroke_linejoin: LineJoin,
    pub stroke_miterlimit: f32,
    pub stroke_opacity: f32,
    /// Dash and gap lengths, in user units; empty is `none`.
    pub stroke_dasharray: Arc<[Length]>,
    pub stroke_dashoffset: Length,
    /// A gradient stop's color and opacity. (Inherited here, where SVG doesn't inherit them; it only differs for a
    /// stop inside an element that sets them.)
    pub stop_color: ColorValue,
    pub stop_opacity: f32,
    pub text_anchor: TextAnchor,
    pub dominant_baseline: DominantBaseline,
}

impl SvgPaint {
    pub(super) fn initial() -> SvgPaint {
        SvgPaint {
            fill: SvgFill::Color(ColorValue::Color(Color::BLACK)),
            fill_rule: FillRule::NonZero,
            clip_rule: FillRule::NonZero,
            fill_opacity: 1.0,
            stroke: SvgFill::None,
            stroke_width: Length::Px(1.0),
            stroke_linecap: LineCap::Butt,
            stroke_linejoin: LineJoin::Miter,
            stroke_miterlimit: 4.0,
            stroke_opacity: 1.0,
            stroke_dasharray: Arc::from([]),
            stroke_dashoffset: Length::ZERO,
            stop_color: ColorValue::Color(Color::BLACK),
            stop_opacity: 1.0,
            text_anchor: TextAnchor::Start,
            dominant_baseline: DominantBaseline::Alphabetic,
        }
    }
}

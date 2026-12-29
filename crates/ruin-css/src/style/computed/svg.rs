//! SVG's presentation properties' computed values: paint, rules, markers' shapes, clips and masks.

use std::sync::Arc;

use super::ShapeBox;
use crate::style::shape::ShapePath;
use crate::style::values::{Color, ColorValue, Gradient, Length, LengthAuto};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

/// What `paint-order` puts in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintLayer {
    Fill,
    Stroke,
    Markers,
}

/// `paint-order`: the fill, the stroke and the markers, first drawn to last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaintOrder(pub [PaintLayer; 3]);

impl PaintOrder {
    /// `normal`: the fill, then the stroke, then the markers.
    pub const NORMAL: PaintOrder = PaintOrder([PaintLayer::Fill, PaintLayer::Stroke, PaintLayer::Markers]);

    /// The order the layers named (each at most once) start, the rest after them in their normal order.
    pub fn of(named: &[PaintLayer]) -> PaintOrder {
        let mut order = PaintOrder::NORMAL.0;
        let rest = PaintOrder::NORMAL.0.into_iter().filter(|l| !named.contains(l));
        for (slot, layer) in order.iter_mut().zip(named.iter().copied().chain(rest)) {
            *slot = layer;
        }
        PaintOrder(order)
    }

    /// Whether the stroke is drawn under the fill.
    pub fn stroke_first(self) -> bool {
        let at = |l: PaintLayer| self.0.iter().position(|&m| m == l);
        at(PaintLayer::Stroke) < at(PaintLayer::Fill)
    }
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

/// `clip-path`, and the older `clip` with it, as so few elements have one.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ClipPathValue {
    #[default]
    None,
    /// `url(#id)`: the `clipPath` element with that id.
    Url(Arc<str>),
    /// A basic shape, in that box of the element's.
    Shape(Arc<BasicShape>, GeometryBox),
    /// That box, with its rounded corners.
    Box(GeometryBox),
    /// `clip: rect()`, and the `clip-path` beside it.
    Clipped(Arc<ClipRect>),
}

/// `clip: rect()` of an element: what an absolutely positioned box shows of itself and all that's in it.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipRect {
    /// Where its top, right, bottom and left edges are, from the top and the left of the border box; `auto` is that
    /// box's own edge.
    pub edges: [LengthAuto; 4],
    /// `clip-path`, never another of these.
    pub path: ClipPathValue,
}

impl ClipPathValue {
    /// `clip-path` alone.
    #[inline]
    pub fn path(&self) -> &ClipPathValue {
        match self {
            Self::Clipped(c) => &c.path,
            v => v,
        }
    }

    /// The edges of `clip: rect()`, or `None` for `auto`.
    pub fn rect(&self) -> Option<&[LengthAuto; 4]> {
        match self {
            Self::Clipped(c) => Some(&c.edges),
            _ => None,
        }
    }

    /// Sets `clip-path`, and leaves `clip` as it is.
    pub fn set_path(&mut self, path: ClipPathValue) {
        match self {
            Self::Clipped(c) => Arc::make_mut(c).path = path,
            v => *v = path,
        }
    }

    /// Sets `clip`, and leaves `clip-path` as it is.
    pub fn set_rect(&mut self, edges: Option<[LengthAuto; 4]>) {
        let path = self.path().clone();
        *self = match edges {
            Some(edges) => Self::Clipped(Arc::new(ClipRect { edges, path })),
            None => path,
        };
    }
}

/// The box a `clip-path` is, or its shape is in: `<geometry-box>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryBox {
    Margin,
    #[default]
    Border,
    /// Along the middle of the borders.
    HalfBorder,
    Padding,
    Content,
    /// An svg element's bounds, without its stroke.
    Fill,
    /// An svg element's bounds, with its stroke.
    Stroke,
    /// The svg viewport an svg element is in.
    View,
}

impl GeometryBox {
    /// The box it is of an element with a CSS box, which has none of the svg ones.
    pub fn of_css_box(self) -> ShapeBox {
        match self {
            Self::Margin => ShapeBox::Margin,
            Self::Border | Self::Stroke | Self::View => ShapeBox::Border,
            Self::HalfBorder => ShapeBox::HalfBorder,
            Self::Padding => ShapeBox::Padding,
            Self::Content | Self::Fill => ShapeBox::Content,
        }
    }

    /// The box it is of an svg element, which has none of the CSS ones: `Fill`, `Stroke` or `View`.
    pub fn of_svg(self) -> GeometryBox {
        match self {
            Self::Margin | Self::Border | Self::HalfBorder | Self::Stroke => Self::Stroke,
            Self::Padding | Self::Content | Self::Fill => Self::Fill,
            Self::View => Self::View,
        }
    }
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
    /// Insets from the top, right, bottom and left, and the corner radii, across and down, from the top left on.
    Inset {
        insets: [Length; 4],
        radii: [[Length; 2]; 4],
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
        /// The radius its corners are rounded by, as far as their sides leave room for.
        round: Length,
        points: Arc<[(Length, Length)]>,
    },
    /// SVG path data, in pixels from the reference box's corner.
    Path {
        rule: FillRule,
        d: Arc<str>,
    },
    Shape {
        rule: FillRule,
        path: Arc<ShapePath>,
    },
}

/// A circle's or ellipse's radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShapeRadius {
    Length(Length),
    ClosestSide,
    FarthestSide,
    ClosestCorner,
    FarthestCorner,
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
    /// The order a shape's (or text's) fill, stroke and markers are drawn in, first to last.
    pub paint_order: PaintOrder,
    /// `marker-start`, `marker-mid` and `marker-end`: the id of the `marker` drawn at a path's first vertex, its
    /// others, and its last; `None` for `none`.
    pub markers: [Option<Arc<str>>; 3],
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
            paint_order: PaintOrder::NORMAL,
            markers: [None, None, None],
        }
    }
}

/// An svg shape's geometry properties, `cx`, `cy`, `r`, `rx`, `ry`, `x` and `y`, and its `vector-effect`: as CSS
/// sets them or their presentation attributes do. Not inherited. Each length is in user units; a percentage is of the viewport's
/// width (`cx`, `rx`, `x`), its height (`cy`, `ry`, `y`) or its diagonal over the square root of 2 (`r`).
#[derive(Clone, Debug, PartialEq)]
pub struct SvgGeometry {
    pub cx: Length,
    pub cy: Length,
    pub r: Length,
    /// `None` is `auto`: the other radius, or 0 where neither is set.
    pub rx: Option<Length>,
    pub ry: Option<Length>,
    pub x: Length,
    pub y: Length,
    /// `vector-effect: non-scaling-stroke`: the stroke's width and dashes are the page's units, whatever the
    /// shape's transforms and viewBox scale it by.
    pub non_scaling_stroke: bool,
}

/// One of the geometry properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Geometry {
    Cx,
    Cy,
    R,
    Rx,
    Ry,
    X,
    Y,
}

impl Geometry {
    pub const ALL: [Geometry; 7] = [
        Geometry::Cx,
        Geometry::Cy,
        Geometry::R,
        Geometry::Rx,
        Geometry::Ry,
        Geometry::X,
        Geometry::Y,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Geometry::Cx => "cx",
            Geometry::Cy => "cy",
            Geometry::R => "r",
            Geometry::Rx => "rx",
            Geometry::Ry => "ry",
            Geometry::X => "x",
            Geometry::Y => "y",
        }
    }

    pub fn from_name(name: &str) -> Option<Geometry> {
        Geometry::ALL.into_iter().find(|g| g.name() == name)
    }

    /// Whether it can be `auto`.
    pub fn has_auto(self) -> bool {
        matches!(self, Geometry::Rx | Geometry::Ry)
    }
}

impl Default for SvgGeometry {
    fn default() -> SvgGeometry {
        let z = Length::ZERO;
        SvgGeometry {
            cx: z,
            cy: z,
            r: z,
            rx: None,
            ry: None,
            x: z,
            y: z,
            non_scaling_stroke: false,
        }
    }
}

impl SvgGeometry {
    /// Property `g`'s value; `None` is `auto`.
    pub fn get(&self, g: Geometry) -> Option<Length> {
        match g {
            Geometry::Cx => Some(self.cx),
            Geometry::Cy => Some(self.cy),
            Geometry::R => Some(self.r),
            Geometry::Rx => self.rx,
            Geometry::Ry => self.ry,
            Geometry::X => Some(self.x),
            Geometry::Y => Some(self.y),
        }
    }

    /// Sets property `g`; `None` is `auto`, which only `rx` and `ry` take (the others take 0).
    pub fn set(&mut self, g: Geometry, v: Option<Length>) {
        let or_zero = v.unwrap_or(Length::ZERO);
        match g {
            Geometry::Cx => self.cx = or_zero,
            Geometry::Cy => self.cy = or_zero,
            Geometry::R => self.r = or_zero,
            Geometry::Rx => self.rx = v,
            Geometry::Ry => self.ry = v,
            Geometry::X => self.x = or_zero,
            Geometry::Y => self.y = or_zero,
        }
    }
}

//! Transitions: which properties animate when they change, for how long and along what curve, and the values
//! they animate between. Tracks share timing between document, CPU renderer and shader evaluators (see
//! `docs/design.md`, Animation). Shader-supported values have twins of [`Easing::at`] and [`AnimatedValue::mix`]
//! in `paint.wgsl`. The render core evaluates transforms and some effect parameters; the document samples
//! discrete text widths before paint and navigation routes during input.

use std::sync::Arc;

use crate::dom::NodeId;

use crate::style::computed::{ComputedStyle, Geometry, SvgGeometry};
use crate::style::corner;
use crate::style::values::{Color, Length, LengthCtx, TransformFn};

#[cfg(test)]
mod border;
pub mod clip;
mod compose;
pub mod filter;
pub mod image;
pub mod layout;
pub mod radius;
pub mod shadow;
pub mod tiles;
mod transform;

pub use compose::compose;
pub use layout::{LayoutSample, LayoutSamples, LayoutValue, LayoutValues};
pub use transform::{
    MAX_PRIMS, Op, Ops, Prim, TransformValue, concat, decompose, plane_scales, transform_pair, transform_stops,
};

/// A supported animated property. Discrete document properties are sampled before paint/input; layout
/// properties (from [`Animatable::Width`] on) before layout ([`LayoutSamples`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Animatable {
    /// `color`, which the text of descendants that inherit it follows.
    Color,
    BackgroundColor,
    BorderTopColor,
    BorderRightColor,
    BorderBottomColor,
    BorderLeftColor,
    Opacity,
    /// `transform`, its functions mixed one by one where the two lists match, as matrices where they don't.
    Transform,
    /// Circular corner longhands, before joint overlap reduction.
    BorderTopLeftRadius,
    BorderTopRightRadius,
    BorderBottomRightRadius,
    BorderBottomLeftRadius,
    BoxShadow,
    TextShadow,
    Filter,
    /// The text foreground, independently of color and its other consumers.
    TextFillColor,
    TextStrokeColor,
    TextStrokeWidth,
    NavUp,
    NavRight,
    NavDown,
    NavLeft,
    BackdropFilter,
    /// An svg shape's `stroke-dashoffset`: drawing a line on is a dash this slides along it.
    StrokeDashoffset,
    /// An svg shape's geometry: `cx`, `cy`, `r`, `rx`, `ry`, `x` and `y`.
    Cx,
    Cy,
    R,
    Rx,
    Ry,
    X,
    Y,
    /// `offset-distance` and `offset-rotate`: where along its `offset-path` a box is, and how it's turned there.
    /// Paint samples them each frame and rewrites the box's transform.
    OffsetDistance,
    OffsetRotate,
    /// `clip-path`, two shapes of a kind mixed length by length ([`clip::ClipValue`]). Paint samples it each frame.
    ClipPath,
    /// The page's `-ruin-bend`, which the app reads each frame (`Document::curve`).
    Bend,
    /// `-ruin-layout`, Ruin's own: where layout put the element's box and how big it made it, whatever moved it. Not one of
    /// [`Animatable::ALL`], as no declaration sets it and `all` doesn't take it in: a transition names it. Paint draws
    /// the box from where it was to where it is ([`AnimatedValue::Place`]), and nothing is laid out again.
    Place,
    /// `background-image`: gradients mixed part by part, other images faded across ([`image::ImagesValue`]). Paint
    /// samples it each frame.
    BackgroundImage,
    /// The `corner-*-shape` longhands, from one curve to another by where they cross the corner's diagonal
    /// ([`corner::CornerShape::half`]). Paint samples them each frame.
    CornerTopLeftShape,
    CornerTopRightShape,
    CornerBottomRightShape,
    CornerBottomLeftShape,
    /// `background-position`'s axes, `background-size`, `mask-position` and `mask-size`: where images are and how big
    /// their tiles are ([`tiles`]). Paint samples them, and the two after them, each frame.
    BackgroundPositionX,
    BackgroundPositionY,
    BackgroundSize,
    MaskPosition,
    MaskSize,
    /// One image each, mixed as a background's are ([`image::SoleImage`]).
    MaskImage,
    BorderImageSource,
    // Layout properties, last, so an element's paint tracks come before them.
    Width,
    Height,
    MinWidth,
    MinHeight,
    MaxWidth,
    MaxHeight,
    Top,
    Right,
    Bottom,
    Left,
    MarginTop,
    MarginRight,
    MarginBottom,
    MarginLeft,
    PaddingTop,
    PaddingRight,
    PaddingBottom,
    PaddingLeft,
    RowGap,
    ColumnGap,
    FlexBasis,
    FlexGrow,
    FlexShrink,
}

impl Animatable {
    pub const ALL: [Animatable; 70] = [
        Animatable::Color,
        Animatable::BackgroundColor,
        Animatable::BorderTopColor,
        Animatable::BorderRightColor,
        Animatable::BorderBottomColor,
        Animatable::BorderLeftColor,
        Animatable::Opacity,
        Animatable::Transform,
        Animatable::BorderTopLeftRadius,
        Animatable::BorderTopRightRadius,
        Animatable::BorderBottomRightRadius,
        Animatable::BorderBottomLeftRadius,
        Animatable::BoxShadow,
        Animatable::TextShadow,
        Animatable::Filter,
        Animatable::TextFillColor,
        Animatable::TextStrokeColor,
        Animatable::TextStrokeWidth,
        Animatable::NavUp,
        Animatable::NavRight,
        Animatable::NavDown,
        Animatable::NavLeft,
        Animatable::BackdropFilter,
        Animatable::StrokeDashoffset,
        Animatable::Cx,
        Animatable::Cy,
        Animatable::R,
        Animatable::Rx,
        Animatable::Ry,
        Animatable::X,
        Animatable::Y,
        Animatable::OffsetDistance,
        Animatable::OffsetRotate,
        Animatable::ClipPath,
        Animatable::Bend,
        Animatable::BackgroundImage,
        Animatable::CornerTopLeftShape,
        Animatable::CornerTopRightShape,
        Animatable::CornerBottomRightShape,
        Animatable::CornerBottomLeftShape,
        Animatable::BackgroundPositionX,
        Animatable::BackgroundPositionY,
        Animatable::BackgroundSize,
        Animatable::MaskPosition,
        Animatable::MaskSize,
        Animatable::MaskImage,
        Animatable::BorderImageSource,
        Animatable::Width,
        Animatable::Height,
        Animatable::MinWidth,
        Animatable::MinHeight,
        Animatable::MaxWidth,
        Animatable::MaxHeight,
        Animatable::Top,
        Animatable::Right,
        Animatable::Bottom,
        Animatable::Left,
        Animatable::MarginTop,
        Animatable::MarginRight,
        Animatable::MarginBottom,
        Animatable::MarginLeft,
        Animatable::PaddingTop,
        Animatable::PaddingRight,
        Animatable::PaddingBottom,
        Animatable::PaddingLeft,
        Animatable::RowGap,
        Animatable::ColumnGap,
        Animatable::FlexBasis,
        Animatable::FlexGrow,
        Animatable::FlexShrink,
    ];

    pub const NAVIGATION: [Self; 4] = [Self::NavUp, Self::NavRight, Self::NavDown, Self::NavLeft];

    /// Whether it's laid out: sampled into [`LayoutSamples`] at each update, which lays its element out again.
    #[inline]
    pub fn is_layout(self) -> bool {
        self >= Self::Width
    }

    /// The svg geometry property it is, if it is one.
    pub fn geometry(self) -> Option<Geometry> {
        Some(match self {
            Self::Cx => Geometry::Cx,
            Self::Cy => Geometry::Cy,
            Self::R => Geometry::R,
            Self::Rx => Geometry::Rx,
            Self::Ry => Geometry::Ry,
            Self::X => Geometry::X,
            Self::Y => Geometry::Y,
            _ => return None,
        })
    }

    pub fn of_geometry(g: Geometry) -> Animatable {
        match g {
            Geometry::Cx => Self::Cx,
            Geometry::Cy => Self::Cy,
            Geometry::R => Self::R,
            Geometry::Rx => Self::Rx,
            Geometry::Ry => Self::Ry,
            Geometry::X => Self::X,
            Geometry::Y => Self::Y,
        }
    }

    pub fn is_filter(self) -> bool {
        matches!(self, Self::Filter | Self::BackdropFilter)
    }

    /// Its bit in a set of properties.
    #[doc(hidden)]
    #[inline]
    pub const fn bit(self) -> u128 {
        1 << self as u32
    }

    /// Whether this supported property can affect the styled box. Markers apply inherited
    /// text paint properties; keyframes must not bypass their box-property restrictions.
    pub fn applies_to(self, style: &ComputedStyle) -> bool {
        style.marker.is_none()
            || matches!(
                self,
                Self::Color | Self::TextShadow | Self::TextFillColor | Self::TextStrokeColor | Self::TextStrokeWidth
            )
    }

    /// These values switch at 50% of eased progress rather than interpolating.
    pub fn discrete(self) -> bool {
        self == Self::TextStrokeWidth || self.navigation_side().is_some()
    }

    pub fn navigation_side(self) -> Option<usize> {
        Self::NAVIGATION.iter().position(|p| *p == self)
    }

    pub const BORDER_COLORS: [Self; 4] = [
        Self::BorderTopColor,
        Self::BorderRightColor,
        Self::BorderBottomColor,
        Self::BorderLeftColor,
    ];

    pub fn border_side(self) -> Option<usize> {
        Self::BORDER_COLORS.iter().position(|p| *p == self)
    }

    pub const RADII: [Self; 4] = [
        Self::BorderTopLeftRadius,
        Self::BorderTopRightRadius,
        Self::BorderBottomRightRadius,
        Self::BorderBottomLeftRadius,
    ];

    /// What a transition changes in the box an inline element draws on each line it's on.
    #[doc(hidden)]
    pub const FRAGMENT: [Self; 9] = [
        Self::BackgroundColor,
        Self::BorderTopColor,
        Self::BorderRightColor,
        Self::BorderBottomColor,
        Self::BorderLeftColor,
        Self::BorderTopLeftRadius,
        Self::BorderTopRightRadius,
        Self::BorderBottomRightRadius,
        Self::BorderBottomLeftRadius,
    ];

    pub fn radius_corner(self) -> Option<usize> {
        Self::RADII.iter().position(|p| *p == self)
    }

    pub const CORNER_SHAPES: [Self; 4] = [
        Self::CornerTopLeftShape,
        Self::CornerTopRightShape,
        Self::CornerBottomRightShape,
        Self::CornerBottomLeftShape,
    ];

    pub fn shape_corner(self) -> Option<usize> {
        Self::CORNER_SHAPES.iter().position(|p| *p == self)
    }

    /// Supported animated longhands affected by a shorthand, in one timing-list slot.
    pub fn shorthand(name: &str) -> &'static [Self] {
        match name {
            "border-radius" => &Self::RADII,
            "corner-shape" => &Self::CORNER_SHAPES,
            "corner-top-shape" => &[Self::CornerTopLeftShape, Self::CornerTopRightShape],
            "corner-right-shape" => &[Self::CornerTopRightShape, Self::CornerBottomRightShape],
            "corner-bottom-shape" => &[Self::CornerBottomLeftShape, Self::CornerBottomRightShape],
            "corner-left-shape" => &[Self::CornerTopLeftShape, Self::CornerBottomLeftShape],
            "background" => &[
                Self::BackgroundColor,
                Self::BackgroundImage,
                Self::BackgroundPositionX,
                Self::BackgroundPositionY,
                Self::BackgroundSize,
            ],
            "background-position" => &[Self::BackgroundPositionX, Self::BackgroundPositionY],
            "mask" => &[Self::MaskImage, Self::MaskPosition, Self::MaskSize],
            "border-image" => &[Self::BorderImageSource],
            "border" | "border-color" => &Self::BORDER_COLORS,
            "border-top" => &[Self::BorderTopColor],
            "border-right" => &[Self::BorderRightColor],
            "border-bottom" => &[Self::BorderBottomColor],
            "border-left" => &[Self::BorderLeftColor],
            "-webkit-text-stroke" => &[Self::TextStrokeColor, Self::TextStrokeWidth],
            "offset" => &[Self::OffsetDistance, Self::OffsetRotate],
            name => layout::shorthand(name),
        }
    }

    /// Pending shorthands can affect more than one animated longhand.
    pub fn set_by(self, d: &crate::style::props::Decl) -> bool {
        use crate::style::props::Decl;
        match d {
            Decl::Pending { name, .. } | Decl::Wide(name, _) => {
                Self::shorthand(name).contains(&self) || Self::from_name(name) == Some(self)
            }
            // Any side: the box's writing mode and direction pick one.
            Decl::Logical(_, d) => crate::style::props::every_mapping(d).any(|d| Self::of_decl(&d) == Some(self)),
            Decl::BackgroundPosition(_) => Self::shorthand("background-position").contains(&self),
            _ => Self::of_decl(d) == Some(self),
        }
    }

    /// The property a declaration sets, if Ruin animates it (a keyframe can set it). `background-position` sets two
    /// ([`Self::set_by`]).
    pub fn of_decl(d: &crate::style::props::Decl) -> Option<Animatable> {
        use crate::style::props::Decl;
        match d {
            Decl::Color(_) => Some(Animatable::Color),
            Decl::TextStrokeWidth(_) => Some(Animatable::TextStrokeWidth),
            Decl::Navigation(side, _) => Self::NAVIGATION.get(*side).copied(),
            Decl::TextStrokeColor(_) => Some(Animatable::TextStrokeColor),
            Decl::TextFillColor(_) => Some(Animatable::TextFillColor),
            Decl::BackgroundColor(_) => Some(Animatable::BackgroundColor),
            Decl::BorderColor(side, _) => Self::BORDER_COLORS.get(*side).copied(),
            Decl::Opacity(_) => Some(Animatable::Opacity),
            Decl::Transform(_) | Decl::Translate(_) | Decl::Rotate(_) | Decl::Scale(_) => Some(Animatable::Transform),
            Decl::BorderRadius(corner, _) => Self::RADII.get(*corner).copied(),
            Decl::CornerShape(corner, _) => Self::CORNER_SHAPES.get(*corner).copied(),
            Decl::BoxShadow(_) => Some(Animatable::BoxShadow),
            Decl::TextShadow(_) => Some(Animatable::TextShadow),
            Decl::Filter(_) => Some(Animatable::Filter),
            Decl::BackdropFilter(_) => Some(Animatable::BackdropFilter),
            Decl::StrokeDashoffset(_) => Some(Animatable::StrokeDashoffset),
            Decl::Geometry(g, _) => Some(Animatable::of_geometry(*g)),
            Decl::OffsetDistance(_) => Some(Animatable::OffsetDistance),
            Decl::OffsetRotate(_) => Some(Animatable::OffsetRotate),
            Decl::ClipPath(_) => Some(Animatable::ClipPath),
            Decl::Bend(_) => Some(Animatable::Bend),
            Decl::BackgroundImage(_) => Some(Animatable::BackgroundImage),
            Decl::BackgroundPositionX(_) => Some(Animatable::BackgroundPositionX),
            Decl::BackgroundPositionY(_) => Some(Animatable::BackgroundPositionY),
            Decl::BackgroundSize(_) => Some(Animatable::BackgroundSize),
            Decl::Mask(_) => Some(Animatable::MaskImage),
            Decl::MaskPosition(_) => Some(Animatable::MaskPosition),
            Decl::MaskSize(_) => Some(Animatable::MaskSize),
            Decl::BorderImageSource(_) => Some(Animatable::BorderImageSource),
            Decl::Pending { name, .. } | Decl::Wide(name, _) => Animatable::from_name(name),
            d => layout::of_decl(d),
        }
    }

    /// The longhand `name` (lowercase) animates, if Ruin animates it. See [`Self::shorthand`] for groups.
    pub fn from_name(name: &str) -> Option<Animatable> {
        Some(match name {
            "color" => Animatable::Color,
            "-webkit-text-stroke" | "-webkit-text-stroke-color" => Animatable::TextStrokeColor,
            "-webkit-text-fill-color" => Animatable::TextFillColor,
            "-webkit-text-stroke-width" => Animatable::TextStrokeWidth,
            "nav-up" => Animatable::NavUp,
            "nav-right" => Animatable::NavRight,
            "nav-down" => Animatable::NavDown,
            "nav-left" => Animatable::NavLeft,
            "background-color" => Animatable::BackgroundColor,
            "border-top-color" => Animatable::BorderTopColor,
            "border-right-color" => Animatable::BorderRightColor,
            "border-bottom-color" => Animatable::BorderBottomColor,
            "border-left-color" => Animatable::BorderLeftColor,
            "opacity" => Animatable::Opacity,
            // The three that compose with `transform` animate with it.
            "transform" | "translate" | "rotate" | "scale" => Animatable::Transform,
            "box-shadow" => Animatable::BoxShadow,
            "text-shadow" => Animatable::TextShadow,
            "filter" => Animatable::Filter,
            "backdrop-filter" => Animatable::BackdropFilter,
            "stroke-dashoffset" => Animatable::StrokeDashoffset,
            "cx" => Animatable::Cx,
            "cy" => Animatable::Cy,
            "r" => Animatable::R,
            "rx" => Animatable::Rx,
            "ry" => Animatable::Ry,
            "x" => Animatable::X,
            "y" => Animatable::Y,
            "offset-distance" => Animatable::OffsetDistance,
            "offset-rotate" => Animatable::OffsetRotate,
            "clip-path" => Animatable::ClipPath,
            "-ruin-bend" => Animatable::Bend,
            "-ruin-layout" => Animatable::Place,
            "background-image" => Animatable::BackgroundImage,
            "background-position-x" => Animatable::BackgroundPositionX,
            "background-position-y" => Animatable::BackgroundPositionY,
            "background-size" => Animatable::BackgroundSize,
            "mask-position" => Animatable::MaskPosition,
            "mask-size" => Animatable::MaskSize,
            "mask-image" => Animatable::MaskImage,
            "border-image-source" => Animatable::BorderImageSource,
            "border-top-left-radius" => Animatable::BorderTopLeftRadius,
            "border-top-right-radius" => Animatable::BorderTopRightRadius,
            "border-bottom-right-radius" => Animatable::BorderBottomRightRadius,
            "border-bottom-left-radius" => Animatable::BorderBottomLeftRadius,
            "corner-top-left-shape" => Animatable::CornerTopLeftShape,
            "corner-top-right-shape" => Animatable::CornerTopRightShape,
            "corner-bottom-right-shape" => Animatable::CornerBottomRightShape,
            "corner-bottom-left-shape" => Animatable::CornerBottomLeftShape,
            name => return layout::from_name(name),
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Animatable::Color => "color",
            Animatable::TextFillColor => "-webkit-text-fill-color",
            Animatable::TextStrokeColor => "-webkit-text-stroke-color",
            Animatable::TextStrokeWidth => "-webkit-text-stroke-width",
            Animatable::NavUp => "nav-up",
            Animatable::NavRight => "nav-right",
            Animatable::NavDown => "nav-down",
            Animatable::NavLeft => "nav-left",
            Animatable::BackgroundColor => "background-color",
            Animatable::BorderTopColor => "border-top-color",
            Animatable::BorderRightColor => "border-right-color",
            Animatable::BorderBottomColor => "border-bottom-color",
            Animatable::BorderLeftColor => "border-left-color",
            Animatable::Opacity => "opacity",
            Animatable::Transform => "transform",
            Animatable::BorderTopLeftRadius => "border-top-left-radius",
            Animatable::BorderTopRightRadius => "border-top-right-radius",
            Animatable::BorderBottomRightRadius => "border-bottom-right-radius",
            Animatable::BorderBottomLeftRadius => "border-bottom-left-radius",
            Animatable::BoxShadow => "box-shadow",
            Animatable::TextShadow => "text-shadow",
            Animatable::Filter => "filter",
            Animatable::BackdropFilter => "backdrop-filter",
            Animatable::StrokeDashoffset => "stroke-dashoffset",
            Animatable::OffsetDistance => "offset-distance",
            Animatable::OffsetRotate => "offset-rotate",
            Animatable::ClipPath => "clip-path",
            Animatable::Bend => "-ruin-bend",
            Animatable::Place => "-ruin-layout",
            Animatable::BackgroundImage => "background-image",
            Animatable::BackgroundPositionX => "background-position-x",
            Animatable::BackgroundPositionY => "background-position-y",
            Animatable::BackgroundSize => "background-size",
            Animatable::MaskPosition => "mask-position",
            Animatable::MaskSize => "mask-size",
            Animatable::MaskImage => "mask-image",
            Animatable::BorderImageSource => "border-image-source",
            Animatable::CornerTopLeftShape => "corner-top-left-shape",
            Animatable::CornerTopRightShape => "corner-top-right-shape",
            Animatable::CornerBottomRightShape => "corner-bottom-right-shape",
            Animatable::CornerBottomLeftShape => "corner-bottom-left-shape",
            p => match p.geometry() {
                Some(g) => g.name(),
                None => layout::name(p),
            },
        }
    }
}

/// One entry of `transition-property`.
#[derive(Clone, Debug, PartialEq)]
pub enum TransitionProperty {
    /// `all`: every property Ruin animates.
    All,
    One(Animatable),
    /// A shorthand occupies one list slot but matches each of its longhands.
    Many(Arc<[Animatable]>),
    /// A custom property, `--name` (as written: custom property names are case-sensitive). Ruin animates those
    /// that are parameters of a registered effect, typed by it (`ruin::fx::effect::Param`); `all` covers them
    /// too.
    Custom(Arc<str>),
    /// `font-size`: it changes the size every length in `em` is measured against, so it runs like a registered
    /// custom property: each frame's size is cascaded into the element, which is restyled and laid out again.
    FontSize,
    /// `display`, with `allow-discrete`: what goes to `none` stays until the end (see [`crate::style::shown`]).
    Display,
    /// `visibility`: what goes to `hidden` is visible until the end.
    Visibility,
    /// A property Ruin doesn't animate: it changes at once. Its declaration is reported.
    Other(Arc<str>),
}

/// Whether transitions may start for discrete properties or incompatible value pairs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransitionBehavior {
    #[default]
    Normal,
    AllowDiscrete,
}

impl TransitionBehavior {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "normal" => Some(Self::Normal),
            "allow-discrete" => Some(Self::AllowDiscrete),
            _ => None,
        }
    }
}

mod linear;
pub use linear::LinearEasing;

/// An easing function: how far along a transition is, from how far through its duration it is.
#[derive(Clone, Debug, PartialEq)]
pub enum Easing {
    /// `cubic-bezier(x1, y1, x2, y2)`; `linear` and the named curves are ones too.
    CubicBezier([f32; 4]),
    /// `steps(count, position)`.
    Steps(u32, StepPosition),
    /// `linear()` with canonical input/output points.
    Linear(LinearEasing),
}

/// Where `steps()` jumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPosition {
    /// `jump-start` (`start`): at the start of each step.
    Start,
    /// `jump-end` (`end`): at the end of each step.
    End,
    /// `jump-none`: at neither end of the whole.
    None,
    /// `jump-both`: at both ends.
    Both,
}

impl Easing {
    pub const LINEAR: Easing = Easing::CubicBezier([0.0, 0.0, 1.0, 1.0]);
    pub const EASE: Easing = Easing::CubicBezier([0.25, 0.1, 0.25, 1.0]);
    pub const EASE_IN: Easing = Easing::CubicBezier([0.42, 0.0, 1.0, 1.0]);
    pub const EASE_OUT: Easing = Easing::CubicBezier([0.0, 0.0, 0.58, 1.0]);
    pub const EASE_IN_OUT: Easing = Easing::CubicBezier([0.42, 0.0, 0.58, 1.0]);

    /// Conservative output range for input progress in [0, 1].
    pub fn bounds(&self) -> [f32; 2] {
        match self {
            Self::CubicBezier([_, a, _, b]) => [a.min(*b).min(0.0), a.max(*b).max(1.0)],
            Self::Steps(..) => [0.0, 1.0],
            Self::Linear(curve) => curve.bounds(),
        }
    }

    /// The named easing `name` (lowercase), if it's one.
    pub fn named(name: &str) -> Option<Easing> {
        Some(match name {
            "linear" => Easing::LINEAR,
            "ease" => Easing::EASE,
            "ease-in" => Easing::EASE_IN,
            "ease-out" => Easing::EASE_OUT,
            "ease-in-out" => Easing::EASE_IN_OUT,
            "step-start" => Easing::Steps(1, StepPosition::Start),
            "step-end" => Easing::Steps(1, StepPosition::End),
            _ => return None,
        })
    }

    /// How far along at `t` of the way through, `t` clamped to 0 to 1 (a transition holds its ends). As
    /// `ease` in paint.wgsl: a curve is solved for `t` by bisection, a fixed number of halvings, so the two
    /// agree to within rounding.
    pub fn at(&self, t: f32) -> f32 {
        self.at_with_before(t, false)
    }

    /// As `at`, selecting the pre-jump value at discontinuities when filling before a forward
    /// animation or after a reverse animation.
    pub fn at_with_before(&self, t: f32, before: bool) -> f32 {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        match *self {
            Easing::CubicBezier([x1, y1, x2, y2]) => {
                // The ends are exact, whatever the curve.
                if (x1 == y1 && x2 == y2) || t == 0.0 || t == 1.0 {
                    return t;
                }
                let bezier = |a: f32, b: f32, s: f32| {
                    let r = 1.0 - s;
                    3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
                };
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                for _ in 0..BISECTIONS {
                    let mid = 0.5 * (lo + hi);
                    if bezier(x1, x2, mid) < t {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                bezier(y1, y2, 0.5 * (lo + hi))
            }
            Easing::Linear(ref curve) => curve.at(t, before),
            Easing::Steps(count, position) => {
                let n = count.max(1) as f32;
                let mut step = (t * n).floor();
                if matches!(position, StepPosition::Start | StepPosition::Both) {
                    step += 1.0;
                }
                let jumps = match position {
                    StepPosition::Start | StepPosition::End => n,
                    StepPosition::None => (n - 1.0).max(1.0),
                    StepPosition::Both => n + 1.0,
                };
                if before && (t * n).fract() == 0.0 {
                    step -= 1.0;
                }
                step.clamp(0.0, jumps) / jumps
            }
        }
    }
}

/// How many halvings [`Easing::at`] solves a curve with: past a millionth of the way through.
pub const BISECTIONS: u32 = 20;

/// `transition-property`, `-duration`, `-delay`, `-timing-function` and `-behavior`: each a list, the others' repeated to
/// as long as the properties' (as CSS has it).
#[derive(Clone, Debug, PartialEq)]
pub struct Transitions {
    /// Empty for `none`.
    pub property: Arc<[TransitionProperty]>,
    /// Seconds, none negative.
    pub duration: Arc<[f32]>,
    /// Seconds; negative starts partway.
    pub delay: Arc<[f32]>,
    pub easing: Arc<[Easing]>,
    pub behavior: Arc<[TransitionBehavior]>,
}

/// How one property transitions.
#[derive(Clone, Debug, PartialEq)]
pub struct Timing {
    /// Seconds.
    pub duration: f32,
    /// Seconds from the change to the start; negative starts partway.
    pub delay: f32,
    pub easing: Easing,
    pub behavior: TransitionBehavior,
}

impl Transitions {
    /// The initial value, `all 0s ease 0s`: nothing transitions.
    pub fn initial() -> Transitions {
        Transitions {
            property: Arc::from([TransitionProperty::All]),
            duration: Arc::from([0.0]),
            delay: Arc::from([0.0]),
            easing: Arc::from([Easing::EASE]),
            behavior: Arc::from([TransitionBehavior::Normal]),
        }
    }

    /// How `p` transitions, if it does: the last entry that names it (or `all`), when its duration and delay
    /// add up to more than nothing.
    pub fn of(&self, p: Animatable) -> Option<Timing> {
        // `all` is every property of the element's, and where it's laid out isn't one.
        if p == Animatable::Place {
            let i = self.property.iter().rposition(|q| *q == TransitionProperty::One(p))?;
            return self.timing_at(i);
        }
        self.timing(|q| match q {
            TransitionProperty::One(a) => *a == p,
            TransitionProperty::Many(a) => a.contains(&p),
            _ => false,
        })
        .filter(|t| !p.discrete() || t.behavior == TransitionBehavior::AllowDiscrete)
    }

    /// The bits ([`Animatable::bit`]) of the properties its list names, `all` naming all but [`Animatable::Place`]:
    /// [`Transitions::of`] any other is `None`.
    #[doc(hidden)]
    pub fn named(&self) -> u128 {
        self.property.iter().fold(0, |named, q| {
            named
                | match q {
                    TransitionProperty::All => !Animatable::Place.bit(),
                    TransitionProperty::One(p) => p.bit(),
                    TransitionProperty::Many(all) => all.iter().fold(0, |k, p| k | p.bit()),
                    _ => 0,
                }
        })
    }

    /// Whether the property list still covers a running transition. Changing timing or behavior only
    /// affects newly started transitions; it does not cancel one already running.
    pub fn covers(&self, p: Animatable) -> bool {
        self.property.iter().any(|q| match q {
            TransitionProperty::All => p != Animatable::Place,
            TransitionProperty::One(a) => *a == p,
            TransitionProperty::Many(a) => a.contains(&p),
            _ => false,
        })
    }

    pub fn covers_custom(&self, name: &str) -> bool {
        self.property
            .iter()
            .any(|q| matches!(q, TransitionProperty::All) || matches!(q, TransitionProperty::Custom(n) if **n == *name))
    }

    /// How custom property `name` (`--` and all) transitions, if it does: as [`Transitions::of`].
    pub fn of_custom(&self, name: &str) -> Option<Timing> {
        self.timing(|q| matches!(q, TransitionProperty::Custom(n) if **n == *name))
    }

    /// Whether the property list still covers a running `font-size` transition.
    pub fn covers_font_size(&self) -> bool {
        self.property
            .iter()
            .any(|q| matches!(q, TransitionProperty::All | TransitionProperty::FontSize))
    }

    /// How `font-size` transitions, if it does: as [`Transitions::of`].
    pub fn of_font_size(&self) -> Option<Timing> {
        self.timing(|q| matches!(q, TransitionProperty::FontSize))
    }

    /// Whether the property list still covers a running `display` transition.
    pub fn covers_display(&self) -> bool {
        self.property
            .iter()
            .any(|q| matches!(q, TransitionProperty::All | TransitionProperty::Display))
    }

    /// How `display` transitions, if it does: as [`Transitions::of`], with `allow-discrete` alone.
    pub fn of_display(&self) -> Option<Timing> {
        self.timing(|q| matches!(q, TransitionProperty::Display))
            .filter(|t| t.behavior == TransitionBehavior::AllowDiscrete)
    }

    /// Whether the property list still covers a running `visibility` transition.
    pub fn covers_visibility(&self) -> bool {
        self.property
            .iter()
            .any(|q| matches!(q, TransitionProperty::All | TransitionProperty::Visibility))
    }

    /// How `visibility` transitions, if it does: as [`Transitions::of`].
    pub fn of_visibility(&self) -> Option<Timing> {
        self.timing(|q| matches!(q, TransitionProperty::Visibility))
    }

    /// The timing of the last entry that's `all` or `names`, if it runs for any time.
    fn timing(&self, names: impl Fn(&TransitionProperty) -> bool) -> Option<Timing> {
        let i = self
            .property
            .iter()
            .rposition(|q| matches!(q, TransitionProperty::All) || names(q))?;
        self.timing_at(i)
    }

    /// The timing of entry `i`, if it runs for any time.
    fn timing_at(&self, i: usize) -> Option<Timing> {
        let at = |n: usize| i % n.max(1);
        let duration = self.duration.get(at(self.duration.len())).copied().unwrap_or(0.0);
        let delay = self.delay.get(at(self.delay.len())).copied().unwrap_or(0.0);
        let easing = self.easing.get(at(self.easing.len())).cloned().unwrap_or(Easing::EASE);
        (duration.max(0.0) + delay > 0.0).then_some(Timing {
            duration: duration.max(0.0),
            delay,
            easing,
            behavior: self.behavior.get(at(self.behavior.len())).copied().unwrap_or_default(),
        })
    }
}

/// An animatable property's value, as a transition animates it.
#[derive(Clone, Debug, PartialEq)]
pub enum AnimatedValue {
    /// A color repeated in all four components. The track's property selects its border side, if any.
    Colors([Color; 4]),
    Opacity(f32),
    /// A computed CSS length with discrete interpolation, sampled by document paint.
    TextStrokeWidth(f32),
    /// A directional route, sampled by document input; None is auto.
    Navigation(Option<crate::style::navigation::NavigationTarget>),
    /// A transform, about the origin (a track's [`Track::pivot`] moves it to the element's `transform-origin`).
    Transform(TransformValue),
    /// Corners in CSS pixels, an ellipse's two radii in one number ([`corner`]); overlap reduction follows
    /// interpolation.
    /// A styled longhand repeats its value; paint fills the other corners with static baselines
    /// before the command binding combines all independently animated corners.
    Radii([f32; 4]),
    /// Box-relative corner expressions; paint lowers these for each fragment before rendering.
    RadiusLengths(Arc<radius::RadiusValue>),
    Filters(Arc<[filter::FilterValue]>),
    FilterData(filter::FilterData),
    /// A shadow list, with lengths resolved and currentColor frozen at the style change.
    Shadows(Arc<[shadow::ShadowValue]>),
    /// A shadow list entry lowered for one draw, retaining absence and segment interpolation mode.
    ShadowItem(shadow::Item),
    /// A layout property's computed value, sampled by the document before layout.
    Layout(LayoutValue),
    /// A length an svg shape is drawn with (its `stroke-dashoffset`), its percentage left for paint to resolve
    /// against the viewport.
    SvgLength(LayoutValue),
    /// `offset-distance`, its percentage of the path's length left for paint, which knows the path.
    OffsetDistance(LayoutValue),
    /// `offset-rotate`: see [`OffsetRotate::mix`](crate::style::computed::OffsetRotate::mix).
    OffsetRotate(crate::style::computed::OffsetRotate),
    /// A corner's curve, by where it crosses the corner's diagonal ([`corner::CornerShape::half`]).
    CornerShape(f32),
    /// `clip-path`, its percentages left for paint, which knows the box.
    ClipPath(Arc<clip::ClipValue>),
    /// `-ruin-bend` in degrees; `None` is `auto`.
    Bend(Option<f32>),
    /// How far a box is drawn from where it's laid out, across and down, and how much wider and taller than it's laid
    /// out: a transition of `-ruin-layout` goes from what it was to nothing.
    Place([f32; 4]),
    /// `background-image`, its percentages left for paint, which knows each layer's tile.
    Images(Arc<image::ImagesValue>),
    /// `mask-image` and `border-image-source`, as `background-image`.
    SoleImage(Arc<image::SoleImage>),
    /// Places of images: each layer's along one axis of a background, or a mask's two axes.
    Positions(Arc<[clip::ClipLength]>),
    /// Sizes of images' tiles, a layer each.
    Sizes(Arc<[tiles::TileSize]>),
}

impl AnimatedValue {
    /// The same value in device pixels. Dimensionless values and colors stay the same.
    pub fn scaled(&self, scale: f32) -> Self {
        match *self {
            Self::TextStrokeWidth(v) => Self::TextStrokeWidth(v * scale),
            Self::Transform(t) => Self::Transform(t.scaled(scale)),
            Self::Radii(r) => Self::Radii(r.map(|v| corner::scale(v, scale))),
            Self::Shadows(ref shadows) => Self::Shadows(shadow::scaled(shadows, scale)),
            Self::ShadowItem(item) => Self::ShadowItem(item.scaled(scale)),
            Self::Filters(ref values) => Self::Filters(filter::scaled(values, scale)),
            Self::FilterData(v) => Self::FilterData(v.scaled(scale)),
            _ => self.clone(),
        }
    }

    /// Whether a transition goes from `self` to `to` little by little. Of a pair that doesn't mix (shadows of two kinds,
    /// `auto` and a length), the values switch halfway, and only with `allow-discrete`.
    pub fn interpolates(&self, to: &AnimatedValue) -> bool {
        match (self, to) {
            (Self::Shadows(a), Self::Shadows(b)) => shadow::compatible(a, b),
            (Self::Filters(a), Self::Filters(b)) => filter::compatible(a, b),
            // `auto`, a keyword or a nonlinear math function with a percentage, against anything else.
            (Self::Layout(a), Self::Layout(b)) => a.interpolates(b),
            (Self::OffsetDistance(a), Self::OffsetDistance(b)) => a.interpolates(b),
            (Self::OffsetRotate(a), Self::OffsetRotate(b)) => a.interpolates(b),
            (Self::ClipPath(a), Self::ClipPath(b)) => a.interpolates(b),
            // `auto` is the app's own, which isn't known here.
            (Self::Bend(a), Self::Bend(b)) => a.is_some() && b.is_some(),
            (Self::Images(a), Self::Images(b)) => a.interpolates(b),
            (Self::SoleImage(a), Self::SoleImage(b)) => a.interpolates(b),
            (Self::Positions(a), Self::Positions(b)) => tiles::positions_interpolate(a, b),
            (Self::Sizes(a), Self::Sizes(b)) => tiles::sizes_interpolate(a, b),
            _ => true,
        }
    }

    /// The value `e` of the way from `self` to `to` (`e` may pass 0 or 1, as an overshooting curve does). Colors
    /// mix premultiplied, as CSS mixes them, and as paint.wgsl's `track_color` does. Values of different kinds
    /// don't mix: `to` is taken.
    pub fn mix(&self, to: &AnimatedValue, e: f32) -> AnimatedValue {
        match (self, to) {
            (Self::TextStrokeWidth(_), Self::TextStrokeWidth(_)) | (Self::Navigation(_), Self::Navigation(_)) => {
                if e < 0.5 { self.clone() } else { to.clone() }
            }
            (AnimatedValue::Colors(a), AnimatedValue::Colors(b)) => {
                AnimatedValue::Colors(std::array::from_fn(|k| mix_color(a[k], b[k], e)))
            }
            (AnimatedValue::Opacity(a), AnimatedValue::Opacity(b)) => {
                AnimatedValue::Opacity((a + (b - a) * e).clamp(0.0, 1.0))
            }
            (AnimatedValue::Transform(a), AnimatedValue::Transform(b)) => AnimatedValue::Transform(a.mix(*b, e)),
            (AnimatedValue::Radii(a), AnimatedValue::Radii(b)) => {
                AnimatedValue::Radii(std::array::from_fn(|k| corner::mix(a[k], b[k], e)))
            }
            (AnimatedValue::RadiusLengths(a), AnimatedValue::RadiusLengths(b)) => {
                AnimatedValue::RadiusLengths(radius::RadiusValue::mix(a, b, e))
            }
            (AnimatedValue::Radii(a), AnimatedValue::RadiusLengths(b)) => {
                let a = Arc::new(radius::RadiusValue::Pixels(*a));
                AnimatedValue::RadiusLengths(radius::RadiusValue::mix(&a, b, e))
            }
            (AnimatedValue::RadiusLengths(a), AnimatedValue::Radii(b)) => {
                let b = Arc::new(radius::RadiusValue::Pixels(*b));
                AnimatedValue::RadiusLengths(radius::RadiusValue::mix(a, &b, e))
            }
            (AnimatedValue::Shadows(a), AnimatedValue::Shadows(b)) => AnimatedValue::Shadows(shadow::mix(a, b, e)),
            (AnimatedValue::ShadowItem(a), AnimatedValue::ShadowItem(b)) => AnimatedValue::ShadowItem(a.mix(*b, e)),
            (AnimatedValue::Filters(a), AnimatedValue::Filters(b)) => AnimatedValue::Filters(filter::mix(a, b, e)),
            (AnimatedValue::FilterData(a), AnimatedValue::FilterData(b)) => AnimatedValue::FilterData(a.mix(*b, e)),
            (AnimatedValue::Layout(a), AnimatedValue::Layout(b)) => AnimatedValue::Layout(a.mix(b, e)),
            (AnimatedValue::SvgLength(a), AnimatedValue::SvgLength(b)) => AnimatedValue::SvgLength(a.mix(b, e)),
            (AnimatedValue::OffsetDistance(a), AnimatedValue::OffsetDistance(b)) => {
                AnimatedValue::OffsetDistance(a.mix(b, e))
            }
            (AnimatedValue::OffsetRotate(a), AnimatedValue::OffsetRotate(b)) => {
                AnimatedValue::OffsetRotate(a.mix(b, e))
            }
            (AnimatedValue::CornerShape(a), AnimatedValue::CornerShape(b)) => {
                AnimatedValue::CornerShape((a + (b - a) * e).clamp(0.0, 1.0))
            }
            (AnimatedValue::ClipPath(a), AnimatedValue::ClipPath(b)) => AnimatedValue::ClipPath(a.mix(b, e)),
            (AnimatedValue::Bend(Some(a)), AnimatedValue::Bend(Some(b))) => AnimatedValue::Bend(Some(a + (b - a) * e)),
            (AnimatedValue::Bend(_), AnimatedValue::Bend(_)) => {
                if e < 0.5 {
                    self.clone()
                } else {
                    to.clone()
                }
            }
            (AnimatedValue::Place(a), AnimatedValue::Place(b)) => {
                AnimatedValue::Place(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * e))
            }
            (AnimatedValue::Images(a), AnimatedValue::Images(b)) => AnimatedValue::Images(a.mix(b, e)),
            (AnimatedValue::SoleImage(a), AnimatedValue::SoleImage(b)) => AnimatedValue::SoleImage(a.mix(b, e)),
            (AnimatedValue::Positions(a), AnimatedValue::Positions(b)) => {
                AnimatedValue::Positions(tiles::mix_positions(a, b, e))
            }
            (AnimatedValue::Sizes(a), AnimatedValue::Sizes(b)) => AnimatedValue::Sizes(tiles::mix_sizes(a, b, e)),
            _ => to.clone(),
        }
    }
}

/// `a` to `b`, `e` of the way, premultiplied, each channel kept within 0 to 1.
pub fn mix_color(a: Color, b: Color, e: f32) -> Color {
    let (pa, pb) = (
        [a.r * a.a, a.g * a.a, a.b * a.a, a.a],
        [b.r * b.a, b.g * b.a, b.b * b.a, b.a],
    );
    let m: [f32; 4] = std::array::from_fn(|k| (pa[k] + (pb[k] - pa[k]) * e).clamp(0.0, 1.0));
    if m[3] <= 0.0 {
        return Color::TRANSPARENT;
    }
    Color::rgba(
        (m[0] / m[3]).min(1.0),
        (m[1] / m[3]).min(1.0),
        (m[2] / m[3]).min(1.0),
        m[3],
    )
}

/// A running transition or keyframe animation of one property of one element. Renderers evaluate continuous
/// values without restyle or layout; discrete text widths repaint when their sampled geometry changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub node: NodeId,
    pub property: Animatable,
    pub from: AnimatedValue,
    pub to: AnimatedValue,
    /// The time it starts at (its delay after the change), in seconds of the document's clock.
    pub start: f64,
    /// Seconds: an animation's, one iteration.
    pub duration: f32,
    pub easing: Easing,
    /// A transform's pivot, `[x, y, x', y']`: its value turns about `(x', y')` and is then moved so that point
    /// lands on `(x, y)` (they differ by a translate the host added before the transform). It's in the
    /// coordinates its command is drawn in, so paint sets it in a display list's copy; zeros elsewhere.
    pub pivot: [f32; 4],
    /// The perspective a transform is seen through, its holder's `perspective` (see paint's
    /// `holder_perspective`): `[x, y, d]`, the eye `d` pixels in front of `(x, y)`, in the same coordinates as
    /// [`Track::pivot`]; `d` is 0 for none. Paint sets it with the pivot.
    pub perspective: [f32; 3],
    /// Corner bits retained after overlap reduction: TL, TR, BR, BL. Normally all four (15).
    pub radii_mask: u8,
    /// Device pixels per CSS pixel its keyframes' moves are drawn at: 1 until [`Track::scaled`] (`from` and `to`
    /// are scaled themselves; the keyframes are shared, and scaled as they're read).
    pub scale: f32,
    /// A keyframe animation's keyframes and how it plays; `from` and `to` are then both the element's own value,
    /// what's drawn while it has no effect. `None` for a transition.
    pub animation: Option<Arc<crate::style::animation::Animation>>,
}

impl Track {
    /// A transition's: how far along it is at `time`: `from` before it starts, `to` once it's over, and between,
    /// its easing of how far through it is. As paint.wgsl `track_at`.
    pub fn progress(&self, time: f64) -> f32 {
        if time < self.start {
            return 0.0;
        }
        if self.duration <= 0.0 || time >= self.start + f64::from(self.duration) {
            return 1.0;
        }
        let t = ((time - self.start) / f64::from(self.duration)) as f32;
        self.easing.at(t)
    }

    /// Whether one of a background's images that it goes from, to or through is a `url()` that `names` takes.
    pub fn shows_image(&self, names: impl Fn(&str) -> bool + Copy) -> bool {
        let shows = |v: &AnimatedValue| match v {
            AnimatedValue::Images(v) => v.shows(names),
            AnimatedValue::SoleImage(v) => matches!(&**v, image::SoleImage::Image(v) if v.shows(names)),
            _ => false,
        };
        let stops = self.animation.iter().flat_map(|a| a.stops.iter());
        shows(&self.from) || shows(&self.to) || stops.into_iter().any(|s| shows(&s.value))
    }

    /// Whether the colors it goes from, to and through are all opaque, so it's opaque at any time.
    pub fn opaque(&self) -> bool {
        let opaque = |v: &AnimatedValue| matches!(v, AnimatedValue::Colors(c) if c.iter().all(|c| c.a >= 1.0));
        let mut stops = self.animation.iter().flat_map(|a| a.stops.iter());
        opaque(&self.from) && opaque(&self.to) && stops.all(|s| opaque(&s.value))
    }

    /// Its value at `time`.
    pub fn at(&self, time: f64) -> AnimatedValue {
        match &self.animation {
            Some(a) => match a.segment_at(a.held.map_or(time - self.start, f64::from), self.duration) {
                Some((from, to, e)) => from.mix(to, e).scaled(self.scale),
                None => self.to.clone(),
            },
            None => self.from.mix(&self.to, self.progress(time)),
        }
    }

    /// When it's over: never for an animation that repeats forever or holds its end.
    pub fn end(&self) -> f64 {
        match &self.animation {
            Some(a) if a.fill.forwards() || a.held.is_some() => f64::INFINITY,
            Some(a) => self.start + a.length(self.duration),
            None => self.start + f64::from(self.duration),
        }
    }

    /// Whether its value may still change after `time` by the clock alone: not when it's paused, or holds its end.
    pub fn moving(&self, time: f64) -> bool {
        match &self.animation {
            Some(a) => a.held.is_none() && time < self.start + a.length(self.duration),
            // An update takes a finished transition away, and a host draws that frame.
            None => true,
        }
    }

    /// A transform's matrix at `time`, about its [`Track::pivot`]: what its command draws through then. `None`
    /// for any other property.
    pub fn transform_at(&self, time: f64) -> Option<[f32; 6]> {
        match self.at(time) {
            AnimatedValue::Transform(v) => Some(self.pivoted(&v.matrix())),
            _ => None,
        }
    }

    /// A transform's 4×4 matrix at `time`, about its [`Track::pivot`] and seen through its
    /// [`Track::perspective`]: what its command draws through then, before it's flattened. `None` for any other
    /// property.
    pub fn transform4_at(&self, time: f64) -> Option<crate::style::transform3d::M4> {
        match self.at(time) {
            AnimatedValue::Transform(v) => Some(self.placed(&v.matrix4())),
            _ => None,
        }
    }

    /// How little and how much a transform scales lengths in the plane over the whole track, whatever the time:
    /// at its ends and its keyframes, halfway between them, and as far past them as its easings go. 1 and 1 for
    /// one that only moves and turns, and for any other property.
    pub fn scales(&self) -> [f32; 2] {
        let mut out: Option<[f32; 2]> = None;
        let mut add = |from: &AnimatedValue, to: &AnimatedValue, easing: &Easing| {
            let (AnimatedValue::Transform(a), AnimatedValue::Transform(b)) = (from, to) else {
                return;
            };
            let mut at = |[lo, hi]: [f32; 2]| {
                let [least, most] = out.unwrap_or([lo, hi]);
                out = Some([least.min(lo), most.max(hi)]);
            };
            if a.keeps_size() && b.keeps_size() {
                at([1.0, 1.0]);
                return;
            }
            let [lo, hi] = easing.bounds();
            for e in [lo, 0.0, 0.5, 1.0, hi] {
                at(plane_scales(&a.mix(*b, e).matrix()));
            }
        };
        match &self.animation {
            Some(a) => {
                // Its element's own value, while it has no effect.
                add(&self.to, &self.to, &Easing::LINEAR);
                for pair in a.stops.windows(2) {
                    add(&pair[0].value, &pair[1].value, &pair[0].easing);
                }
            }
            None => add(&self.from, &self.to, &self.easing),
        }
        out.unwrap_or([1.0, 1.0])
    }

    /// Whether a transform scales, turns or slants things at any time, rather than only move them.
    pub fn reshapes(&self) -> bool {
        let does = |v: &AnimatedValue| matches!(v, AnimatedValue::Transform(t) if !t.only_moves());
        match &self.animation {
            Some(a) => does(&self.to) || a.stops.iter().any(|s| does(&s.value)),
            None => does(&self.from) || does(&self.to),
        }
    }

    /// `m` about the pivot, seen through the perspective ([`placed`]).
    pub fn placed(&self, m: &crate::style::transform3d::M4) -> crate::style::transform3d::M4 {
        placed(self.pivot, self.perspective, m)
    }

    /// `m` about the pivot.
    pub fn pivoted(&self, m: &[f32; 6]) -> [f32; 6] {
        let [x, y, ox, oy] = self.pivot;
        concat(&concat(&[1.0, 0.0, 0.0, 1.0, x, y], m), &[1.0, 0.0, 0.0, 1.0, -ox, -oy])
    }

    /// The same track at `s` device pixels per CSS pixel: a transform's moves and pivot scaled (what a scaled
    /// display list draws).
    pub fn scaled(&self, s: f32) -> Track {
        Track {
            from: self.from.scaled(s),
            to: self.to.scaled(s),
            pivot: self.pivot.map(|v| v * s),
            perspective: self.perspective.map(|v| v * s),
            scale: self.scale * s,
            ..self.clone()
        }
    }
}

/// The values of an element's animatable properties, as [`AnimatedValue`]s of them: what a transition starts
/// from when they change.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimatedValues {
    pub color: Color,
    pub text_fill_color: Color,
    pub text_stroke_color: Color,
    pub text_stroke_width: f32,
    pub navigation: crate::style::navigation::Navigation,
    pub background_color: Color,
    pub border_color: [Color; 4],
    pub opacity: f32,
    pub stroke_dashoffset: Length,
    pub offset_distance: Length,
    pub offset_rotate: crate::style::computed::OffsetRotate,
    pub clip_path: crate::style::computed::ClipPathValue,
    pub bend: Option<f32>,
    pub background_image: Option<Arc<[crate::style::values::BgImage]>>,
    pub background_position: Option<Arc<[(Length, Length)]>>,
    pub background_size: Option<Arc<[crate::style::values::BgSize]>>,
    pub mask: crate::style::computed::MaskValue,
    /// Its place and size are the ones that animate.
    pub mask_layer: Option<Arc<crate::style::computed::MaskLayer>>,
    /// Its source is what animates.
    pub border_image: Option<Arc<crate::style::border_image::BorderImage>>,
    /// An svg shape's geometry, as written: its percentages are of the viewport, which paint knows.
    pub geometry: Option<Arc<SvgGeometry>>,
    /// As written: its lengths are resolved against the element's box ([`Ops::of`]).
    pub transform: Arc<[TransformFn]>,
    /// Each corner's radii, across and down.
    pub border_radius: [[Length; 2]; 4],
    pub corner_shape: corner::CornerShapes,
    pub box_shadow: Arc<[crate::style::values::Shadow]>,
    pub text_shadow: Arc<[crate::style::values::Shadow]>,
    pub filter: Arc<[crate::style::values::FilterFn]>,
    pub backdrop_filter: Arc<[crate::style::values::FilterFn]>,
    /// The custom properties, as written: those that are a registered effect's parameters transition too.
    pub custom: Arc<[(Arc<str>, Arc<str>)]>,
    /// The custom properties without running transitions and animations of them, where they differ: what a
    /// transition of a registered property headed for ([`ComputedStyle::custom_base`]).
    pub custom_base: Option<crate::style::computed::CustomProperties>,
    /// Pixels: drawn, and without a running transition or animation of it ([`ComputedStyle::font_size_base`](crate::style::ComputedStyle::font_size_base)).
    pub font_size: f32,
    pub font_size_base: Option<f32>,
    /// Whether it shows: its `display` and `visibility`.
    pub shown: crate::style::shown::Shown,
    /// Sizes, insets, margins, paddings, gaps and flex values, as written: their relative units are resolved
    /// with the element's context ([`AnimatedValues::resolved`]).
    pub layout: LayoutValues,
}

impl AnimatedValues {
    fn mask_layer(&self) -> crate::style::computed::MaskLayer {
        self.mask_layer.as_deref().copied().unwrap_or_default()
    }

    /// Svg geometry property `g`'s value as written; `None` is `auto`.
    fn geometry_of(&self, g: Geometry) -> Option<Length> {
        match &self.geometry {
            Some(geometry) => geometry.get(g),
            None => SvgGeometry::default().get(g),
        }
    }

    /// `style`'s, `currentColor` resolved.
    pub fn of(style: &ComputedStyle) -> AnimatedValues {
        AnimatedValues {
            color: style.color,
            text_fill_color: style.text_color(),
            text_stroke_color: style.text_stroke_color.resolve(style.color),
            text_stroke_width: style.text_stroke_width,
            navigation: style.navigation.clone(),
            background_color: style.background_color.resolve(style.color),
            border_color: style.border_color.map(|c| c.resolve(style.color)),
            opacity: style.opacity,
            stroke_dashoffset: style.svg.stroke_dashoffset,
            offset_distance: style.motion().distance,
            offset_rotate: style.motion().rotate,
            clip_path: style.clip_path.clone(),
            bend: style.bend,
            background_image: style.background_image.clone(),
            background_position: style.background_position.clone(),
            background_size: style.background_size.clone(),
            mask: style.mask.clone(),
            mask_layer: style.mask_layer.clone(),
            border_image: style.border_image.clone(),
            geometry: style.svg_geometry.clone(),
            transform: match style.transforms() {
                std::borrow::Cow::Borrowed(_) => style.transform.clone(),
                std::borrow::Cow::Owned(all) => Arc::from(all),
            },
            border_radius: std::array::from_fn(|k| style.corner(k)),
            corner_shape: style.corner_shapes(),
            box_shadow: style.box_shadow.clone(),
            text_shadow: style.text_shadow.clone(),
            filter: style.filter.clone(),
            backdrop_filter: style.backdrop_filter.clone(),
            custom: style.custom.clone(),
            custom_base: style.custom_base.clone(),
            font_size: style.font_size,
            font_size_base: style.font_size_base(),
            shown: crate::style::shown::Shown::of(style),
            layout: LayoutValues::of(style),
        }
    }

    /// Property `p`'s value; `None` for a transform, whose lengths are resolved against the element's box
    /// ([`Ops::of`]), and for those whose lengths need the element's context ([`AnimatedValues::resolved`]).
    pub fn get(&self, p: Animatable) -> Option<AnimatedValue> {
        Some(match p {
            Animatable::Color => AnimatedValue::Colors([self.color; 4]),
            Animatable::TextFillColor => AnimatedValue::Colors([self.text_fill_color; 4]),
            Animatable::TextStrokeColor => AnimatedValue::Colors([self.text_stroke_color; 4]),
            Animatable::TextStrokeWidth => AnimatedValue::TextStrokeWidth(self.text_stroke_width),
            Animatable::NavUp | Animatable::NavRight | Animatable::NavDown | Animatable::NavLeft => {
                AnimatedValue::Navigation(
                    self.navigation
                        .as_ref()
                        .and_then(|v| v[p.navigation_side().unwrap()].clone()),
                )
            }
            Animatable::BackgroundColor => AnimatedValue::Colors([self.background_color; 4]),
            Animatable::BorderTopColor
            | Animatable::BorderRightColor
            | Animatable::BorderBottomColor
            | Animatable::BorderLeftColor => AnimatedValue::Colors([self.border_color[p.border_side().unwrap()]; 4]),
            Animatable::Opacity => AnimatedValue::Opacity(self.opacity),
            Animatable::OffsetRotate => AnimatedValue::OffsetRotate(self.offset_rotate),
            Animatable::Bend => AnimatedValue::Bend(self.bend),
            Animatable::CornerTopLeftShape
            | Animatable::CornerTopRightShape
            | Animatable::CornerBottomRightShape
            | Animatable::CornerBottomLeftShape => {
                AnimatedValue::CornerShape(self.corner_shape[p.shape_corner()?].half())
            }
            Animatable::Transform
            | Animatable::BorderTopLeftRadius
            | Animatable::BorderTopRightRadius
            | Animatable::BorderBottomRightRadius
            | Animatable::BorderBottomLeftRadius
            | Animatable::BoxShadow
            | Animatable::TextShadow
            | Animatable::Filter
            | Animatable::BackdropFilter => {
                return None;
            }
            _ => return None,
        })
    }

    /// Whether property `p` is surely the same in `self` and `to`, both resolved with one [`LengthCtx`] (and, for
    /// a transform, one box): as [`AnimatedValues::resolved`] would find them, without building their lists.
    /// `false` says only that it may differ.
    pub fn unchanged(&self, to: &AnimatedValues, p: Animatable) -> bool {
        // A list resolves the same from the same functions, and from none at all; only `currentColor` in them
        // reads anything else.
        fn same<T: PartialEq>(a: &Arc<[T]>, b: &Arc<[T]>, color: bool) -> bool {
            a.is_empty() && b.is_empty() || (Arc::ptr_eq(a, b) || a == b) && color
        }
        let color = self.color == to.color;
        match p {
            Animatable::Transform => Arc::ptr_eq(&self.transform, &to.transform) || self.transform == to.transform,
            Animatable::BorderTopLeftRadius
            | Animatable::BorderTopRightRadius
            | Animatable::BorderBottomRightRadius
            | Animatable::BorderBottomLeftRadius => {
                let c = p.radius_corner().unwrap();
                self.border_radius[c] == to.border_radius[c]
            }
            Animatable::BoxShadow => same(&self.box_shadow, &to.box_shadow, color),
            Animatable::TextShadow => same(&self.text_shadow, &to.text_shadow, color),
            Animatable::Filter => same(&self.filter, &to.filter, color),
            Animatable::BackdropFilter => same(&self.backdrop_filter, &to.backdrop_filter, color),
            Animatable::BackgroundColor => self.background_color == to.background_color,
            Animatable::BorderTopColor
            | Animatable::BorderRightColor
            | Animatable::BorderBottomColor
            | Animatable::BorderLeftColor => {
                let side = p.border_side().unwrap();
                self.border_color[side] == to.border_color[side]
            }
            Animatable::CornerTopLeftShape
            | Animatable::CornerTopRightShape
            | Animatable::CornerBottomRightShape
            | Animatable::CornerBottomLeftShape => {
                let c = p.shape_corner().unwrap();
                self.corner_shape[c] == to.corner_shape[c]
            }
            p if p.is_layout() => self.layout.unchanged(&to.layout, p),
            Animatable::StrokeDashoffset => self.stroke_dashoffset == to.stroke_dashoffset,
            Animatable::OffsetDistance => self.offset_distance == to.offset_distance,
            Animatable::ClipPath => self.clip_path == to.clip_path,
            Animatable::BackgroundImage => match (&self.background_image, &to.background_image) {
                (None, None) => true,
                (Some(a), Some(b)) => same(a, b, color),
                _ => false,
            },
            Animatable::BackgroundPositionX | Animatable::BackgroundPositionY => tiles::same_positions(
                &self.background_position,
                &to.background_position,
                usize::from(p == Animatable::BackgroundPositionY),
            ),
            Animatable::BackgroundSize => self.background_size == to.background_size,
            Animatable::MaskPosition => self.mask_layer().position == to.mask_layer().position,
            Animatable::MaskSize => self.mask_layer().size == to.mask_layer().size,
            Animatable::MaskImage => {
                self.mask == to.mask && (color || !matches!(self.mask, crate::style::computed::MaskValue::Image(_)))
            }
            Animatable::BorderImageSource => {
                let source = |v: &AnimatedValues| v.border_image.as_ref().and_then(|b| b.source.clone());
                match (&self.border_image, &to.border_image) {
                    (None, None) => true,
                    (Some(a), Some(b)) if Arc::ptr_eq(a, b) => color,
                    _ => source(self) == source(to) && color,
                }
            }
            p if p.geometry().is_some() => {
                let g = p.geometry().unwrap();
                self.geometry_of(g) == to.geometry_of(g)
            }
            _ => self.get(p) == to.get(p),
        }
    }

    /// A property's computed value. Corner percentages remain unresolved until paint knows each fragment;
    /// other lengths resolve here. Transforms are paired separately against `size`.
    pub fn resolved(&self, p: Animatable, _size: (f32, f32), ctx: &LengthCtx) -> Option<AnimatedValue> {
        if p.is_layout() {
            return Some(AnimatedValue::Layout(self.layout.resolved(p, ctx)));
        }
        if let Some(g) = p.geometry() {
            return Some(AnimatedValue::SvgLength(match self.geometry_of(g) {
                Some(l) => LayoutValue::of_length(l, ctx),
                None => LayoutValue::Size(crate::style::values::Size::Auto),
            }));
        }
        if p == Animatable::OffsetDistance {
            return Some(AnimatedValue::OffsetDistance(LayoutValue::of_length(
                self.offset_distance,
                ctx,
            )));
        }
        if p == Animatable::ClipPath {
            return Some(AnimatedValue::ClipPath(Arc::new(clip::ClipValue::of(
                &self.clip_path,
                ctx,
            ))));
        }
        if p == Animatable::BackgroundImage {
            return Some(AnimatedValue::Images(Arc::new(image::ImagesValue::of(
                &self.background_image,
                self.color,
                ctx,
            ))));
        }
        match p {
            Animatable::BackgroundPositionX | Animatable::BackgroundPositionY => {
                let axis = usize::from(p == Animatable::BackgroundPositionY);
                let list = tiles::positions(&self.background_position, axis, ctx);
                return Some(AnimatedValue::Positions(list));
            }
            Animatable::BackgroundSize => {
                return Some(AnimatedValue::Sizes(tiles::sizes(&self.background_size, ctx)));
            }
            Animatable::MaskPosition => {
                let (x, y) = self.mask_layer().position;
                let at = [x, y].map(|l| clip::ClipLength::of(l, ctx));
                return Some(AnimatedValue::Positions(Arc::new(at)));
            }
            Animatable::MaskSize => {
                let size = tiles::TileSize::of(self.mask_layer().size, ctx);
                return Some(AnimatedValue::Sizes(Arc::new([size])));
            }
            Animatable::MaskImage => {
                let mask = image::SoleImage::of_mask(&self.mask, self.color, ctx);
                return Some(AnimatedValue::SoleImage(Arc::new(mask)));
            }
            Animatable::BorderImageSource => {
                let source = image::SoleImage::of_border(self.border_image.as_deref(), self.color, ctx);
                return Some(AnimatedValue::SoleImage(Arc::new(source)));
            }
            _ => {}
        }
        if p == Animatable::StrokeDashoffset {
            return Some(AnimatedValue::SvgLength(LayoutValue::of_length(
                self.stroke_dashoffset,
                ctx,
            )));
        }
        if let Some(corner) = p.radius_corner() {
            let lengths = self.border_radius[corner];
            if !lengths.iter().any(|l| l.has_percent()) {
                let radii = lengths.map(|l| l.resolve(0.0, ctx));
                return Some(AnimatedValue::Radii([corner::animated(radii); 4]));
            }
            Some(AnimatedValue::RadiusLengths(Arc::new(radius::RadiusValue::Lengths {
                lengths: [lengths; 4],
                context: *ctx,
            })))
        } else if p.is_filter() {
            let values = if p == Animatable::BackdropFilter {
                &self.backdrop_filter
            } else {
                &self.filter
            };
            Some(AnimatedValue::Filters(filter::resolve(values, self.color, ctx)))
        } else if matches!(p, Animatable::BoxShadow | Animatable::TextShadow) {
            Some(AnimatedValue::Shadows(shadow::resolve(
                if p == Animatable::TextShadow {
                    &self.text_shadow
                } else {
                    &self.box_shadow
                },
                self.color,
                ctx,
            )))
        } else {
            self.get(p)
        }
    }
}

/// `m` about `pivot` (`[x, y, x', y']`, as [`Track::pivot`]), seen through `perspective` (`[x, y, d]`, as
/// [`Track::perspective`]; none for a `d` of 0): what a box is drawn through, before it's flattened.
pub fn placed(
    pivot: [f32; 4],
    perspective: [f32; 3],
    m: &crate::style::transform3d::M4,
) -> crate::style::transform3d::M4 {
    use crate::style::transform3d::{mul, perspective as eye, translate};
    let [x, y, ox, oy] = pivot;
    let m = mul(&mul(&translate(x, y, 0.0), m), &translate(-ox, -oy, 0.0));
    let [px, py, d] = perspective;
    if d <= 0.0 {
        return m;
    }
    mul(
        &mul(&mul(&translate(px, py, 0.0), &eye(Some(d))), &translate(-px, -py, 0.0)),
        &m,
    )
}

#[cfg(test)]
mod tests;

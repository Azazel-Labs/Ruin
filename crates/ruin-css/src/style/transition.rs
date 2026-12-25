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
    /// `background-image`: gradients mixed part by part, other images faded across ([`image::ImagesValue`]). Paint
    /// samples it each frame.
    BackgroundImage,
    /// The `corner-*-shape` longhands, from one curve to another by where they cross the corner's diagonal
    /// ([`corner::CornerShape::half`]). Paint samples them each frame.
    CornerTopLeftShape,
    CornerTopRightShape,
    CornerBottomRightShape,
    CornerBottomLeftShape,
    /// `layout`, Ruin's own: where layout put the element's box and how big it made it, whatever moved it. Not one of
    /// [`Animatable::ALL`], as no declaration sets it and `all` doesn't take it in: a transition names it. Paint draws
    /// the box from where it was to where it is ([`AnimatedValue::Place`]), and nothing is laid out again.
    Place,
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
    pub const ALL: [Animatable; 62] = [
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
        Animatable::BackgroundImage,
        Animatable::CornerTopLeftShape,
        Animatable::CornerTopRightShape,
        Animatable::CornerBottomRightShape,
        Animatable::CornerBottomLeftShape,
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
            "background" => &[Self::BackgroundColor, Self::BackgroundImage],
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
            _ => Self::of_decl(d) == Some(self),
        }
    }

    /// The property a declaration sets, if Ruin animates it (a keyframe can set it).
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
            Decl::BackgroundImage(_) => Some(Animatable::BackgroundImage),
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
            "background-image" => Animatable::BackgroundImage,
            "layout" => Animatable::Place,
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
            Animatable::BackgroundImage => "background-image",
            Animatable::CornerTopLeftShape => "corner-top-left-shape",
            Animatable::CornerTopRightShape => "corner-top-right-shape",
            Animatable::CornerBottomRightShape => "corner-bottom-right-shape",
            Animatable::CornerBottomLeftShape => "corner-bottom-left-shape",
            Animatable::Place => "layout",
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
    /// `background-image`, its percentages left for paint, which knows each layer's tile.
    Images(Arc<image::ImagesValue>),
    /// How far a box is drawn from where it's laid out, across and down, and how much wider and taller than it's laid
    /// out: a transition of `layout` goes from what it was to nothing.
    Place([f32; 4]),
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
            (AnimatedValue::Images(a), AnimatedValue::Images(b)) => AnimatedValue::Images(a.mix(b, e)),
            (AnimatedValue::Place(a), AnimatedValue::Place(b)) => {
                AnimatedValue::Place(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * e))
            }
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
    // An easing may go past its ends: a channel stops at white, or at the brighter end when that's past it.
    let m: [f32; 4] = std::array::from_fn(|k| (pa[k] + (pb[k] - pa[k]) * e).clamp(0.0, pa[k].max(pb[k]).max(1.0)));
    if m[3] <= 0.0 {
        return Color::TRANSPARENT;
    }
    Color::rgba(
        (m[0] / m[3]).min(a.r.max(b.r).max(1.0)),
        (m[1] / m[3]).min(a.g.max(b.g).max(1.0)),
        (m[2] / m[3]).min(a.b.max(b.b).max(1.0)),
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
        let shows = |v: &AnimatedValue| matches!(v, AnimatedValue::Images(v) if v.shows(names));
        let stops = self.animation.iter().flat_map(|a| a.stops.iter());
        shows(&self.from) || shows(&self.to) || stops.into_iter().any(|s| shows(&s.value))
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
    pub background_image: Option<Arc<[crate::style::values::BgImage]>>,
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
    /// Pixels: drawn, and without a running transition or animation of it ([`ComputedStyle::font_size_base`]).
    pub font_size: f32,
    pub font_size_base: Option<f32>,
    /// Sizes, insets, margins, paddings, gaps and flex values, as written: their relative units are resolved
    /// with the element's context ([`AnimatedValues::resolved`]).
    pub layout: LayoutValues,
}

impl AnimatedValues {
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
            background_image: style.background_image.clone(),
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
            font_size_base: style.font_size_base,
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
            p if p.is_layout() => self.layout.unchanged(&to.layout, p),
            Animatable::StrokeDashoffset => self.stroke_dashoffset == to.stroke_dashoffset,
            Animatable::OffsetDistance => self.offset_distance == to.offset_distance,
            Animatable::ClipPath => self.clip_path == to.clip_path,
            Animatable::BackgroundImage => match (&self.background_image, &to.background_image) {
                (None, None) => true,
                (Some(a), Some(b)) => same(a, b, color),
                _ => false,
            },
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
mod tests {
    use super::*;

    #[test]
    fn easings() {
        for e in [
            Easing::LINEAR,
            Easing::EASE,
            Easing::EASE_IN,
            Easing::EASE_OUT,
            Easing::EASE_IN_OUT,
        ] {
            assert_eq!((e.at(-1.0), e.at(0.0)), (0.0, 0.0), "{e:?}");
            assert!(
                (e.at(1.0) - 1.0).abs() < 1e-5 && (e.at(2.0) - 1.0).abs() < 1e-5,
                "{e:?}"
            );
        }
        assert_eq!(Easing::LINEAR.at(0.25), 0.25);
        // ease-in-out is symmetric; ease is ahead of linear by the middle.
        let m = Easing::EASE_IN_OUT;
        assert!((m.at(0.3) + m.at(0.7) - 1.0).abs() < 1e-4);
        assert!((m.at(0.5) - 0.5).abs() < 1e-4);
        assert!((Easing::EASE.at(0.5) - 0.8024).abs() < 1e-3, "{}", Easing::EASE.at(0.5));
        // An overshooting curve passes 1.
        assert!(Easing::CubicBezier([0.3, 1.6, 0.6, 1.0]).at(0.6) > 1.0);
        let steps = |n, p, t| Easing::Steps(n, p).at(t);
        assert_eq!(
            [0.0, 0.24, 0.25, 0.99, 1.0].map(|t| steps(4, StepPosition::End, t)),
            [0.0, 0.0, 0.25, 0.75, 1.0]
        );
        assert_eq!(
            [0.0, 0.24, 0.99, 1.0].map(|t| steps(4, StepPosition::Start, t)),
            [0.25, 0.25, 1.0, 1.0]
        );
        assert_eq!(
            [0.0, 0.5, 1.0].map(|t| steps(3, StepPosition::None, t)),
            [0.0, 0.5, 1.0]
        );
        assert_eq!(
            [0.0, 0.5, 1.0].map(|t| steps(2, StepPosition::Both, t)),
            [1.0 / 3.0, 2.0 / 3.0, 1.0]
        );
    }

    #[test]
    fn colors_mix_premultiplied() {
        let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
        // From transparent, the color doesn't pass through black: it fades in as itself.
        let half = mix_color(Color::TRANSPARENT, red, 0.5);
        assert_eq!((half.r, half.g, half.a), (1.0, 0.0, 0.5));
        let mid = mix_color(red, Color::rgba(0.0, 0.0, 1.0, 1.0), 0.25);
        assert_eq!((mid.r, mid.b, mid.a), (0.75, 0.25, 1.0));
        let a = AnimatedValue::Opacity(0.2).mix(&AnimatedValue::Opacity(1.0), 0.5);
        assert_eq!(a, AnimatedValue::Opacity(0.6));
    }

    /// How far a transform track scales what's inside it, whatever the time: past its ends as far as its easing
    /// goes, and over every keyframe.
    #[test]
    fn a_track_knows_how_far_it_scales() {
        let of = |prims: &[Prim]| AnimatedValue::Transform(TransformValue::of(prims));
        let track = |from: &AnimatedValue, to: &AnimatedValue, easing: Easing| Track {
            node: NodeId::from_bits(1 << 32).unwrap(),
            property: Animatable::Transform,
            from: from.clone(),
            to: to.clone(),
            start: 0.0,
            duration: 1.0,
            easing,
            pivot: [40.0, 30.0, 40.0, 30.0],
            perspective: [0.0; 3],
            radii_mask: 15,
            scale: 1.0,
            animation: None,
        };
        let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5;
        let (small, big) = (of(&[Prim::Scale(0.5, 0.8)]), of(&[Prim::Scale(1.2, 1.5)]));
        let s = track(&small, &big, Easing::LINEAR).scales();
        assert!(close(s, [0.5, 1.5]), "{s:?}");
        // An overshoot goes past the end, and its values stay within what was said.
        let t = track(&small, &big, Easing::CubicBezier([0.3, 1.6, 0.6, 1.0]));
        let s = t.scales();
        assert!(s[1] > 1.5, "{s:?}");
        for k in 0..=50 {
            let [lo, hi] = plane_scales(&t.transform_at(f64::from(k) / 50.0).unwrap());
            assert!(lo >= s[0] - 1e-5 && hi <= s[1] + 1e-5, "{k}: {lo} {hi} {s:?}");
        }
        // Moving and turning scale nothing, exactly.
        let (a, b) = (
            of(&[Prim::Translate(3.0, 4.0), Prim::Rotate(10.0)]),
            of(&[Prim::Translate(90.0, 0.0), Prim::Rotate(200.0)]),
        );
        assert_eq!(track(&a, &b, Easing::EASE).scales(), [1.0, 1.0]);
        let turned = plane_scales(&TransformValue::of(&[Prim::Rotate(37.0)]).matrix());
        assert!(close(turned, [1.0, 1.0]), "{turned:?}");
        // Another property scales nothing.
        let fade = track(&AnimatedValue::Opacity(0.0), &AnimatedValue::Opacity(1.0), Easing::EASE);
        assert_eq!(fade.scales(), [1.0, 1.0]);
    }

    /// The middle of a transform transition, from `from` to `to` (lists of functions, in a 100 by 50 box).
    /// A transform's keyframes line up with each other, so each mixes with the next function by function: as
    /// written when they pair as CSS pairs two, taken apart as matrices otherwise.
    #[test]
    fn transform_keyframes_line_up() {
        use crate::style::values::Length;
        use TransformFn as F;
        let ctx = LengthCtx {
            font_size: 16.0,
            line_height: 20.0,
            root_font_size: 16.0,
            root_line_height: 20.0,
            viewport: (800.0, 600.0),
            container: (800.0, 600.0),
            units: crate::style::values::FontUnits::DEFAULT,
            root_units: crate::style::values::FontUnits::DEFAULT,
        };
        let ops = |list: &[TransformFn]| Ops::of(list, (100.0, 50.0), &ctx);
        let kinds = |v: &TransformValue| v.prims().iter().map(|p| p.kind()).collect::<Vec<_>>();
        let lined = transform_stops(&[
            ops(&[]),
            ops(&[F::Translate(Length::Percent(10.0), Length::ZERO)]),
            ops(&[F::Translate(Length::Px(20.0), Length::ZERO), F::Rotate(720.0)]),
        ]);
        assert!(lined.iter().all(|v| kinds(v) == [0, 2]), "{lined:?}");
        assert_eq!(lined[0].prims(), [Prim::Translate(0.0, 0.0), Prim::Rotate(0.0)]);
        assert_eq!(
            lined[1].prims()[0],
            Prim::Translate(10.0, 0.0),
            "a percentage of the box"
        );
        assert_eq!(lined[2].prims()[1], Prim::Rotate(720.0), "turns as written");
        let apart = transform_stops(&[ops(&[F::Rotate(170.0)]), ops(&[F::Scale(2.0, 2.0), F::Rotate(-170.0)])]);
        assert!(apart.iter().all(|v| kinds(v) == [0, 2, 3, 1]), "{apart:?}");
        let Prim::Rotate(turn) = apart[1].prims()[1] else {
            unreachable!()
        };
        assert!((turn - 190.0).abs() < 1e-3, "the short way: {turn}");
        assert_eq!(
            Ops::value(&ops(&[F::Matrix([1.0, 0.0, 0.0, 1.0, 5.0, 6.0])])).prims()[0],
            Prim::Translate(5.0, 6.0)
        );
    }

    fn halfway(from: &[TransformFn], to: &[TransformFn]) -> [f32; 6] {
        let ctx = LengthCtx {
            font_size: 16.0,
            line_height: 20.0,
            root_font_size: 16.0,
            root_line_height: 20.0,
            viewport: (800.0, 600.0),
            container: (800.0, 600.0),
            units: crate::style::values::FontUnits::DEFAULT,
            root_units: crate::style::values::FontUnits::DEFAULT,
        };
        let (a, b) = transform_pair(&Ops::of(from, (100.0, 50.0), &ctx), &Ops::of(to, (100.0, 50.0), &ctx));
        a.mix(b, 0.5).matrix()
    }

    fn near(a: [f32; 6], b: [f32; 6]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
    }

    /// Lists of the same functions mix function by function (two turns go round twice, from `none` too, with
    /// percentages of the box); any others as matrices taken apart, turning the short way; and the ends are the
    /// lists' own matrices.
    #[test]
    fn transforms_pair_their_functions() {
        use crate::style::values::Length;
        use TransformFn as F;
        let turn = |deg: f32| Prim::Rotate(deg).matrix();
        assert!(near(halfway(&[F::Rotate(0.0)], &[F::Rotate(720.0)]), turn(360.0)));
        assert!(near(halfway(&[], &[F::Rotate(720.0)]), turn(360.0)));
        let moved = halfway(&[], &[F::Translate(Length::Percent(50.0), Length::Px(10.0))]);
        assert!(near(moved, [1.0, 0.0, 0.0, 1.0, 25.0, 5.0]), "{moved:?}");
        // A turn of 350deg against a scale: as matrices, 10deg back the other way, halfway at -5deg.
        let m = halfway(&[F::Scale(1.0, 1.0)], &[F::Rotate(350.0)]);
        assert!(near(m, turn(-5.0)), "{m:?}");
        // Matrices taken apart are made again at the ends.
        let ends = [
            [F::Rotate(30.0), F::Scale(2.0, 0.5)],
            [F::Skew(20.0, 0.0), F::Translate(Length::Px(4.0), Length::Px(-3.0))],
        ];
        let ctx = LengthCtx {
            font_size: 16.0,
            line_height: 20.0,
            root_font_size: 16.0,
            root_line_height: 20.0,
            viewport: (800.0, 600.0),
            container: (800.0, 600.0),
            units: crate::style::values::FontUnits::DEFAULT,
            root_units: crate::style::values::FontUnits::DEFAULT,
        };
        let (from, to) = (Ops::of(&ends[0], (1.0, 1.0), &ctx), Ops::of(&ends[1], (1.0, 1.0), &ctx));
        let (a, b) = transform_pair(&from, &to);
        assert!(near(a.mix(b, 0.0).matrix(), from.matrix_2d()) && near(a.mix(b, 1.0).matrix(), to.matrix_2d()));
        let (m, back) = (
            from.matrix_2d(),
            TransformValue::of(&decompose(&from.matrix_2d())).matrix(),
        );
        assert!(near(m, back), "{m:?} {back:?}");
    }

    #[test]
    fn the_last_entry_naming_a_property_wins() {
        let t = Transitions {
            property: Arc::from([
                TransitionProperty::All,
                TransitionProperty::Other("width".into()),
                TransitionProperty::One(Animatable::Opacity),
            ]),
            duration: Arc::from([1.0, 2.0]),
            delay: Arc::from([0.0]),
            easing: Arc::from([Easing::LINEAR]),
            behavior: Arc::from([TransitionBehavior::Normal]),
        };
        assert_eq!(t.of(Animatable::Opacity).map(|t| t.duration), Some(1.0));
        assert_eq!(t.of(Animatable::Color).map(|t| t.duration), Some(1.0));
        assert_eq!(Transitions::initial().of(Animatable::Color), None);
    }
}

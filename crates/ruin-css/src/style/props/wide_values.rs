//! Freeze the relative parts of an explicitly inherited computed value.

use super::*;
use crate::style::border_image::{ImageWidth, Outset};

pub(super) trait Inherited: Clone {
    fn inherited(&self, ctx: &LengthCtx) -> Self;
}

pub(super) fn get<T: Inherited>(v: &T, ctx: &LengthCtx, inherit: bool) -> T {
    if inherit { v.inherited(ctx) } else { v.clone() }
}

impl Inherited for Length {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match *self {
            Length::Calc(c) => c.computed(ctx),
            l => l.to_px(ctx).map_or(l, Length::Px),
        }
    }
}

impl Inherited for ColorValue {
    /// `currentColor` computes to itself, so what inherits it draws in its own `color`.
    fn inherited(&self, _: &LengthCtx) -> Self {
        *self
    }
}

impl<T: Inherited> Inherited for Option<T> {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        self.as_ref().map(|v| v.inherited(ctx))
    }
}

impl<A: Inherited, B: Inherited> Inherited for (A, B) {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        (self.0.inherited(ctx), self.1.inherited(ctx))
    }
}

impl<T: Inherited, const N: usize> Inherited for [T; N] {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        std::array::from_fn(|i| self[i].inherited(ctx))
    }
}

impl<T: Inherited + PartialEq> Inherited for Arc<[T]> {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        let values: Vec<_> = self.iter().map(|v| v.inherited(ctx)).collect();
        if values.as_slice() == &**self {
            self.clone()
        } else {
            values.into()
        }
    }
}

impl<T: Inherited + PartialEq> Inherited for Arc<T> {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        let value = (**self).inherited(ctx);
        if value == **self { self.clone() } else { Arc::new(value) }
    }
}

macro_rules! length_variant {
    ($($ty:ty),+ $(,)?) => { $(
        impl Inherited for $ty {
            fn inherited(&self, ctx: &LengthCtx) -> Self {
                match *self { Self::Length(l) => Self::Length(l.inherited(ctx)), v => v }
            }
        }
    )+ };
}
length_variant!(LengthAuto, Size, Breadth, ShapeRadius, ImageWidth, Outset);

impl Inherited for BgSize {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match *self {
            Self::Size(x, y) => Self::Size(x.inherited(ctx), y.inherited(ctx)),
            v => v,
        }
    }
}

impl Inherited for Shadow {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        Self {
            x: self.x.inherited(ctx),
            y: self.y.inherited(ctx),
            blur: self.blur.inherited(ctx),
            spread: self.spread.inherited(ctx),
            color: self.color.inherited(ctx),
            ..*self
        }
    }
}

impl Inherited for FilterFn {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match *self {
            Self::Blur(l) => Self::Blur(l.inherited(ctx)),
            Self::DropShadow(s) => Self::DropShadow(s.inherited(ctx)),
            v => v,
        }
    }
}

impl Inherited for TransformFn {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match *self {
            Self::Translate(x, y) => Self::Translate(x.inherited(ctx), y.inherited(ctx)),
            v => v,
        }
    }
}

impl Inherited for TrackSize {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match *self {
            Self::MinMax(a, b) => Self::MinMax(a.inherited(ctx), b.inherited(ctx)),
            Self::FitContent(l) => Self::FitContent(l.inherited(ctx)),
        }
    }
}

impl Inherited for Track {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Single(s) => Self::Single(s.inherited(ctx)),
            Self::Repeat(n, tracks) => Self::Repeat(*n, tracks.iter().map(|v| v.inherited(ctx)).collect()),
            v => v.clone(),
        }
    }
}

impl Inherited for Gradient {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        let kind = match &self.kind {
            GradientKind::Linear { .. } => self.kind.clone(),
            GradientKind::Radial { circle, size, center } => GradientKind::Radial {
                circle: *circle,
                size: match size {
                    RadialSize::Radii(x, y) => RadialSize::Radii(x.inherited(ctx), y.inherited(ctx)),
                    s => *s,
                },
                center: center.inherited(ctx),
            },
            GradientKind::Conic { from, center } => GradientKind::Conic {
                from: *from,
                center: center.inherited(ctx),
            },
        };
        Self {
            kind,
            repeating: self.repeating,
            mixing: self.mixing,
            stops: self
                .stops
                .iter()
                .map(|s| GradientStop {
                    color: s.color.inherited(ctx),
                    position: s.position.inherited(ctx),
                })
                .collect(),
        }
    }
}

impl Inherited for BgImage {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Gradient(g) => Self::Gradient(g.inherited(ctx)),
            v => v.clone(),
        }
    }
}

impl Inherited for SvgFill {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Color(c) => Self::Color(c.inherited(ctx)),
            Self::Url { id, fallback } => Self::Url {
                id: id.clone(),
                fallback: fallback.inherited(ctx),
            },
            Self::None => Self::None,
        }
    }
}

impl Inherited for ClipPathValue {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Shape(s, b) => Self::Shape(s.inherited(ctx), *b),
            v => v.clone(),
        }
    }
}

impl Inherited for ShapeOutside {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Shape(s, b) => Self::Shape(s.inherited(ctx), *b),
            Self::Image(i) => Self::Image(i.inherited(ctx)),
            v => v.clone(),
        }
    }
}

impl Inherited for MaskValue {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Image(g) => Self::Image(g.inherited(ctx)),
            v => v.clone(),
        }
    }
}

impl Inherited for BasicShape {
    fn inherited(&self, ctx: &LengthCtx) -> Self {
        match self {
            Self::Inset { insets, radii } => Self::Inset {
                insets: insets.inherited(ctx),
                radii: radii.inherited(ctx),
            },
            Self::Circle { radius, at } => Self::Circle {
                radius: radius.inherited(ctx),
                at: at.inherited(ctx),
            },
            Self::Ellipse { rx, ry, at } => Self::Ellipse {
                rx: rx.inherited(ctx),
                ry: ry.inherited(ctx),
                at: at.inherited(ctx),
            },
            Self::Polygon { rule, round, points } => Self::Polygon {
                rule: *rule,
                round: round.inherited(ctx),
                points: points.inherited(ctx),
            },
            Self::Shape { rule, path } => Self::Shape {
                rule: *rule,
                path: Arc::new(path.map(|l, _| l.inherited(ctx))),
            },
            v => v.clone(),
        }
    }
}

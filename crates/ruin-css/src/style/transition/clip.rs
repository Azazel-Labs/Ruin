//! `clip-path` as it animates: a basic shape's lengths in a row, so that two of the same kind mix length by length,
//! as CSS Shapes has it, and any others switch halfway.

use std::sync::Arc;

use crate::style::computed::{BasicShape, ClipPathValue, FillRule, ShapeRadius};
use crate::style::path::PathNumbers;
use crate::style::values::{FontUnits, Length, LengthCtx, Root};

/// A length of a shape: pixels, a part of its percentage basis, and any math functions that aren't a sum of the two
/// (`min(20px, 50%)`), each with a weight. Mixing lengths mixes each, as CSS's `calc()` of the two would.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipLength {
    px: f32,
    fraction: f32,
    functions: Vec<(f32, Length)>,
}

impl ClipLength {
    /// A part of its percentage basis.
    pub(super) fn fraction(fraction: f32) -> ClipLength {
        ClipLength {
            fraction,
            ..ClipLength::default()
        }
    }

    /// Which of `self` and `to` is longer whatever their basis, when that's sure: both are pixels alone, or a part of
    /// the basis alone.
    pub(super) fn compare(&self, to: &ClipLength) -> Option<std::cmp::Ordering> {
        if !self.functions.is_empty() || !to.functions.is_empty() {
            return None;
        }
        match (self.px == to.px, self.fraction == to.fraction) {
            (_, true) => self.px.partial_cmp(&to.px),
            (true, _) => self.fraction.partial_cmp(&to.fraction),
            _ => None,
        }
    }

    pub(super) fn px(px: f32) -> ClipLength {
        ClipLength {
            px,
            ..ClipLength::default()
        }
    }

    pub(super) fn of(l: Length, ctx: &LengthCtx) -> ClipLength {
        match l {
            Length::Percent(p) => ClipLength {
                fraction: p / 100.0,
                ..ClipLength::default()
            },
            Length::Calc(c) if c.has_percent() => {
                if c.is_linear() {
                    let px = c.resolve(0.0, ctx);
                    return ClipLength {
                        px,
                        fraction: (c.resolve(100.0, ctx) - px) / 100.0,
                        functions: Vec::new(),
                    };
                }
                ClipLength {
                    functions: vec![(1.0, c.computed(ctx))],
                    ..ClipLength::default()
                }
            }
            l => ClipLength::px(l.to_px(ctx).unwrap_or(0.0)),
        }
    }

    /// `a` of `self` and `b` of `to`.
    pub(super) fn sum(&self, a: f32, to: &ClipLength, b: f32) -> ClipLength {
        let mut functions: Vec<(f32, Length)> = self.functions.iter().map(|&(w, l)| (w * a, l)).collect();
        for &(w, l) in &to.functions {
            match functions.iter_mut().find(|(_, m)| *m == l) {
                Some((v, _)) => *v += w * b,
                None => functions.push((w * b, l)),
            }
        }
        ClipLength {
            px: self.px * a + to.px * b,
            fraction: self.fraction * a + to.fraction * b,
            functions,
        }
    }

    /// Pixels, with percentages of `basis`.
    pub fn resolve(&self, basis: f32) -> f32 {
        let functions: f32 = self
            .functions
            .iter()
            .map(|&(w, l)| w * l.resolve(basis, &unitless()))
            .sum();
        self.px + self.fraction * basis + functions
    }
}

/// What lengths with no units but pixels and percentages left resolve in.
pub(super) fn unitless() -> LengthCtx {
    LengthCtx {
        font_size: 0.0,
        line_height: 0.0,
        root_font_size: Root::default().font_size,
        root_line_height: 0.0,
        viewport: (0.0, 0.0),
        container: (0.0, 0.0),
        units: FontUnits::DEFAULT,
        root_units: FontUnits::DEFAULT,
    }
}

/// What a clip path is, apart from its lengths: two mix when theirs are the same.
#[derive(Clone, Debug, PartialEq)]
enum Form {
    /// Its insets, then each corner's radii, across and down.
    Inset,
    /// Its radius, then its center.
    Circle,
    /// Its radii, then its center.
    Ellipse,
    /// Its points.
    Polygon(FillRule),
    /// Its commands' numbers, in absolute coordinates.
    Path(FillRule, Arc<[u8]>),
    /// Nothing that mixes: `none`, a `url()`, a circle or an ellipse with a keyword for a radius.
    Fixed(ClipPathValue),
}

/// A `clip-path`, with its units resolved but its percentages kept until paint knows the box.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipValue {
    form: Form,
    lengths: Vec<ClipLength>,
}

impl ClipValue {
    pub fn of(value: &ClipPathValue, ctx: &LengthCtx) -> ClipValue {
        let of = |form, lengths: &[Length]| ClipValue {
            form,
            lengths: lengths.iter().map(|&l| ClipLength::of(l, ctx)).collect(),
        };
        let ClipPathValue::Shape(shape) = value else {
            return of(Form::Fixed(value.clone()), &[]);
        };
        match &**shape {
            BasicShape::Inset { insets, radii } => of(Form::Inset, &[insets, radii.as_flattened()].concat()),
            BasicShape::Circle {
                radius: ShapeRadius::Length(r),
                at,
            } => of(Form::Circle, &[*r, at.0, at.1]),
            BasicShape::Ellipse {
                rx: ShapeRadius::Length(rx),
                ry: ShapeRadius::Length(ry),
                at,
            } => of(Form::Ellipse, &[*rx, *ry, at.0, at.1]),
            BasicShape::Polygon { rule, points } => ClipValue {
                form: Form::Polygon(*rule),
                lengths: points
                    .iter()
                    .flat_map(|p| [ClipLength::of(p.0, ctx), ClipLength::of(p.1, ctx)])
                    .collect(),
            },
            BasicShape::Path { rule, d } => match PathNumbers::parse(d) {
                Some(p) => ClipValue {
                    form: Form::Path(*rule, p.commands.into()),
                    lengths: p.numbers.into_iter().map(ClipLength::px).collect(),
                },
                None => of(Form::Fixed(value.clone()), &[]),
            },
            _ => of(Form::Fixed(value.clone()), &[]),
        }
    }

    /// Whether the two mix length by length: they're the same kind of shape, with as many lengths, and with no
    /// radius a keyword. Others switch halfway.
    pub fn interpolates(&self, to: &ClipValue) -> bool {
        !matches!(self.form, Form::Fixed(_)) && self.form == to.form && self.lengths.len() == to.lengths.len()
    }

    /// `e` of the way from `self` to `to`; `e` may pass 0 or 1, as an overshooting curve does.
    pub fn mix(self: &Arc<Self>, to: &Arc<Self>, e: f32) -> Arc<ClipValue> {
        if !self.interpolates(to) {
            return if e < 0.5 { self } else { to }.clone();
        }
        match e {
            0.0 => self.clone(),
            1.0 => to.clone(),
            _ => Arc::new(self.sum(1.0 - e, to, e)),
        }
    }

    /// Their lengths added, as `animation-composition: add` has it; `over` where they don't mix.
    pub fn add(under: &Arc<Self>, over: &Arc<Self>) -> Arc<ClipValue> {
        if under.interpolates(over) {
            Arc::new(under.sum(1.0, over, 1.0))
        } else {
            over.clone()
        }
    }

    fn sum(&self, a: f32, to: &ClipValue, b: f32) -> ClipValue {
        // An arc's flags switch where the mix of them reaches a half, as the numbers of any path do on their own.
        ClipValue {
            form: self.form.clone(),
            lengths: self
                .lengths
                .iter()
                .zip(&to.lengths)
                .map(|(x, y)| x.sum(a, y, b))
                .collect(),
        }
    }

    /// The clip path in a reference box `w` by `h`, its lengths in pixels.
    pub fn resolve(&self, w: f32, h: f32) -> ClipPathValue {
        let at = |k: usize, basis: f32| Length::Px(self.lengths[k].resolve(basis));
        let radius = |k: usize, basis: f32| Length::Px(self.lengths[k].resolve(basis).max(0.0));
        let shape = match &self.form {
            Form::Fixed(v) => return v.clone(),
            Form::Inset => BasicShape::Inset {
                insets: [at(0, h), at(1, w), at(2, h), at(3, w)],
                radii: std::array::from_fn(|k| [radius(4 + 2 * k, w), radius(5 + 2 * k, h)]),
            },
            Form::Circle => BasicShape::Circle {
                radius: ShapeRadius::Length(radius(0, w.hypot(h) / std::f32::consts::SQRT_2)),
                at: (at(1, w), at(2, h)),
            },
            Form::Ellipse => BasicShape::Ellipse {
                rx: ShapeRadius::Length(radius(0, w)),
                ry: ShapeRadius::Length(radius(1, h)),
                at: (at(2, w), at(3, h)),
            },
            Form::Polygon(rule) => BasicShape::Polygon {
                rule: *rule,
                points: (0..self.lengths.len() / 2)
                    .map(|k| (at(2 * k, w), at(2 * k + 1, h)))
                    .collect(),
            },
            Form::Path(rule, commands) => {
                let numbers: Vec<f32> = self.lengths.iter().map(|l| l.px).collect();
                BasicShape::Path {
                    rule: *rule,
                    d: PathNumbers::text(commands, &numbers).into(),
                }
            }
        };
        ClipPathValue::Shape(Arc::new(shape))
    }
}

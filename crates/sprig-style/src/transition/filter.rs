//! Computed filter lists and function-by-function interpolation (Filter Effects 1, sections 6 and 14).
//! Matrix interpolation would give different results, notably for hue rotation and compound filters.

use std::sync::Arc;

use crate::values::{Color, FilterFn, LengthCtx};

/// One computed filter function. Lengths are CSS pixels and shadow blur is a standard deviation, unlike
/// `box-shadow`'s blur radius. A list keeps function order until the paint layer folds compatible steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FilterValue {
    Blur(f32),
    Brightness(f32),
    Contrast(f32),
    Grayscale(f32),
    HueRotate(f32),
    Invert(f32),
    Opacity(f32),
    Saturate(f32),
    Sepia(f32),
    DropShadow {
        offset: [f32; 2],
        sigma: f32,
        color: Color,
    },
    /// Internal lowering for a text-shadow list entry; unlike drop-shadow this omits the source.
    ShadowOnly {
        offset: [f32; 2],
        sigma: f32,
        color: Color,
    },
}

/// One retained filter pass's geometric arguments: sigma, x offset and y offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterData {
    pub values: [f32; 3],
    /// A shadow-only composite also interpolates its tint on the GPU.
    pub color: Option<Color>,
    /// The whole source filter list switches discretely in this segment.
    pub discrete: bool,
}

impl FilterData {
    pub fn scaled(self, scale: f32) -> Self {
        Self {
            values: self.values.map(|v| v * scale),
            ..self
        }
    }
    pub fn mix(self, to: Self, e: f32) -> Self {
        if self.discrete {
            return if e < 0.5 { self } else { to };
        }
        let mut values = std::array::from_fn(|i| self.values[i] + (to.values[i] - self.values[i]) * e);
        values[0] = values[0].max(0.0);
        Self {
            values,
            color: self.color.zip(to.color).map(|(a, b)| super::mix_color(a, b, e)),
            discrete: false,
        }
    }
}

impl FilterValue {
    /// A missing function at the end of the shorter list: the matching function with no effect.
    pub fn identity(self) -> Self {
        match self {
            Self::Blur(_) => Self::Blur(0.0),
            Self::Brightness(_) => Self::Brightness(1.0),
            Self::Contrast(_) => Self::Contrast(1.0),
            Self::Grayscale(_) => Self::Grayscale(0.0),
            Self::HueRotate(_) => Self::HueRotate(0.0),
            Self::Invert(_) => Self::Invert(0.0),
            Self::Opacity(_) => Self::Opacity(1.0),
            Self::Saturate(_) => Self::Saturate(1.0),
            Self::Sepia(_) => Self::Sepia(0.0),
            Self::DropShadow { .. } => Self::DropShadow {
                offset: [0.0; 2],
                sigma: 0.0,
                color: Color::TRANSPARENT,
            },
            Self::ShadowOnly { .. } => Self::ShadowOnly {
                offset: [0.0; 2],
                sigma: 0.0,
                color: Color::TRANSPARENT,
            },
        }
    }

    pub fn same_kind(self, other: Self) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }

    /// Corresponding functions interpolate their arguments, with the function's range applied afterward.
    pub fn mix(self, to: Self, e: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * e;
        if let (
            Self::ShadowOnly {
                offset: a,
                sigma: sa,
                color: ca,
            },
            Self::ShadowOnly {
                offset: b,
                sigma: sb,
                color: cb,
            },
        ) = (self, to)
        {
            return Self::ShadowOnly {
                offset: [lerp(a[0], b[0]), lerp(a[1], b[1])],
                sigma: lerp(sa, sb).max(0.0),
                color: super::mix_color(ca, cb, e),
            };
        }
        match (self, to) {
            (Self::Blur(a), Self::Blur(b)) => Self::Blur(lerp(a, b).max(0.0)),
            (Self::Brightness(a), Self::Brightness(b)) => Self::Brightness(lerp(a, b).max(0.0)),
            (Self::Contrast(a), Self::Contrast(b)) => Self::Contrast(lerp(a, b).max(0.0)),
            (Self::Grayscale(a), Self::Grayscale(b)) => Self::Grayscale(lerp(a, b).clamp(0.0, 1.0)),
            (Self::HueRotate(a), Self::HueRotate(b)) => Self::HueRotate(lerp(a, b)),
            (Self::Invert(a), Self::Invert(b)) => Self::Invert(lerp(a, b).clamp(0.0, 1.0)),
            (Self::Opacity(a), Self::Opacity(b)) => Self::Opacity(lerp(a, b).clamp(0.0, 1.0)),
            (Self::Saturate(a), Self::Saturate(b)) => Self::Saturate(lerp(a, b).max(0.0)),
            (Self::Sepia(a), Self::Sepia(b)) => Self::Sepia(lerp(a, b).clamp(0.0, 1.0)),
            (
                Self::DropShadow {
                    offset: a,
                    sigma: sa,
                    color: ca,
                },
                Self::DropShadow {
                    offset: b,
                    sigma: sb,
                    color: cb,
                },
            ) => Self::DropShadow {
                offset: [lerp(a[0], b[0]), lerp(a[1], b[1])],
                sigma: lerp(sa, sb).max(0.0),
                color: super::mix_color(ca, cb, e),
            },
            _ => {
                if e < 0.5 {
                    self
                } else {
                    to
                }
            }
        }
    }

    pub fn scaled(self, scale: f32) -> Self {
        match self {
            Self::Blur(sigma) => Self::Blur(sigma * scale),
            Self::DropShadow { offset, sigma, color } => Self::DropShadow {
                offset: offset.map(|v| v * scale),
                sigma: sigma * scale,
                color,
            },
            Self::ShadowOnly { offset, sigma, color } => Self::ShadowOnly {
                offset: offset.map(|v| v * scale),
                sigma: sigma * scale,
                color,
            },
            value => value,
        }
    }
}

pub fn resolve(functions: &[FilterFn], current: Color, ctx: &LengthCtx) -> Arc<[FilterValue]> {
    functions
        .iter()
        .map(|f| match *f {
            FilterFn::Blur(l) => FilterValue::Blur(l.to_px(ctx).unwrap_or(0.0).max(0.0)),
            FilterFn::Brightness(v) => FilterValue::Brightness(v),
            FilterFn::Contrast(v) => FilterValue::Contrast(v),
            FilterFn::Grayscale(v) => FilterValue::Grayscale(v),
            FilterFn::HueRotate(v) => FilterValue::HueRotate(v),
            FilterFn::Invert(v) => FilterValue::Invert(v),
            FilterFn::Opacity(v) => FilterValue::Opacity(v),
            FilterFn::Saturate(v) => FilterValue::Saturate(v),
            FilterFn::Sepia(v) => FilterValue::Sepia(v),
            FilterFn::DropShadow(s) => FilterValue::DropShadow {
                offset: [s.x.to_px(ctx).unwrap_or(0.0), s.y.to_px(ctx).unwrap_or(0.0)],
                sigma: s.blur.to_px(ctx).unwrap_or(0.0).max(0.0),
                color: s.color.resolve(current),
            },
        })
        .collect()
}

/// A mismatch in the common prefix makes the entire list discrete; trailing functions pad with identities.
pub fn compatible(a: &[FilterValue], b: &[FilterValue]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.same_kind(*b))
}

/// Samples a filter track into reusable storage. No allocation after its longest list has fit.
pub fn sample(track: &super::Track, time: f64, out: &mut Vec<FilterValue>) {
    let (a, b, e, scale) = match &track.animation {
        Some(animation) => {
            match animation.progress(animation.held.map_or(time - track.start, f64::from), track.duration) {
                Some(p) => {
                    let (a, b, e) = animation.segment(p);
                    (a, b, e, track.scale)
                }
                None => (&track.to, &track.to, 0.0, 1.0),
            }
        }
        None => (&track.from, &track.to, track.progress(time), 1.0),
    };
    out.clear();
    let (super::AnimatedValue::Filters(a), super::AnimatedValue::Filters(b)) = (a, b) else {
        return;
    };
    if !compatible(a, b) || e == 0.0 || e == 1.0 {
        let values = if e < 0.5 { a } else { b };
        out.extend(values.iter().map(|f| f.scaled(scale)));
    } else {
        out.extend((0..a.len().max(b.len())).map(|i| {
            let a = a.get(i).copied().unwrap_or_else(|| b[i].identity());
            let b = b.get(i).copied().unwrap_or_else(|| a.identity());
            a.mix(b, e).scaled(scale)
        }));
    }
}

pub fn mix(a: &Arc<[FilterValue]>, b: &Arc<[FilterValue]>, e: f32) -> Arc<[FilterValue]> {
    if !compatible(a, b) {
        return if e < 0.5 { a.clone() } else { b.clone() };
    }
    if e == 0.0 {
        return a.clone();
    }
    if e == 1.0 {
        return b.clone();
    }
    (0..a.len().max(b.len()))
        .map(|i| {
            let left = a.get(i).copied().unwrap_or_else(|| b[i].identity());
            let right = b.get(i).copied().unwrap_or_else(|| a[i].identity());
            left.mix(right, e)
        })
        .collect()
}

pub fn scaled(values: &Arc<[FilterValue]>, scale: f32) -> Arc<[FilterValue]> {
    if scale == 1.0 {
        values.clone()
    } else {
        values.iter().map(|f| f.scaled(scale)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorter_lists_pad_with_function_identities_in_order() {
        let none: Arc<[FilterValue]> = Arc::from([]);
        let filters: Arc<[FilterValue]> = Arc::from([
            FilterValue::Blur(8.0),
            FilterValue::Brightness(3.0),
            FilterValue::Grayscale(1.0),
            FilterValue::Opacity(0.0),
            FilterValue::HueRotate(720.0),
            FilterValue::DropShadow {
                offset: [8.0, -4.0],
                sigma: 6.0,
                color: Color::rgba(1.0, 0.0, 0.0, 1.0),
            },
        ]);
        assert_eq!(
            &*mix(&none, &filters, 0.5),
            &[
                FilterValue::Blur(4.0),
                FilterValue::Brightness(2.0),
                FilterValue::Grayscale(0.5),
                FilterValue::Opacity(0.5),
                FilterValue::HueRotate(360.0),
                FilterValue::DropShadow {
                    offset: [4.0, -2.0],
                    sigma: 3.0,
                    color: Color::rgba(1.0, 0.0, 0.0, 0.5)
                },
            ]
        );
        assert_eq!(scaled(&filters, 2.0)[0], FilterValue::Blur(16.0));
        assert_eq!(scaled(&filters, 2.0)[4], FilterValue::HueRotate(720.0));
        assert_eq!(mix(&none, &filters, -0.5)[0], FilterValue::Blur(0.0));
        assert_eq!(mix(&none, &filters, 1.5)[2], FilterValue::Grayscale(1.0));
    }

    #[test]
    fn function_mismatch_makes_every_function_discrete() {
        let a: Arc<[FilterValue]> = Arc::from([FilterValue::Blur(0.0), FilterValue::Contrast(1.0)]);
        let b: Arc<[FilterValue]> = Arc::from([FilterValue::Blur(10.0), FilterValue::Brightness(3.0)]);
        assert!(!compatible(&a, &b));
        assert_eq!(mix(&a, &b, 0.49), a);
        assert_eq!(mix(&a, &b, 0.5), b);
    }
}

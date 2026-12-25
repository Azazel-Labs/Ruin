//! `animation-composition`: a keyframe's value combined with the element's own, the value under it.

use super::clip::ClipValue;
use super::{AnimatedValue, LayoutValue};
use crate::style::animation::Composite;
use crate::style::corner;
use crate::style::values::Color;

/// `over`, a keyframe's value, combined with `under`, the element's own, as `composite` says. Values that don't
/// add (discrete ones, filters, shadows, box-relative radii) and a mismatched pair are `over`, as `replace` has
/// them: design.md's Status lists them.
pub fn compose(under: &AnimatedValue, over: &AnimatedValue, composite: Composite) -> AnimatedValue {
    if composite == Composite::Replace {
        return over.clone();
    }
    match (under, over) {
        (AnimatedValue::Colors(a), AnimatedValue::Colors(b)) => {
            AnimatedValue::Colors(std::array::from_fn(|k| add_color(a[k], b[k])))
        }
        (AnimatedValue::Opacity(a), AnimatedValue::Opacity(b)) => AnimatedValue::Opacity((a + b).clamp(0.0, 1.0)),
        (AnimatedValue::TextStrokeWidth(a), AnimatedValue::TextStrokeWidth(b)) => AnimatedValue::TextStrokeWidth(a + b),
        (AnimatedValue::Radii(a), AnimatedValue::Radii(b)) => {
            AnimatedValue::Radii(std::array::from_fn(|k| corner::sum(a[k], 1.0, b[k], 1.0)))
        }
        (AnimatedValue::Layout(a), AnimatedValue::Layout(b)) => AnimatedValue::Layout(add_layout(a, b)),
        (AnimatedValue::SvgLength(a), AnimatedValue::SvgLength(b)) => AnimatedValue::SvgLength(add_layout(a, b)),
        (AnimatedValue::ClipPath(a), AnimatedValue::ClipPath(b)) => AnimatedValue::ClipPath(ClipValue::add(a, b)),
        (AnimatedValue::Positions(a), AnimatedValue::Positions(b)) => {
            AnimatedValue::Positions(super::tiles::add_positions(a, b))
        }
        _ => over.clone(),
    }
}

/// Two colors added channel by channel, premultiplied, each clamped as CSS clamps a color: to white, or to the brighter
/// of the two when that's past it.
fn add_color(a: Color, b: Color) -> Color {
    let (pa, pb) = (
        [a.r * a.a, a.g * a.a, a.b * a.a, a.a],
        [b.r * b.a, b.g * b.a, b.b * b.a, b.a],
    );
    let m: [f32; 4] = std::array::from_fn(|k| (pa[k] + pb[k]).clamp(0.0, pa[k].max(pb[k]).max(1.0)));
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

fn add_layout(a: &LayoutValue, b: &LayoutValue) -> LayoutValue {
    match (a, b) {
        (LayoutValue::Length { px, fraction }, LayoutValue::Length { px: p, fraction: f }) => LayoutValue::Length {
            px: px + p,
            fraction: fraction + f,
        },
        (LayoutValue::Number(a), LayoutValue::Number(b)) => LayoutValue::Number(a + b),
        _ => *b,
    }
}

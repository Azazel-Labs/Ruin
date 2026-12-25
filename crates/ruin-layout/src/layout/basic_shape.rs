//! CSS basic shapes in a reference box of a known size, for whoever clips to them, moves along them or sets lines
//! around them.

use super::Rect;
use crate::style::computed::ShapeRadius;
use crate::style::corner;
use crate::style::values::{Length, LengthCtx};

/// An `inset()`'s box in `r`: x0, y0, x1, y1. Insets that cross meet.
pub fn inset_box(insets: &[Length; 4], r: Rect, ctx: &LengthCtx) -> [f32; 4] {
    let x0 = r.x + insets[3].resolve(r.w, ctx);
    let y0 = r.y + insets[0].resolve(r.h, ctx);
    let x1 = (r.x + r.w - insets[1].resolve(r.w, ctx)).max(x0);
    let y1 = (r.y + r.h - insets[2].resolve(r.h, ctx)).max(y0);
    [x0, y0, x1, y1]
}

/// Corner radii (top left on) of a `w` by `h` box in reference box `of`, which percentages are of, scaled down
/// together where neighbors would overlap, as CSS does.
pub fn corner_radii(radii: &[[Length; 2]; 4], of: Rect, w: f32, h: f32, ctx: &LengthCtx) -> [f32; 4] {
    let radii = radii.map(|[x, y]| corner::animated([x.resolve(of.w, ctx), y.resolve(of.h, ctx)]));
    corner::fit(radii, (w, h))
}

/// A circle's center and radius in `r`.
pub fn circle(radius: ShapeRadius, at: (Length, Length), r: Rect, ctx: &LengthCtx) -> ([f32; 2], f32) {
    let c = [r.x + at.0.resolve(r.w, ctx), r.y + at.1.resolve(r.h, ctx)];
    let sides = [c[0] - r.x, r.x + r.w - c[0], c[1] - r.y, r.y + r.h - c[1]].map(f32::abs);
    let radius = match radius {
        ShapeRadius::ClosestSide => sides.into_iter().fold(f32::INFINITY, f32::min),
        ShapeRadius::FarthestSide => sides.into_iter().fold(0.0, f32::max),
        ShapeRadius::Length(l) => l.resolve(r.w.hypot(r.h) / std::f32::consts::SQRT_2, ctx),
    };
    (c, radius.max(0.0))
}

/// An ellipse's center and radii in `r`.
pub fn ellipse(
    rx: ShapeRadius,
    ry: ShapeRadius,
    at: (Length, Length),
    r: Rect,
    ctx: &LengthCtx,
) -> ([f32; 2], f32, f32) {
    let c = [r.x + at.0.resolve(r.w, ctx), r.y + at.1.resolve(r.h, ctx)];
    let one = |radius: ShapeRadius, near: f32, far: f32, basis: f32| match radius {
        ShapeRadius::ClosestSide => near.abs().min(far.abs()),
        ShapeRadius::FarthestSide => near.abs().max(far.abs()),
        ShapeRadius::Length(l) => l.resolve(basis, ctx).max(0.0),
    };
    let rx = one(rx, c[0] - r.x, r.x + r.w - c[0], r.w);
    let ry = one(ry, c[1] - r.y, r.y + r.h - c[1], r.h);
    (c, rx, ry)
}

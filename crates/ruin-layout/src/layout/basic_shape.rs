//! CSS basic shapes in a reference box of a known size, for whoever clips to them, moves along them or sets lines
//! around them.

use super::Rect;
use crate::style::computed::{ShapeBox, ShapeRadius};
use crate::style::corner;
use crate::style::values::{Length, LengthCtx};

/// What's around a box's content, each `[top, right, bottom, left]`.
#[derive(Clone, Copy, Debug)]
pub struct Edges {
    pub margin: [f32; 4],
    pub border: [f32; 4],
    pub padding: [f32; 4],
}

impl Edges {
    /// The box `which` names, where the border box is `border_box`.
    pub fn rect(&self, border_box: Rect, which: ShapeBox) -> Rect {
        match which {
            ShapeBox::Margin => border_box.inset(self.margin.map(|v| -v)),
            ShapeBox::Border => border_box,
            ShapeBox::HalfBorder => border_box.inset(self.border.map(|v| v / 2.0)),
            ShapeBox::Padding => border_box.inset(self.border),
            ShapeBox::Content => border_box.inset(self.border).inset(self.padding),
        }
    }

    /// The radii of that box's corners, across and down from the top left on, where the border box's are `radii`.
    pub fn radii(&self, radii: [[f32; 2]; 4], which: ShapeBox) -> [[f32; 2]; 4] {
        let less = |radii: [[f32; 2]; 4], by: [f32; 4]| {
            let by = corner_sides(by);
            std::array::from_fn(|k| std::array::from_fn(|axis| (radii[k][axis] - by[k][axis]).max(0.0)))
        };
        match which {
            ShapeBox::Margin => {
                let by = corner_sides(self.margin);
                std::array::from_fn(|k| std::array::from_fn(|axis| outset(radii[k][axis], by[k][axis])))
            }
            ShapeBox::Border => radii,
            ShapeBox::HalfBorder => less(radii, self.border.map(|v| v / 2.0)),
            ShapeBox::Padding => less(radii, self.border),
            ShapeBox::Content => less(less(radii, self.border), self.padding),
        }
    }
}

/// The sides beside each corner, from the top left on: the one across from it, then the one down.
fn corner_sides([top, right, bottom, left]: [f32; 4]) -> [[f32; 2]; 4] {
    [[left, top], [right, top], [right, bottom], [left, bottom]]
}

/// A corner's radius outside a margin: as much longer, but less so for a corner that's sharper than its margin is
/// wide, so that a square one stays square.
fn outset(radius: f32, margin: f32) -> f32 {
    if radius <= 0.0 {
        0.0
    } else if margin <= radius {
        (radius + margin).max(0.0)
    } else {
        radius + margin * (1.0 + (radius / margin - 1.0).powi(3))
    }
}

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

/// How far the corner of `r` that `pick` finds, of two, is from `c`.
fn corner_from(c: [f32; 2], r: Rect, pick: fn(f32, f32) -> f32) -> f32 {
    let of = |at: f32, side: f32, long: f32| pick((at - side).abs(), (side + long - at).abs());
    of(c[0], r.x, r.w).hypot(of(c[1], r.y, r.h))
}

/// A circle's center and radius in `r`.
pub fn circle(radius: ShapeRadius, at: (Length, Length), r: Rect, ctx: &LengthCtx) -> ([f32; 2], f32) {
    let c = [r.x + at.0.resolve(r.w, ctx), r.y + at.1.resolve(r.h, ctx)];
    let sides = [c[0] - r.x, r.x + r.w - c[0], c[1] - r.y, r.y + r.h - c[1]].map(f32::abs);
    let radius = match radius {
        ShapeRadius::ClosestSide => sides.into_iter().fold(f32::INFINITY, f32::min),
        ShapeRadius::FarthestSide => sides.into_iter().fold(0.0, f32::max),
        ShapeRadius::ClosestCorner => corner_from(c, r, f32::min),
        ShapeRadius::FarthestCorner => corner_from(c, r, f32::max),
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
        ShapeRadius::ClosestCorner => corner_from(c, r, f32::min),
        ShapeRadius::FarthestCorner => corner_from(c, r, f32::max),
        ShapeRadius::Length(l) => l.resolve(basis, ctx).max(0.0),
    };
    let rx = one(rx, c[0] - r.x, r.x + r.w - c[0], r.w);
    let ry = one(ry, c[1] - r.y, r.y + r.h - c[1], r.h);
    (c, rx, ry)
}

/// A polygon's points in `r`.
pub fn polygon_points(points: &[(Length, Length)], r: Rect, ctx: &LengthCtx) -> Vec<[f32; 2]> {
    points
        .iter()
        .map(|(x, y)| [r.x + x.resolve(r.w, ctx), r.y + y.resolve(r.h, ctx)])
        .collect()
}

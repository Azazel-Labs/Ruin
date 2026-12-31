//! Vector math for what's drawn in a 3D view, on the arrays it takes ([`Vec3`]).
//!
//! ```
//! # extern crate ruin_paint as ruin;
//! use ruin::paint::view3d::math;
//!
//! // A point two units along the way from `a` to `b`, and an arrow's side square to that way.
//! let (a, b) = ([0.0, 1.0, 0.0], [4.0, 1.0, 0.0]);
//! let way = math::unit(math::sub(b, a)).unwrap();
//! assert_eq!(math::along(a, way, 2.0), [2.0, 1.0, 0.0]);
//! let [side, _] = math::sides(way);
//! assert_eq!(math::dot(side, way), 0.0);
//! ```

use super::Vec3;

/// `a` and `b` added.
pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `b` taken from `a`: the way from point `b` to point `a`.
pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a` made `by` times as long.
pub fn scale(a: Vec3, by: f32) -> Vec3 {
    [a[0] * by, a[1] * by, a[2] * by]
}

/// The point `far` times direction `way` from point `from`.
pub fn along(from: Vec3, way: Vec3, far: f32) -> Vec3 {
    add(from, scale(way, far))
}

/// The point `t` of the way from `a` (0) to `b` (1).
pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    along(a, sub(b, a), t)
}

/// The dot product: for directions a unit long, the cosine of the angle between them.
pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The cross product, square to both by the right hand's rule: x crossed with y is z.
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// How long `a` is.
pub fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

/// How far point `a` is from point `b`.
pub fn distance(a: Vec3, b: Vec3) -> f32 {
    length(sub(a, b))
}

/// Direction `a` made a unit long, or `None` for one with no length, or an endless one.
pub fn unit(a: Vec3) -> Option<Vec3> {
    let l = length(a);
    (l > 0.0 && l.is_finite()).then(|| scale(a, 1.0 / l))
}

/// Two directions a unit long, square to `way` and to each other, where which ones doesn't matter: a circle's round
/// `way`. Crossed, they point along `way`. For no direction at all, they're x and z.
pub fn sides(way: Vec3) -> [Vec3; 2] {
    let n = unit(way).unwrap_or([0.0, -1.0, 0.0]);
    let other = if n[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = unit(cross(other, n)).unwrap_or([1.0, 0.0, 0.0]);
    [u, cross(n, u)]
}

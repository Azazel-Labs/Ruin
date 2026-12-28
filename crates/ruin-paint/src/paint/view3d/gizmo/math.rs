//! Where a pointer's ray meets the lines and planes handles move on, and what's near a point on the screen.

use super::super::model::turn_round;
use super::super::piece::{add, cross, dot, scale, sub, unit};
use super::super::render3d::Frame3d;
use super::super::{Vec3, len};

/// How much farther than the handle a drag can go, in its distances from the eye: past it the pointer is all but at the
/// horizon, where a pixel is a mile.
const FAR: f32 = 200.0;

pub(super) fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// How far `at` is from the line through `points`, or from the one point.
pub(super) fn along(points: &[[f32; 2]], at: [f32; 2]) -> f32 {
    let to = |a: [f32; 2], b: [f32; 2]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l2 = d[0] * d[0] + d[1] * d[1];
        let t = if l2 > 0.0 {
            (((at[0] - a[0]) * d[0] + (at[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        distance(at, [a[0] + d[0] * t, a[1] + d[1] * t])
    };
    match points {
        [] => f32::INFINITY,
        [p] => distance(at, *p),
        _ => points.windows(2).map(|w| to(w[0], w[1])).fold(f32::INFINITY, f32::min),
    }
}

/// Whether `at` is in the polygon of `points`.
pub(super) fn inside(points: &[[f32; 2]], at: [f32; 2]) -> bool {
    let mut odd = false;
    for (i, a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        if (a[1] > at[1]) != (b[1] > at[1]) && at[0] < (b[0] - a[0]) * (at[1] - a[1]) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
    }
    odd
}

/// The turn that takes +y to direction `d`.
pub(super) fn facing(d: Vec3) -> [f32; 4] {
    let Some(u) = unit(d) else { return [0.0, 0.0, 0.0, 1.0] };
    let axis = cross([0.0, 1.0, 0.0], u);
    let down = [1.0, 0.0, 0.0, 0.0];
    turn_round(axis, len(axis).atan2(u[1]).to_degrees()).unwrap_or(if u[1] < 0.0 { down } else { [0.0, 0.0, 0.0, 1.0] })
}

/// Some direction square to unit `n`.
pub(super) fn beside(n: Vec3) -> Vec3 {
    let other = if n[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    unit(cross(other, n)).unwrap_or([1.0, 0.0, 0.0])
}

/// Where the ray through `at` meets the plane through `pivot` with unit normal `n`, from the pivot. `None` where it
/// doesn't, or only all but at the horizon.
pub(super) fn on_plane(view: &Frame3d, at: [f32; 2], pivot: Vec3, n: Vec3) -> Option<Vec3> {
    let [from, ray] = view.ray(at);
    // From the pivot, so it holds far from the scene's origin.
    let from = sub(from, pivot);
    let t = -dot(from, n) / dot(ray, n);
    // An orthographic view has no horizon: what's as far as the eye would be if it saw as much in perspective.
    let far = if view.even() {
        len(from) + FAR * view.height / view.focal
    } else {
        FAR * len(from)
    };
    (t > 0.0 && t < far).then(|| add(from, scale(ray, t)))
}

/// How far along unit `axis` from `pivot` the pointer at `at` is: on the plane through the axis that faces the eye most.
pub(super) fn on_axis(view: &Frame3d, at: [f32; 2], pivot: Vec3, axis: Vec3) -> Option<f32> {
    let eye = view.toward_eye(pivot);
    let n = unit(sub(eye, scale(axis, dot(eye, axis))))?;
    Some(dot(on_plane(view, at, pivot, n)?, axis))
}

/// The angle in radians from direction `from` to `to` round unit `axis`, both square to it.
pub(super) fn angle(axis: Vec3, from: Vec3, to: Vec3) -> f32 {
    dot(cross(from, to), axis).atan2(dot(from, to))
}

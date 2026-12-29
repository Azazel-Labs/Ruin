//! Lengths and angles, as a drawing has them.

use super::super::math::{self, add, along, dot, length, mix, scale, sub, unit};
use super::super::{Draw3d, Px, Stroke, Vec3};
use super::{EDGE, LETTERS, faint};

impl Draw3d<'_> {
    /// How far it is from `a` to `b`, as a builder's plan has it: a line between them moved `off` out of the way, with an
    /// arrow at each end, a line from each point to it, and `text` on it. `off` can be nothing.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::{Camera, View3d, math};
    /// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 40.0, 8.0));
    /// let (a, b) = ([0.0, 0.0, 0.0], [2.4, 0.0, 0.0]);
    /// view.record(|d| {
    ///     d.measure(a, b, [0.0, 0.0, 0.5], &format!("{:.2} m", math::distance(a, b)));
    /// });
    /// # assert!(!view.shapes().is_empty());
    /// ```
    pub fn measure(&mut self, a: Vec3, b: Vec3, off: Vec3, text: &str) -> &mut Self {
        let line = self.line();
        self.apart(|d| {
            d.fill(line.color.with_alpha(1.0)).stroke(line);
            let (p, q) = (add(a, off), add(b, off));
            let mid = mix(p, q, 0.5);
            if off != [0.0; 3] {
                d.stroke(faint(line, 0.6));
                for end in [a, b] {
                    d.segment(along(end, off, 0.12), along(end, off, 1.2));
                }
                d.stroke(line);
            }
            d.arrow(mid, p, Px(8.0));
            d.arrow(mid, q, Px(8.0));
            // Its edge is wide, so that it breaks the line behind it.
            d.stroke(Stroke::px(LETTERS * 0.8).color(EDGE)).on_top();
            d.flat_text(mid, text, Px(LETTERS), [0.0, -0.36]);
        })
    }

    /// The angle at `corner` between the ways to `a` and to `b`: both lines, an arc between them `radius` scene units out,
    /// and its degrees.
    pub fn measure_angle(&mut self, a: Vec3, corner: Vec3, b: Vec3, radius: f32) -> &mut Self {
        let (Some(u), Some(w)) = (unit(sub(a, corner)), unit(sub(b, corner))) else {
            return self;
        };
        let line = self.line();
        let deg = angle(u, w);
        self.apart(|d| {
            d.fill(line.color.with_alpha(1.0));
            d.stroke(faint(line, 0.7).dash(Px(6.0), Px(4.0)));
            d.segment(corner, a);
            d.segment(corner, b);
            // Square to `u`, toward `w`: with the two opposite, any way round.
            let side = unit(sub(w, scale(u, dot(u, w)))).unwrap_or(math::sides(u)[0]);
            let on = |share: f32| super::light::off(u, side, deg * share);
            d.stroke(line);
            let arc: Vec<Vec3> = (0..=24).map(|i| along(corner, on(i as f32 / 24.0), radius)).collect();
            d.polyline(&arc);
            for p in [a, corner, b] {
                d.dot(p, 4.0, line.color);
            }
            d.label(along(corner, on(0.5), radius * 1.6), &format!("{deg:.1}°"), LETTERS);
        })
    }
}

/// Degrees between two directions, 0 to 180: to within a hundredth of one even when they're nearly the same.
pub(super) fn angle(u: Vec3, w: Vec3) -> f32 {
    2.0 * length(sub(u, w)).atan2(length(add(u, w))).to_degrees()
}

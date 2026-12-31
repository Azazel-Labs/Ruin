//! Amounts that point somewhere, and what a ray or a swept shape meets.

use super::super::math::{self, along, distance, length, mix, sub, unit};
use super::super::{Draw3d, Px, Stroke, Vec3, World};
use super::{ColorScale, faint};

/// The points of a lattice in the box from `lo` to `hi`, `count` along each axis with the ends among them (one alone is in
/// the middle): where to sample a wind, or anything else that's everywhere.
pub fn lattice([lo, hi]: [Vec3; 2], count: [usize; 3]) -> impl Iterator<Item = Vec3> {
    let on = move |k: usize, i: usize| match count[k] {
        1 => (lo[k] + hi[k]) / 2.0,
        n => lo[k] + (hi[k] - lo[k]) * i as f32 / (n - 1) as f32,
    };
    (0..count[0] * count[1] * count[2]).map(move |i| {
        let (x, rest) = (i % count[0], i / count[0]);
        [on(0, x), on(1, rest % count[1]), on(2, rest / count[1])]
    })
}

impl Draw3d<'_> {
    /// An arrow at each point of `samples` the way its vector goes, centered on it, in the color `scale` has for how long that
    /// is: a wind, a current, a magnet's pull. The most is `longest` scene units long, and the least a third of it, so
    /// that it still shows its way. [`ColorScale::lines`] stands out on a dark background.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::{Camera, View3d, show::{ColorScale, lattice}};
    /// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 40.0, 8.0));
    /// // A whirl round the middle, up to 2 meters a second.
    /// let wind = |[x, _, z]: [f32; 3]| [-z, 0.0, x];
    /// let points = lattice([[-1.4, 0.0, -1.4], [1.4, 0.0, 1.4]], [8, 1, 8]);
    /// view.record(|d| {
    ///     d.field(points.map(|p| (p, wind(p))), &ColorScale::lines([0.0, 2.0]), 0.3);
    /// });
    /// # assert_eq!(view.shapes().len(), 64);
    /// ```
    pub fn field(
        &mut self,
        samples: impl IntoIterator<Item = (Vec3, Vec3)>,
        scale: &ColorScale,
        longest: f32,
    ) -> &mut Self {
        self.apart(|d| {
            for (at, v) in samples {
                let amount = length(v);
                let Some(way) = unit(v) else { continue };
                let long = longest * (1.0 + 2.0 * scale.share(amount)) / 3.0;
                let color = scale.color(amount);
                d.fill(color).stroke(Stroke::px(1.8).color(color));
                let half = long / 2.0;
                d.arrow(along(at, way, -half), along(at, way, half), World(longest * 0.24));
            }
        })
    }

    /// `force` on what's at `at`, as an arrow from there `per` scene units long for each unit of it, in the color `scale` has
    /// for how strong it is.
    pub fn force(&mut self, at: Vec3, force: Vec3, scale: &ColorScale, per: f32) -> &mut Self {
        let color = scale.color(length(force));
        self.apart(|d| {
            d.fill(color).stroke(Stroke::px(2.2).color(color));
            if force != [0.0; 3] {
                d.arrow(at, along(at, force, per), Px(9.0));
            }
        })
    }

    /// Where two things touch: a ring at `at` round `normal`, and the push of `strength` along it as [`Draw3d::force`] draws
    /// one. They're often inside what touches: draw them [`Draw3d::on_top`].
    pub fn contact(&mut self, at: Vec3, normal: Vec3, strength: f32, scale: &ColorScale, per: f32) -> &mut Self {
        let Some(n) = unit(normal) else { return self };
        let color = scale.color(strength);
        self.force(at, math::scale(n, strength), scale, per);
        self.apart(|d| {
            d.no_fill().stroke(Stroke::px(1.6).color(color));
            d.ring(at, Px(8.0)).normal(n);
            d.dot(at, 2.6, color);
        })
    }

    /// A ray cast from `from` toward `to`, in the stroke. With what it hit, `hit` (where, and which way the surface there
    /// faces), it stops there with a mark on the surface and an arrow off it, and the rest is dashed; one that hit nothing is
    /// dashed all the way.
    pub fn cast(&mut self, from: Vec3, to: Vec3, hit: Option<(Vec3, Vec3)>) -> &mut Self {
        let line = self.line();
        self.apart(|d| {
            let missed = faint(line, 0.5).dash(Px(6.0), Px(5.0));
            d.dot(from, 4.0, line.color);
            let Some((at, normal)) = hit else {
                d.stroke(missed).segment(from, to);
                return;
            };
            d.stroke(missed).segment(at, to);
            d.stroke(line).segment(from, at);
            if let Some(n) = unit(normal) {
                let size = distance(from, to) * 0.08;
                d.no_fill().ring(at, World(size * 0.3)).normal(n);
                d.fill(line.color).arrow(at, along(at, n, size), Px(8.0));
            }
            d.dot(at, 3.5, line.color);
        })
    }

    /// A ball of `radius` swept from `from` toward `to`: the way it went in the stroke, and the ball where it stopped, in the
    /// fill. `stopped` is how far of the way it got, from 0 to 1: 1 when nothing was in its way.
    pub fn sweep(&mut self, from: Vec3, to: Vec3, radius: f32, stopped: f32) -> &mut Self {
        let share = if stopped.is_nan() { 1.0 } else { stopped.clamp(0.0, 1.0) };
        let end = mix(from, to, share);
        let line = self.line();
        self.apart(|d| {
            d.stroke(line).wire_capsule(from, end, radius);
            if share < 1.0 {
                if let Some(way) = unit(sub(to, from)) {
                    d.stroke(faint(line, 0.5).dash(Px(6.0), Px(5.0)));
                    d.segment(along(end, way, radius), along(to, way, radius));
                }
                d.no_stroke().sphere(end, World(radius));
            }
        })
    }
}

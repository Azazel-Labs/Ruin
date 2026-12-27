//! Where the points of a page that stands in a 3D scene are, and which of them a ray meets: what a game needs for the mouse, a
//! crosshair or a hand to find its place on the page.

use std::f64::consts::{PI, TAU};

/// The surface that a page in a scene is on, in the space of what it's attached to and in its units: the page's middle is where
/// all three are 0, x goes right and y up, and the page faces its reader along z.
///
/// The camera sees the page there with a [`WorldView`](super::WorldView) whose `panel_to_clip` goes from this space, after a
/// scale by `width / page[0]`, and by less than 0 for y, as a page's own y goes down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPanel {
    /// The page's size, in CSS pixels.
    pub page: [f32; 2],
    /// How wide it is along its curve. Its height follows from the page's size.
    pub width: f32,
    /// How far around its reader it goes, in degrees, as [`WorldView::curve`](super::WorldView::curve).
    pub curve: f32,
}

impl WorldPanel {
    pub fn height(&self) -> f32 {
        self.width * self.page[1] / self.page[0]
    }

    /// The radius of the curve, less than 0 for one that bulges toward its reader: `None` for a flat page.
    fn radius(&self) -> Option<f64> {
        let turn = f64::from(self.curve).to_radians();
        (turn.abs() >= 1e-3).then(|| f64::from(self.width) / turn)
    }

    /// Where a point of the page, in CSS pixels, is, and the way the page faces there.
    pub fn place(&self, point: [f32; 2]) -> ([f32; 3], [f32; 3]) {
        let along = f64::from(point[0] / self.page[0] - 0.5) * f64::from(self.width);
        let y = (0.5 - point[1] / self.page[1]) * self.height();
        let Some(r) = self.radius() else {
            return ([along as f32, y, 0.0], [0.0, 0.0, 1.0]);
        };
        let (sin, cos) = (along / r).sin_cos();
        (
            [(r * sin) as f32, y, (r * (1.0 - cos)) as f32],
            [-sin as f32, 0.0, cos as f32],
        )
    }

    /// The point of the page that's `along` its width from its middle, and at height `y`.
    fn point(&self, along: f64, y: f64) -> [f32; 2] {
        let across = |v: f64, size: f32, page: f32| ((v / f64::from(size) + 0.5) * f64::from(page)) as f32;
        [
            across(along, self.width, self.page[0]),
            across(-y, self.height(), self.page[1]),
        ]
    }

    /// Where a ray from `from` along `along`, of any length, meets the front of the page: the point of the page, in CSS pixels,
    /// and how many times `along` away it is.
    pub fn trace(&self, from: [f32; 3], along: [f32; 3]) -> Option<([f32; 2], f32)> {
        let (from, along) = (from.map(f64::from), along.map(f64::from));
        for t in self.meets(from, along).ok()? {
            let p = at(from, along, t);
            let point = self.point(self.unrolled(p), p[1]);
            let on = (0..2).all(|i| (0.0..=self.page[i]).contains(&point[i]));
            let faces = self.place(point).1.map(f64::from);
            if t >= 0.0 && on && faces[0] * along[0] + faces[2] * along[2] < 0.0 {
                return Some((point, t as f32));
            }
        }
        None
    }

    /// The point of the page a ray is at, past the page's edges too, so that a drag which leaves the page goes on. It's far off
    /// the page for a ray that goes away from it.
    pub fn follow(&self, from: [f32; 3], along: [f32; 3]) -> [f32; 2] {
        if let Some((point, _)) = self.trace(from, along) {
            return point;
        }
        let (from, along) = (from.map(f64::from), along.map(f64::from));
        match self.meets(from, along) {
            Ok(ts) => {
                let ahead = ts.into_iter().filter(|t| t.is_finite() && *t >= 0.0);
                // The front of a hollow page is the far side of its circle, and of one that bulges the near side.
                let hollow = self.radius().is_some_and(|r| r > 0.0);
                let t = ahead.reduce(|near, far| if hollow { far } else { near });
                t.map_or([-1e4; 2], |t| {
                    let p = at(from, along, t);
                    self.point(self.unrolled(p), p[1])
                })
            }
            // Past the side of a curve, it goes on from where a ray would just touch it, by as much as this one misses it.
            Err(t) if t >= 0.0 && t.is_finite() => {
                let p = at(from, along, t);
                let r = self.radius().unwrap_or(1.0);
                let polar = |p: [f64; 3]| ((p[0] / r).atan2(1.0 - p[2] / r), (p[0].hypot(p[2] - r) / r.abs()));
                let ((eye, far), (there, away)) = (polar(from), polar(p));
                let side = turn(there - eye).signum();
                let touches = eye + side * (1.0 / far).min(1.0).acos();
                // From in front of a hollow page the sight goes around its circle's far side, from its middle back to its sides.
                let on = if r > 0.0 { -side } else { side };
                self.point((turn(touches) + on * (away - 1.0)) * r, p[1])
            }
            Err(_) => [-1e4; 2],
        }
    }

    /// How far along the page's width from its middle the point is that `p` is in front of or behind.
    fn unrolled(&self, p: [f64; 3]) -> f64 {
        self.radius().map_or(p[0], |r| (p[0] / r).atan2(1.0 - p[2] / r) * r)
    }

    /// How far along a ray meets the surface, the nearer first, if it went on past its edges. An error has how far along a ray
    /// that misses the curve is nearest to it.
    fn meets(&self, from: [f64; 3], along: [f64; 3]) -> Result<[f64; 2], f64> {
        let Some(r) = self.radius() else {
            let t = -from[2] / along[2];
            return if t.is_finite() { Ok([t; 2]) } else { Err(t) };
        };
        // A line and a circle, seen from above.
        let (x, z) = (from[0], from[2] - r);
        let a = along[0] * along[0] + along[2] * along[2];
        let b = x * along[0] + z * along[2];
        let under = b * b - a * (x * x + z * z - r * r);
        if a < 1e-24 || under < 0.0 {
            return Err(-b / a);
        }
        let root = under.sqrt();
        Ok([(-b - root) / a, (-b + root) / a])
    }
}

fn at(from: [f64; 3], along: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| from[i] + along[i] * t)
}

/// The same angle, no more than half a turn either way.
fn turn(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(curve: f32) -> WorldPanel {
        WorldPanel {
            page: [800.0, 400.0],
            width: 2.0,
            curve,
        }
    }

    fn near(a: &[f32], b: &[f32], by: f32) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < by)
    }

    #[test]
    fn a_curve_goes_around_its_reader() {
        let edge = |curve| panel(curve).place([800.0, 200.0]);
        assert_eq!(edge(0.0), ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
        // Half around: a half circle whose edges face each other, as far toward the reader as it's deep.
        let r = 2.0 / std::f32::consts::PI;
        for (curve, x) in [(180.0, -1.0), (-180.0, 1.0)] {
            let (at, faces) = edge(curve);
            assert!(near(&at, &[r, 0.0, -x * r], 1e-5), "{at:?}");
            assert!(near(&faces, &[x, 0.0, 0.0], 1e-5), "{faces:?}");
        }
    }

    #[test]
    fn a_ray_finds_the_point_it_goes_to() {
        let eye = [0.4, 0.3, 2.5];
        for curve in [0.0, 70.0, -70.0] {
            let panel = panel(curve);
            for point in [[5.0, 5.0], [400.0, 200.0], [700.0, 390.0]] {
                let (to, _) = panel.place(point);
                let along: [f32; 3] = std::array::from_fn(|i| (to[i] - eye[i]) * 0.5);
                let (found, far) = panel.trace(eye, along).expect("it's in front");
                assert!(near(&found, &point, 0.01), "{found:?} for {point:?} bent {curve}");
                assert!((far - 2.0).abs() < 1e-4);
                assert_eq!(panel.follow(eye, along), found);
            }
        }
    }

    #[test]
    fn only_the_front_is_met() {
        let flat = panel(0.0);
        assert_eq!(
            flat.trace([0.0, 0.0, 3.0], [0.0, 0.0, -1.0]),
            Some(([400.0, 200.0], 3.0))
        );
        for (from, along) in [(-3.0, 1.0), (3.0, 1.0)] {
            assert_eq!(flat.trace([0.0, 0.0, from], [0.0, 0.0, along]), None);
        }
        // Through the back of a page that goes most of the way around, to the front on its other side.
        let round = panel(300.0);
        let (point, _) = round.trace([0.0, 0.0, 3.0], [0.1, 0.0, -1.0]).expect("it's open there");
        assert!((point[0] - 400.0).abs() < 200.0);
        assert_eq!(round.trace([0.0, 0.0, -3.0], [0.0, 0.0, 1.0]), None);
    }

    /// A slider that's dragged past the page's edge doesn't come back.
    #[test]
    fn a_drag_goes_on_past_the_edges() {
        for curve in [0.0, 40.0, 90.0, -40.0, -90.0, -170.0] {
            let panel = panel(curve);
            let mut last = 400.0;
            for step in 1..70 {
                let (x, z) = (step as f32 * 0.02).sin_cos();
                let [found, y] = panel.follow([0.0, 0.0, 3.0], [x, 0.0, -z]);
                assert!(found > last, "{found} after {last}, step {step}, bent {curve}");
                assert!((y - 200.0).abs() < 1e-3);
                last = found;
            }
            assert!(last > 900.0, "{last} bent {curve}");
        }
    }
}

//! Where the points of a page that stands in a 3D scene are, and which of them a ray meets: what a game needs for the mouse, a
//! crosshair or a hand to find its place on the page.

use std::f64::consts::{PI, TAU};

use super::Bend;

/// The surface that a page in a scene is on, in the space of what it's attached to and in its units: the page's middle is where
/// all three are 0, x goes right and y up, and the page faces its reader along z.
///
/// The camera sees the page there with a [`WorldView`](super::WorldView) whose `panel_to_clip` goes from this space, after a
/// scale by `width / page[0]`, and by less than 0 for y, as a page's own y goes down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldPanel {
    /// The page's size, in CSS pixels.
    pub page: [f32; 2],
    /// How wide it is along its bend. Its height follows from the page's size.
    pub width: f32,
    /// How it goes around its reader, as [`WorldView::bend`](super::WorldView::bend).
    pub bend: Bend,
}

impl WorldPanel {
    pub fn height(&self) -> f32 {
        self.width * self.page[1] / self.page[0]
    }

    /// The radius of the bend, less than 0 for one that bulges toward its reader: `None` for a flat page.
    fn radius(&self) -> Option<f64> {
        self.bend.radius([self.width, self.height()]).map(f64::from)
    }

    /// One that bends about y in place of one that bends about x: the page with its x and y in each other's places, in a space
    /// that [`swapped`] takes points to and from.
    fn about_y(&self) -> Option<WorldPanel> {
        let Bend::X(degrees) = self.bend else {
            return None;
        };
        Some(WorldPanel {
            page: [self.page[1], self.page[0]],
            width: self.height(),
            bend: Bend::Y(degrees),
        })
    }

    /// A dome's ball, when it's one.
    fn dome(&self) -> Option<Ball> {
        let Bend::Dome(_) = self.bend else {
            return None;
        };
        self.radius().map(|r| Ball { r })
    }

    /// Where a point of the page, in CSS pixels, is, and the way the page faces there.
    pub fn place(&self, point: [f32; 2]) -> ([f32; 3], [f32; 3]) {
        if let Some(turned) = self.about_y() {
            let (at, faces) = turned.place([point[1], point[0]]);
            return (swapped(at), swapped(faces));
        }
        if let Some(ball) = self.dome() {
            let across = |i: usize, size: f32| f64::from(point[i] / self.page[i] - 0.5) * f64::from(size);
            let (at, faces) = ball.place([across(0, self.width), -across(1, self.height())]);
            return (at.map(|v| v as f32), faces.map(|v| v as f32));
        }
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
        if let Some(turned) = self.about_y() {
            let ([y, x], far) = turned.trace(swapped(from), swapped(along))?;
            return Some(([x, y], far));
        }
        let (from, along) = (from.map(f64::from), along.map(f64::from));
        for t in self.meets(from, along).ok()? {
            let [x, y] = self.unrolled(at(from, along, t));
            let point = self.point(x, y);
            let on = (0..2).all(|i| (0.0..=self.page[i]).contains(&point[i]));
            let faces = self.place(point).1.map(f64::from);
            if t >= 0.0 && on && dot(faces, along) < 0.0 {
                return Some((point, t as f32));
            }
        }
        None
    }

    /// The point of the page a ray is at, past the page's edges too, so that a drag which leaves the page goes on. It's far off
    /// the page for a ray that goes away from it.
    pub fn follow(&self, from: [f32; 3], along: [f32; 3]) -> [f32; 2] {
        if let Some(turned) = self.about_y() {
            let [y, x] = turned.follow(swapped(from), swapped(along));
            return [x, y];
        }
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
                    let [x, y] = self.unrolled(at(from, along, t));
                    self.point(x, y)
                })
            }
            // Past the side of a curve, it goes on from where a ray would just touch it, by as much as this one misses it.
            Err(t) if t >= 0.0 && t.is_finite() => {
                let p = at(from, along, t);
                if let Some(ball) = self.dome() {
                    let [x, y] = ball.beside(from, p);
                    return self.point(x, y);
                }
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

    /// How far from the page's middle the point is that `p` is in front of or behind, along its width and its height.
    fn unrolled(&self, p: [f64; 3]) -> [f64; 2] {
        if let Some(ball) = self.dome() {
            return ball.unrolled(p);
        }
        let along = self.radius().map_or(p[0], |r| (p[0] / r).atan2(1.0 - p[2] / r) * r);
        [along, p[1]]
    }

    /// How far along a ray meets the surface, the nearer first, if it went on past its edges. An error has how far along a ray
    /// that misses the curve is nearest to it.
    fn meets(&self, from: [f64; 3], along: [f64; 3]) -> Result<[f64; 2], f64> {
        let Some(r) = self.radius() else {
            let t = -from[2] / along[2];
            return if t.is_finite() { Ok([t; 2]) } else { Err(t) };
        };
        // A line and a ball, or a circle, seen from above.
        let flat = |p: [f64; 3]| if self.dome().is_some() { p } else { [p[0], 0.0, p[2]] };
        let (out, along) = (flat([from[0], from[1], from[2] - r]), flat(along));
        let (a, b) = (dot(along, along), dot(out, along));
        let under = b * b - a * (dot(out, out) - r * r);
        if a < 1e-24 || under < 0.0 {
            return Err(-b / a);
        }
        let root = under.sqrt();
        Ok([(-b - root) / a, (-b + root) / a])
    }
}

/// The ball that a page bends around as a dome: its middle is `r` in front of the page's, or behind it for less than 0. Where
/// on it a point of the page is says how far it is from the page's middle, and which way.
struct Ball {
    r: f64,
}

impl Ball {
    /// Where the point is that's `to` from the page's middle, and the way the page faces there.
    fn place(&self, to: [f64; 2]) -> ([f64; 3], [f64; 3]) {
        let far = to[0].hypot(to[1]);
        let (sin, cos) = (far / self.r).sin_cos();
        let [x, y] = to.map(|v| if far > 0.0 { v / far * sin } else { 0.0 });
        ([self.r * x, self.r * y, self.r * (1.0 - cos)], [-x, -y, cos])
    }

    /// How far from the page's middle the point is that `p` is in front of or behind.
    fn unrolled(&self, p: [f64; 3]) -> [f64; 2] {
        let [x, y] = [p[0] / self.r, p[1] / self.r];
        let sin = x.hypot(y);
        let wider = if sin > 0.0 {
            sin.atan2(1.0 - p[2] / self.r) / sin
        } else {
            1.0
        };
        [x, y].map(|v| v * wider * self.r)
    }

    /// Where a ray that misses it goes on: from where one from `from` would just touch it on the way to `p`, which is this
    /// one's nearest point to it, by as much as it misses.
    fn beside(&self, from: [f64; 3], p: [f64; 3]) -> [f64; 2] {
        let out = |p: [f64; 3]| {
            let p = [p[0], p[1], p[2] - self.r];
            let far = dot(p, p).sqrt();
            (p.map(|v| v / far), far / self.r.abs())
        };
        let ((eye, far), (there, away)) = (out(from), out(p));
        let along = dot(there, eye);
        let side: [f64; 3] = std::array::from_fn(|i| there[i] - eye[i] * along);
        let wide = dot(side, side).sqrt().max(1e-12);
        let cos = (1.0 / far).min(1.0);
        let sin = (1.0 - cos * cos).sqrt();
        let r = self.r.abs();
        let [x, y, z] = std::array::from_fn(|i| (eye[i] * cos + side[i] / wide * sin) * r);
        // Straight out from the page's middle: the ball itself comes back to it on its other side.
        let [x, y] = self.unrolled([x, y, z + self.r]);
        let on = 1.0 + (away - 1.0) * r / x.hypot(y).max(1e-12);
        [x * on, y * on]
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A panel's space with the page's x, which goes right, and its y, which goes down, in each other's places; and back.
fn swapped([x, y, z]: [f32; 3]) -> [f32; 3] {
    [-y, -x, z]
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

    fn panel(degrees: f32) -> WorldPanel {
        bent(Bend::Y(degrees))
    }

    fn bent(bend: Bend) -> WorldPanel {
        WorldPanel {
            page: [800.0, 400.0],
            width: 2.0,
            bend,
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
    fn one_about_x_brings_its_top_and_bottom_nearer() {
        let r = 1.0 / std::f32::consts::PI;
        for (degrees, y) in [(180.0, -1.0), (-180.0, 1.0)] {
            let (at, faces) = bent(Bend::X(degrees)).place([600.0, 0.0]);
            assert!(near(&at, &[0.5, r, -y * r], 1e-5), "{at:?}");
            assert!(near(&faces, &[0.0, y, 0.0], 1e-5), "{faces:?}");
        }
    }

    #[test]
    fn a_dome_brings_every_edge_nearer() {
        let r = 2.0 / std::f32::consts::PI;
        for (degrees, z) in [(180.0, r), (-180.0, -r)] {
            let dome = bent(Bend::Dome(degrees));
            assert_eq!(dome.place([400.0, 200.0]), ([0.0; 3], [0.0, 0.0, 1.0]));
            // The middle of its side is a quarter around, and that of its top, half as far, an eighth.
            let (at, faces) = dome.place([800.0, 200.0]);
            assert!(near(&at, &[r, 0.0, z], 1e-5), "{at:?}");
            assert!(near(&faces, &[-z / r, 0.0, 0.0], 1e-5), "{faces:?}");
            let half = std::f32::consts::FRAC_1_SQRT_2;
            let (at, _) = dome.place([400.0, 0.0]);
            assert!(near(&at, &[0.0, r * half, z * (1.0 - half)], 1e-5), "{at:?}");
        }
    }

    #[test]
    fn a_ray_finds_the_point_it_goes_to() {
        let eye = [0.4, 0.3, 2.5];
        for curve in [0.0, 70.0, -70.0]
            .into_iter()
            .flat_map(|a| [Bend::Y(a), Bend::X(a), Bend::Dome(a)])
        {
            let panel = bent(curve);
            for point in [[5.0, 5.0], [400.0, 200.0], [700.0, 390.0]] {
                let (to, _) = panel.place(point);
                let along: [f32; 3] = std::array::from_fn(|i| (to[i] - eye[i]) * 0.5);
                let (found, far) = panel.trace(eye, along).expect("it's in front");
                assert!(near(&found, &point, 0.01), "{found:?} for {point:?} bent {curve:?}");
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

    /// The ray nearest to one that misses a bend is told of the way it left by, up and to the side as well.
    #[test]
    fn a_drag_goes_on_past_the_edges_of_a_dome_and_one_about_x() {
        let on = |bend: Bend, way: [f32; 2]| {
            let panel = bent(bend);
            let mut last = 0.0;
            for step in 1..60 {
                let (out, z) = (step as f32 * 0.02).sin_cos();
                let [x, y] = panel.follow([0.0, 0.0, 3.0], [way[0] * out, -way[1] * out, -z]);
                let [x, y] = [x - 400.0, y - 200.0];
                let far = x * way[0] + y * way[1];
                assert!(far > last, "{far} after {last}, step {step}, {bend:?} {way:?}");
                if let Bend::Dome(_) = bend {
                    // Straight on.
                    assert!((x * way[1] - y * way[0]).abs() < 1e-2, "{x} {y} {bend:?} {way:?}");
                }
                last = far;
            }
        };
        for degrees in [40.0, 90.0, -40.0, -90.0] {
            on(Bend::X(degrees), [0.0, 1.0]);
            on(Bend::X(degrees), [0.0, -1.0]);
            for way in [[1.0, 0.0], [0.0, 1.0], [-0.6, 0.8]] {
                on(Bend::Dome(degrees), way);
            }
        }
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

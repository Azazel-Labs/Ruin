//! Round solids and their edges: a wedge of what something sees, a donut, a stretched ball, half a ball and an arrow.

use std::f32::consts::{PI, TAU};

use super::math::{add, along, cross, dot, length, scale, sides, sub, unit};
use super::scene::Transform;
use super::{Added, Draw3d, Mesh, Vec3};

/// How many flat sides a whole turn has.
const ROUND: usize = 48;

/// How many of them there are in `turn` radians.
fn steps(turn: f32) -> usize {
    ((turn.abs() / TAU * ROUND as f32).ceil() as usize).max(1)
}

/// Whether `v` can be how long something is.
fn long(v: f32) -> bool {
    v > 0.0 && v.is_finite()
}

/// The sides of a solid as they're added, each with corners of its own, so that the edges between them are sharp.
#[derive(Default)]
struct Sides {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

impl Sides {
    /// A side bent as `at` says, which gives the point `u` of the way across it and `v` of the way up it (each from 0 to 1) and
    /// the way out of the solid there. Which way round it goes doesn't matter, and where it narrows to a point it's
    /// triangles.
    fn side(&mut self, [across, up]: [usize; 2], at: impl Fn(f32, f32) -> (Vec3, Vec3)) {
        let first = self.points.len();
        for j in 0..=up {
            for i in 0..=across {
                let (p, n) = at(i as f32 / across as f32, j as f32 / up as f32);
                self.points.push(p);
                self.normals.push(n);
            }
        }
        let row = across + 1;
        for (j, i) in (0..up).flat_map(|j| (0..across).map(move |i| (j, i))) {
            let c = first + j * row + i;
            for t in [[c, c + 1, c + row + 1], [c, c + row + 1, c + row]] {
                self.triangle(t);
            }
        }
    }

    /// The triangle between points `t`, turned to face out, unless it's too thin to see.
    fn triangle(&mut self, [a, b, c]: [usize; 3]) {
        let [p, q, r] = [a, b, c].map(|i| self.points[i]);
        let (e, f) = (sub(q, p), sub(r, p));
        let face = cross(e, f);
        let longest = dot(e, e).max(dot(f, f)).max(dot(sub(r, q), sub(r, q)));
        if !longest.is_finite() || length(face) <= 1e-5 * longest {
            return;
        }
        let out = [a, b, c].iter().fold([0.0; 3], |n, &i| add(n, self.normals[i]));
        let t = if dot(face, out) < 0.0 { [a, c, b] } else { [a, b, c] };
        self.triangles.push(t.map(|i| i as u32));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(self.points, self.triangles).normals(self.normals)
    }
}

/// The points that `at` gives from 0 to 1, `n` steps of it.
fn bend(n: usize, at: impl Fn(f32) -> Vec3) -> Vec<Vec3> {
    (0..=n).map(|i| at(i as f32 / n as f32)).collect()
}

/// How high a [`Wedge`] is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WedgeHeight {
    /// Scene units, the same all the way out, half of them above where it starts and half below: a slice of a cylinder.
    Units(f32),
    /// Degrees from its lowest edge to its highest, so it's higher further out: a slice of a ball. 180 goes from straight
    /// down to straight up.
    Degrees(f32),
}

/// A slice of a ball or of a cylinder: what a guard sees, a turret's reach, a door's swing. It starts at a point, or a way out
/// from it ([`Wedge::near`]), and is as wide to the left of the way it faces as to the right.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Camera, Color, View3d, Wedge};
///
/// // 90 degrees across, 30 high, and nothing nearer than half a meter.
/// let sees = Wedge::ball([0.0, 1.7, 0.0], [0.0, 0.0, 1.0], 8.0, 90.0, 30.0).near(0.5);
/// assert!(sees.holds([1.0, 1.5, 5.0]) && !sees.holds([0.0, 1.7, -2.0]));
///
/// let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 30.0, 20.0));
/// view.record(|d| {
///     d.fill(Color::rgba(1.0, 0.6, 0.1, 0.25)).wedge(&sees);
///     d.wire_wedge(&sees);
/// });
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wedge {
    pub at: Vec3,
    /// The way it faces.
    pub way: Vec3,
    /// Which side of it is its top. It's made square to `way`, and one that's along it leaves it to Ruin.
    pub up: Vec3,
    /// How far from `at` it starts and ends, in scene units.
    pub reach: [f32; 2],
    /// Degrees from its left edge to its right, up to 360.
    pub across_deg: f32,
    pub height: WedgeHeight,
}

/// A wedge as it's drawn: its own axes, and how far it goes along each of its angles.
struct Laid {
    at: Vec3,
    /// Ahead, up and right.
    axes: [Vec3; 3],
    reach: [f32; 2],
    /// Radians across, from the middle to an edge.
    across: f32,
    height: Up,
}

/// What a wedge's height is from its middle to an edge: scene units, or radians.
#[derive(Clone, Copy)]
enum Up {
    Units(f32),
    Turn(f32),
}

impl Wedge {
    /// A slice of a ball round `at`, out to `far` scene units the way `way`, `across_deg` degrees wide and `high_deg` high.
    pub fn ball(at: Vec3, way: Vec3, far: f32, across_deg: f32, high_deg: f32) -> Wedge {
        Wedge {
            at,
            way,
            up: [0.0, 1.0, 0.0],
            reach: [0.0, far],
            across_deg,
            height: WedgeHeight::Degrees(high_deg),
        }
    }

    /// A slice of a cylinder round `at`, out to `far` scene units the way `way`, `across_deg` degrees wide and `high` scene
    /// units high, half above `at` and half below.
    pub fn cylinder(at: Vec3, way: Vec3, far: f32, across_deg: f32, high: f32) -> Wedge {
        Wedge {
            height: WedgeHeight::Units(high),
            ..Wedge::ball(at, way, far, across_deg, 0.0)
        }
    }

    /// The wedge starting `near` scene units out, with nothing nearer in it.
    pub fn near(self, near: f32) -> Wedge {
        Wedge {
            reach: [near, self.reach[1]],
            ..self
        }
    }

    /// The wedge with its top toward `up`.
    pub fn up(self, up: Vec3) -> Wedge {
        Wedge { up, ..self }
    }

    /// Whether `point` is in it.
    pub fn holds(&self, point: Vec3) -> bool {
        let Some(w) = self.laid() else { return false };
        let to = sub(point, w.at);
        let [x, y, z] = w.axes.map(|a| dot(to, a));
        let flat = x.hypot(z);
        let far = match w.height {
            Up::Units(h) if y.abs() <= h => flat,
            Up::Turn(t) if y.atan2(flat).abs() <= t => length(to),
            _ => return false,
        };
        far >= w.reach[0] && far <= w.reach[1] && z.atan2(x).abs() <= w.across
    }

    /// How it's drawn, or `None` where there's nothing of it.
    fn laid(&self) -> Option<Laid> {
        let ahead = unit(self.way)?;
        let up = unit(self.up).map(|u| along(u, ahead, -dot(u, ahead)));
        let up = (up.filter(|u| length(*u) > 1e-3).and_then(unit)).unwrap_or_else(|| sides(ahead)[1]);
        let [near, far] = self.reach;
        let turn = |deg: f32, most: f32| long(deg).then(|| (deg.min(most) / 2.0).to_radians());
        let height = match self.height {
            WedgeHeight::Units(h) => long(h).then_some(Up::Units(h / 2.0))?,
            WedgeHeight::Degrees(d) => Up::Turn(turn(d, 180.0)?),
        };
        let there = near >= 0.0 && near < far && far.is_finite() && self.at.iter().all(|v| v.is_finite());
        there.then_some(Laid {
            at: self.at,
            axes: [ahead, up, cross(ahead, up)],
            reach: self.reach,
            across: turn(self.across_deg, 360.0)?,
            height,
        })
    }
}

impl Laid {
    /// The way out at `a` of the way across, from -1 on its left to 1 on its right, level with where it starts.
    fn out(&self, a: f32) -> Vec3 {
        let (s, c) = (a * self.across).sin_cos();
        add(scale(self.axes[0], c), scale(self.axes[2], s))
    }

    /// The point `r` scene units out, at `a` across and `h` up it, each from -1 to 1.
    fn point(&self, r: f32, a: f32, h: f32) -> Vec3 {
        let [_, up, _] = self.axes;
        match self.height {
            Up::Units(half) => along(along(self.at, self.out(a), r), up, half * h),
            Up::Turn(_) => along(self.at, self.outward(a, h), r),
        }
    }

    /// The way out of its far side at `a` across and `h` up it.
    fn outward(&self, a: f32, h: f32) -> Vec3 {
        match self.height {
            Up::Units(_) => self.out(a),
            Up::Turn(half) => {
                let (s, c) = (half * h).sin_cos();
                add(scale(self.out(a), c), scale(self.axes[1], s))
            }
        }
    }

    /// The way out of its top (`h` 1) or its bottom (-1).
    fn over(&self, a: f32, h: f32) -> Vec3 {
        match self.height {
            Up::Units(_) => scale(self.axes[1], h),
            Up::Turn(half) => {
                let (s, c) = half.sin_cos();
                add(scale(self.axes[1], h * c), scale(self.out(a), -s))
            }
        }
    }

    /// How many steps there are across it, and up it.
    fn steps(&self) -> [usize; 2] {
        let up = match self.height {
            Up::Units(_) => 1,
            Up::Turn(t) => steps(t * 2.0),
        };
        [steps(self.across * 2.0), up]
    }

    /// Whether it goes all the way round.
    fn whole(&self) -> bool {
        self.across >= PI
    }

    /// Whether its top is a point, straight up.
    fn pointed(&self) -> bool {
        matches!(self.height, Up::Turn(t) if t >= PI / 2.0)
    }

    fn mesh(&self) -> Mesh {
        let mut all = Sides::default();
        let [across, up] = self.steps();
        let on = |t: f32| t * 2.0 - 1.0;
        let [near, far] = self.reach;
        all.side([across, up], |u, v| {
            (self.point(far, on(u), on(v)), self.outward(on(u), on(v)))
        });
        if near > 0.0 {
            let back = |u, v| scale(self.outward(on(u), on(v)), -1.0);
            all.side([across, up], |u, v| (self.point(near, on(u), on(v)), back(u, v)));
        }
        let out = |v: f32| near + (far - near) * v;
        for end in [-1.0, 1.0] {
            if !self.pointed() {
                all.side([across, 1], |u, v| {
                    (self.point(out(v), on(u), end), self.over(on(u), end))
                });
            }
            if !self.whole() {
                let side = scale(cross(self.out(end), self.axes[1]), end);
                all.side([up, 1], |u, v| (self.point(out(v), end, on(u)), side));
            }
        }
        all.mesh()
    }

    /// The lines along its edges.
    fn edges(&self) -> Vec<Vec<Vec3>> {
        let mut lines = Vec::new();
        let [across, up] = self.steps();
        let on = |t: f32| t * 2.0 - 1.0;
        let [near, far] = self.reach;
        let ball = matches!(self.height, Up::Turn(_));
        // Its edges, and the middle of a ball's far side, which has no edge of its own to show that it's round.
        let mut heights = vec![(-1.0, [near, far]), (1.0, [near, far])];
        if self.pointed() {
            heights.clear();
        }
        if ball {
            heights.push((0.0, [0.0, far]));
        }
        for (h, ends) in heights {
            lines.extend(ends.into_iter().filter(|r| *r > 0.0).map(|r| {
                // Up to where it starts again, so that a whole one closes.
                bend(across, |t| self.point(r, on(t), h))
            }));
        }
        let ribs: &[f32] = if self.whole() {
            &[-0.5, 0.0, 0.5, 1.0]
        } else {
            &[-1.0, 1.0]
        };
        for (i, &a) in ribs.iter().enumerate() {
            // Where it starts at a point there's one line up it, not one for each side.
            let up_it = |r: f32| r > 0.0 || !ball && !self.whole() && i == 0;
            let ups = self.reach.into_iter().filter(|r| up_it(*r));
            lines.extend(ups.map(|r| bend(up, |t| self.point(r, a, on(t)))));
            // Out along its top and its bottom, which for one that goes up to a point is one line for all of it.
            let out = match () {
                () if self.pointed() => !self.whole() && i == 0,
                () => ball || !self.whole() || near > 0.0,
            };
            if out {
                lines.extend([-1.0, 1.0].map(|h| vec![self.point(near, a, h), self.point(far, a, h)]));
            }
        }
        lines
    }
}

/// A donut, whole or part of one: a pipe's bend, a life belt, an arc as thick as you like.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Mesh, Torus};
///
/// // Standing up, from its right a third of the way round.
/// let bend = Torus::new([0.0; 3], [0.0, 0.0, 1.0], 2.0, 0.25).part([1.0, 0.0, 0.0], 120.0);
/// # assert!(!Mesh::torus(&bend).triangles().is_empty());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Torus {
    pub center: Vec3,
    /// The way through its hole.
    pub axis: Vec3,
    /// From its center to the middle of its tube, in scene units.
    pub radius: f32,
    /// From the middle of its tube to its skin.
    pub thick: f32,
    /// Where part of one starts, made square to `axis`: one that's along it leaves it to Ruin.
    pub from: Vec3,
    /// Degrees it goes round from there, counterclockwise looking down `axis` toward it, or the other way for less than 0. 360
    /// is all of it.
    pub sweep_deg: f32,
}

impl Torus {
    /// A whole one round `center`, `radius` from there to the middle of its tube, which is `thick` from its own middle to its
    /// skin.
    pub fn new(center: Vec3, axis: Vec3, radius: f32, thick: f32) -> Torus {
        Torus {
            center,
            axis,
            radius,
            thick,
            from: [1.0, 0.0, 0.0],
            sweep_deg: 360.0,
        }
    }

    /// The part of it that starts at direction `from` and goes `sweep_deg` degrees round: closed at both ends.
    pub fn part(self, from: Vec3, sweep_deg: f32) -> Torus {
        Torus {
            from,
            sweep_deg,
            ..self
        }
    }

    /// Its axis, where it starts and which way it goes from there, and how many radians it goes round.
    fn laid(&self) -> Option<([Vec3; 3], f32)> {
        let axis = unit(self.axis)?;
        let from = unit(self.from).map(|f| along(f, axis, -dot(f, axis)));
        let from = (from.filter(|f| length(*f) > 1e-3).and_then(unit)).unwrap_or_else(|| sides(axis)[0]);
        let sweep = self.sweep_deg.clamp(-360.0, 360.0).to_radians();
        let there =
            long(self.radius) && long(self.thick) && long(sweep.abs()) && self.center.iter().all(|v| v.is_finite());
        there.then(|| ([axis, from, cross(axis, from)], sweep))
    }
}

/// The way out from the middle of a donut `turn` radians from where it starts.
fn round([_, from, next]: [Vec3; 3], turn: f32) -> Vec3 {
    let (s, c) = turn.sin_cos();
    add(scale(from, c), scale(next, s))
}

impl Mesh {
    /// The solid that `wedge` is, in the fill it's drawn with. One with nothing in it is an empty mesh.
    pub fn wedge(wedge: &Wedge) -> Mesh {
        wedge.laid().map(|w| w.mesh()).unwrap_or_default()
    }

    /// The solid that `torus` is, in the fill it's drawn with: part of one has flat ends. One with no size is an empty mesh.
    pub fn torus(torus: &Torus) -> Mesh {
        let Some((axes, sweep)) = torus.laid() else {
            return Mesh::default();
        };
        let mut all = Sides::default();
        let skin = |u: f32, v: f32| {
            let out = round(axes, u * sweep);
            let (s, c) = (v * TAU).sin_cos();
            let n = add(scale(out, c), scale(axes[0], s));
            (along(along(torus.center, out, torus.radius), n, torus.thick), n)
        };
        let tube = ROUND / 2;
        all.side([steps(sweep), tube], skin);
        if sweep.abs() < TAU {
            for (end, back) in [(0.0, -1.0), (1.0, 1.0)] {
                let out = round(axes, end * sweep);
                let (middle, way) = (
                    along(torus.center, out, torus.radius),
                    scale(cross(axes[0], out), back * sweep.signum()),
                );
                all.side([tube, 1], |u, v| (along(middle, sub(skin(end, u).0, middle), v), way));
            }
        }
        all.mesh()
    }

    /// A ball of radius 1 as `place` puts it, in the fill it's drawn with: its scale is how far it reaches along each of its
    /// own axes, so three different ones stretch it. One with no size is an empty mesh.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::{Mesh, Transform};
    ///
    /// // Twice as long as it's thick, tipped up a little.
    /// let place = Transform::translate([0.0, 1.0, 0.0]).rotate([0.0, 0.0, 1.0], 20.0).scale3([2.0, 1.0, 1.0]);
    /// let egg = Mesh::ellipsoid(&place);
    /// # assert!(!egg.triangles().is_empty());
    /// ```
    pub fn ellipsoid(place: &Transform) -> Mesh {
        if !stretched(place) {
            return Mesh::default();
        }
        let turn = Transform {
            rotate: place.rotate,
            ..Transform::IDENTITY
        };
        let mut all = Sides::default();
        all.side([ROUND, ROUND / 2], |u, v| {
            let ((s, c), (up, flat)) = ((u * TAU).sin_cos(), ((v - 0.5) * PI).sin_cos());
            let p = [c * flat, up, s * flat];
            // The way out of a stretched ball isn't the way from its middle.
            let out = [0, 1, 2].map(|k| p[k] / place.scale[k]);
            (place.put(p), turn.way(unit(out).unwrap_or(p)))
        });
        all.mesh()
    }

    /// Half a ball of `radius` round `center`, the half that `way` points at, closed by a flat bottom there: a dome. It's in the
    /// fill it's drawn with, and one with no size is an empty mesh.
    pub fn half_sphere(center: Vec3, way: Vec3, radius: f32) -> Mesh {
        let Some(way) = unit(way).filter(|_| long(radius)) else {
            return Mesh::default();
        };
        let [u, v] = sides(way);
        let out = |t: f32| {
            let (s, c) = (t * TAU).sin_cos();
            add(scale(u, c), scale(v, s))
        };
        let mut all = Sides::default();
        all.side([ROUND, ROUND / 4], |a, b| {
            let (s, c) = (b * PI / 2.0).sin_cos();
            let n = add(scale(out(a), c), scale(way, s));
            (along(center, n, radius), n)
        });
        all.side([ROUND, 1], |a, b| (along(center, out(a), radius * b), scale(way, -1.0)));
        all.mesh()
    }

    /// An arrow from `from` to its point at `to`, its shaft `radius` thick, in the fill it's drawn with. Its head is a cone 2.2
    /// times as thick and 5 times as long as that, or 0.6 of a short arrow. One with no length or no thickness is an
    /// empty mesh.
    pub fn solid_arrow(from: Vec3, to: Vec3, radius: f32) -> Mesh {
        let Some(arrow) = Arrow::new(from, to, radius) else {
            return Mesh::default();
        };
        let [u, v] = sides(arrow.way);
        let out = |t: f32| {
            let (s, c) = (t * TAU).sin_cos();
            add(scale(u, c), scale(v, s))
        };
        let back = scale(arrow.way, -1.0);
        let mut all = Sides::default();
        all.side([ROUND, 1], |a, b| (along(from, out(a), radius * b), back));
        let shaft = sub(arrow.neck, from);
        all.side([ROUND, 1], |a, b| {
            (along(along(from, shaft, b), out(a), radius), out(a))
        });
        let wide = arrow.wide - radius;
        all.side([ROUND, 1], |a, b| (along(arrow.neck, out(a), radius + wide * b), back));
        let head = sub(to, arrow.neck);
        // Its slope: out by as much as it's long, and ahead by as much as it's wide.
        all.side([ROUND, 1], |a, b| {
            let n = add(scale(out(a), length(head)), scale(arrow.way, arrow.wide));
            (along(along(arrow.neck, head, b), out(a), arrow.wide * (1.0 - b)), n)
        });
        all.mesh()
    }
}

/// Whether there's a ball where `place` puts one.
fn stretched(place: &Transform) -> bool {
    place.valid() && place.scale.iter().all(|v| *v != 0.0)
}

/// A solid arrow's parts.
struct Arrow {
    way: Vec3,
    /// Where its shaft ends and its head starts, and how thick its head is there.
    neck: Vec3,
    wide: f32,
}

impl Arrow {
    fn new(from: Vec3, to: Vec3, radius: f32) -> Option<Arrow> {
        let whole = sub(to, from);
        let way = unit(whole).filter(|_| long(radius))?;
        let head = (radius * 5.0).min(length(whole) * 0.6);
        Some(Arrow {
            way,
            neck: along(to, way, -head),
            wide: radius * 2.2,
        })
    }
}

impl Draw3d<'_> {
    /// `wedge`, solid, in the fill, shaded by the light: with a see-through fill, what a guard sees or a turret reaches.
    /// [`Draw3d::wire_wedge`] draws its edges.
    pub fn wedge(&mut self, wedge: &Wedge) -> Added<'_> {
        self.made(Mesh::wedge(wedge))
    }

    /// The edges of `wedge`, in the stroke, with the middle of a ball's far side.
    pub fn wire_wedge(&mut self, wedge: &Wedge) -> &mut Self {
        let Some(wedge) = wedge.laid() else { return self };
        self.wired(&wedge.edges())
    }

    /// `torus`, a donut or part of one, in the fill, shaded by the light. [`Draw3d::arc`] draws one as thin as a line.
    pub fn torus(&mut self, torus: &Torus) -> Added<'_> {
        self.made(Mesh::torus(torus))
    }

    /// `torus` as lines, in the stroke: round the outside, the inside, the top and the bottom of its tube, and across it at each
    /// quarter turn and at its ends.
    pub fn wire_torus(&mut self, torus: &Torus) -> &mut Self {
        let Some((axes, sweep)) = torus.laid() else { return self };
        let skin = |turn: f32, tube: f32| {
            let out = round(axes, turn);
            let (s, c) = tube.sin_cos();
            along(
                along(along(torus.center, out, torus.radius), out, torus.thick * c),
                axes[0],
                torus.thick * s,
            )
        };
        let mut lines: Vec<Vec<Vec3>> = (0..4)
            .map(|side| bend(steps(sweep), |t| skin(sweep * t, side as f32 * TAU / 4.0)))
            .collect();
        let whole = sweep.abs() >= TAU;
        let across = (sweep.abs() / (TAU / 4.0)).ceil().max(1.0) as usize;
        let ends = if whole { across } else { across + 1 };
        lines.extend((0..ends).map(|i| {
            let turn = sweep * i as f32 / across as f32;
            bend(ROUND / 2, |t| skin(turn, t * TAU))
        }));
        self.wired(&lines)
    }

    /// A ball of radius 1 as `place` puts it, in the fill, shaded by the light: its scale is how far it reaches along each of its
    /// own axes. [`Draw3d::sphere`] is one that's round.
    pub fn ellipsoid(&mut self, place: &Transform) -> Added<'_> {
        self.made(Mesh::ellipsoid(place))
    }

    /// A ball of radius 1 as `place` puts it, stretched by its scale, as three rings, one square to each of its axes.
    pub fn wire_ellipsoid(&mut self, place: &Transform) -> &mut Self {
        if !stretched(place) {
            return self;
        }
        let ring = |k: usize| {
            bend(ROUND, |t| {
                let (s, c) = (t * TAU).sin_cos();
                let mut p = [0.0; 3];
                (p[(k + 1) % 3], p[(k + 2) % 3]) = (c, s);
                place.put(p)
            })
        };
        self.wired(&[ring(0), ring(1), ring(2)])
    }

    /// Half a ball of `radius` round `center`, the half that `way` points at, with a flat bottom, in the fill, shaded by the light.
    pub fn half_sphere(&mut self, center: Vec3, way: Vec3, radius: f32) -> Added<'_> {
        self.made(Mesh::half_sphere(center, way, radius))
    }

    /// Half a ball as its edge, a ring round `center`, and two lines over it, in the stroke.
    pub fn wire_half_sphere(&mut self, center: Vec3, way: Vec3, radius: f32) -> &mut Self {
        let Some(way) = unit(way).filter(|_| long(radius)) else {
            return self;
        };
        let [u, v] = sides(way);
        let turn = |a: Vec3, b: Vec3, far: f32| {
            bend(steps(far), move |t| {
                let (s, c) = (t * far).sin_cos();
                along(along(center, a, radius * c), b, radius * s)
            })
        };
        self.wired(&[turn(u, v, TAU), turn(u, way, PI), turn(v, way, PI)])
    }

    /// A solid arrow from `from` to its point at `to`, its shaft `radius` thick, in the fill, shaded by the light, and as big as
    /// it is in the scene from any distance. [`Draw3d::arrow`] draws a flat one, in the stroke.
    pub fn solid_arrow(&mut self, from: Vec3, to: Vec3, radius: f32) -> Added<'_> {
        self.made(Mesh::solid_arrow(from, to, radius))
    }

    /// The edges of a solid arrow, in the stroke.
    pub fn wire_arrow(&mut self, from: Vec3, to: Vec3, radius: f32) -> &mut Self {
        if let Some(arrow) = Arrow::new(from, to, radius) {
            self.wire_cylinder(from, arrow.neck, radius)
                .wire_cone(to, arrow.neck, arrow.wide);
        }
        self
    }

    /// Lines in the stroke, each closed when it ends where it starts, with no fill.
    pub(super) fn wired(&mut self, lines: &[Vec<Vec3>]) -> &mut Self {
        self.wires(|d| {
            for line in lines {
                let Some((first, last)) = line.first().zip(line.last()) else {
                    continue;
                };
                let span = line.iter().map(|p| length(sub(*p, *first))).fold(0.0, f32::max);
                if span == 0.0 {
                    continue;
                }
                match line.len() {
                    2 => d.segment(*first, *last),
                    n if length(sub(*last, *first)) <= span * 1e-4 => d.polygon(&line[..n - 1]),
                    _ => d.polyline(line),
                };
            }
        })
    }
}

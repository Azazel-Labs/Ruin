//! Cameras that keep something in view ([`Fit`]): a ball, a block, points, any shapes, a scene's node or all a
//! view draws. The camera keeps the way it looks, its field of view and its `up`; how far off it is and where it's
//! aimed are worked out so that what it keeps fills the view, whole, inside a margin.
//!
//! What's kept is taken as a list of `Reach`es: points, each with how far what's drawn reaches round it in the
//! scene and in pixels. Each edge of the view is a plane through the eye that every one of them must be inside.
//! With the camera's turn fixed, how far those planes let the eye come forward is the root of a convex function
//! made of straight pieces, which Newton's method reaches in a few steps (`forward`). An orthographic camera's edges are
//! planes along the way it looks, and it's how high the view is that's worked out, the same way (`Camera::level`).

use std::sync::Arc;

use super::piece::{add, block_corners, dot, scale, sub};
use super::render3d::Frame3d;
use super::scene::{SceneNode, Shape};
use super::{Camera, Geometry, Length, Px, Shape3d, Stroke, Vec3, View, World};
use crate::paint::vector::{LineCap, Path, Seg};

/// The margin a [`Fit`] keeps unless told otherwise: a twentieth of the view's height on every side.
pub const MARGIN: Length = View(0.05);

/// What a 3D view's camera keeps in view, and how (`Document::fit_camera3d`, [`Camera::fitted`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    of: Of,
    margin: Length,
    steady: bool,
    zoom: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Of {
    All,
    Node(SceneNode),
    Shapes(Arc<[Shape]>),
}

impl Fit {
    fn of(of: Of) -> Fit {
        Fit {
            of,
            margin: MARGIN,
            steady: false,
            zoom: 1.0,
        }
    }

    /// Everything the view draws, as it's drawn: its scene and what's drawn over it, lines by their width and
    /// labels by their size on screen.
    pub fn scene() -> Fit {
        Fit::of(Of::All)
    }

    /// Node `node` of the view's scene and what it holds, wherever it goes. While none of it is drawn the camera is
    /// left where it was set.
    pub fn node(node: SceneNode) -> Fit {
        Fit::of(Of::Node(node))
    }

    /// A ball round `center`, `radius` in the scene's units.
    pub fn sphere(center: Vec3, radius: f32) -> Fit {
        Fit::shape(Shape::sphere(center, World(radius)))
    }

    /// A box round `center`, `size` across (x), high (y) and deep (z) in the scene's units.
    pub fn block(center: Vec3, size: Vec3) -> Fit {
        Fit::shape(Shape::block(center, size))
    }

    /// Every one of `points`.
    pub fn points(points: &[Vec3]) -> Fit {
        Fit::shape(Shape::polyline(points))
    }

    /// `shape`, whether or not it's drawn: a ring on the ground, a capsule. Text counts as the point it's at.
    pub fn shape(shape: Shape) -> Fit {
        Fit::shapes([shape])
    }

    /// All of `shapes`, whether or not they're drawn.
    pub fn shapes(shapes: impl IntoIterator<Item = Shape>) -> Fit {
        Fit::of(Of::Shapes(shapes.into_iter().collect()))
    }

    /// Keeps `margin` clear between it and each of the view's edges ([`MARGIN`] unless told otherwise): `Px` in
    /// pixels, `View` a share of the view's height, `World` scene units round what's kept. `Px(0.0)` fits it edge
    /// to edge.
    pub fn margin(self, margin: Length) -> Fit {
        Fit { margin, ..self }
    }

    /// Keeps the camera the same distance off whichever way it's turned, by fitting a ball round what's kept
    /// rather than what's seen of it from here: for a view that's turned by a drag or on its own, which would
    /// otherwise move nearer and farther as it turns.
    pub fn steady(self) -> Fit {
        Fit { steady: true, ..self }
    }

    /// Comes `by` times as near as fits (a wheel's zoom): 1 fits, 2 is half as far off, 0.5 twice; an orthographic
    /// camera's view is as many times less high. One that isn't positive and finite leaves it as it was.
    pub fn zoom(self, by: f32) -> Fit {
        let zoom = if by > 0.0 && by.is_finite() { by } else { self.zoom };
        Fit { zoom, ..self }
    }

    /// The scene node it keeps in view, if that's what it keeps.
    pub fn kept_node(&self) -> Option<SceneNode> {
        match self.of {
            Of::Node(n) => Some(n),
            _ => None,
        }
    }
}

impl Camera {
    /// The camera moved so that what `fit` keeps fills a view whose content is `size` (width and height in
    /// pixels): it looks the same way, from as near as shows all of it inside the margin, with it in the middle.
    /// Its near plane moves in step, and never into it. `shapes` are what the view draws ([`View3d::shapes`]) for
    /// [`Fit::scene`], and what the node draws ([`Scene::record_node`]) for [`Fit::node`]; the others don't read
    /// them. A camera that can't draw, a view with no size and a fit of nothing leave it as it is, and a single
    /// point is put in the middle at the distance the camera had. An orthographic camera's height is worked out rather than
    /// how far off it is: it only moves back when something would be behind it.
    ///
    /// `Document::fit_camera3d` does this at each update; this is for a host that draws a view itself, or a camera
    /// placed once.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::{Camera, Px, fit::Fit};
    ///
    /// let fit = Fit::sphere([0.0, 1.0, 0.0], 2.0).margin(Px(0.0));
    /// let camera = Camera::orbit([0.0; 3], 30.0, 20.0, 1.0).fov_deg(60.0).fitted([320.0, 200.0], &fit, &[]);
    /// // The ball touches the top and bottom: 2 / sin 30° away.
    /// let d = (0..3).map(|k| (camera.target[k] - camera.eye[k]).powi(2)).sum::<f32>().sqrt();
    /// assert!((d - 4.0).abs() < 1e-3);
    /// ```
    ///
    /// [`View3d::shapes`]: super::View3d::shapes
    /// [`Scene::record_node`]: super::scene::Scene::record_node
    pub fn fitted(self, size: [f32; 2], fit: &Fit, shapes: &[Shape3d]) -> Camera {
        let [w, h] = size;
        let Some(axes) = Frame3d::axes(&self) else { return self };
        if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
            return self;
        }
        let mut reaches = Vec::new();
        match &fit.of {
            Of::Shapes(s) => {
                for g in s.iter().filter_map(Shape::geometry) {
                    reach(g, None, h, &mut reaches);
                }
            }
            Of::All | Of::Node(_) => {
                for s in shapes {
                    reach(&s.geometry, s.stroke, h, &mut reaches);
                }
            }
        }
        reaches.retain(Reach::finite);
        if fit.steady {
            reaches = ball(&reaches).into_iter().collect();
        }
        let (round, px) = split(fit.margin, h);
        for r in &mut reaches {
            r.round += round;
            r.px = r.px.map(|p| p + px);
        }
        let moved = match self.height {
            Some(height) => self.level(axes, size, f64::from(height), fit.zoom, &reaches),
            None => self.placed(axes, size, fit.zoom, &reaches),
        };
        moved.unwrap_or(self)
    }

    /// An orthographic camera `height` units high, its axes `axes`, moved and its height changed to show `reaches` whole,
    /// then `zoom` times nearer.
    fn level(self, axes: [Vec3; 3], [w, h]: [f32; 2], height: f64, zoom: f32, reaches: &[Reach]) -> Option<Camera> {
        /// What's kept along an axis, as an edge of the view sees it: how far it goes toward the edge, and how much of the
        /// view's height the edge is from the middle, in by its pixels, and those.
        struct Side {
            to: f64,
            room: f64,
            px: f64,
        }
        let sides = |k: usize| {
            let half = [f64::from(w) / f64::from(h) / 2.0, 0.5][k];
            [1.0, -1.0].map(|way| {
                let one = |r: &Reach| {
                    let px = f64::from(r.px[k * 2 + usize::from(way < 0.0)]) / f64::from(h);
                    Side {
                        to: way * (f64::from(dot(sub(r.at, self.eye), axes[k])) + f64::from(r.side[k]))
                            + f64::from(r.round),
                        // As in perspective: what's wider than the view in pixels can't fit.
                        room: (half - px).max(half * 0.05),
                        px,
                    }
                };
                reaches.iter().map(one).collect::<Vec<Side>>()
            })
        };
        let all = [sides(0), sides(1)];
        // How far apart the edges would have to be moved for a view `tall`, and how fast that falls as it grows.
        let most = |s: &[Side], tall: f64| {
            (s.iter().map(|s| (s.to - s.room * tall, s.room))).reduce(|a, b| if b.0 > a.0 { b } else { a })
        };
        let mut tall = 0.0;
        for [hi, lo] in &all {
            for _ in 0..32 {
                let (a, b) = (most(hi, tall)?, most(lo, tall)?);
                let step = (a.0 + b.0) / (a.1 + b.1);
                if step.is_nan() || step <= 1e-9 * tall {
                    break;
                }
                tall += step;
            }
        }
        // A point fits a view of any height.
        if tall <= height * 1e-6 {
            tall = height;
        }
        let mut at = [0.0f32; 3];
        for (k, [hi, lo]) in all.iter().enumerate() {
            let reach = |s: &[Side]| s.iter().map(|s| s.to + s.px * tall).fold(f64::NEG_INFINITY, f64::max);
            let (least, greatest) = (most(hi, tall)?.0, -most(lo, tall)?.0);
            let middle = (reach(hi) - reach(lo)) / 2.0;
            at[k] = if least < greatest {
                middle.clamp(least, greatest)
            } else {
                (least + greatest) / 2.0
            } as f32;
        }
        let deep = |r: &Reach| dot(sub(r.at, self.eye), axes[2]);
        let near = reaches.iter().map(|r| deep(r) - r.round).reduce(f32::min)?;
        let far = reaches.iter().map(|r| deep(r) + r.round).reduce(f32::max)?;
        let middle = near + (far - near) / 2.0;
        let had = super::len(sub(self.target, self.eye));
        // Far enough back that all of it is past the near plane.
        let distance = had.max(middle - near + self.near * 1.1);
        let place = |z: f32| {
            let p = [at[0], at[1], z];
            (0..3).fold(self.eye, |e, k| add(e, scale(axes[k], p[k])))
        };
        Some(
            Camera {
                eye: place(middle - distance),
                target: place(middle),
                ..self
            }
            .orthographic((tall / f64::from(zoom)) as f32),
        )
        .filter(Camera::valid)
    }

    /// The camera, its axes `axes`, moved to show `reaches` whole, then `zoom` times nearer.
    fn placed(self, axes: [Vec3; 3], [w, h]: [f32; 2], zoom: f32, reaches: &[Reach]) -> Option<Camera> {
        // What a pixel at depth 1 is tall and wide, and the slopes of the view's edges.
        let slope = (f64::from(self.fov_deg).to_radians() / 2.0).tan();
        let pixel = 2.0 * slope / f64::from(h);
        let halves = [slope * f64::from(w) / f64::from(h), slope];
        let seen: Vec<Seen> = reaches
            .iter()
            .map(|r| {
                let d = sub(r.at, self.eye);
                Seen {
                    at: [
                        f64::from(dot(d, axes[0]) + r.side[0]),
                        f64::from(dot(d, axes[1]) + r.side[1]),
                    ],
                    z: f64::from(dot(d, axes[2])),
                    round: f64::from(r.round),
                    // An edge isn't moved in past a twentieth of the way from the middle: what's wider than the view
                    // in pixels can't fit however far off it is.
                    slopes: [0, 1, 2, 3]
                        .map(|k| (halves[k / 2] - f64::from(r.px[k]) * pixel).max(halves[k / 2] * 0.05)),
                }
            })
            .collect();
        let near = seen.iter().map(|s| s.z - s.round).reduce(f64::min)?;
        let far = seen.iter().map(|s| s.z + s.round).reduce(f64::max)?;
        let middle = (near + far) / 2.0;
        let had = f64::from(super::len(sub(self.target, self.eye)));
        let eye = (0..2).fold(near, |eye, k| forward(&seen, k, eye));
        // A point is fitted from any distance.
        let mut distance = middle - eye;
        if distance <= had * 1e-6 {
            distance = had;
        }
        let eye = middle - distance;
        let at = [0, 1].map(|k| across(&seen, k, eye));
        let distance = distance / f64::from(zoom);
        let place = |z: f64| {
            let p = [at[0] as f32, at[1] as f32, z as f32];
            (0..3).fold(self.eye, |e, k| add(e, scale(axes[k], p[k])))
        };
        // In step with the distance, short of what's kept.
        let mut clip = f64::from(self.near) * distance / had;
        let room = near - (middle - distance);
        if room > 0.0 {
            clip = clip.min(room * 0.9);
        }
        Some(Camera {
            eye: place(middle - distance),
            target: place(middle),
            near: clip as f32,
            ..self
        })
        .filter(Camera::valid)
    }
}

/// A point that must be in view and how far what's drawn there reaches round it.
#[derive(Clone, Copy, Debug)]
struct Reach {
    at: Vec3,
    /// How far right and up of the point, along the camera's axes, in the scene's units: a facing shape's edge.
    side: [f32; 2],
    /// A ball's radius round it.
    round: f32,
    /// Pixels on screen to its right, left, top and bottom.
    px: [f32; 4],
}

impl Reach {
    fn finite(&self) -> bool {
        self.at
            .iter()
            .chain(&self.side)
            .chain(&self.px)
            .chain([&self.round])
            .all(|v| v.is_finite())
    }
}

/// A [`Reach`] in the camera's coordinates, from the eye it had.
struct Seen {
    /// Right and up.
    at: [f64; 2],
    z: f64,
    round: f64,
    /// The slopes of the edges it must be inside: right, left, top and bottom, each in by its pixels.
    slopes: [f64; 4],
}

impl Seen {
    /// How far past the eye's place across axis `k` it needs the edges on the high and low sides to be, from an eye
    /// at depth `eye`: the eye must be at `high` or more, and at `-low` or less.
    fn needs(&self, k: usize, eye: f64) -> [f64; 2] {
        let d = self.z - eye;
        let side = |s: f64, at: f64| at + self.round * (1.0 + s * s).sqrt() - s * d;
        let [hi, lo] = [self.slopes[k * 2], self.slopes[k * 2 + 1]];
        [side(hi, self.at[k]), side(lo, -self.at[k])]
    }

    /// The slope from an eye `d` in front of it to its far edge on the side it's `x` to: the tangent to its ball.
    fn edge(&self, x: f64, d: f64) -> f64 {
        let r = self.round;
        let room = d * d - r * r;
        (x * d + r * (x * x + room).max(0.0).sqrt()) / room
    }
}

/// The farthest forward the eye can be, `from` at most, with all of `seen` between the view's edges on axis `k` (0
/// across, 1 up): where the room the two edges leave the eye closes to nothing.
fn forward(seen: &[Seen], k: usize, from: f64) -> f64 {
    let mut eye = from;
    // Each step lands on the root of the straight piece it's on, short of the true root or at it.
    for _ in 0..32 {
        let mut most = [(f64::NEG_INFINITY, 0.0); 2];
        for s in seen {
            for (side, need) in s.needs(k, eye).into_iter().enumerate() {
                if need > most[side].0 {
                    most[side] = (need, s.slopes[k * 2 + side]);
                }
            }
        }
        let over = most[0].0 + most[1].0;
        let step = over / (most[0].1 + most[1].1);
        if step.is_nan() || step <= 1e-9 * (1.0 + eye.abs()) {
            break;
        }
        eye -= step;
    }
    eye
}

/// Where on axis `k` an eye at depth `eye` puts `seen` in the middle of the view, within what its edges allow.
fn across(seen: &[Seen], k: usize, eye: f64) -> f64 {
    let mut room = [f64::NEG_INFINITY; 2];
    for s in seen {
        let n = s.needs(k, eye);
        room = [room[0].max(n[0]), room[1].max(n[1])];
    }
    let (least, most) = (room[0], -room[1]);
    let mut at = (least + most) / 2.0;
    if least >= most {
        return at;
    }
    let half = |s: &Seen, side: usize| s.slopes[k * 2 + side];
    let widest = seen.iter().flat_map(|s| [half(s, 0), half(s, 1)]).fold(0.0, f64::max);
    for _ in 0..8 {
        // The outermost drawn on each side, as slopes from the eye, and how fast each moves as the eye does.
        let mut hi = (f64::NEG_INFINITY, 0.0);
        let mut lo = (f64::INFINITY, 0.0);
        for s in seen {
            let d = s.z - eye;
            let up = s.edge(s.at[k] - at, d) + widest - half(s, 0);
            let down = -s.edge(at - s.at[k], d) - widest + half(s, 1);
            if up > hi.0 {
                hi = (up, 1.0 / d);
            }
            if down < lo.0 {
                lo = (down, 1.0 / d);
            }
        }
        let step = (hi.0 + lo.0) / (hi.1 + lo.1);
        if !step.is_finite() {
            break;
        }
        at = (at + step).clamp(least, most);
    }
    at
}

/// The ball round `reaches`: the middle of the box round them, and the farthest any goes from it.
fn ball(reaches: &[Reach]) -> Option<Reach> {
    let out = |r: &Reach| r.round + r.side[0].hypot(r.side[1]);
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for r in reaches {
        for k in 0..3 {
            lo[k] = lo[k].min(r.at[k] - out(r));
            hi[k] = hi[k].max(r.at[k] + out(r));
        }
    }
    let at = [0, 1, 2].map(|k| lo[k] + (hi[k] - lo[k]) / 2.0);
    let round = reaches
        .iter()
        .map(|r| super::len(sub(r.at, at)) + out(r))
        .reduce(f32::max)?;
    let px = reaches.iter().flat_map(|r| r.px).fold(0.0, f32::max);
    Some(Reach {
        at,
        side: [0.0; 2],
        round,
        px: [px; 4],
    })
}

/// A length as scene units and pixels, one of them 0, in a view `h` pixels high.
fn split(l: Length, h: f32) -> (f32, f32) {
    match l {
        World(v) => (v, 0.0),
        Px(v) => (0.0, v),
        View(v) => (0.0, v * h),
    }
}

/// Adds what `g`, stroked with `stroke`, reaches in a view `h` pixels high.
fn reach(g: &Geometry, stroke: Option<Stroke>, h: f32, out: &mut Vec<Reach>) {
    // Half the line's width, or to a square end's corner.
    let (line, line_px) = stroke.map_or((0.0, 0.0), |s| {
        let (w, px) = split(s.width, h);
        let k = if s.cap == LineCap::Square {
            0.5 * std::f32::consts::SQRT_2
        } else {
            0.5
        };
        (w.max(0.0) * k, px.max(0.0) * k)
    });
    let ball = |at: Vec3, radius: Length| {
        let (r, px) = split(radius, h);
        Reach {
            at,
            side: [0.0; 2],
            round: r + line,
            px: [px + line_px; 4],
        }
    };
    let point = |at: Vec3| ball(at, World(0.0));
    match g {
        Geometry::Segment(ends) => out.extend(ends.map(point)),
        Geometry::Polyline { points, .. } => out.extend(points.iter().map(|&p| point(p))),
        Geometry::Ring(r) | Geometry::Disc(r) => {
            let (radius, px) = split(r.radius, h);
            if px != 0.0 {
                out.push(ball(r.center, r.radius));
                return;
            }
            if r.normal.is_none() && r.sweep.abs() >= std::f32::consts::TAU {
                // Facing the camera, its four sides are what reaches the view's.
                out.extend(
                    [[radius, 0.0], [-radius, 0.0], [0.0, radius], [0.0, -radius]].map(|side| Reach {
                        side,
                        ..point(r.center)
                    }),
                );
                return;
            }
            let Some((arc, u, v)) = super::flat::arc(r) else { return };
            // Out to where the tangents at its points meet, so the arc between them is inside.
            let step = arc.windows(2).next().map_or(1.0, |w| dot(w[0], w[1]).clamp(-1.0, 1.0));
            let grow = radius * (2.0 / (1.0 + step)).max(1.0).sqrt();
            let facing = r.normal.is_none();
            out.extend(arc.iter().map(|c| {
                let (x, y) = (c[0] * grow, c[1] * grow);
                if facing {
                    return Reach {
                        side: [x, y],
                        ..point(r.center)
                    };
                }
                point(add(r.center, add(scale(u, x), scale(v, y))))
            }));
            if matches!(g, Geometry::Disc(_)) {
                out.push(point(r.center));
            }
        }
        Geometry::Grid { origin, u, v, cells } => {
            let [u, v] = [scale(*u, f32::from(cells[0])), scale(*v, f32::from(cells[1]))];
            let o = *origin;
            out.extend([o, add(o, u), add(o, v), add(add(o, u), v)].map(point));
        }
        Geometry::Arrow { ends: [a, b], head } => {
            // Its head runs back from its tip, 0.45 of its length to each side.
            let half = match *head {
                World(v) => World(v * 0.45),
                Px(v) => Px(v * 0.45),
                View(v) => View(v * 0.45),
            };
            out.extend([point(*a), ball(*b, half)]);
        }
        Geometry::Sphere { center, radius, .. } => out.push(ball(*center, *radius)),
        Geometry::Capsule { ends, radius, .. } => out.extend(ends.map(|e| ball(e, *radius))),
        Geometry::Block {
            center, axes, taper, ..
        } => out.extend(block_corners(*center, *axes, *taper).map(point)),
        Geometry::Flat { path, at, size, plane } => {
            let Some([x0, y0, x1, y1]) = extent(path) else {
                out.push(point(*at));
                return;
            };
            let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
            let (em, em_px) = split(*size, h);
            match plane {
                Some([u, v]) if em_px == 0.0 => {
                    out.extend(corners.map(|[x, y]| point(add(*at, add(scale(*u, x * em), scale(*v, y * em))))))
                }
                // Laid in a plane at a size in pixels: no farther than its farthest corner.
                Some(_) => {
                    let far = corners.iter().map(|[x, y]| x.hypot(*y)).fold(0.0, f32::max);
                    out.push(ball(*at, Px(far * em_px)));
                }
                None if em_px == 0.0 => out.extend(corners.map(|[x, y]| Reach {
                    side: [x * em, y * em],
                    ..point(*at)
                })),
                None => out.push(Reach {
                    px: [x1, -x0, y1, -y0].map(|v| v * em_px + line_px),
                    ..point(*at)
                }),
            }
        }
        Geometry::Mesh { mesh, .. } => out.extend(mesh.points().iter().map(|&p| point(p))),
        // The box round it: a model's shapes aren't kept.
        Geometry::Model { model, place } => {
            let [lo, hi] = place.bounds(model.bounds());
            if lo[0] <= hi[0] {
                let corner = |c: usize| [0, 1, 2].map(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
                out.extend((0..8).map(|c| point(corner(c))));
            }
        }
    }
}

/// The box round `path`'s points: left, bottom, right, top. `None` for one with none.
fn extent(path: &Path) -> Option<[f32; 4]> {
    let mut b: Option<[f32; 4]> = None;
    let mut to = |p: &[f32; 2]| {
        let [x0, y0, x1, y1] = b.unwrap_or([p[0], p[1], p[0], p[1]]);
        b = Some([x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1])]);
    };
    for s in path.segs() {
        match s {
            Seg::Move(a) | Seg::Line(a) => to(a),
            Seg::Quad(c, a) => [c, a].into_iter().for_each(&mut to),
            Seg::Cubic(c, d, a) => [c, d, a].into_iter().for_each(&mut to),
            Seg::Close => {}
        }
    }
    b
}

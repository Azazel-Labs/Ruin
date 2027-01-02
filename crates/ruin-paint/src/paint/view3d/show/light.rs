//! What a light and a camera reach.

use std::sync::Arc;

use super::super::math::{self, add, along, cross, mix, scale, sides, unit};
use super::super::render3d::Frame3d;
use super::super::wire::frustum;
use super::super::{Camera, Color, Draw3d, Mesh, Px, Vec3, World};
use super::{faint, thin};

/// A light that shines one way ([`Draw3d::light_cone`]): a spot light, a sensor, what a guard sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightCone {
    pub at: Vec3,
    /// The way it shines.
    pub way: Vec3,
    /// How far it reaches, in scene units.
    pub range: f32,
    /// Degrees from one edge of it to the other.
    pub angle_deg: f32,
    /// Degrees from edge to edge of the part that's at its brightest, or 0 for none.
    pub inner_deg: f32,
}

/// Points round a cone's mouth.
const RIM: usize = 48;

impl LightCone {
    /// A light at `at` shining the way `way`, `range` far and `angle_deg` degrees wide.
    pub fn new(at: Vec3, way: Vec3, range: f32, angle_deg: f32) -> LightCone {
        LightCone {
            at,
            way,
            range,
            angle_deg,
            inner_deg: 0.0,
        }
    }

    /// The light with its brightest part `deg` degrees wide.
    pub fn inner(self, deg: f32) -> LightCone {
        LightCone { inner_deg: deg, ..self }
    }

    /// Whether `point` is in it.
    pub fn holds(&self, point: Vec3) -> bool {
        let to = math::sub(point, self.at);
        let far = math::length(to);
        let Some(way) = unit(self.way) else { return false };
        far <= self.range && math::dot(to, way) >= far * (self.angle_deg / 2.0).to_radians().cos()
    }

    /// The unit way it shines, or `None` for a light there's nothing to draw of.
    pub(in super::super) fn aim(&self) -> Option<Vec3> {
        let ok = self.range > 0.0
            && self
                .at
                .iter()
                .chain([&self.range, &self.angle_deg, &self.inner_deg])
                .all(|v| v.is_finite());
        unit(self.way).filter(|_| ok)
    }
}

/// The unit way `deg` degrees off unit `way` toward unit `side`.
pub(in super::super) fn off(way: Vec3, side: Vec3, deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    add(scale(way, c), scale(side, s))
}

impl Draw3d<'_> {
    /// What `light` reaches: its edges in the stroke, and its sides in the fill, fading as the light does.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// # use ruin::paint::view3d::{Camera, Color, Stroke, View3d, show::LightCone};
    /// # let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 25.0, 12.0));
    /// let lamp = LightCone::new([0.0, 3.0, 0.0], [0.0, -1.0, 0.0], 4.0, 52.0).inner(30.0);
    /// let gold = Color::from_hex(0xffc857);
    /// view.record(|d| {
    ///     d.fill(gold.with_alpha(0.25)).stroke(Stroke::px(1.5).color(gold));
    ///     d.light_cone(&lamp);
    /// });
    /// # assert!(!view.shapes().is_empty());
    /// ```
    pub fn light_cone(&mut self, light: &LightCone) -> &mut Self {
        let Some(way) = light.aim() else { return self };
        let (at, range) = (light.at, light.range);
        let [u, v] = sides(way);
        let round = |half: f32, i: usize, of: usize| {
            let (s, c) = (i as f32 / of as f32 * std::f32::consts::TAU).sin_cos();
            along(at, off(way, add(scale(u, c), scale(v, s)), half), range)
        };
        let line = self.line();
        self.apart(|d| {
            for (deg, share) in [(light.angle_deg, 1.0), (light.inner_deg, 0.5)] {
                let half = deg.clamp(0.0, 360.0) / 2.0;
                if half <= 0.0 {
                    continue;
                }
                if let Some(fill) = d.fill {
                    let mut points = vec![at; RIM];
                    points.extend((0..RIM).map(|i| round(half, i, RIM)));
                    let mut colors = vec![fill; RIM];
                    colors.resize(RIM * 2, thin(fill, 0.12));
                    let n = RIM as u32;
                    let skin = (0..n).map(|i| [i, n + i, n + (i + 1) % n]).collect();
                    let mesh = Arc::new(Mesh::new(points, skin).colors(colors));
                    d.fill(Color::WHITE).mesh(&mesh);
                    d.fill(fill);
                }
                d.stroke(faint(line, share));
                let (s, c) = half.to_radians().sin_cos();
                d.ring(along(at, way, range * c), World(range * s)).normal(way);
                if share == 1.0 {
                    for i in 0..4 {
                        d.segment(at, round(half, i, 4));
                    }
                    // Over its mouth, which is round: everywhere there is as far.
                    for side in [u, v] {
                        let from = off(way, side, half);
                        d.arc(at, World(range), 0.0, half * 2.0)
                            .normal(cross(side, way))
                            .from(from);
                    }
                }
            }
        })
    }
}

/// What a camera in the scene sees ([`Draw3d::frustum`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frustum {
    /// The camera: from its `near` on.
    pub camera: Camera,
    /// How many times as wide as it's high its picture is.
    pub aspect: f32,
    /// How far off what's sharp is, or `None` when everything is.
    pub focus: Option<f32>,
    /// How far it sees.
    pub far: f32,
}

impl Frustum {
    /// What `camera` sees as far as `far`, in a picture `aspect` times as wide as it's high.
    pub fn new(camera: Camera, aspect: f32, far: f32) -> Frustum {
        Frustum {
            camera,
            aspect,
            focus: None,
            far,
        }
    }

    /// The camera focused on what's `far` off.
    pub fn focus(self, far: f32) -> Frustum {
        Frustum {
            focus: Some(far),
            ..self
        }
    }

    /// The four corners of its picture at `depth`, in order round it, from the top left.
    pub fn picture(&self, depth: f32) -> Option<[Vec3; 4]> {
        let c = frustum(&self.camera, self.aspect, depth, depth)?;
        Some([c[2], c[3], c[1], c[0]])
    }
}

impl Draw3d<'_> {
    /// What the camera of `seen` sees: its nearest and farthest pictures and the edges between them in the stroke, its
    /// sides in the fill, its focus dashed, and a mark over the top of its farthest one.
    pub fn frustum(&mut self, seen: &Frustum) -> &mut Self {
        let near = seen.camera.near;
        let (Some(a), Some(b)) = (seen.picture(near), seen.picture(seen.far)) else {
            return self;
        };
        let line = self.line();
        self.apart(|d| {
            let skin = d.fill.take();
            if let Some(fill) = skin {
                d.no_stroke().fill(fill);
                for i in 0..4 {
                    let k = (i + 1) % 4;
                    d.polygon(&[a[i], a[k], b[k], b[i]]);
                }
            }
            d.stroke(line);
            d.outline(&a);
            d.outline(&b);
            for i in 0..4 {
                d.segment(a[i], b[i]);
            }
            if seen.camera.height.is_none() {
                d.stroke(faint(line, 0.4));
                for p in a {
                    d.segment(seen.camera.eye, p);
                }
            }
            if let Some(q) = seen.focus.and_then(|f| seen.picture(f)) {
                d.stroke(faint(line, 0.8).dash(Px(4.0), Px(4.0))).no_fill();
                if let Some(fill) = skin {
                    d.fill(thin(fill, 2.0));
                }
                d.polygon(&q);
            }
            // Which way is up.
            if let Some([_, up, _]) = Frame3d::axes(&seen.camera) {
                let top = mix(b[0], b[1], 0.5);
                let half = scale(math::sub(b[1], b[0]), 0.06);
                let high = math::length(half) * 1.5;
                let foot = along(top, up, high * 0.25);
                d.no_stroke().fill(line.color);
                d.polygon(&[math::sub(foot, half), add(foot, half), along(foot, up, high)]);
            }
        })
    }
}

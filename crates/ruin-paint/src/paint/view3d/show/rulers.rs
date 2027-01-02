//! A box to measure by, round points that are amounts and not places.

use super::super::math::{add, dot, length, mix, scale, sub, unit};
use super::super::render3d::Frame3d;
use super::super::{Camera, Color, Draw3d, Vec3, World};
use super::{EDGE, faint, thin};
use crate::paint::ramp::ticks;

/// How high the numbers on it are, and its names, in pixels.
const NUMBERS: f32 = 11.5;
const NAMES: f32 = 13.0;

/// A box with rulers along its edges ([`Draw3d::rulers`]), for a graph in space: each thing in it stands where three amounts say.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Color, Orbit, View3d, World, show::Rulers};
///
/// // How far, how much damage and how often, for each weapon.
/// let weapons = [[12.0, 34.0, 6.0], [40.0, 80.0, 1.1], [25.0, 21.0, 11.0]];
/// let rulers = Rulers::over(&weapons, [[-2.0, 0.0, -1.5], [2.0, 2.4, 1.5]]).names(["Range", "Damage", "Shots a second"]);
/// let look = Orbit::new([0.0, 1.0, 0.0], 30.0, 20.0, 9.0);
/// let mut view = View3d::new(look.camera());
/// view.record(|d| {
///     d.rulers(&rulers, &look.camera());
///     d.shadows(&rulers, &weapons, 0.05, &look.camera());
///     d.fill(Color::from_hex(0xffc857));
///     for weapon in weapons {
///         d.sphere(rulers.at(weapon), World(0.07));
///     }
/// });
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rulers<'a> {
    /// Its least corner in the scene and its greatest.
    pub bounds: [Vec3; 2],
    /// The amounts at each: along x, y and z.
    pub amounts: [Vec3; 2],
    /// What's along each, or nothing.
    pub names: [&'a str; 3],
    /// About how many numbers there are along each.
    pub ticks: usize,
}

impl<'a> Rulers<'a> {
    /// The box from `bounds`' least corner to its greatest, for `amounts` from the least to the most along x, y and z.
    pub fn new(amounts: [Vec3; 2], bounds: [Vec3; 2]) -> Rulers<'a> {
        Rulers {
            bounds,
            amounts,
            names: [""; 3],
            ticks: 5,
        }
    }

    /// The box for `points`, each three amounts, with round ones at its ends.
    pub fn over(points: &[Vec3], bounds: [Vec3; 2]) -> Rulers<'a> {
        let rulers = Rulers::new([[0.0; 3], [1.0; 3]], bounds);
        let mut amounts = rulers.amounts;
        for k in 0..3 {
            let of = || points.iter().map(|p| p[k]).filter(|v| v.is_finite());
            let (Some(lo), Some(hi)) = (of().reduce(f32::min), of().reduce(f32::max)) else {
                continue;
            };
            let (lo, hi) = if lo < hi { (lo, hi) } else { (lo - 1.0, hi + 1.0) };
            let step = match ticks([lo, hi], rulers.ticks)[..] {
                [a, b, ..] => b - a,
                _ => hi - lo,
            };
            // A hair of give, so that an end that's already round stays.
            let slack = 1e-3;
            amounts[0][k] = (lo / step + slack).floor() * step;
            amounts[1][k] = (hi / step - slack).ceil() * step;
        }
        Rulers { amounts, ..rulers }
    }

    /// It with a name along each of x, y and z: what the amounts are, and in what.
    pub fn names(self, names: [&'a str; 3]) -> Rulers<'a> {
        Rulers { names, ..self }
    }

    /// Where three amounts are in the scene. Those past its ends are past its walls.
    pub fn at(&self, amounts: Vec3) -> Vec3 {
        let ([lo, hi], [from, to]) = (self.bounds, self.amounts);
        [0, 1, 2].map(|k| lo[k] + (hi[k] - lo[k]) * (amounts[k] - from[k]) / (to[k] - from[k]))
    }

    /// The amounts at `place` in the scene.
    pub fn amounts_at(&self, place: Vec3) -> Vec3 {
        let ([lo, hi], [from, to]) = (self.bounds, self.amounts);
        [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * (place[k] - lo[k]) / (hi[k] - lo[k]))
    }

    fn valid(&self) -> bool {
        let wide = |[a, b]: [Vec3; 2]| (0..3).all(|k| (b[k] - a[k]).is_finite() && a[k] != b[k]);
        wide(self.bounds) && wide(self.amounts)
    }

    /// The corner where its three walls meet that `camera` sees the insides of, and the one across from it.
    fn corners(&self, camera: &Camera) -> [Vec3; 2] {
        let [lo, hi] = self.bounds;
        let middle = mix(lo, hi, 0.5);
        // Without perspective every wall is seen the way the camera looks.
        let toward = match camera.height {
            Some(_) => sub(camera.eye, camera.target),
            None => sub(camera.eye, middle),
        };
        let near = [0, 1, 2].map(|k| {
            if (toward[k] >= 0.0) == (hi[k] >= lo[k]) {
                hi[k]
            } else {
                lo[k]
            }
        });
        [sub(add(lo, hi), near), near]
    }
}

/// Text on the rulers: `text`, `px` high, its first line's baseline `off` ems from `at`.
pub(super) struct Mark {
    pub at: Vec3,
    pub text: String,
    pub px: f32,
    pub off: [f32; 2],
}

impl Mark {
    /// Half as wide and as high as `text` is, in ems: about, as there's no font to ask here.
    pub fn half(text: &str) -> [f32; 2] {
        [0.27 * text.chars().count() as f32, 0.4]
    }

    /// `text` beside `at`: all of it `gap` ems or more from there, the way `out` on the screen.
    fn beside(at: Vec3, text: &str, px: f32, out: [f32; 2], gap: f32) -> Mark {
        let far = gap + reach(text, out);
        Mark {
            at,
            text: text.to_string(),
            px,
            off: [out[0] * far, out[1] * far - 0.36],
        }
    }
}

/// How far `text` reaches from its middle, the way `out` on the screen, in ems.
fn reach(text: &str, out: [f32; 2]) -> f32 {
    let [w, h] = Mark::half(text);
    w * out[0].abs() + h * out[1].abs()
}

/// The ruler along axis `k`: on the edge that nothing's behind, which is along the floor's near edges, and up the wall at the
/// side.
struct Edge {
    k: usize,
    far: Vec3,
    near: Vec3,
    /// The axis that its edge is at the near end of.
    front: usize,
    /// A mark at a number, outward from the edge.
    tick: Vec3,
}

impl Edge {
    fn new(rulers: &Rulers<'_>, k: usize, [far, near]: [Vec3; 2]) -> Edge {
        let front = if k == 1 { 2 } else { 2 - k };
        let mut out = [0.0; 3];
        out[front] = near[front] - far[front];
        let size = length(sub(rulers.bounds[1], rulers.bounds[0])) * 0.02;
        let tick = scale(unit(out).unwrap_or(out), size);
        Edge {
            k,
            far,
            near,
            front,
            tick,
        }
    }

    /// The point on the edge that's at `v` along it.
    fn at(&self, v: f32) -> Vec3 {
        let mut p = self.far;
        p[self.k] = v;
        p[self.front] = self.near[self.front];
        p
    }

    /// Straight out from the edge on the screen that `camera` draws, away from the box.
    fn out(&self, camera: &Camera, [right, up, forward]: [Vec3; 3]) -> [f32; 2] {
        let seen = |p: Vec3| {
            let to = sub(p, camera.eye);
            let deep = if camera.height.is_some() {
                1.0
            } else {
                dot(to, forward).max(1e-3)
            };
            [dot(to, right) / deep, dot(to, up) / deep]
        };
        let [a, b] = [self.far, self.near].map(|p| seen(self.at(p[self.k])));
        let middle = seen(mix(self.far, self.near, 0.5));
        let out = [b[1] - a[1], a[0] - b[0]];
        let long = out[0].hypot(out[1]);
        if long < 1e-4 {
            // Seen from its end.
            return [0.0, -1.0];
        }
        let from = [0, 1].map(|i| (a[i] + b[i]) / 2.0 - middle[i]);
        let long = long.copysign(out[0] * from[0] + out[1] * from[1]);
        out.map(|v| v / long)
    }
}

impl Rulers<'_> {
    /// Where the amount `v` is along axis `k`.
    fn along(&self, k: usize, v: f32) -> f32 {
        let mut amounts = self.amounts[0];
        amounts[k] = v;
        self.at(amounts)[k]
    }

    /// The numbers and names as `camera`, which has these `axes`, sees them: the numbers beside their marks, and a name past them, or
    /// over the top of the ruler that stands.
    pub(super) fn marks(&self, camera: &Camera, axes: [Vec3; 3]) -> Vec<Mark> {
        let mut marks = Vec::new();
        for k in 0..3 {
            let edge = Edge::new(self, k, self.corners(camera));
            let out = edge.out(camera, axes);
            let mut widest = 0.0_f32;
            for v in ticks([self.amounts[0][k], self.amounts[1][k]], self.ticks) {
                let (place, text) = (self.along(k, v), v.to_string());
                widest = widest.max(reach(&text, out));
                let mut mark = Mark::beside(add(edge.at(place), edge.tick), &text, NUMBERS, out, 0.3);
                let [far, near] = [edge.far[k], edge.near[k]];
                if k == 1 && (place - far).abs() < 0.04 * (near - far).abs() {
                    // The floor's first number is at this corner too.
                    mark.off[1] += 0.6_f32.copysign((near - far) * axes[1][1]);
                }
                marks.push(mark);
            }
            let (name, far, near) = (self.names[k], edge.far[k], edge.near[k]);
            if name.is_empty() {
                continue;
            }
            marks.push(if k == 1 {
                let up = axes[1][1];
                let top = if (far > near) == (up >= 0.0) { far } else { near };
                Mark::beside(edge.at(top), name, NAMES, [0.0, 1.0], 0.7)
            } else {
                let middle = add(edge.at((far + near) / 2.0), edge.tick);
                let gap = (0.3 + 2.0 * widest) * NUMBERS / NAMES + 0.35;
                Mark::beside(middle, name, NAMES, out, gap)
            });
        }
        marks
    }
}

impl Draw3d<'_> {
    /// `rulers`' box as `camera` sees it: its three far walls, with a line across them at each number, and the numbers and the
    /// names along its near edges, so that nothing's in front of what is in it. In the stroke.
    pub fn rulers(&mut self, rulers: &Rulers<'_>, camera: &Camera) -> &mut Self {
        let Some(axes) = Frame3d::axes(camera).filter(|_| rulers.valid()) else {
            return self;
        };
        let [far, near] = rulers.corners(camera);
        let line = self.line();
        let ink = self.fill.unwrap_or(Color::WHITE);
        // The point at `far` but along the axes that `on` has.
        let put = |on: &[(usize, f32)]| {
            let mut p = far;
            for (k, v) in on {
                p[*k] = *v;
            }
            p
        };
        self.apart(|d| {
            for (k, share) in [(0, 0.10), (1, 0.14), (2, 0.07)] {
                let (i, j) = ((k + 1) % 3, (k + 2) % 3);
                d.no_stroke().fill(thin(line.color, share));
                d.polygon(&[
                    far,
                    put(&[(i, near[i])]),
                    put(&[(i, near[i]), (j, near[j])]),
                    put(&[(j, near[j])]),
                ]);
            }
            d.no_fill();
            for k in 0..3 {
                let edge = Edge::new(rulers, k, [far, near]);
                d.stroke(line).segment(edge.at(far[k]), edge.at(near[k]));
                // The other axis that the lines on the two walls go along.
                let across = 3 - k - edge.front;
                for v in ticks([rulers.amounts[0][k], rulers.amounts[1][k]], rulers.ticks) {
                    let v = rulers.along(k, v);
                    d.stroke(faint(line, 0.35));
                    d.segment(edge.at(v), put(&[(k, v)]));
                    d.segment(put(&[(k, v)]), put(&[(k, v), (across, near[across])]));
                    d.stroke(line).segment(edge.at(v), add(edge.at(v), edge.tick));
                }
            }
            d.fill(ink);
            for mark in rulers.marks(camera, axes) {
                d.label_at(mark.at, &mark.text, mark.px, mark.off);
            }
        })
    }

    /// Where `points`, each three amounts, are along two of `rulers` at a time: a dot for each on the three far walls,
    /// `radius` scene units round, in the fill, or dark with none. They tell which of two is behind the other.
    pub fn shadows(&mut self, rulers: &Rulers<'_>, points: &[Vec3], radius: f32, camera: &Camera) -> &mut Self {
        if !rulers.valid() || Frame3d::axes(camera).is_none() {
            return self;
        }
        let [far, near] = rulers.corners(camera);
        // A hair off the wall, on this side of it.
        let off = scale(sub(near, far), 0.002);
        self.apart(|d| {
            let fill = d.fill.unwrap_or(EDGE.with_alpha(0.55));
            d.no_stroke().fill(fill);
            for p in points.iter().map(|p| rulers.at(*p)) {
                for k in 0..3 {
                    let inside = (0..3).all(|i| i == k || (p[i] >= far[i].min(near[i]) && p[i] <= far[i].max(near[i])));
                    if inside {
                        let (mut at, mut normal) = (p, [0.0; 3]);
                        at[k] = far[k] + off[k];
                        normal[k] = 1.0;
                        d.disc(at, World(radius)).normal(normal);
                    }
                }
            }
        })
    }
}

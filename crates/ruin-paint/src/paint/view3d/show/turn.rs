//! How far something is turned, and how far it may be.

use std::sync::Arc;

use super::super::math::{add, along, cross, dot, scale, sides, sub, unit};
use super::super::{Color, Draw3d, Mesh, Px, Vec3, World};
use super::light::off;
use super::{LETTERS, faint, thin};

/// How far something is turned round an axis ([`Draw3d::dial`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dial {
    pub center: Vec3,
    /// What it's turned round, counterclockwise as seen from its tip.
    pub axis: Vec3,
    /// Which way 0 degrees is.
    pub zero: Vec3,
    /// How big the dial is, in scene units.
    pub radius: f32,
    /// Where the turn starts, in degrees from `zero`.
    pub start_deg: f32,
    /// How far it's turned from there, in degrees. More than a whole turn goes round again.
    pub turn_deg: f32,
}

impl Dial {
    /// Something turned `turn_deg` degrees round `axis` from the way `zero`, on a dial of `radius` round `center`.
    pub fn new(center: Vec3, axis: Vec3, zero: Vec3, radius: f32, turn_deg: f32) -> Dial {
        Dial {
            center,
            axis,
            zero,
            radius,
            start_deg: 0.0,
            turn_deg,
        }
    }

    /// The dial with its turn starting `deg` degrees from its zero.
    pub fn start(self, deg: f32) -> Dial {
        Dial { start_deg: deg, ..self }
    }

    /// Its axis, the way of its zero square to that, and the way of its 90 degrees; `None` when they aren't directions.
    pub(in super::super) fn axes(&self) -> Option<[Vec3; 3]> {
        let ok = self.radius > 0.0 && self.radius.is_finite() && self.center.iter().all(|v| v.is_finite());
        let axis = unit(self.axis).filter(|_| ok && self.start_deg.is_finite() && self.turn_deg.is_finite())?;
        let zero = unit(sub(self.zero, scale(axis, dot(self.zero, axis)))).unwrap_or(sides(axis)[0]);
        Some([axis, zero, cross(axis, zero)])
    }
}

impl Draw3d<'_> {
    /// `dial`: a ring with a mark each 10 degrees, the turn as a slice in the fill and an arc in the stroke, and how many
    /// degrees it is.
    pub fn dial(&mut self, dial: &Dial) -> &mut Self {
        let Some([axis, zero, quarter]) = dial.axes() else {
            return self;
        };
        let (c, r) = (dial.center, dial.radius);
        let way = |deg: f32| {
            let (s, k) = deg.to_radians().sin_cos();
            add(scale(zero, k), scale(quarter, s))
        };
        let line = self.line();
        let to = dial.start_deg + dial.turn_deg;
        self.apart(|d| {
            d.stroke(faint(line, 0.45));
            d.ring(c, World(r)).normal(axis);
            for i in 0..36 {
                let w = way(i as f32 * 10.0);
                let deep = if i % 3 == 0 { 0.1 } else { 0.05 };
                d.segment(along(c, w, r * (1.0 - deep)), along(c, w, r));
            }
            let fill = d.fill;
            let turned = dial.turn_deg.clamp(-360.0, 360.0);
            if turned != 0.0 {
                d.no_stroke();
                d.sector(c, World(r), 0.0, turned)
                    .normal(axis)
                    .from(way(dial.start_deg));
                d.no_fill().stroke(line);
                d.arc(c, World(r), 0.0, turned).normal(axis).from(way(dial.start_deg));
            }
            d.stroke(faint(line, 0.6).dash(Px(5.0), Px(4.0)));
            d.segment(c, along(c, way(dial.start_deg), r * 1.15));
            d.stroke(line);
            d.segment(c, along(c, way(to), r * 1.15));
            if let Some(f) = fill {
                d.fill(f.with_alpha(1.0));
            }
            let text = format!("{:+.0}°", dial.turn_deg);
            let mid = way(dial.start_deg + turned / 2.0);
            d.label(along(c, mid, r * 0.65), &text, LETTERS);
        })
    }
}

/// How far a joint may turn ([`Draw3d::joint`]): a shoulder, a hip, a ragdoll's limb, a robot's wrist. Its bone swings
/// inside a cone that can be wider one way than the other, and twists round itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointLimits {
    pub at: Vec3,
    /// The way its bone points at rest.
    pub way: Vec3,
    /// Square to that: the way the first of `swing_deg` goes.
    pub side: Vec3,
    /// How long to draw it, in scene units: the bone's length.
    pub length: f32,
    /// The most degrees the bone swings from rest toward `side` (and as far the other way), and square to that.
    pub swing_deg: [f32; 2],
    /// The least and the most degrees it twists round itself.
    pub twist_deg: [f32; 2],
}

/// Points round the cone that a joint swings in.
const RIM: usize = 64;

impl JointLimits {
    /// A joint at `at` with a bone `length` long that points `way` at rest, swinging up to `swing_deg` degrees every
    /// way and not twisting.
    pub fn new(at: Vec3, way: Vec3, length: f32, swing_deg: f32) -> JointLimits {
        JointLimits {
            at,
            way,
            side: sides(way)[0],
            length,
            swing_deg: [swing_deg; 2],
            twist_deg: [0.0; 2],
        }
    }

    /// The joint swinging up to `first` degrees toward `side`, and `second` square to it.
    pub fn swing(self, side: Vec3, first: f32, second: f32) -> JointLimits {
        JointLimits {
            side,
            swing_deg: [first, second],
            ..self
        }
    }

    /// The joint twisting between `least` and `most` degrees.
    pub fn twist(self, least: f32, most: f32) -> JointLimits {
        JointLimits {
            twist_deg: [least, most],
            ..self
        }
    }

    /// The way it points at rest, and the two it swings, all a unit long and square to each other.
    pub(in super::super) fn axes(&self) -> Option<[Vec3; 3]> {
        let all = self.at.iter().chain(&self.swing_deg).chain(&self.twist_deg);
        let ok = self.length > 0.0 && self.length.is_finite() && all.clone().all(|v| v.is_finite());
        let way = unit(self.way).filter(|_| ok)?;
        let side = unit(sub(self.side, scale(way, dot(self.side, way)))).unwrap_or(sides(way)[0]);
        Some([way, side, cross(way, side)])
    }

    /// Where its twist is drawn on a bone that points the way `now`, or as it rests: the way that is and the way of no twist
    /// there, the slice's middle, and how big it is. The last argument is the first two of its `axes`.
    pub(in super::super) fn twisted(&self, now: Option<Vec3>, [way, side]: [Vec3; 2]) -> ([Vec3; 2], Vec3, f32) {
        let now = now.and_then(unit).unwrap_or(way);
        // Carried from rest to where the bone points by the shortest turn, as a swing is.
        let zero = carried(way, now, side);
        ([now, zero], along(self.at, now, self.length * 0.6), self.length * 0.3)
    }

    /// The way its bone points swung as far as it goes, `round` of the way round from `side`, from 0 to 1.
    pub fn edge(&self, round: f32) -> Vec3 {
        let Some([way, u, v]) = self.axes() else {
            return self.way;
        };
        let (s, c) = (round * std::f32::consts::TAU).sin_cos();
        let to = self.swing_deg.map(|d| d.clamp(0.0, 180.0));
        let (x, y) = (c * to[0], s * to[1]);
        match unit(add(scale(u, x), scale(v, y))) {
            Some(side) => off(way, side, x.hypot(y)),
            None => way,
        }
    }

    /// Whether its bone may point the way `way`.
    pub fn allows(&self, way: Vec3) -> bool {
        let (Some([rest, u, v]), Some(way)) = (self.axes(), unit(way)) else {
            return false;
        };
        let deg = dot(rest, way).clamp(-1.0, 1.0).acos().to_degrees();
        let (x, y) = (dot(way, u), dot(way, v));
        let l = x.hypot(y);
        if l < 1e-6 {
            return deg < 90.0 || self.swing_deg.iter().any(|d| *d >= 180.0);
        }
        let share = |to: f32, most: f32| if to.abs() < 1e-4 { 0.0 } else { to / most.max(1e-6) };
        share(deg * x / l, self.swing_deg[0]).hypot(share(deg * y / l, self.swing_deg[1])) <= 1.0 + 1e-4
    }
}

impl Draw3d<'_> {
    /// How far `joint` may turn: the cone it swings in, filled and stroked, and a slice across the bone for its twist. With
    /// where its bone is now, `pose` (the way it points, and the degrees it's twisted), that's drawn in it.
    pub fn joint(&mut self, joint: &JointLimits, pose: Option<(Vec3, f32)>) -> &mut Self {
        let Some([way, side, _]) = joint.axes() else {
            return self;
        };
        let (at, long) = (joint.at, joint.length);
        let line = self.line();
        self.apart(|d| {
            let fill = d.fill;
            let rim: Vec<Vec3> = (0..RIM)
                .map(|i| along(at, joint.edge(i as f32 / RIM as f32), long))
                .collect();
            if joint.swing_deg.iter().any(|d| *d > 0.0) {
                if let Some(fill) = fill {
                    let mut points = vec![at; RIM];
                    points.extend(&rim);
                    let mut colors = vec![fill; RIM];
                    colors.resize(RIM * 2, thin(fill, 0.35));
                    let n = RIM as u32;
                    let skin = (0..n).map(|i| [i, n + i, n + (i + 1) % n]).collect();
                    d.fill(Color::WHITE)
                        .mesh(&Arc::new(Mesh::new(points, skin).colors(colors)));
                }
                d.stroke(line);
                d.outline(&rim);
                d.stroke(faint(line, 0.4));
                for p in rim.iter().step_by(RIM / 8) {
                    d.segment(at, *p);
                }
            }
            let (now, twisted) = pose.map_or((way, None), |(w, t)| (unit(w).unwrap_or(way), Some(t)));
            let [least, most] = joint.twist_deg;
            if most > least {
                let ([_, zero], mid, r) = joint.twisted(Some(now), [way, side]);
                d.stroke(line);
                if let Some(f) = fill {
                    d.fill(f);
                }
                let turned = |deg: f32| off(zero, cross(now, zero), deg);
                d.sector(mid, World(r), 0.0, (most - least).min(360.0))
                    .normal(now)
                    .from(turned(least));
                if let Some(t) = twisted {
                    d.segment(mid, along(mid, turned(t), r * 1.15));
                }
            }
            if pose.is_some() {
                let mut thick = line;
                thick.width = match line.width {
                    Px(w) => Px(w * 2.5),
                    w => w,
                };
                d.stroke(thick).segment(at, along(at, now, long * 1.05));
            }
        })
    }
}

/// `v` turned as unit `from` is to come to unit `to` by the shortest way.
pub(in super::super) fn carried(from: Vec3, to: Vec3, v: Vec3) -> Vec3 {
    let (axis, c) = (cross(from, to), dot(from, to));
    if c < -0.9999 {
        // Any way round is as short: about `v`, which stays.
        return v;
    }
    // Rodrigues' formula, with (1 - c) / s² as 1 / (1 + c).
    add(add(scale(v, c), cross(axis, v)), scale(axis, dot(axis, v) / (1.0 + c)))
}

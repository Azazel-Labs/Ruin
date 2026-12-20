//! Spheres and capsules: their outlines through the camera, and gradients that shade them as lit by one light.
//!
//! A sphere's outline is the circle where the cone from the eye touches it, so it projects as the conics a ring
//! does. Its shading is a radial gradient over the ellipse it projects to, focused on its highlight: the
//! gradient's stops are the sphere lit exactly along the line from the highlight to the far rim, and the gradient
//! carries them round. A capsule is two such outlines joined by the quad along its sides, shaded across by a
//! linear gradient lit as a cylinder is.

use std::sync::Arc;

use super::super::solids::Solid as DepthSolid;
use super::super::{Color, Geometry, Length, Vec3};
use super::{Conic, Pen, Projection, add, cross, dot, len, scale, sub, unit};
use crate::paint::vector::{self, Point};
use crate::paint::{Brush, PathGradient, Spread, Stop};

/// How many stops a shading gradient has.
const STOPS: usize = 16;

/// What's lit by no light at all.
const AMBIENT: f32 = 0.3;

/// The highlight's strength and tightness.
const SHINE: f32 = 0.5;
const SHININESS: i32 = 32;

/// `base` at a surface with normal `n`, lit from direction `l`, seen from direction `v` (all unit).
pub(super) fn lit(base: Color, n: Vec3, l: Vec3, v: Vec3) -> Color {
    let diffuse = dot(n, l).max(0.0);
    let spec = match unit(add(l, v)) {
        Some(h) if diffuse > 0.0 => SHINE * dot(n, h).max(0.0).powi(SHININESS),
        _ => 0.0,
    };
    let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
    let c = |x: f32| (x * k + spec).clamp(0.0, 1.0);
    Color::rgba(c(base.r), c(base.g), c(base.b), base.a)
}

impl Projection {
    /// A radius in scene units at depth `z`.
    pub(super) fn units(&self, radius: Length, z: f32) -> Option<f32> {
        let r = radius.units(self.px_per_unit(z), self.height);
        (r > 0.0 && r.is_finite()).then_some(r)
    }

    /// The outline of the sphere round `c` (camera coordinates), `radius`: the circle where the cone from the eye
    /// touches it. `None` when any of it is behind the near plane.
    pub(super) fn ball(&self, c: Vec3, radius: Length) -> Option<Conic> {
        let r = self.units(radius, c[2])?;
        let d2 = dot(c, c);
        if c[2] - r < self.near || d2 <= r * r {
            return None;
        }
        let s = 1.0 - r * r / d2;
        let n = unit(c)?;
        let u = unit(cross(n, [0.0, 1.0, 0.0])).or_else(|| unit(cross(n, [1.0, 0.0, 0.0])))?;
        let v = cross(n, u);
        let rr = r * s.sqrt();
        Some(Conic {
            c: scale(c, s),
            u: scale(u, rr),
            v: scale(v, rr),
        })
    }

    /// The fill outline of the capsule between `ends`, `radius`: both ends' outlines and the quad along its
    /// sides, all wound the same way, so they fill as one. Nothing when either end reaches behind the near plane.
    pub(super) fn capsule(&self, ends: [Vec3; 2], radius: Length, pen: &mut Pen) {
        let (qa, qb) = (self.view(ends[0]), self.view(ends[1]));
        let Some(r) = self.units(radius, (qa[2] + qb[2]) / 2.0) else {
            return;
        };
        let (Some(ka), Some(kb)) = (self.ball(qa, Length::World(r)), self.ball(qb, Length::World(r))) else {
            return;
        };
        for k in [&ka, &kb] {
            self.conic(k, 0.0, std::f32::consts::TAU, pen);
            pen.end(true);
        }
        // Its sides: square to its axis and to the line of sight at each end.
        let axis = sub(qb, qa);
        let (Some(wa), Some(wb)) = (unit(cross(axis, qa)), unit(cross(axis, qb))) else {
            return;
        };
        let mut quad = [
            add(qa, scale(wa, r)),
            add(qb, scale(wb, r)),
            sub(qb, scale(wb, r)),
            sub(qa, scale(wa, r)),
        ];
        let turning = |ps: &[Point]| {
            (0..ps.len())
                .map(|i| {
                    let (a, b) = (ps[i], ps[(i + 1) % ps.len()]);
                    a[0] * b[1] - b[0] * a[1]
                })
                .sum::<f32>()
        };
        let tau = std::f32::consts::TAU;
        let round = turning(&[0.0, tau / 3.0, 2.0 * tau / 3.0].map(|t| self.screen(ka.at(t))));
        if turning(&quad.map(|q| self.screen(q))) * round < 0.0 {
            quad.reverse();
        }
        for i in 0..4 {
            self.line(quad[i], quad[(i + 1) % 4], pen);
        }
        pen.end(true);
    }

    /// The brush that shades a sphere's or capsule's fill of `base`; `None` for other shapes.
    pub(super) fn shade(&self, g: &Geometry, base: Color) -> Option<Brush> {
        match g {
            Geometry::Sphere { center, radius, light } => self.shade_sphere(*center, *radius, *light, base),
            Geometry::Capsule { ends, radius, light } => self.shade_capsule(*ends, *radius, *light, base),
            _ => None,
        }
    }

    fn shade_sphere(&self, center: Vec3, radius: Length, light: Vec3, base: Color) -> Option<Brush> {
        let c = self.view(center);
        self.ball(c, radius)?;
        let r = self.units(radius, c[2])?;
        let l = unit(self.turn(light))?;
        // Page points (x, y, 1) to rays from the eye in camera coordinates.
        let f = f64::from(self.focal);
        let (cx, cy) = (f64::from(self.center[0]), f64::from(self.center[1]));
        let m = [[1.0 / f, 0.0, -cx / f], [0.0, -1.0 / f, cy / f], [0.0, 0.0, 1.0]];
        let cd = c.map(f64::from);
        let k = cd.iter().map(|v| v * v).sum::<f64>() - f64::from(r) * f64::from(r);
        // A ray d grazes the sphere where (d·c)² = k|d|²: the outline's conic, d'Qd = 0, positive inside.
        let q = |i: usize, j: usize| cd[i] * cd[j] - if i == j { k } else { 0.0 };
        let a = |i: usize, j: usize| {
            let mut s = 0.0;
            for p in 0..3 {
                for o in 0..3 {
                    s += m[p][i] * q(p, o) * m[o][j];
                }
            }
            s
        };
        let (a00, a01, a11, a02, a12, a22) = (a(0, 0), a(0, 1), a(1, 1), a(0, 2), a(1, 2), a(2, 2));
        let det = a00 * a11 - a01 * a01;
        if det.abs() < 1e-30 {
            return None;
        }
        // The ellipse's center, and its shape there: (x - p)'S(x - p) = 1.
        let p = [(-a02 * a11 + a12 * a01) / det, (-a12 * a00 + a02 * a01) / det];
        let inside = a22 + a02 * p[0] + a12 * p[1];
        let (s00, s01, s11) = (-a00 / inside, -a01 / inside, -a11 / inside);
        if !(inside > 0.0 && s00 > 0.0 && s00 * s11 - s01 * s01 > 0.0) {
            return None;
        }
        // S = LL': the unit circle is L'(x - p).
        let l00 = s00.sqrt();
        let l10 = s01 / l00;
        let l11 = (s11 - l10 * l10).sqrt();
        let to_unit = [
            l00 as f32,
            0.0,
            l10 as f32,
            l11 as f32,
            (-(l00 * p[0] + l10 * p[1])) as f32,
            (-l11 * p[1]) as f32,
        ];
        let from_unit = |u: [f64; 2]| {
            let y = p[1] + u[1] / l11;
            [p[0] + (u[0] - l10 * (y - p[1])) / l00, y]
        };
        // The highlight: where the surface faces halfway between the light and the eye.
        let v0 = unit(scale(c, -1.0))?;
        let h = unit(add(l, v0)).unwrap_or(v0);
        let hp = vector::apply(&to_unit, self.screen(add(c, scale(h, r))));
        let mut focal = [f64::from(hp[0]), f64::from(hp[1])];
        let fl = focal[0].hypot(focal[1]);
        if !fl.is_finite() {
            focal = [0.0; 2];
        } else if fl > 0.9 {
            focal = [focal[0] * 0.9 / fl, focal[1] * 0.9 / fl];
        }
        // The stops: the sphere lit exactly along the line from the highlight to the rim away from it.
        let fl = focal[0].hypot(focal[1]);
        let rim = if fl > 1e-3 {
            [-focal[0] / fl, -focal[1] / fl]
        } else {
            [0.0, 1.0]
        };
        let stops: Arc<[Stop]> = (0..STOPS)
            .map(|i| {
                let t = i as f64 / (STOPS - 1) as f64;
                let u = [
                    focal[0] + t * (rim[0] * 0.999 - focal[0]),
                    focal[1] + t * (rim[1] * 0.999 - focal[1]),
                ];
                let [x, y] = from_unit(u);
                let d = [m[0][0] * x + m[0][2], m[1][1] * y + m[1][2], 1.0];
                let (b, dd) = (
                    d[0] * cd[0] + d[1] * cd[1] + d[2] * cd[2],
                    d.iter().map(|v| v * v).sum::<f64>(),
                );
                let s = (b - (b * b - dd * k).max(0.0).sqrt()) / dd;
                let hit = d.map(|v| (v * s) as f32);
                let n = unit(sub(hit, c)).unwrap_or(v0);
                let v = unit(scale(hit, -1.0)).unwrap_or(v0);
                Stop {
                    offset: t as f32,
                    color: lit(base, n, l, v),
                }
            })
            .collect();
        Some(Brush::Gradient(Arc::new(PathGradient {
            to_unit,
            focal: Some([focal[0] as f32, focal[1] as f32]),
            spread: Spread::Pad,
            stops,
        })))
    }

    fn shade_capsule(&self, ends: [Vec3; 2], radius: Length, light: Vec3, base: Color) -> Option<Brush> {
        let (qa, qb) = (self.view(ends[0]), self.view(ends[1]));
        let mid = scale(add(qa, qb), 0.5);
        let r = self.units(radius, mid[2])?;
        let axis = unit(sub(qb, qa))?;
        let l = unit(self.turn(light))?;
        let v = unit(scale(mid, -1.0))?;
        // Across it on the page, and the way its middle faces the eye.
        let w = unit(cross(axis, mid))?;
        let facing = unit(sub(v, scale(axis, dot(v, axis))))?;
        let (pa, pb) = (self.screen(add(mid, scale(w, r))), self.screen(sub(mid, scale(w, r))));
        if len([pb[0] - pa[0], pb[1] - pa[1], 0.0]) <= 0.0 {
            return None;
        }
        let stops: Arc<[Stop]> = (0..STOPS)
            .map(|i| {
                let t = i as f32 / (STOPS - 1) as f32;
                let cos = 1.0 - 2.0 * t;
                let sin = (1.0 - cos * cos).max(0.0).sqrt();
                let n = add(scale(w, cos), scale(facing, sin));
                Stop {
                    offset: t,
                    color: lit(base, n, l, v),
                }
            })
            .collect();
        PathGradient::linear(pa, pb, &vector::IDENTITY, Spread::Pad, stops).map(|g| Brush::Gradient(Arc::new(g)))
    }
}

impl Projection {
    /// `shape` as a solid drawn with depth ([`super::super::solids`]): an opaque filled sphere or capsule, its
    /// light and ends in the camera's coordinates, a sphere's solid stroke its outline. `None` for other shapes,
    /// translucent ones (drawn as paths, after), and ones reaching behind the near plane (not drawn).
    pub(in crate::paint::view3d) fn solid(&self, shape: &super::super::Shape3d) -> Option<DepthSolid> {
        let fill = shape.fill.filter(|c| c.a >= 1.0)?;
        let rgba = |c: Color| [c.r, c.g, c.b, c.a];
        if let Geometry::Block {
            center,
            axes,
            taper,
            light,
        } = &shape.geometry
        {
            let (c, block) = self.block(*center, *axes, *taper)?;
            return Some(DepthSolid {
                ends: [c, c],
                block: Some(block),
                radius: 0.0,
                color: rgba(fill),
                light: unit(self.turn(*light)).unwrap_or([0.0, 0.0, 1.0]),
                outline: 0.0,
                outline_color: [0.0; 4],
            });
        }
        let (ends, radius, light, outline) = match &shape.geometry {
            Geometry::Sphere { center, radius, light } => {
                let c = self.view(*center);
                (
                    [c, c],
                    self.units(*radius, c[2])?,
                    light,
                    shape.stroke.filter(|s| s.dash.is_none()),
                )
            }
            Geometry::Capsule { ends, radius, light } => {
                let (a, b) = (self.view(ends[0]), self.view(ends[1]));
                ([a, b], self.units(*radius, (a[2] + b[2]) / 2.0)?, light, None)
            }
            _ => return None,
        };
        let (width, outline_color) = match outline {
            Some(s) => {
                let ppu = self.px_per_unit(ends[0][2]);
                let w = s.width.px(ppu, self.height) / ppu;
                (if w > 0.0 && w.is_finite() { w } else { 0.0 }, s.color)
            }
            None => (0.0, Color::TRANSPARENT),
        };
        if ends[0][2].min(ends[1][2]) - radius - width / 2.0 < self.near {
            return None;
        }
        Some(DepthSolid {
            ends,
            block: None,
            radius,
            color: rgba(fill),
            light: unit(self.turn(*light)).unwrap_or([0.0, 0.0, 1.0]),
            outline: width,
            outline_color: rgba(outline_color),
        })
    }

    /// Their view's solids, for the view with id `id`.
    pub(in crate::paint::view3d) fn solids(&self, id: u64, items: Vec<DepthSolid>) -> super::super::solids::Solids {
        let [x0, y0, x1, y1] = self.window;
        let rect = crate::paint::Rect {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        };
        super::super::solids::Solids::new(id, rect, self.focal, self.center, items)
    }
}

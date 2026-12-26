//! What stands on the ground, a square at a time: buildings and trees as one mesh with its light painted in, the
//! shadows they cast, and the buildings' windows, which are only worth drawing from near.

use std::f32::consts::TAU;

use ruin::view3d::{Color, Model3d, Vec3};

use super::land::{P, dist, hash, lerp, noise, step, to_lake, to_line};
use super::marks::Beam;
use super::plan::{Kind, QUARTERS};
use super::regions::{climate, to_runway};
use super::roads::Way;
use super::tiles::{Sheet, World, color, field, mix, orchard, times, woods};
use super::town::{Part, SQUARE};

/// The way to the sun: the west, a little south, so the walls a map tilted from the south shows aren't in the dark.
const SUN: Vec3 = [-0.72, 1.0, 0.38];
/// How tall a floor is.
const FLOOR: f32 = 0.42;

/// The models of a square of [`SQUARE`] units.
pub struct Square {
    pub solid: Model3d,
    pub shadows: Option<Model3d>,
    pub windows: Option<Model3d>,
}

fn unit(v: Vec3) -> Vec3 {
    let l = v.iter().map(|c| c * c).sum::<f32>().sqrt().max(1e-9);
    v.map(|c| c / l)
}

/// `c` on a face looking along `normal`: warm in the sun, a little blue out of it.
fn lit(c: Color, normal: Vec3) -> Color {
    let (n, s) = (unit(normal), unit(SUN));
    let sun = (n[0] * s[0] + n[1] * s[1] + n[2] * s[2]).max(0.0);
    let sky = 0.5 + 0.12 * n[1].max(0.0);
    let k = [sky * 0.95 + sun * 0.56, sky + sun * 0.52, sky * 1.12 + sun * 0.42];
    Color::rgba((c.r * k[0]).min(1.0), (c.g * k[1]).min(1.0), (c.b * k[2]).min(1.0), 1.0)
}

/// The four corners of `p` seen from above, going round, grown by `more` on every side.
fn corners(p: &Part, more: f32) -> [P; 4] {
    let (u, v) = (p.size[0] / 2.0 + more, p.size[1] / 2.0 + more);
    [(-u, -v), (u, -v), (u, v), (-u, v)].map(|(u, v)| {
        [
            p.at[0] + p.way[0] * u - p.way[1] * v,
            p.at[1] + p.way[1] * u + p.way[0] * v,
        ]
    })
}

impl Sheet {
    fn quad(&mut self, points: [Vec3; 4], colors: [Color; 4]) {
        let ring: Vec<u32> = points.into_iter().zip(colors).map(|(p, c)| self.point(p, c)).collect();
        self.fan(&ring);
    }

    /// The walls and the roof of `p`.
    fn block(&mut self, p: &Part) {
        let c = color(p.color);
        let (low, high) = (p.foot, p.foot + p.high);
        let ring = corners(p, 0.0);
        if p.taper > 0.0 {
            return self.gable(p, ring);
        }
        // Darker toward the street, where less of the sky is seen.
        let deep = 1.0 - 0.3 * (p.high / 2.0).min(1.0);
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            let out = [b[1] - a[1], 0.0, a[0] - b[0]];
            let wall = lit(c, out);
            let foot = times(wall, deep);
            self.quad(
                [
                    [a[0], low, a[1]],
                    [b[0], low, b[1]],
                    [b[0], high, b[1]],
                    [a[0], high, a[1]],
                ],
                [foot, foot, wall, wall],
            );
        }
        // A rim round the roof, and the roof inside it.
        let top = lit(c, [0.0, 1.0, 0.0]);
        let roof = |s: &mut Sheet, ring: [P; 4], y: f32, c: Color| {
            s.quad(ring.map(|q| [q[0], y, q[1]]), [c; 4]);
        };
        roof(self, ring, high, times(top, 1.06));
        let rim = -0.07;
        if p.size[0].min(p.size[1]) > 0.8 {
            let grey = mix(top, color(0x9a9c98), 0.45);
            roof(self, corners(p, rim), high + 0.012, grey);
        }
    }

    /// A roof of two slopes, its ridge along the part's second side.
    fn gable(&mut self, p: &Part, ring: [P; 4]) {
        let c = color(p.color);
        let (low, high) = (p.foot, p.foot + p.high);
        let mid = |a: P, b: P| [(a[0] + b[0]) / 2.0, high, (a[1] + b[1]) / 2.0];
        let (from, to) = (mid(ring[0], ring[1]), mid(ring[3], ring[2]));
        let eave = |q: P| [q[0], low, q[1]];
        let half = p.size[0] / 2.0;
        for (side, a, b) in [(-1.0, ring[0], ring[3]), (1.0, ring[1], ring[2])] {
            let out = [p.way[0] * side * p.high, half, p.way[1] * side * p.high];
            let t = lit(c, out);
            self.quad([eave(a), eave(b), to, from], [times(t, 0.93), times(t, 0.93), t, t]);
        }
        for (side, a, b, top) in [(-1.0, ring[0], ring[1], from), (1.0, ring[3], ring[2], to)] {
            let t = lit(color(0xded6c6), [-p.way[1] * side, 0.0, p.way[0] * side]);
            let three = [eave(a), eave(b), top].map(|q| self.point(q, t));
            self.fan(&three);
        }
    }

    /// A tree at `at`, its foot at `y`, `high` tall: a cone for a fir, a rounder one otherwise.
    fn tree(&mut self, at: P, y: f32, high: f32, round: bool, c: Color, turn: f32) {
        let n = 5;
        let wide = high * if round { 0.42 } else { 0.27 };
        let ring = |k: usize, r: f32| {
            let a = turn + k as f32 / n as f32 * TAU;
            [at[0] + a.cos() * r, at[1] + a.sin() * r]
        };
        for k in 0..n {
            let (a, b) = (ring(k, wide), ring(k + 1, wide));
            let out = [(a[0] + b[0]) / 2.0 - at[0], wide * 0.8, (a[1] + b[1]) / 2.0 - at[1]];
            let t = lit(c, out);
            let dark = times(t, 0.72);
            if round {
                let (e, f) = (ring(k, wide * 0.62), ring(k + 1, wide * 0.62));
                self.quad(
                    [
                        [a[0], y + high * 0.38, a[1]],
                        [b[0], y + high * 0.38, b[1]],
                        [f[0], y + high * 0.8, f[1]],
                        [e[0], y + high * 0.8, e[1]],
                    ],
                    [dark, dark, t, t],
                );
                let under = ring(k, wide * 0.5);
                let next = ring(k + 1, wide * 0.5);
                self.quad(
                    [
                        [under[0], y, under[1]],
                        [next[0], y, next[1]],
                        [b[0], y + high * 0.38, b[1]],
                        [a[0], y + high * 0.38, a[1]],
                    ],
                    [times(dark, 0.7), times(dark, 0.7), dark, dark],
                );
                let top = times(t, 1.1);
                let cap = [
                    self.point([e[0], y + high * 0.8, e[1]], t),
                    self.point([f[0], y + high * 0.8, f[1]], t),
                    self.point([at[0], y + high, at[1]], top),
                ];
                self.fan(&cap);
            } else {
                let cone = [
                    self.point([a[0], y, a[1]], dark),
                    self.point([b[0], y, b[1]], dark),
                    self.point([at[0], y + high, at[1]], t),
                ];
                self.fan(&cone);
            }
        }
    }

    /// A palm at `at`, its foot at `y`: a trunk, and leaves that hang from its top.
    fn palm(&mut self, at: P, y: f32, high: f32, turn: f32) {
        let trunk = color(0x9a8262);
        let lean = [at[0] + 0.16 * turn.cos(), at[1] + 0.16 * turn.sin()];
        for (dx, dz) in [(0.05, 0.0), (0.0, 0.05)] {
            self.quad(
                [
                    [at[0] - dx, y, at[1] - dz],
                    [at[0] + dx, y, at[1] + dz],
                    [lean[0] + dx, y + high, lean[1] + dz],
                    [lean[0] - dx, y + high, lean[1] - dz],
                ],
                [times(trunk, 0.7), times(trunk, 0.7), trunk, trunk],
            );
        }
        let top = y + high;
        for k in 0..6 {
            let (s, c) = (turn + k as f32 / 6.0 * TAU).sin_cos();
            let out = |r: f32, w: f32, h: f32| [lean[0] + c * r - s * w, top + h, lean[1] + s * r + c * w];
            let green = lit(
                mix(color(0x6fa348), color(0x8fbd55), (k % 3) as f32 / 2.0),
                [c * 0.5, 1.0, s * 0.5],
            );
            self.quad(
                [
                    [lean[0], top, lean[1]],
                    out(0.38, 0.13, 0.1),
                    out(0.78, 0.0, -0.22),
                    out(0.38, -0.13, 0.1),
                ],
                [green, green, times(green, 0.75), green],
            );
        }
    }

    /// A straight beam, its light its own.
    fn beam(&mut self, b: &Beam) {
        let sub = |a: Vec3, b: Vec3| [0, 1, 2].map(|k| a[k] - b[k]);
        let cross = |a: Vec3, b: Vec3| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let way = unit(sub(b.ends[1], b.ends[0]));
        let deep = unit(cross(way, b.side));
        let side = unit(cross(deep, way));
        let at = |end: usize, u: f32, v: f32| {
            let (w, h) = (b.size[0] / 2.0 * u, b.size[1] / 2.0 * v);
            [0, 1, 2].map(|k| b.ends[end][k] + side[k] * w + deep[k] * h)
        };
        let c = color(b.color);
        let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for k in 0..4 {
            let ((u, v), (s, t)) = (ring[k], ring[(k + 1) % 4]);
            let out = [0, 1, 2].map(|i| side[i] * (u + s) + deep[i] * (v + t));
            self.quad([at(0, u, v), at(0, s, t), at(1, s, t), at(1, u, v)], [lit(c, out); 4]);
        }
        for (end, sign) in [(0, -1.0), (1, 1.0)] {
            self.quad(ring.map(|(u, v)| at(end, u, v)), [lit(c, way.map(|v| v * sign)); 4]);
        }
    }

    /// Bands of windows round `p`, a row a floor.
    fn windows(&mut self, p: &Part) {
        if p.taper > 0.0 || p.high < 0.7 {
            return;
        }
        // Tall ones have bigger bands, so there aren't too many.
        let floor = if p.high > 5.0 { FLOOR * 1.7 } else { FLOOR };
        let rows = ((p.high - 0.35) / floor) as usize;
        let ring = corners(p, 0.012);
        let glass = mix(color(0x3f5563), color(p.color), 0.18);
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            let c = lit(glass, [b[1] - a[1], 0.0, a[0] - b[0]]);
            let at = |t: f32| [lerp(a[0], b[0], t), lerp(a[1], b[1], t)];
            let edge = (0.09 / dist(a, b)).min(0.2);
            let (s, e) = (at(edge), at(1.0 - edge));
            for r in 0..rows {
                let y = p.foot + 0.42 + r as f32 * floor;
                let up = y + floor * 0.5;
                self.quad(
                    [[s[0], y, s[1]], [e[0], y, e[1]], [e[0], up, e[1]], [s[0], up, s[1]]],
                    [times(c, 0.9), times(c, 0.9), times(c, 1.12), times(c, 1.12)],
                );
            }
        }
    }
}

impl World {
    /// What's built and what grows in the square at `key`: `None` where nothing does.
    pub fn square(&self, key: (i32, i32)) -> Option<Square> {
        let parts = self.town.parts.get(&key).map_or(&[][..], Vec::as_slice);
        let (mut solid, mut shadows, mut windows) = (Sheet::default(), Sheet::default(), Sheet::default());
        for p in parts {
            solid.block(p);
            self.shadow(&mut shadows, p);
            windows.windows(p);
        }
        for b in self.marks.get(&key).into_iter().flatten() {
            if b.fine { windows.beam(b) } else { solid.beam(b) }
        }
        self.trees(key, &mut solid, &mut shadows);
        let model = |sheet: Sheet| {
            let mesh = sheet.mesh()?;
            Some(Model3d::record(|d| {
                d.no_stroke().fill(Color::WHITE).mesh(&mesh);
            }))
        };
        Some(Square {
            solid: model(solid)?,
            shadows: model(shadows),
            windows: model(windows),
        })
    }

    /// The square's trees: woods where the ground is wooded, and here and there in parks and gardens.
    fn trees(&self, key: (i32, i32), solid: &mut Sheet, shadows: &mut Sheet) {
        const GAP: f32 = 2.1;
        let n = (SQUARE / GAP) as i32;
        let from = [key.0 as f32 * SQUARE, key.1 as f32 * SQUARE];
        let among = self.quarters(from, from.map(|v| v + SQUARE));
        let parts = self.town.parts.get(&key).map_or(&[][..], Vec::as_slice);
        let ways: Vec<&Way> = (self.ways_in(key).iter())
            .map(|&w| &self.roads.ways[w as usize])
            .collect();
        for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
            let (gi, gj) = (key.0 * n + i, key.1 * n + j);
            let roll = |s: u32| hash(gi, gj, 500 + s);
            let even = [from[0] + (i as f32 + 0.5) * GAP, from[1] + (j as f32 + 0.5) * GAP];
            let mut p = [
                from[0] + (i as f32 + 0.15 + 0.7 * roll(0)) * GAP,
                from[1] + (j as f32 + 0.15 + 0.7 * roll(1)) * GAP,
            ];
            let shore = self.land.shore(p);
            if shore < 3.0 {
                continue;
            }
            let quarter = self.quarter(p, &among);
            let mut h = self.land.height(p);
            let at = climate(p);
            let mut rows = false;
            let share = match quarter.map(|q| QUARTERS[q].kind) {
                Some(Kind::Park) => park(p),
                Some(Kind::Homes) => 0.2,
                Some(Kind::Town) => 0.16,
                Some(Kind::Resort) => 0.3,
                Some(_) => 0.0,
                None => {
                    // Thinner at the wood's edge, and a few in the hedges.
                    let w = woods(p, h, &at);
                    let (crop, edge) = field(even);
                    if w > 0.0 {
                        0.3 + 0.7 * step(0.0, 0.08, w)
                    } else if at.farm > 0.6 && orchard(crop) && edge > 1.0 && h < 9.0 {
                        rows = true;
                        0.95
                    } else {
                        (0.018 + 0.14 * at.warm + 0.03 * at.dry) * (1.0 - at.fen) * (1.0 - at.ash)
                    }
                }
            };
            if roll(2) >= share || (quarter.is_none() && h > 40.0) {
                continue;
            }
            if rows {
                p = even;
                h = self.land.height(p);
            }
            let clear = |room: f32| {
                parts
                    .iter()
                    .all(|q| dist(q.at, p) > q.size[0].max(q.size[1]) * 0.62 + room)
                    && ways
                        .iter()
                        .all(|w| to_line(p, &w.points).0 > w.class.width() / 2.0 + room)
            };
            if to_lake(p) < 1.5 || self.stream(p).0 > -1.2 || to_runway(p) < 5.0 || !clear(0.35) {
                continue;
            }
            let palm = at.warm > 0.5;
            let scrub = at.dry > 0.5;
            let fir = !rows && !palm && !scrub && quarter.is_none() && (h > 9.0 || roll(3) < 0.3 + at.pine);
            let mut high = lerp(0.85, 1.6, roll(4)) * if quarter.is_some() { 0.8 } else { 1.0 };
            if rows {
                high = 0.8;
            } else if scrub {
                high *= 0.45;
            } else if fir {
                high *= 1.0 + 0.4 * at.pine;
            }
            let green = if scrub {
                mix(color(0x8c8a4f), color(0x6f8250), roll(5))
            } else if fir {
                // Snow lies on the high ones.
                let green = mix(color(0x4c7050), color(0x5d7f4d), roll(5));
                mix(
                    mix(green, color(0x3f6348), at.pine),
                    color(0xe9eef0),
                    step(28.0, 38.0, h) * 0.8,
                )
            } else {
                mix(color(0x6f9a4e), color(0x8fae58), roll(5))
            };
            if palm {
                solid.palm(p, h - 0.05, high, roll(6) * 6.0);
            } else {
                solid.tree(p, h - 0.05, high, !fir, green, roll(6) * 6.0);
            }
            // Its shadow, a short way off to the side.
            let l = high * 0.42;
            let y = h + 0.3;
            let dark = color(0x1f2a33);
            let (r, way) = (high * 0.3, unit([-SUN[0], 0.0, -SUN[2]]));
            let across = [-way[2] * r, way[0] * r];
            let tip = [p[0] + way[0] * (l + r), p[1] + way[2] * (l + r)];
            shadows.quad(
                [
                    [p[0] - way[0] * r, y, p[1] - way[2] * r],
                    [p[0] + across[0], y, p[1] + across[1]],
                    [tip[0], y, tip[1]],
                    [p[0] - across[0], y, p[1] - across[1]],
                ],
                [dark; 4],
            );
        }
    }

    /// The shadow of `p` on the ground, over the roads.
    fn shadow(&self, sheet: &mut Sheet, p: &Part) {
        let ground = self.land.height(p.at);
        let top = p.foot + p.high - ground;
        if top < 0.2 {
            return;
        }
        let l = top.min(10.0) * 0.5;
        let by = [-SUN[0] / SUN[1] * l, -SUN[2] / SUN[1] * l];
        let foot = corners(p, 0.0);
        let dark = color(0x1f2a33);
        let at = |q: P| [q[0], self.land.height(q).max(ground - 1.0) + 0.3, q[1]];
        let far = foot.map(|q| [q[0] + by[0], q[1] + by[1]]);
        // Where its top's shadow falls, and the ground between that and its foot.
        sheet.quad(far.map(at), [dark; 4]);
        for k in 0..4 {
            let m = (k + 1) % 4;
            sheet.quad([at(foot[k]), at(foot[m]), at(far[m]), at(far[k])], [dark; 4]);
        }
    }
}

/// How far out Mercer Park's wandering path is, at angle `a` from its bandstand.
fn wander(a: f32) -> f32 {
    23.0 + 3.0 * (a * 3.0 + 0.6).sin()
}

/// The way Mercer Park's path `k` to a gate goes, `r` from the bandstand.
fn spoke(k: usize, r: f32) -> f32 {
    k as f32 / 5.0 * TAU + 0.35 + 0.012 * r
}

/// Mercer Park's paths: a ring round the bandstand, a wandering one farther out, and five from the first out past the
/// gates.
pub fn park_paths() -> Vec<Vec<P>> {
    let c = QUARTERS[2].at;
    let at = |a: f32, r: f32| [c[0] + a.cos() * r, c[1] + a.sin() * r];
    let round = |n: usize, r: &dyn Fn(f32) -> f32| -> Vec<P> {
        (0..=n)
            .map(|i| i as f32 / n as f32 * TAU)
            .map(|a| at(a, r(a)))
            .collect()
    };
    let mut out = vec![round(32, &|_| 5.0), round(96, &wander)];
    out.extend((0..5).map(|k| {
        (0..=36)
            .map(|i| 5.0 + i as f32 * 2.0)
            .map(|r| at(spoke(k, r), r))
            .collect()
    }));
    out
}

/// How far into Mercer Park's pond `p` is: less than 0 outside.
pub fn pond(p: P) -> f32 {
    let c = QUARTERS[2].at;
    let (u, v) = ((p[0] - c[0] - 13.0) / 7.5, (p[1] - c[1] + 11.0) / 4.6);
    5.5 * (1.0 - u.hypot(v) - 0.12 * (3.0 * v.atan2(u)).sin())
}

/// How wooded Mercer Park is at `p`: over 0 under its trees.
pub fn grove(p: P) -> f32 {
    noise(p[0] / 13.0, p[1] / 13.0, 431) - 0.05
}

/// How thick the trees are at `p` in Mercer Park: none on its paths or in its pond.
fn park(p: P) -> f32 {
    let c = QUARTERS[2].at;
    let (x, z) = (p[0] - c[0], p[1] - c[1]);
    let (r, a) = (x.hypot(z), z.atan2(x));
    let spokes = (0..5).map(|k| a - spoke(k, r)).filter(|d| d.cos() > 0.0);
    let path = spokes
        .map(|d| (r * d.sin()).abs())
        .fold((r - wander(a)).abs(), f32::min);
    match grove(p) {
        _ if path < 1.1 || pond(p) > -1.4 || r < 7.0 => 0.0,
        g if g > 0.0 => 0.62,
        _ => 0.03,
    }
}

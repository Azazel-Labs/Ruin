//! Land from its heights, lit by the sun.

use std::f32::consts::TAU;
use std::sync::Arc;

use super::super::math::{along, dot, unit};
use super::super::{Color, Mesh, Model3d, Stroke, Vec3};
use super::thin;

/// Land, drawn as a relief map: in the sun with the shadows its hills throw, dim in its hollows, with lines where it's as high, and
/// water. [`Terrain::model`] is what to draw.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Orbit, View3d, show::Terrain};
///
/// // Hills on 60 by 40 meters, a height each half meter.
/// let mut land = Terrain::new([[-30.0, -20.0], [30.0, 20.0]], [121, 81], |x, z| 3.0 * (x * 0.2).sin() * (z * 0.25).cos());
/// land.water = Some(-1.0);
/// // Make this once, or when the land changes, and draw it each frame.
/// let model = land.model();
/// let mut view = View3d::new(Orbit::new([0.0; 3], 30.0, 40.0, 90.0).camera());
/// view.record(|d| {
///     d.model(&model);
/// });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Terrain {
    /// Where it starts and ends, on x and z.
    pub area: [[f32; 2]; 2],
    /// How many heights there are along x and along z, both edges among them.
    points: [usize; 2],
    /// Its heights, row by row along x.
    heights: Vec<f32>,
    /// The way to the sun: low for long shadows.
    pub sun: Vec3,
    /// How high the water in it stands, or `None` for dry land.
    pub water: Option<f32>,
    /// How far apart in height its lines are, each fourth of them stronger, or 0 for none.
    pub lines: f32,
    /// What it's covered with.
    pub cover: Cover,
}

/// What a [`Terrain`] is covered with. The heights are in the scene.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Cover {
    /// Sand up to `sand`, grass over it, rock where it's steep, and snow from `snow` up.
    Land { sand: f32, snow: f32 },
    /// One color all over: a clay model.
    Plain(Color),
    /// A color for each height, row by row as those are: a map of what grows where, or a heat map.
    Colors(Vec<Color>),
}

const SAND: Color = Color::rgba(0.80, 0.70, 0.50, 1.0);
const GRASS: Color = Color::rgba(0.42, 0.52, 0.28, 1.0);
const ROCK: Color = Color::rgba(0.55, 0.50, 0.46, 1.0);
const SNOW: Color = Color::rgba(0.97, 0.98, 1.0, 1.0);
const WATER: Color = Color::rgba(0.247, 0.561, 0.769, 0.55);
const LINE: Color = Color::rgba(0.063, 0.082, 0.118, 1.0);

/// The most heights along a side.
const MOST: usize = 2048;

fn blend(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Color::rgba(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a))
}

impl Terrain {
    /// Land over `area`, from its corner with the least x and z to the one with the most, with `points` heights along each, both
    /// edges among them (2 to 2048): `height` is asked for each.
    pub fn new(area: [[f32; 2]; 2], points: [usize; 2], height: impl Fn(f32, f32) -> f32) -> Terrain {
        let [nx, nz] = points.map(|n| n.clamp(2, MOST));
        let on = |k: usize, i: usize, n: usize| area[0][k] + (area[1][k] - area[0][k]) * i as f32 / (n - 1) as f32;
        let heights = (0..nx * nz)
            .map(|i| height(on(0, i % nx, nx), on(1, i / nx, nz)))
            .collect();
        Terrain::made(area, [nx, nz], heights)
    }

    /// Land over `area` from a height map: `row` heights along x, row after row along z. `None` when that isn't two rows of two or
    /// more, up to 2048 each way, or the last row isn't whole.
    pub fn from_heights(area: [[f32; 2]; 2], row: usize, heights: impl Into<Vec<f32>>) -> Option<Terrain> {
        let heights = heights.into();
        let rows = heights.len().checked_div(row)?;
        let fits = (2..=MOST).contains(&row) && (2..=MOST).contains(&rows) && row * rows == heights.len();
        fits.then(|| Terrain::made(area, [row, rows], heights))
    }

    fn made(area: [[f32; 2]; 2], points: [usize; 2], mut heights: Vec<f32>) -> Terrain {
        for h in heights.iter_mut().filter(|h| !h.is_finite()) {
            *h = 0.0;
        }
        let mut land = Terrain {
            area,
            points,
            heights,
            sun: [-0.75, 0.42, -0.35],
            water: None,
            lines: 0.0,
            cover: Cover::Plain(SAND),
        };
        let [lo, hi] = land.between();
        let high = hi - lo;
        land.lines = crate::paint::ramp::ticks([lo, hi], 14)
            .windows(2)
            .next()
            .map_or(0.0, |t| t[1] - t[0]);
        land.cover = Cover::Land {
            sand: lo + high * 0.2,
            snow: lo + high * 0.72,
        };
        land
    }

    /// Its heights, row by row along x.
    pub fn heights(&self) -> &[f32] {
        &self.heights
    }

    /// Its heights to change, as a brush does. Make its [`Terrain::model`] again after.
    pub fn heights_mut(&mut self) -> &mut [f32] {
        &mut self.heights
    }

    /// How many heights there are along x and along z.
    pub fn points(&self) -> [usize; 2] {
        self.points
    }

    /// Its least height and its greatest.
    pub fn between(&self) -> [f32; 2] {
        let ends = [f32::INFINITY, f32::NEG_INFINITY];
        self.heights.iter().fold(ends, |[a, b], h| [a.min(*h), b.max(*h)])
    }

    /// How far apart its heights are, along x and z.
    fn cell(&self) -> [f32; 2] {
        [0, 1].map(|k| (self.area[1][k] - self.area[0][k]) / (self.points[k] - 1) as f32)
    }

    /// How high it is at `x` and `z`, held to its edges.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let cell = self.cell();
        let [nx, nz] = self.points;
        let on = |k: usize, v: f32, n: usize| {
            let at = ((v - self.area[0][k]) / cell[k]).clamp(0.0, (n - 1) as f32);
            let i = (at as usize).min(n - 2);
            (i, at - i as f32)
        };
        let ((i, s), (j, t)) = (on(0, x, nx), on(1, z, nz));
        let h = |i: usize, j: usize| self.heights[j * nx + i];
        let row = |j: usize| h(i, j) + (h(i + 1, j) - h(i, j)) * s;
        row(j) + (row(j + 1) - row(j)) * t
    }

    /// The way it faces at the height at `i` along x and `j` along z.
    fn normal(&self, i: usize, j: usize) -> Vec3 {
        let [nx, nz] = self.points;
        let cell = self.cell();
        let h = |i: usize, j: usize| self.heights[j * nx + i];
        let (a, b) = (i.saturating_sub(1), (i + 1).min(nx - 1));
        let (c, d) = (j.saturating_sub(1), (j + 1).min(nz - 1));
        let across = (h(b, j) - h(a, j)) / ((b - a) as f32 * cell[0]);
        let down = (h(i, d) - h(i, c)) / ((d - c) as f32 * cell[1]);
        unit([-across, 1.0, -down]).unwrap_or([0.0, 1.0, 0.0])
    }

    /// How much light each of its heights gets, about 0 to 1.2: from the sun where no hill's in the way, and from the sky, less in
    /// a hollow.
    fn light(&self) -> Vec<f32> {
        let sun = unit(self.sun).unwrap_or([0.0, 1.0, 0.0]);
        let [nx, nz] = self.points;
        let cell = self.cell();
        let wide = (self.area[1][0] - self.area[0][0]).max(self.area[1][1] - self.area[0][1]);
        // As far as a shadow can reach: from the lowest place to where the sun's way is over the highest.
        let [_, top] = self.between();
        let flat = sun[0].hypot(sun[2]);
        let step = cell[0].min(cell[1]).max(wide / 240.0) * 1.3 / flat.max(0.05);
        let near = (wide * 0.014).max(cell[0].min(cell[1]));
        let ways: [[f32; 2]; 8] = std::array::from_fn(|a| (a as f32 / 8.0 * TAU).sin_cos().into());
        let mut light = Vec::with_capacity(self.heights.len());
        for at in 0..self.heights.len() {
            let (i, j) = (at % nx, at / nx);
            debug_assert!(j < nz);
            let p = [
                self.area[0][0] + i as f32 * cell[0],
                self.heights[at],
                self.area[0][1] + j as f32 * cell[1],
            ];
            let n = self.normal(i, j);
            // How nearly a hill's in the way softens the shadow's edge, more the further off it is.
            let mut lit = 1.0f32;
            if sun[1] > 0.0 && dot(n, sun) > 0.0 {
                let mut far = step;
                while lit > 0.0 && far < wide * 3.0 {
                    let u = along(p, sun, far);
                    let out = (0..2).any(|k| {
                        let v = u[k * 2];
                        v < self.area[0][k] || v > self.area[1][k]
                    });
                    if u[1] > top || out {
                        break;
                    }
                    lit = lit.min((u[1] - self.height(u[0], u[2])) * 9.0 / far.max(wide * 0.05) + 0.6);
                    far += step;
                }
            }
            let mut sky = 0.0;
            for [s, c] in ways {
                let rise = (1..8).fold(0.0f32, |most, k| {
                    let r = k as f32 * near;
                    most.max((self.height(p[0] + c * r, p[2] + s * r) - p[1]) / r)
                });
                sky += 1.0 / (1.0 + rise * rise) / 8.0;
            }
            let from_sun = if sun[1] > 0.0 {
                dot(n, sun).max(0.0) * lit.clamp(0.0, 1.0)
            } else {
                0.0
            };
            light.push((0.22 + 0.2 * n[1]) * sky.powf(1.7) * 1.35 + 0.95 * from_sun);
        }
        light
    }

    /// Its color at each height, before it's lit.
    fn colors(&self) -> Vec<Color> {
        let [nx, _] = self.points;
        let [lo, hi] = self.between();
        let high = (hi - lo).max(f32::MIN_POSITIVE);
        match &self.cover {
            Cover::Plain(color) => vec![*color; self.heights.len()],
            Cover::Colors(colors) => {
                let mut colors = colors.clone();
                colors.resize(self.heights.len(), Color::rgba(0.5, 0.5, 0.5, 1.0));
                colors
            }
            Cover::Land { sand, snow } => (self.heights.iter().enumerate())
                .map(|(at, h)| {
                    let up = self.normal(at % nx, at / nx)[1];
                    let mut color = blend(SAND, GRASS, 0.5 + (h - sand) / high * 20.0);
                    color = blend(color, ROCK, (1.0 - up) * 3.2 - 0.6);
                    blend(color, SNOW, (0.3 + (h - snow) / high * 12.0) * up)
                })
                .collect(),
        }
    }

    /// Its surface alone, lit: its colors have the light in them already, so it's the same from every side.
    pub fn mesh(&self) -> Mesh {
        let [nx, nz] = self.points;
        let cell = self.cell();
        if !cell.iter().all(|c| c.is_finite() && *c > 0.0) {
            return Mesh::default();
        }
        let points = (0..nx * nz)
            .map(|at| {
                let (i, j) = (at % nx, at / nx);
                [
                    self.area[0][0] + i as f32 * cell[0],
                    self.heights[at],
                    self.area[0][1] + j as f32 * cell[1],
                ]
            })
            .collect();
        let lit = |(c, l): (Color, f32)| {
            // What the sky lights is bluer than what the sun does.
            Color::rgba(
                (c.r * l * 1.05).min(1.0),
                (c.g * l).min(1.0),
                (c.b * (l * 0.92 + 0.05)).min(1.0),
                c.a,
            )
        };
        let colors = self.colors().into_iter().zip(self.light()).map(lit).collect();
        let mut triangles = Vec::with_capacity((nx - 1) * (nz - 1) * 2);
        for j in 0..nz - 1 {
            for i in 0..nx - 1 {
                let a = (j * nx + i) as u32;
                let b = a + nx as u32;
                triangles.extend([[a, b, a + 1], [a + 1, b, b + 1]]);
            }
        }
        Mesh::new(points, triangles).colors(colors)
    }

    /// All of it as a model: the surface, the lines on it and the water. It takes tens of milliseconds for a few hundred heights each
    /// way, so make it when the land changes, and draw it with [`Draw3d::model`](super::super::Draw3d::model).
    pub fn model(&self) -> Model3d {
        let mesh = self.mesh();
        let [lo, hi] = self.between();
        let high = hi - lo;
        // As many lines as can be told apart.
        let step = if self.lines > 0.0 {
            self.lines.max(high / 200.0)
        } else {
            0.0
        };
        let mut lines = Vec::new();
        let from = self.water.map_or(lo, |w| w.max(lo));
        // None when it's all under water, however deep.
        if step > 0.0 && from < hi && !mesh.points().is_empty() {
            let first = (from / step).floor() as i64 + 1;
            let last = (hi / step).floor() as i64;
            for i in first..=last {
                lines.extend(
                    mesh.contours(&self.heights, &[i as f32 * step])
                        .into_iter()
                        .map(|l| (i % 4 == 0, l)),
                );
            }
        }
        // A hair over the surface.
        let lift = high * 0.0025;
        Model3d::record(|d| {
            d.no_stroke().fill(Color::WHITE);
            d.mesh(&Arc::new(mesh));
            d.no_fill();
            for (strong, mut line) in lines {
                for p in &mut line {
                    p[1] += lift;
                }
                let (alpha, wide) = if strong { (0.6, 1.3) } else { (0.3, 0.8) };
                d.stroke(Stroke::px(wide).color(thin(LINE, alpha)));
                d.polyline(&line);
            }
            if let Some(y) = self.water.filter(|w| w.is_finite()) {
                let [[x0, z0], [x1, z1]] = self.area;
                d.no_stroke().fill(WATER);
                d.polygon(&[[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]]);
            }
        })
    }
}

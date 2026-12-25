//! The island as the map draws it: models (`Model3d`) recorded a square at a time, off the frame, and kept. The ground
//! comes in levels, each square of one covering four of the next: the coarsest is the whole island in one, the finest
//! a few blocks. A square has the ground, colored and shaded; the water; and the roads that show at its size, lying on
//! its own ground. What's built is in squares of one size, its shadows apart, so they can be faded in.

use std::collections::HashMap;
use std::sync::Arc;

use ruin::view3d::{Color, Draw3d, LineCap, LineJoin, Mesh, Model3d, Stroke, Vec3};

use super::built::{grove, park_paths, pond};
use super::land::{
    HALF, LAKE_HEIGHT, Land, P, RIVER_HALF, fbm, hash, inside, lerp, noise, step, to_lake, to_line, to_segment,
};
use super::marks::{Marks, marks};
use super::nav::Route;
use super::plan::{Kind, QUARTERS};
use super::regions::{Climate, climate, edge, tinted, to_runway, watery};
use super::roads::{Class, Roads};
use super::town::{SQUARE, Town};
use super::trace::{between, dense, simplify};

/// The way to the light on the ground: from the west and a little north, as maps are lit.
const SUN: Vec3 = [-0.7, 0.95, -0.35];
/// The finest level of ground.
pub const FINEST: u32 = 5;
/// Squares on a side of a tile of ground.
const CELLS: usize = 64;

/// A square of ground: its level, and its place from the northwest corner.
pub type Key = (u32, i32, i32);

/// How wide a level's tiles are, and the squares they're made of.
pub fn side(level: u32) -> f32 {
    2.0 * HALF / (1 << level) as f32
}

pub fn cell(level: u32) -> f32 {
    side(level) / CELLS as f32
}

/// The box of tile `key`: its least and greatest corners.
pub fn bounds((level, i, j): Key) -> [Vec3; 2] {
    let s = side(level);
    let (x, z) = (i as f32 * s - HALF, j as f32 * s - HALF);
    [[x, 0.0, z], [x + s, 0.0, z + s]]
}

pub fn color(hex: u32) -> Color {
    Color::from_hex(hex)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::rgba(lerp(a.r, b.r, t), lerp(a.g, b.g, t), lerp(a.b, b.b, t), 1.0)
}

pub fn times(c: Color, k: f32) -> Color {
    Color::rgba((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), 1.0)
}

/// `c` lit `k` as much as level ground is: a little blue where that's less, as the sky lights it.
fn shaded(c: Color, k: f32) -> Color {
    let c = times(c, k);
    let sky = 0.16 * (1.0 - k).max(0.0);
    Color::rgba(
        c.r,
        (c.g + sky * 0.4 * c.g).min(1.0),
        (c.b + sky * c.b + sky * 0.2).min(1.0),
        1.0,
    )
}

/// Triangles as they're gathered.
#[derive(Default)]
pub struct Sheet {
    points: Vec<Vec3>,
    colors: Vec<Color>,
    triangles: Vec<[u32; 3]>,
}

impl Sheet {
    pub fn point(&mut self, p: Vec3, c: Color) -> u32 {
        self.points.push(p);
        self.colors.push(c);
        self.points.len() as u32 - 1
    }

    /// The fan round polygon `ring`.
    pub fn fan(&mut self, ring: &[u32]) {
        for k in 1..ring.len().saturating_sub(1) {
            self.triangles.push([ring[0], ring[k], ring[k + 1]]);
        }
    }

    pub fn mesh(self) -> Option<Arc<Mesh>> {
        (!self.triangles.is_empty()).then(|| Arc::new(Mesh::new(self.points, self.triangles).colors(self.colors)))
    }
}

/// The color of the sea over ground `h` high.
pub fn sea(h: f32) -> Color {
    let d = -h;
    let near = mix(color(0x5fa9a8), color(0x2f7f8e), step(0.0, 1.0, d));
    mix(near, color(0x14495f), step(0.8, 9.5, d))
}

/// Woods stand where this is over 0; `at` is what the country there is like.
pub fn woods(p: P, h: f32, at: &Climate) -> f32 {
    let n = fbm(p[0] / 62.0, p[1] / 62.0, 4, 401);
    let kind = 0.42 * at.pine - 0.14 * at.farm - 0.2 * at.warm - at.dry - at.fen - at.ash;
    n - 0.1 + kind + 0.1 * step(4.0, 14.0, h) - 0.7 * step(30.0, 44.0, h)
}

/// Whether the field numbered `crop` is an orchard, its trees in rows.
pub fn orchard(crop: f32) -> bool {
    (0.3..0.42).contains(&crop)
}

/// The field `p` is in: a number for its crop and how far in from its edge it is.
pub fn field(p: P) -> (f32, f32) {
    let bend = [
        p[0] + 9.0 * noise(p[0] / 70.0, p[1] / 70.0, 411),
        p[1] + 9.0 * noise(p[0] / 70.0, p[1] / 70.0, 412),
    ];
    let (s, c) = 0.32f32.sin_cos();
    let u = (bend[0] * c + bend[1] * s) / 15.0;
    let row = u.floor();
    let v = (bend[1] * c - bend[0] * s) / 22.0 + hash(row as i32, 0, 413);
    let edge = |t: f32| (t - t.floor()).min(1.0 - (t - t.floor()));
    let (i, j) = (row as i32, v.floor() as i32);
    (hash(i, j, 414), (edge(u) * 15.0).min(edge(v) * 22.0))
}

/// The world as it's drawn.
pub struct World {
    pub land: Land,
    pub roads: Roads,
    pub town: Town,
    pub marks: Marks,
    /// The river's line, thinned.
    river: Vec<P>,
    /// The ways that pass through each square of [`SQUARE`] units.
    ways: HashMap<(i32, i32), Vec<u32>>,
    /// The quarters' boxes, to look only at those a tile touches.
    boxes: Vec<[P; 2]>,
}

/// The ground of the park: lawns, darker under its trees.
fn park_tone(p: P) -> Color {
    mix(color(0x86ab5f), color(0x6b9450), step(-0.09, 0.09, grove(p)))
}

/// A tile's ground: the heights at its squares' corners, and what's needed to lie on it.
struct Ground {
    from: P,
    cell: f32,
    n: usize,
    high: Vec<f32>,
}

impl Ground {
    /// How high the drawn ground is at `p`: straight between its corners, as its triangles are.
    fn at(&self, p: P) -> f32 {
        let (x, z) = ((p[0] - self.from[0]) / self.cell, (p[1] - self.from[1]) / self.cell);
        let last = (self.n - 1) as f32;
        let (i, j) = (x.floor().clamp(0.0, last), z.floor().clamp(0.0, last));
        let (u, v) = ((x - i).clamp(0.0, 1.0), (z - j).clamp(0.0, 1.0));
        let c = |di: usize, dj: usize| self.high[(j as usize + dj) * (self.n + 1) + i as usize + di].max(0.02);
        // Its squares are cut from the northeast corner to the southwest.
        if u + v <= 1.0 {
            c(0, 0) + (c(1, 0) - c(0, 0)) * u + (c(0, 1) - c(0, 0)) * v
        } else {
            c(1, 1) + (c(0, 1) - c(1, 1)) * (1.0 - u) + (c(1, 0) - c(1, 1)) * (1.0 - v)
        }
    }
}

/// The part of `line` in the box from `lo` to `hi`, in pieces.
fn clipped(line: &[[f32; 3]], lo: P, hi: P) -> Vec<Vec<[f32; 3]>> {
    let mut out: Vec<Vec<[f32; 3]>> = Vec::new();
    let mut open = false;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (mut t0, mut t1) = (0f32, 1f32);
        for k in 0..2 {
            let d = b[k] - a[k];
            for (from, room) in [(-d, a[k] - lo[k]), (d, hi[k] - a[k])] {
                if from == 0.0 {
                    if room < 0.0 {
                        t1 = -1.0;
                    }
                } else if from < 0.0 {
                    t0 = t0.max(room / from);
                } else {
                    t1 = t1.min(room / from);
                }
            }
        }
        if t0 >= t1 {
            open = false;
            continue;
        }
        let at = |t: f32| [0, 1, 2].map(|k| lerp(a[k], b[k], t));
        if !open || t0 > 0.0 {
            out.push(vec![at(t0)]);
        }
        if let Some(run) = out.last_mut() {
            run.push(at(t1));
        }
        open = t1 >= 1.0;
    }
    out
}

/// A road's color, and its edge's.
fn paint(class: Class) -> (Color, Color) {
    let (fill, edge) = match class {
        Class::Highway => (0xf0b95c, 0x9a6a2c),
        Class::Main => (0xf4e4b8, 0x7a7052),
        Class::Avenue => (0xf2ecdb, 0x6c6d62),
        Class::Street => (0xe6e2d5, 0x71736a),
        Class::Lane => (0xdcd8ca, 0x74766c),
        Class::Path => (0xd9cfae, 0x7f9a5c),
    };
    (color(fill), color(edge))
}

impl World {
    pub fn new() -> World {
        let land = Land::new();
        let roads = Roads::new(&land);
        let town = Town::new(&land, &roads);
        let mut ways: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (k, w) in roads.ways.iter().enumerate() {
            for p in dense(&w.points, 8.0) {
                for (dx, dz) in [(-2.0, -2.0), (2.0, -2.0), (-2.0, 2.0), (2.0, 2.0)] {
                    let at = |v: f32| (v / SQUARE).floor() as i32;
                    let list = ways.entry((at(p[0] + dx), at(p[1] + dz))).or_default();
                    if list.last() != Some(&(k as u32)) {
                        list.push(k as u32);
                    }
                }
            }
        }
        let boxes = (roads.ground.iter())
            .map(|g| {
                let b = |k: usize, f: fn(f32, f32) -> f32, z: f32| g.iter().map(|p| p[k]).fold(z, f);
                let (lo, hi) = (f32::INFINITY, f32::NEG_INFINITY);
                [
                    [b(0, f32::min, lo), b(1, f32::min, lo)],
                    [b(0, f32::max, hi), b(1, f32::max, hi)],
                ]
            })
            .collect();
        World {
            river: simplify(&land.river, 0.4),
            marks: marks(&land, &roads),
            land,
            roads,
            town,
            ways,
            boxes,
        }
    }

    /// The quarters whose box meets the one from `lo` to `hi`.
    pub fn quarters(&self, lo: P, hi: P) -> Vec<usize> {
        let meets = |b: &[P; 2]| b[0][0] <= hi[0] && b[1][0] >= lo[0] && b[0][1] <= hi[1] && b[1][1] >= lo[1];
        (0..self.boxes.len()).filter(|&i| meets(&self.boxes[i])).collect()
    }

    /// The quarter `p` is in, of `among`.
    pub fn quarter(&self, p: P, among: &[usize]) -> Option<usize> {
        among.iter().copied().find(|&i| inside(&self.roads.ground[i], p))
    }

    /// The ways that pass through the square at `key`.
    pub fn ways_in(&self, key: (i32, i32)) -> &[u32] {
        self.ways.get(&key).map_or(&[], Vec::as_slice)
    }

    /// How high way `way` runs at `p`: on the ground, or up on its deck.
    pub fn road_height(&self, way: u32, p: P) -> f32 {
        let way = &self.roads.ways[way as usize];
        let ground = self.land.height(p).max(0.0);
        let near = (way.points.windows(2).zip(way.deck.windows(2)))
            .map(|(s, h)| {
                let (d, t) = to_segment(p, s[0], s[1]);
                (d, lerp(h[0], h[1], t))
            })
            .fold((f32::INFINITY, 0.0), |a, b| if b.0 < a.0 { b } else { a });
        if near.0 < 1.0 { near.1.max(ground) } else { ground }
    }

    /// `route` as it lies on its roads: its points, close enough together to follow the hills, and how far along each
    /// is.
    pub fn laid(&self, route: &Route) -> Vec<(Vec3, f32)> {
        let mut out = Vec::new();
        for (k, w) in route.points.windows(2).enumerate() {
            let (a, b) = (route.far[k], route.far[k + 1]);
            let n = ((b - a) / 1.5).ceil().max(1.0) as usize;
            let way = route.ways[k];
            for i in 0..n {
                let t = i as f32 / n as f32;
                let p = between(w[0], w[1], t);
                out.push(([p[0], self.road_height(way, p), p[1]], lerp(a, b, t)));
            }
        }
        if let (Some(&p), Some(&far), Some(&way)) = (route.points.last(), route.far.last(), route.ways.last()) {
            out.push(([p[0], self.road_height(way, p), p[1]], far));
        }
        out
    }

    /// The quarter or the town `p` is in.
    pub fn quarter_at(&self, p: P) -> Option<usize> {
        self.quarter(p, &self.quarters(p, p))
    }

    /// The ground's color at `p`, `h` high and as steep as `slope`, before it's shaded. What's finer than the
    /// tile's squares, `cell` wide, is blended away.
    fn tone(&self, p: P, h: f32, slope: f32, among: &[usize], cell: f32) -> Color {
        let fine = 1.0 - step(2.0, 11.0, cell);
        let at = climate(p);
        if let Some(i) = self.quarter(p, among) {
            if QUARTERS[i].kind == Kind::Park && cell < 2.0 {
                return park_tone(p);
            }
            let built = color(match QUARTERS[i].kind {
                Kind::Center => 0xa9aca6,
                Kind::Mid => 0xa6a698,
                Kind::Old => 0xaba391,
                Kind::Works => 0x9da09b,
                Kind::Resort => 0xaeab93,
                Kind::Homes => 0x8f9a74,
                Kind::Town => 0x95996f,
                Kind::Park => 0x6f9a5a,
            });
            // A town's ground is half its country's.
            let town = QUARTERS[i].reach > 0.0;
            return if town {
                mix(built, tinted(built, &at, p, h, 0.0), 0.6)
            } else {
                built
            };
        }
        let shore = self.land.shore(p);
        let grass = mix(
            color(0x7c8f5c),
            color(0x8d9764),
            0.5 + 0.5 * noise(p[0] / 34.0, p[1] / 34.0, 421),
        );
        let mut c = grass;
        // Fields on the level ground, hedges round them.
        if h < 11.0 && shore > 9.0 {
            let (crop, edge) = field(p);
            let tone = match (crop * 12.0) as u32 {
                _ if orchard(crop) => 0x7f9a55,
                0 => 0xc4b06a,
                1 => 0xdcc24e,
                2 => 0xb7a765,
                3 => 0x6f9450,
                6 => 0x9a8a5a,
                7 => 0xa08cb4,
                8 => 0x8a6f4c,
                9 => 0xa9b567,
                _ => 0x829659,
            };
            let level = (1.0 - step(0.10, 0.2, slope)) * (1.0 - step(8.0, 11.0, h)) * step(9.0, 14.0, shore);
            // Few outside farm country.
            let level = level * lerp(0.3, 1.0, at.farm);
            c = mix(c, mix(color(0x93a064), color(tone), 0.35 + 0.65 * fine), level * 0.9);
            c = mix(
                c,
                color(0x5d7447),
                level * 0.7 * fine * (1.0 - step(0.3, 1.2 + cell, edge)),
            );
        }
        let w = woods(p, h, &at);
        c = mix(
            c,
            mix(color(0x55703f), color(0x3e5f41), at.pine),
            step(-0.012 * cell, 0.05 + 0.012 * cell, w) * step(3.0, 7.0, shore),
        );
        // Moor, then rock.
        c = mix(c, color(0x8b8a68), step(15.0, 26.0, h) * 0.8);
        c = mix(c, color(0x9b968a), step(0.55, 1.1, slope));
        c = tinted(c, &at, p, h, slope);
        c = mix(c, color(0xb9b5aa), step(36.0, 54.0, h) * 0.8);
        // Snow, down to where it's too warm or too steep.
        let line = 38.0 + 7.0 * noise(p[0] / 17.0, p[1] / 17.0, 422);
        c = mix(
            c,
            color(0xf4f7fa),
            step(line, line + 7.0, h) * (1.0 - 0.55 * step(1.1, 1.8, slope)),
        );
        let runway = to_runway(p);
        if runway < 6.0 {
            c = mix(color(0x5d6367), c, step(2.2, 2.5 + 0.7 * cell, runway));
        }
        // Sand along the low shores, wide where it's warm.
        if h < 1.1 && at.ash < 0.5 {
            c = mix(
                c,
                color(0xdfcf9f),
                (1.0 - step(1.4 + 3.0 * at.warm, 3.2 + 4.0 * at.warm, shore))
                    * (1.0 - step(0.5, 1.1, h))
                    * (1.0 - at.fen),
            );
        }
        c
    }

    /// The model of a tile of ground.
    pub fn ground(&self, key: Key) -> Model3d {
        let level = key.0;
        let [lo, hi] = bounds(key).map(|p| [p[0], p[2]]);
        let mut n = CELLS;
        // Open sea needs few.
        let far = [between(lo, hi, 0.5), lo, hi, [lo[0], hi[1]], [hi[0], lo[1]]];
        if far.iter().all(|&p| self.land.shore(p) < -side(level) * 0.8 - 12.0) {
            n = 16;
        }
        let cell = side(level) / n as f32;
        // A row more all round, for the slopes at its edge.
        let wide = n + 3;
        let point = |k: usize| {
            let (i, j) = ((k % wide) as f32 - 1.0, (k / wide) as f32 - 1.0);
            [lo[0] + i * cell, lo[1] + j * cell]
        };
        let high: Vec<f32> = (0..wide * wide).map(|k| self.land.height(point(k))).collect();
        let ground = Ground {
            from: lo,
            cell,
            n,
            high: (0..=n)
                .flat_map(|j| (0..=n).map(move |i| (i, j)))
                .map(|(i, j)| high[(j + 1) * wide + i + 1])
                .collect(),
        };
        let mut sheet = Sheet::default();
        self.surface(&mut sheet, &ground, &high, self.quarters(lo, hi));
        if level >= 3 {
            self.waters(&mut sheet, &ground);
        }
        let mut lines = Vec::new();
        self.lines(level, lo, hi, &ground, &mut lines);
        let near = level >= 4;
        if near {
            ribbons(&mut sheet, &lines);
        }
        Model3d::record(|d| {
            if let Some(m) = sheet.mesh() {
                d.no_stroke().fill(Color::WHITE).mesh(&m);
            }
            d.no_fill();
            if level < 3 {
                let water: Vec<[f32; 3]> = (self.river.iter())
                    .filter(|&&p| self.land.shore(p) > 0.0)
                    .map(|&p| [p[0], p[1], ground.at(p) + 0.15])
                    .collect();
                for run in clipped(&water, lo, hi) {
                    let c = color(0x2f7788);
                    d.stroke(Stroke::world(2.0 * RIVER_HALF).at_least(1.5).color(c).hidden(0.0))
                        .polyline(&run.iter().map(|p| [p[0], p[2], p[1]]).collect::<Vec<_>>());
                }
                self.lake(d, &ground, lo, hi);
            }
            if !near {
                strokes(d, &lines, level);
            }
        })
    }

    /// The land and the sea, cut along the shore.
    fn surface(&self, sheet: &mut Sheet, g: &Ground, high: &[f32], among: Vec<usize>) {
        let (n, wide) = (g.n, g.n + 3);
        let sun = {
            let l = SUN.iter().map(|v| v * v).sum::<f32>().sqrt();
            SUN.map(|v| v / l)
        };
        // Each corner: its place, how far inland, its color as land and as sea.
        let corners: Vec<(P, f32, f32, Color, Color)> = (0..=n)
            .flat_map(|j| (0..=n).map(move |i| (i, j)))
            .map(|(i, j)| {
                let p = [g.from[0] + i as f32 * g.cell, g.from[1] + j as f32 * g.cell];
                let k = (j + 1) * wide + i + 1;
                let h = high[k];
                let dx = (high[k + 1] - high[k - 1]) / (2.0 * g.cell);
                let dz = (high[k + wide] - high[k - wide]) / (2.0 * g.cell);
                let l = (dx * dx + dz * dz + 1.0).sqrt();
                // How bright, against level ground: a little more than it would be, so hills read.
                let lit = (-dx * sun[0] + sun[1] - dz * sun[2]) / l / sun[1];
                let shade = if lit > 0.0 {
                    lerp(0.56, 1.0, lit)
                } else {
                    0.56 + 0.2 * lit
                }
                .min(1.24);
                let shore = self.land.shore(p);
                let ground = if shore > 0.0 {
                    shaded(self.tone(p, h, dx.hypot(dz), &among, g.cell), shade)
                } else {
                    color(0xdfcf9f)
                };
                (p, h, shore, ground, watery(sea(h.min(0.0)), p, -h))
            })
            .collect();
        let mut land: Vec<Option<u32>> = vec![None; corners.len()];
        let mut water: Vec<Option<u32>> = vec![None; corners.len()];
        for (j, i) in (0..n).flat_map(|j| (0..n).map(move |i| (j, i))) {
            let k = j * (n + 1) + i;
            for tri in [[k, k + n + 1, k + 1], [k + 1, k + n + 1, k + n + 2]] {
                for dry in [true, false] {
                    let mut ring: Vec<u32> = Vec::with_capacity(4);
                    for a in 0..3 {
                        let (a, b) = (tri[a], tri[(a + 1) % 3]);
                        let (ca, cb) = (&corners[a], &corners[b]);
                        if (ca.2 > 0.0) == dry {
                            let slot = if dry { &mut land[a] } else { &mut water[a] };
                            ring.push(*slot.get_or_insert_with(|| {
                                if dry {
                                    sheet.point([ca.0[0], ca.1.max(0.02), ca.0[1]], ca.3)
                                } else {
                                    sheet.point([ca.0[0], 0.0, ca.0[1]], ca.4)
                                }
                            }));
                        }
                        if (ca.2 > 0.0) != (cb.2 > 0.0) {
                            let t = (ca.2 / (ca.2 - cb.2)).clamp(0.01, 0.99);
                            let p = between(ca.0, cb.0, t);
                            let c = if dry { edge(p) } else { watery(sea(0.0), p, 0.0) };
                            ring.push(sheet.point([p[0], if dry { 0.02 } else { 0.0 }, p[1]], c));
                        }
                    }
                    sheet.fan(&ring);
                }
            }
        }
        // Its edges hang down a little, so no gap shows beside a coarser tile.
        let drop = g.cell * 0.6;
        let row = n + 1;
        let edges: [(usize, usize); 4] = [(0, 1), (n * row, 1), (0, row), (n, row)];
        for (from, by) in edges {
            for s in 0..n {
                if let (Some(a), Some(b)) = (land[from + s * by], land[from + (s + 1) * by]) {
                    let hung = [a, b].map(|v| {
                        let (p, c) = (sheet.points[v as usize], sheet.colors[v as usize]);
                        sheet.point([p[0], p[1] - drop, p[2]], c)
                    });
                    sheet.fan(&[a, b, hung[1], hung[0]]);
                }
            }
        }
    }

    /// How far inside the river `p` is, and how high its water stands there.
    pub fn stream(&self, p: P) -> (f32, f32) {
        let (d, at) = to_line(p, &self.land.river);
        let i = (at as usize).min(self.land.river.len() - 2);
        let h = &self.land.river_height;
        // It widens to its mouth, and ends at the shore, the lake's too.
        let shore = self.land.shore(p);
        let wide = RIVER_HALF + 2.2 * (1.0 - step(0.0, 12.0, shore));
        let ends = (shore + 0.6).min(to_lake(p) + 0.6);
        ((wide - d).min(ends), lerp(h[i], h[i + 1], at - i as f32))
    }

    /// The river, the lake and the park's pond, cut along their banks.
    fn waters(&self, sheet: &mut Sheet, g: &Ground) {
        let hi = [g.from[0] + g.n as f32 * g.cell, g.from[1] + g.n as f32 * g.cell];
        let near = |p: P| p[0] > g.from[0] - 4.0 && p[0] < hi[0] + 4.0 && p[1] > g.from[1] - 4.0 && p[1] < hi[1] + 4.0;
        let river = dense(&self.river, 4.0).into_iter().any(near);
        let [c, r] = [super::land::LAKE.0, super::land::LAKE.1];
        let lake = c[0] - r[0] * 1.4 < hi[0]
            && c[0] + r[0] * 1.4 > g.from[0]
            && c[1] - r[1] * 1.4 < hi[1]
            && c[1] + r[1] * 1.4 > g.from[1];
        let park = (self.quarters(g.from, hi).into_iter()).any(|i| QUARTERS[i].kind == Kind::Park);
        // At its mouth the river takes the sea's color.
        let tint = |p: P, deep: f32| {
            let water = mix(color(0x4f97a0), color(0x2a6f82), step(0.0, 6.0, deep));
            mix(sea(-0.1), water, step(0.0, 16.0, self.land.shore(p)))
        };
        for (on, of) in [
            (river, &(|p: P| self.stream(p)) as &dyn Fn(P) -> (f32, f32)),
            (lake, &|p: P| (-to_lake(p), LAKE_HEIGHT)),
            (park, &|p: P| (pond(p), g.at(p))),
        ] {
            if !on {
                continue;
            }
            // Squares half as wide as the ground's, so its banks are smooth.
            let n = g.n * 2;
            let cell = g.cell / 2.0;
            let at = |k: usize| {
                [
                    g.from[0] + (k % (n + 1)) as f32 * cell,
                    g.from[1] + (k / (n + 1)) as f32 * cell,
                ]
            };
            let v: Vec<(f32, f32)> = (0..(n + 1) * (n + 1)).map(|k| of(at(k))).collect();
            for (j, i) in (0..n).flat_map(|j| (0..n).map(move |i| (j, i))) {
                let k = j * (n + 1) + i;
                for tri in [[k, k + n + 1, k + 1], [k + 1, k + n + 1, k + n + 2]] {
                    if tri.iter().all(|&k| v[k].0 <= 0.0) {
                        continue;
                    }
                    let mut ring = Vec::with_capacity(4);
                    for a in 0..3 {
                        let (a, b) = (tri[a], tri[(a + 1) % 3]);
                        let mut put = |p: P, (deep, h): (f32, f32)| {
                            let h = h.max(0.0) + 0.05;
                            ring.push(sheet.point([p[0], h, p[1]], tint(p, deep)));
                        };
                        if v[a].0 > 0.0 {
                            put(at(a), v[a]);
                        }
                        if (v[a].0 > 0.0) != (v[b].0 > 0.0) {
                            let t = v[a].0 / (v[a].0 - v[b].0);
                            put(between(at(a), at(b), t), (0.0, lerp(v[a].1, v[b].1, t)));
                        }
                    }
                    sheet.fan(&ring);
                }
            }
        }
    }

    /// The lake as one shape, for the coarse levels.
    fn lake(&self, d: &mut Draw3d<'_>, g: &Ground, lo: P, hi: P) {
        let c = super::land::LAKE.0;
        if c[0] < lo[0] || c[0] >= hi[0] || c[1] < lo[1] || c[1] >= hi[1] {
            return;
        }
        let ring: Vec<Vec3> = (0..48)
            .map(|k| {
                let a = k as f32 / 48.0 * std::f32::consts::TAU;
                // Out from its middle to its bank.
                let (mut near, mut far) = (0.0, 90.0);
                for _ in 0..12 {
                    let m = (near + far) / 2.0;
                    if to_lake([c[0] + a.cos() * m, c[1] + a.sin() * m]) < 0.0 {
                        near = m;
                    } else {
                        far = m;
                    }
                }
                let p = [c[0] + a.cos() * near, c[1] + a.sin() * near];
                [p[0], g.at(p).max(LAKE_HEIGHT) + 0.2, p[1]]
            })
            .collect();
        d.no_stroke().fill(color(0x35798a)).polygon(&ring);
        d.no_fill();
    }

    /// The roads in the box from `lo` to `hi` that a tile of `level` shows, the smallest first, as they lie on its
    /// ground: each point's x, z and height.
    fn lines(&self, level: u32, lo: P, hi: P, g: &Ground, out: &mut Vec<(Class, Vec<[f32; 3]>)>) {
        let least = match level {
            0 | 1 => Class::Main,
            2 => Class::Avenue,
            _ => Class::Path,
        };
        let of = |v: f32| (v / SQUARE).floor() as i32;
        let mut ways: Vec<u32> = (of(lo[0])..=of(hi[0]))
            .flat_map(|i| (of(lo[1])..=of(hi[1])).map(move |j| (i, j)))
            .filter_map(|k| self.ways.get(&k))
            .flatten()
            .copied()
            .collect();
        ways.sort_unstable();
        ways.dedup();
        ways.sort_by_key(|&w| self.roads.ways[w as usize].class);
        let lift = 0.06 + g.cell * 0.02;
        let mut lay = |class: Class, line: &[[f32; 3]]| {
            for run in clipped(line, lo, hi) {
                // As finely as the ground bends.
                let mut laid: Vec<[f32; 3]> = Vec::new();
                for s in run.windows(2) {
                    let l = (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1]);
                    let k = (l / g.cell.max(0.8)).ceil().max(1.0) as usize;
                    laid.extend((0..k).map(|i| [0, 1, 2].map(|c| lerp(s[0][c], s[1][c], i as f32 / k as f32))));
                }
                laid.extend(run.last());
                for p in &mut laid {
                    p[2] = p[2].max(g.at([p[0], p[1]])) + lift;
                }
                out.push((class, straightened(&laid, 0.02 + g.cell * 0.01)));
            }
        };
        let park = self
            .quarters(lo, hi)
            .into_iter()
            .find(|&i| QUARTERS[i].kind == Kind::Park);
        if let Some(park) = park.filter(|_| least == Class::Path) {
            let ground = &self.roads.ground[park];
            for path in park_paths() {
                for run in path.split(|&p| !inside(ground, p) || pond(p) > 0.0) {
                    lay(Class::Path, &run.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>());
                }
            }
        }
        for w in ways {
            let way = &self.roads.ways[w as usize];
            if way.class < least {
                continue;
            }
            let line: Vec<[f32; 3]> = if way.deck.is_empty() {
                way.points.iter().map(|p| [p[0], p[1], 0.0]).collect()
            } else {
                way.points
                    .iter()
                    .zip(&way.deck)
                    .map(|(p, h)| [p[0], p[1], *h])
                    .collect()
            };
            lay(way.class, &line);
        }
    }

    /// The sea beyond the island's square, out to the horizon.
    pub fn ocean() -> Model3d {
        let (a, b) = (HALF, 9000.0);
        let deep = sea(-20.0);
        Model3d::record(|d| {
            d.no_stroke().fill(deep);
            let mut sheet = Sheet::default();
            for [lo, hi] in [
                [[-b, -b], [b, -a]],
                [[-b, a], [b, b]],
                [[-b, -a], [-a, a]],
                [[a, -a], [b, a]],
            ] {
                let ring = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]]
                    .map(|p: P| sheet.point([p[0], 0.0, p[1]], Color::WHITE));
                sheet.fan(&ring);
            }
            if let Some(m) = sheet.mesh() {
                d.mesh(&m);
            }
        })
    }
}

/// `line` without the points it's straight at, heights and all.
fn straightened(line: &[[f32; 3]], room: f32) -> Vec<[f32; 3]> {
    fn go(line: &[[f32; 3]], room: f32, out: &mut Vec<[f32; 3]>) {
        let n = line.len();
        let (a, b) = (line[0], line[n - 1]);
        let d = [0, 1, 2].map(|k| b[k] - a[k]);
        let l2: f32 = d.iter().map(|v| v * v).sum::<f32>().max(1e-9);
        let far = |p: [f32; 3]| {
            let e = [0, 1, 2].map(|k| p[k] - a[k]);
            let t = ((e[0] * d[0] + e[1] * d[1] + e[2] * d[2]) / l2).clamp(0.0, 1.0);
            [0, 1, 2].map(|k| (e[k] - d[k] * t).powi(2)).iter().sum::<f32>().sqrt()
        };
        let worst = (1..n.saturating_sub(1))
            .map(|i| (far(line[i]), i))
            .fold((0.0, 0), |m, v| if v.0 > m.0 { v } else { m });
        if worst.0 > room {
            go(&line[..=worst.1], room, out);
            go(&line[worst.1..], room, out);
        } else {
            out.push(a);
        }
    }
    let mut out = Vec::new();
    if line.len() > 1 {
        go(line, room, &mut out);
    }
    out.extend(line.last());
    out
}

/// Roads as lines that keep a least width on screen, their edges under them all.
fn strokes(d: &mut Draw3d<'_>, lines: &[(Class, Vec<[f32; 3]>)], level: u32) {
    let px = |c: Class| match c {
        Class::Highway => 2.6,
        Class::Main => 1.5,
        Class::Avenue => 1.2,
        Class::Street => 0.8,
        Class::Lane => 0.6,
        Class::Path => 0.5,
    };
    for edges in [true, false] {
        for (class, line) in lines {
            if edges && (level == 3 && *class < Class::Avenue) {
                continue;
            }
            let (fill, edge) = paint(*class);
            let (color, more) = if edges { (edge, 1.4) } else { (fill, 0.0) };
            let line: Vec<Vec3> = line.iter().map(|p| [p[0], p[2], p[1]]).collect();
            d.stroke(
                Stroke::world(class.width() + if edges { 0.3 } else { 0.0 })
                    .at_least(px(*class) + more)
                    .color(if edges { color.with_alpha(0.55) } else { color })
                    .cap(LineCap::Butt)
                    .join(LineJoin::Round)
                    .hidden(0.0),
            )
            .polyline(&line);
        }
    }
}

/// The dashes between a highway's lanes, `line` its middle.
fn lanes(sheet: &mut Sheet, line: &[[f32; 3]]) {
    const EVERY: f32 = 1.3;
    let white = mix(color(0xffffff), paint(Class::Highway).0, 0.15);
    let lift = 0.07 + 0.03 * (Class::Highway as u8 as f32) + 0.02;
    // How far along the last dash began.
    let mut next = 0.3;
    let mut done = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        while next < done + l {
            let ends = [next, (next + 0.5 * EVERY).min(done + l)].map(|s| (s - done) / l);
            let across = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
            for lane in [-0.52, 0.52] {
                let corner = |t: f32, side: f32| {
                    let [x, z, y] = [0, 1, 2].map(|k| lerp(a[k], b[k], t));
                    [x + across[0] * (lane + side), y + lift, z + across[1] * (lane + side)]
                };
                let ring = [(ends[0], 0.035), (ends[1], 0.035), (ends[1], -0.035), (ends[0], -0.035)];
                let ring = ring.map(|(t, side)| sheet.point(corner(t, side), white));
                sheet.fan(&ring);
            }
            next += EVERY;
        }
        done += l;
    }
}

/// Roads as strips of ground, their edges under them.
fn ribbons(sheet: &mut Sheet, lines: &[(Class, Vec<[f32; 3]>)]) {
    for (_, line) in lines.iter().filter(|l| l.0 == Class::Highway) {
        lanes(sheet, line);
    }
    for edges in [true, false] {
        for (class, line) in lines {
            if line.len() < 2 {
                continue;
            }
            let (fill, edge) = paint(*class);
            let half = class.width() / 2.0 + if edges { 0.13 } else { 0.0 };
            // Bigger roads lie over smaller ones.
            let lift = if edges {
                0.07
            } else {
                0.07 + 0.03 * (*class as u8 as f32)
            };
            let c = if edges { mix(edge, fill, 0.25) } else { fill };
            let mut last: Option<[u32; 2]> = None;
            for (i, p) in line.iter().enumerate() {
                let way = |a: &[f32; 3], b: &[f32; 3]| {
                    let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
                    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
                };
                let into = if i > 0 { way(&line[i - 1], p) } else { way(p, &line[1]) };
                let out = line.get(i + 1).map_or(into, |q| way(p, q));
                // Across the bend, long enough that both sides stay parallel.
                let m = [-(into[1] + out[1]), into[0] + out[0]];
                let l = m[0].hypot(m[1]).max(1e-6);
                let m = [m[0] / l, m[1] / l];
                let k = half / (m[0] * -out[1] + m[1] * out[0]).max(0.5);
                let pair = [1.0, -1.0].map(|s| sheet.point([p[0] + m[0] * k * s, p[2] + lift, p[1] + m[1] * k * s], c));
                if let Some(l) = last {
                    sheet.fan(&[l[0], l[1], pair[1], pair[0]]);
                }
                last = Some(pair);
            }
        }
    }
}

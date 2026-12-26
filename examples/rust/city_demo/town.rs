//! What's built on the island: towers, terraces, sheds and houses on the lots between each quarter's streets, wherever
//! one fits clear of the roads and the water.

use std::collections::HashMap;

use super::land::{Land, P, RIVER_HALF, dist, hash, inside, lerp, step, to_lake, to_line, to_segment};
use super::plan::{Kind, QUARTERS, Quarter};
use super::regions::{climate, to_runway};
use super::roads::{Class, Roads};
use super::trace::simplify;

/// One block of a building.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub at: P,
    /// Its foot and how far it stands above it.
    pub foot: f32,
    pub high: f32,
    /// Its size along the street and away from it, and which way along the street is.
    pub size: P,
    pub way: P,
    /// How far its top narrows to a ridge: 0 for a flat roof, 1 for a gable.
    pub taper: f32,
    pub color: u32,
}

/// The side of the squares buildings are kept by.
pub const SQUARE: f32 = 40.0;

pub struct Town {
    /// The parts in each square, by its place counting from the scene's middle.
    pub parts: HashMap<(i32, i32), Vec<Part>>,
    pub count: usize,
}

/// A straight piece of a road: its ends, and how far from its middle to keep.
type Stretch = (P, P, f32);

/// The roads by the squares they pass through, to keep clear of.
struct Clear<'a> {
    land: &'a Land,
    river: Vec<P>,
    near: HashMap<(i32, i32), Vec<Stretch>>,
}

const CELL: f32 = 6.0;

impl Clear<'_> {
    fn new<'a>(land: &'a Land, roads: &Roads) -> Clear<'a> {
        let mut near: HashMap<(i32, i32), Vec<Stretch>> = HashMap::new();
        for w in &roads.ways {
            let room = w.class.width() / 2.0 + if w.class == Class::Highway { 1.0 } else { 0.22 };
            for s in w.points.windows(2) {
                let of = |v: f32| (v / CELL).floor() as i32;
                let reach = room + 0.1;
                let span = |k: usize| of(s[0][k].min(s[1][k]) - reach)..=of(s[0][k].max(s[1][k]) + reach);
                for i in span(0) {
                    for j in span(1) {
                        // Only the squares near the segment, not all of its box.
                        let mid = [(i as f32 + 0.5) * CELL, (j as f32 + 0.5) * CELL];
                        if to_segment(mid, s[0], s[1]).0 < reach + CELL * 0.71 {
                            near.entry((i, j)).or_default().push((s[0], s[1], room));
                        }
                    }
                }
            }
        }
        Clear {
            land,
            river: simplify(&land.river, 0.4),
            near,
        }
    }

    fn point(&self, p: P) -> bool {
        let key = (((p[0]) / CELL).floor() as i32, (p[1] / CELL).floor() as i32);
        let roads = self.near.get(&key).into_iter().flatten();
        roads.into_iter().all(|&(a, b, room)| to_segment(p, a, b).0 > room)
    }

    /// Whether a building this big fits at `at`: its corners, its sides' middles and its own are clear.
    fn fits(&self, at: P, size: P, way: P) -> bool {
        if self.land.shore(at) < 2.6
            || to_lake(at) < 2.0
            || to_line(at, &self.river).0 < RIVER_HALF + 1.4 + size[0].max(size[1]) / 2.0
        {
            return false;
        }
        let (n, m) = ((size[0] / 1.2).ceil() as i32, (size[1] / 1.2).ceil() as i32);
        (0..=n).all(|i| {
            (0..=m).all(|j| {
                let (u, v) = (
                    size[0] * (i as f32 / n as f32 - 0.5),
                    size[1] * (j as f32 / m as f32 - 0.5),
                );
                self.point([at[0] + way[0] * u - way[1] * v, at[1] + way[1] * u + way[0] * v])
            })
        })
    }
}

fn pick(tones: &[u32], roll: f32) -> u32 {
    tones[((roll * tones.len() as f32) as usize).min(tones.len() - 1)]
}

const STONE: [u32; 7] = [0xd9d3c4, 0xcdc6b6, 0xe3ddcf, 0xc4beb0, 0xd4cfc6, 0xcfc4b0, 0xdedad2];
const GLASS: [u32; 5] = [0xc3d0d6, 0xb3c3cb, 0xd2dbde, 0xa9bbc4, 0xc9cfd0];
const BRICK: [u32; 6] = [0xc9a78d, 0xd6c3a9, 0xbf9c86, 0xd9cdb8, 0xc6b49c, 0xb78f7a];
const SHED: [u32; 5] = [0xb7bcbb, 0xa7b0b4, 0xc6c6bf, 0x9aa7ad, 0xbfb6a6];
const WALLS: [u32; 5] = [0xe0d9ca, 0xd7cfbf, 0xe8e3d7, 0xcfd3d0, 0xdccdb8];
const PASTEL: [u32; 7] = [0xf4cdbb, 0xc3e2d8, 0xf6e4ad, 0xcbdaee, 0xf2bfa6, 0xf7f3ea, 0xe3cfe6];
const ADOBE: [u32; 5] = [0xdba87c, 0xcf9669, 0xe4bd93, 0xc88b60, 0xe9caa6];
const TIMBER: [u32; 4] = [0x86664c, 0x735741, 0x9a7a5c, 0x5f4a3a];
const SLATE: [u32; 3] = [0x5d676d, 0x4d565c, 0x6b6660];
const ROOFS: [u32; 7] = [0xb07f63, 0xa06f58, 0x8d7a6c, 0xbd8c6c, 0x7d8488, 0x96705c, 0xa58a74];

/// What a quarter's buildings are made with.
struct Lots<'a> {
    clear: Clear<'a>,
    town: Town,
}

impl Lots<'_> {
    fn put(&mut self, p: Part) {
        let key = p.at.map(|v| (v / SQUARE).floor() as i32);
        self.town.parts.entry((key[0], key[1])).or_default().push(p);
    }

    /// The parts of one building, its foot on the ground's lowest corner under it.
    fn build(&mut self, at: P, size: P, way: P, kind: Kind, roll: [f32; 4], near_center: f32) {
        let [a, b, c, d] = roll;
        let corners = [(0.5, 0.5), (0.5, -0.5), (-0.5, 0.5), (-0.5, -0.5), (0.0, 0.0)].map(|(i, j)| {
            let (u, v) = (size[0] * i, size[1] * j);
            self.clear
                .land
                .height([at[0] + way[0] * u - way[1] * v, at[1] + way[1] * u + way[0] * v])
        });
        let low = corners.into_iter().fold(f32::INFINITY, f32::min);
        let top = corners.into_iter().fold(f32::NEG_INFINITY, f32::max);
        if top - low > 1.4 {
            return;
        }
        // Sunk a little, and tall enough to clear the ground's high side.
        let (foot, over) = (low - 0.3, 0.3 + top - low);
        let part = |high: f32, size: P, from: f32, color: u32| Part {
            at,
            foot: foot + from,
            high,
            size,
            way,
            taper: 0.0,
            color,
        };
        self.town.count += 1;
        // What the country round it builds with.
        let country = climate(at);
        let alpine = low > 8.0 || country.pine > 0.5;
        match kind {
            Kind::Center => {
                let peak = 2.6 + 17.0 * near_center * near_center * b.powf(1.3) + 5.0 * near_center * a;
                let tone = if c < 0.6 { pick(&GLASS, d) } else { pick(&STONE, d) };
                if peak < 6.0 {
                    self.put(part(peak + over, size, 0.0, tone));
                    return;
                }
                let podium = 0.8 + 0.9 * a;
                self.put(part(podium + over, size, 0.0, pick(&STONE, c)));
                let shaft = [size[0] * lerp(0.6, 0.86, a), size[1] * lerp(0.62, 0.88, c)];
                let shoulder = if d > 0.45 { peak * lerp(0.55, 0.8, a) } else { peak };
                self.put(part(shoulder - podium, shaft, over + podium, tone));
                if shoulder < peak {
                    let crown = [shaft[0] * 0.66, shaft[1] * 0.66];
                    self.put(part(peak - shoulder, crown, over + shoulder, tone));
                }
            }
            Kind::Resort => {
                // Hotels by the beach, and lower the farther from it.
                let front = 1.0 - step(12.0, 30.0, self.clear.land.shore(at));
                let high = 0.7 + 0.9 * a + front * (1.0 + 4.4 * b * b);
                self.put(part(high + over, size, 0.0, pick(&PASTEL, d)));
            }
            Kind::Mid | Kind::Old => {
                let high = if kind == Kind::Old {
                    0.9 + 1.3 * b
                } else {
                    1.1 + 2.3 * b * b + 2.6 * near_center * a
                };
                let tones: &[u32] = if c < 0.45 { &STONE } else { &BRICK };
                self.put(part(high + over, size, 0.0, pick(tones, d)));
                // A stair head or a plant room.
                if a > 0.6 && size[0] > 1.3 {
                    let room = [size[0] * 0.3, size[1] * 0.34];
                    self.put(part(0.28, room, high + over, pick(&STONE, b)));
                }
            }
            Kind::Works => {
                let high = 0.8 + 0.7 * b;
                self.put(part(high + over, size, 0.0, pick(&SHED, d)));
            }
            Kind::Homes | Kind::Town | Kind::Park => {
                let walls = 0.42 + 0.2 * b;
                if country.dry > 0.5 {
                    // Flat roofs, where it never rains.
                    self.put(part(walls + 0.25 * a + over, size, 0.0, pick(&ADOBE, d)));
                    return;
                }
                let (tones, roofs, pitch): (&[u32], &[u32], f32) = if country.warm > 0.5 {
                    (&PASTEL, &ROOFS, 0.34)
                } else if alpine {
                    (&TIMBER, &SLATE, 0.66)
                } else if country.farm > 0.5 && a > 0.8 {
                    (&[0xa8483a], &SLATE, 0.5)
                } else {
                    (&WALLS, &ROOFS, 0.42)
                };
                self.put(part(walls + over, size, 0.0, pick(tones, d)));
                let mut roof = part(pitch, [size[0] + 0.14, size[1] + 0.14], walls + over, pick(roofs, c));
                roof.taper = 1.0;
                if size[1] > size[0] {
                    // Its ridge runs along the longer side.
                    roof.way = [-way[1], way[0]];
                    roof.size = [roof.size[1], roof.size[0]];
                }
                // The taper narrows across: the ridge runs away from it.
                roof.way = [-roof.way[1], roof.way[0]];
                roof.size = [roof.size[1], roof.size[0]];
                self.put(roof);
            }
        }
    }

    /// Fills quarter `i`'s blocks.
    fn fill(&mut self, i: usize, q: &Quarter, poly: &[P]) {
        let reach = poly.iter().map(|&p| dist(p, q.at)).fold(0.0, f32::max);
        let (n, m) = ((reach / q.block[0]) as i32 + 1, (reach / q.block[1]) as i32 + 1);
        // Lots along a block and away from its street, and how much of each is built on.
        let (lots, rows, full) = match q.kind {
            Kind::Center => (2, 2, 0.94),
            Kind::Mid => (4, 2, 0.95),
            Kind::Old => (4, 2, 0.98),
            Kind::Works => (2, 1, 0.86),
            Kind::Homes => (6, 2, 0.72),
            Kind::Resort => (3, 2, 0.62),
            Kind::Town => (5, 2, 0.72),
            Kind::Park => return,
        };
        // How wide its streets are, in blocks.
        let edge = [0.62 / q.block[0], 0.62 / q.block[1]];
        for (u, v) in (-n..=n).flat_map(|u| (-m..=m).map(move |v| (u, v))) {
            if !inside(poly, q.map(u as f32 + 0.5, v as f32 + 0.5)) && !inside(poly, q.map(u as f32, v as f32)) {
                continue;
            }
            for (a, b) in (0..lots).flat_map(|a| (0..rows).map(move |b| (a, b))) {
                let roll: [f32; 4] =
                    std::array::from_fn(|k| hash(u * 64 + a, v * 64 + b, i as u32 * 8 + k as u32 + 300));
                let across = |t: f32, k: usize| lerp(edge[k], 1.0 - edge[k], t);
                let (s, t) = ((a as f32 + 0.5) / lots as f32, (b as f32 + 0.5) / rows as f32);
                let (pu, pv) = (u as f32 + across(s, 0), v as f32 + across(t, 1));
                let at = q.map(pu, pv);
                if !inside(poly, at) {
                    continue;
                }
                let ahead = q.map(pu + 0.1, pv);
                let l = dist(at, ahead).max(1e-3);
                let way = [(ahead[0] - at[0]) / l, (ahead[1] - at[1]) / l];
                let room = [
                    q.block[0] * (1.0 - 2.0 * edge[0]) / lots as f32,
                    q.block[1] * (1.0 - 2.0 * edge[1]) / rows as f32,
                ];
                let near_center = (1.0 - dist(at, [146.0, 14.0]) / 62.0).clamp(0.0, 1.0);
                let wide = match q.kind {
                    Kind::Homes | Kind::Town => {
                        // Houses stand near their street, the garden behind.
                        if roll[0] < 0.07 {
                            continue;
                        }
                        [lerp(0.84, 1.16, roll[1]), lerp(0.78, 1.02, roll[2])]
                    }
                    Kind::Resort if roll[0] < 0.3 => continue,
                    Kind::Works => [room[0] * lerp(0.6, 0.92, roll[1]), room[1] * lerp(0.55, 0.9, roll[2])],
                    _ => [
                        room[0] * full * lerp(0.9, 1.0, roll[1]),
                        room[1] * lerp(0.7, 0.98, roll[2]),
                    ],
                };
                let at = if matches!(q.kind, Kind::Homes | Kind::Town) {
                    let side = if b == 0 { -1.0 } else { 1.0 };
                    let to = side * (room[1] / 2.0 - wide[1] / 2.0 - 0.35);
                    [at[0] - way[1] * to, at[1] + way[0] * to]
                } else {
                    at
                };
                // One that doesn't fit is tried smaller.
                for k in [1.0, 0.74, 0.5] {
                    let size = [wide[0] * k, wide[1] * k];
                    if k < 1.0 && matches!(q.kind, Kind::Homes | Kind::Town) {
                        break;
                    }
                    if size[1] > 0.7 && self.clear.fits(at, size, way) {
                        self.build(at, size, way, q.kind, roll, near_center);
                        break;
                    }
                }
            }
        }
    }

    /// Farmhouses and cottages along the country roads.
    fn farms(&mut self, roads: &Roads) {
        for (w, way) in roads.ways.iter().enumerate().filter(|(_, w)| w.class == Class::Main) {
            for (k, s) in way.points.windows(2).enumerate() {
                let roll: [f32; 4] = std::array::from_fn(|r| hash(w as i32, k as i32, 700 + r as u32));
                let l = dist(s[0], s[1]);
                if roll[0] > 0.34 || l < 1.0 {
                    continue;
                }
                let d = [(s[1][0] - s[0][0]) / l, (s[1][1] - s[0][1]) / l];
                let side = if roll[1] < 0.5 { -2.4 } else { 2.4 };
                let at = [s[0][0] - d[1] * side, s[0][1] + d[0] * side];
                let size = [lerp(1.0, 1.7, roll[2]), lerp(0.8, 1.1, roll[3])];
                if self.clear.land.height(at) < 16.0
                    && climate(at).fen < 0.5
                    && to_runway(at) > 6.0
                    && self.clear.fits(at, size, d)
                {
                    self.build(at, size, d, Kind::Homes, roll, 0.0);
                }
            }
        }
    }
}

impl Town {
    pub fn new(land: &Land, roads: &Roads) -> Town {
        let mut lots = Lots {
            clear: Clear::new(land, roads),
            town: Town {
                parts: HashMap::new(),
                count: 0,
            },
        };
        for (i, q) in QUARTERS.iter().enumerate() {
            lots.fill(i, q, &roads.ground[i]);
        }
        lots.farms(roads);
        lots.town
    }
}

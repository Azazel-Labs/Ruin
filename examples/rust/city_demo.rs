//! The city map's 3D: the whole window is a box of the page made a 3D view (`Document::set_camera`), and every
//! frame this app draws Saltmere into it (`Document::draw3d`), as an open-world game's map screen shows its city:
//! the water, the land and the streets flat and dark, the buildings low-poly blocks in pale map tones, lit and
//! drawn with depth. The houses' roofs are blocks narrowed to a ridge (`Added::taper`), turned along their street
//! (`Added::along`).
//!
//! The page holds the rest. Its icons, the player's marker, the waypoint's flag and the districts' names are
//! elements pinned to points of the city (`Document::pin3d`), so they're styled, hovered and clicked as any
//! markup is. The app reads the input: a drag pans the map, the wheel (`EventKind::Wheel`) and the zoom buttons
//! zoom it toward the pointer, a click on an icon or a street sets a waypoint, and the route there along the
//! streets is worked out on their graph and drawn on the ground; a right-click clears it. The legend's buttons
//! hide and show the icons of a kind, and zoomed far out the small places' icons step aside.
//!
//! The city is laid out once from a seeded hash: towers rise toward the Glass Quarter's middle, houses scatter
//! over the hill with gardens between, warehouses line the harbor.

use ruin::view3d::{Camera, Color, Draw3d, LineCap, LineJoin, Stroke, Vec3, World};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// Where the camera looks from: its turn, its pitch, how wide it sees, and how near and far it may zoom.
const YAW: f32 = -16.0;
const PITCH: f32 = 56.0;
const FOV: f32 = 36.0;
const NEAREST: f32 = 24.0;
const FARTHEST: f32 = 125.0;
/// Where it starts.
const START: (Vec3, f32) = ([10.0, 0.0, -6.0], 92.0);
/// Where it starts in a window taller than it's wide, a phone's: far enough out for the city to fit across it, which
/// is as far as it zooms there.
const START_TALL: (Vec3, f32) = ([-7.0, 0.0, -4.0], 150.0);
/// Zoomed past these, the map shows fewer icons, or quieter names.
const FAR: f32 = 104.0;
const NEAR: f32 = 40.0;
/// Pixels a press moves before it's a drag rather than a click.
const SLOP: f32 = 4.0;
/// Meters a scene unit stands for, and how fast a car crosses town, in meters a minute.
const METERS: f32 = 12.0;
const CAR: f32 = 750.0;
/// Seconds the route takes to draw itself out.
const REVEAL: f32 = 0.6;

/// Where the player stands, and the way they face.
const PLAYER: [f32; 2] = [7.0, -10.0];

/// The districts: their names are the page's, pinned here.
const AREAS: [[f32; 2]; 5] = [[2.0, 3.2], [16.0, -14.0], [-19.0, -13.0], [-2.0, -16.0], [-22.0, 9.5]];
const AREA_NAMES: [&str; 5] = [
    "Old Harbor",
    "Glass Quarter",
    "Hillside",
    "Riverside Park",
    "Lighthouse Point",
];

/// A place on the map: its icon is `b-{index}` in the page; `kind` is its row in the legend.
struct Place {
    name: &'static str,
    at: [f32; 2],
    kind: usize,
}

const PLACES: [Place; 14] = [
    Place {
        name: "Harbor Loft",
        at: [12.9, -6.6],
        kind: 1,
    },
    Place {
        name: "Dell: Paper Trail",
        at: [14.0, -13.0],
        kind: 0,
    },
    Place {
        name: "Rosa: Millrace",
        at: [-5.5, -25.5],
        kind: 0,
    },
    Place {
        name: "A Cat Named Admiral",
        at: [-15.5, -14.0],
        kind: 0,
    },
    Place {
        name: "Gull Bay Ferry",
        at: [6.0, 7.2],
        kind: 4,
    },
    Place {
        name: "Kettle & Crab",
        at: [-5.8, -2.2],
        kind: 2,
    },
    Place {
        name: "Mill Café",
        at: [-0.5, -20.5],
        kind: 2,
    },
    Place {
        name: "Brine Street Market",
        at: [17.3, -2.2],
        kind: 2,
    },
    Place {
        name: "Topside Outfitters",
        at: [19.0, -19.0],
        kind: 2,
    },
    Place {
        name: "Hillside Garage",
        at: [-24.0, -7.5],
        kind: 3,
    },
    Place {
        name: "Quayside Fuel",
        at: [27.0, -6.5],
        kind: 3,
    },
    Place {
        name: "St. Brine Hospital",
        at: [-24.0, -20.0],
        kind: 3,
    },
    Place {
        name: "The Old Light",
        at: [-21.5, 15.0],
        kind: 5,
    },
    Place {
        name: "Hilltop Lookout",
        at: [-30.0, -25.0],
        kind: 5,
    },
];
/// The legend's rows.
const KINDS: usize = 6;

/// The land round the bay, as (x, z) seen from above: north is -z, the open sea +z.
const LAND: [[f32; 2]; 27] = [
    [-90.0, -90.0],
    [90.0, -90.0],
    [90.0, -2.0],
    [60.0, -1.0],
    [40.0, 1.0],
    [35.0, 3.0],
    [30.0, 4.5],
    [24.0, 4.0],
    [19.0, 2.0],
    [15.0, 0.5],
    [9.0, 0.0],
    [3.0, 0.0],
    [-3.0, 0.3],
    [-8.0, 1.5],
    [-12.0, 5.0],
    [-15.0, 9.0],
    [-17.5, 13.0],
    [-20.0, 16.5],
    [-22.5, 17.5],
    [-24.5, 16.0],
    [-25.5, 12.0],
    [-27.0, 7.0],
    [-30.0, 4.0],
    [-35.0, 2.5],
    [-45.0, 3.0],
    [-60.0, 6.0],
    [-90.0, 8.0],
];

/// The river Wend's middle, north to its mouth, and its width.
const RIVER: [[f32; 2]; 7] = [
    [-6.0, -31.0],
    [-4.5, -24.0],
    [-1.0, -18.0],
    [-2.5, -12.0],
    [-1.0, -7.0],
    [0.5, -3.0],
    [0.5, 1.0],
];
const RIVER_WIDTH: f32 = 2.6;

/// The park along the river: its lawns.
const PARK: [[f32; 2]; 4] = [[-7.0, -30.0], [3.0, -30.0], [3.0, -7.5], [-7.0, -7.5]];

/// The streets: avenues east and west (their z), the Glass Quarter's streets north and south (their x), the
/// hill's lanes (their x), the road down the point, the ferry pier, and how wide each kind is.
const AVENUES: [f32; 4] = [-22.0, -16.0, -10.0, -4.5];
const STREETS: [f32; 5] = [4.0, 10.0, 16.0, 22.0, 28.0];
const LANES: [f32; 3] = [-28.0, -20.0, -13.0];
const POINT_ROAD: [[f32; 2]; 4] = [[-12.0, -4.5], [-13.0, 1.5], [-16.5, 7.0], [-19.5, 11.2]];
const PIER: [[f32; 2]; 2] = [[6.0, -4.5], [6.0, 6.6]];
const AVENUE: f32 = 1.3;
const STREET: f32 = 1.0;
const LANE: f32 = 0.8;

fn color(hex: u32) -> Color {
    Color::from_hex(hex)
}

/// A number in [0, 1) that stays the same for the same arguments.
fn hash(a: i32, b: i32, salt: u32) -> f32 {
    let mut h =
        (a as u32).wrapping_mul(0x8da6_b343) ^ (b as u32).wrapping_mul(0xd816_3841) ^ salt.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 16_777_216.0
}

/// One of `tones`, picked by `roll` in [0, 1).
fn pick(tones: &[u32], roll: f32) -> Color {
    color(tones[((roll * tones.len() as f32) as usize).min(tones.len() - 1)])
}

/// One piece of a building: a block, its top narrowed by `taper`.
#[derive(Clone, Copy)]
struct Part {
    center: Vec3,
    size: Vec3,
    /// The way its width runs, on the ground.
    across: Vec3,
    taper: f32,
    color: Color,
}

struct Tree {
    at: Vec3,
    size: f32,
    color: Color,
}

/// The city as laid out: what's built, and the ground under it.
struct City {
    parts: Vec<Part>,
    trees: Vec<Tree>,
    /// The coast's line, closed, under the sea's level and at the land's.
    shallows: Vec<Vec3>,
    shore: Vec<Vec3>,
    land: Vec<Vec3>,
    river: Vec<Vec3>,
}

fn inside(poly: &[[f32; 2]], x: f32, z: f32) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > z) != (b[1] > z) && x < a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// How far (x, z) is from the line through `points`, and the nearest point on it.
fn nearest(points: &[[f32; 2]], x: f32, z: f32) -> (f32, [f32; 2]) {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            let p = [a[0] + dx * t, a[1] + dz * t];
            ((x - p[0]).hypot(z - p[1]), p)
        })
        .fold((f32::INFINITY, [x, z]), |m, d| if d.0 < m.0 { d } else { m })
}

fn distance(points: &[[f32; 2]], x: f32, z: f32) -> f32 {
    nearest(points, x, z).0
}

/// The closed outline `poly` moved out by `by` (in by a negative one), each corner along its corners' mitre.
fn offset(poly: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let n = poly.len();
    let area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let side = if area > 0.0 { -1.0 } else { 1.0 };
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dz).max(1e-6);
        [side * dz / l, -side * dx / l]
    };
    (0..n)
        .map(|i| {
            let (p, c, q) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
            let (m, k) = (normal(p, c), normal(c, q));
            let s = (1.0 + m[0] * k[0] + m[1] * k[1]).max(0.5);
            [c[0] + (m[0] + k[0]) / s * by, c[1] + (m[1] + k[1]) / s * by]
        })
        .collect()
}

/// A band `width` wide along the line through `points`: down its one side and back up the other. `widen` makes
/// it wider toward the end by that share.
fn band(points: &[[f32; 2]], width: f32, widen: f32) -> Vec<[f32; 2]> {
    let mut one = Vec::new();
    let mut other = Vec::new();
    for (i, p) in points.iter().enumerate() {
        let (a, b) = (points[i.saturating_sub(1)], points[(i + 1).min(points.len() - 1)]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dz).max(1e-6);
        let w = width / 2.0 * (1.0 + widen * i as f32 / (points.len() - 1) as f32);
        let n = [-dz / l * w, dx / l * w];
        one.push([p[0] - n[0], p[1] - n[1]]);
        other.push([p[0] + n[0], p[1] + n[1]]);
    }
    other.reverse();
    one.extend(other);
    one
}

/// `poly`'s points with its first again at the end, for a line round it.
fn closed(poly: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = poly.to_vec();
    out.extend(poly.first());
    out
}

fn at(points: &[[f32; 2]], y: f32) -> Vec<Vec3> {
    points.iter().map(|p| [p[0], y, p[1]]).collect()
}

/// Every street, as the line down its middle, and its width.
fn streets() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut out = Vec::new();
    for z in AVENUES {
        out.push((vec![[-36.0, z], [33.0, z]], AVENUE));
    }
    for x in STREETS {
        out.push((vec![[x, -28.0], [x, -4.5]], STREET));
    }
    for x in LANES {
        out.push((vec![[x, -28.0], [x, -4.5]], LANE));
    }
    out.push((POINT_ROAD.to_vec(), LANE));
    out
}

fn on_road(x: f32, z: f32, clear: f32) -> bool {
    streets()
        .iter()
        .any(|(line, width)| distance(line, x, z) < width / 2.0 + clear)
}

const EAST: Vec3 = [1.0, 0.0, 0.0];
const SOUTH: Vec3 = [0.0, 0.0, 1.0];

impl City {
    fn build() -> City {
        let land = LAND.to_vec();
        let coast = offset(&land, -1.2);
        let mut city = City {
            parts: Vec::new(),
            trees: Vec::new(),
            shallows: at(&closed(&land), -0.29),
            shore: at(&closed(&land), -0.01),
            land: at(&land, -0.02),
            river: at(&band(&RIVER, RIVER_WIDTH, 0.5), 0.01),
        };
        let free = |x: f32, z: f32, room: f32| {
            inside(&coast, x, z) && distance(&RIVER, x, z) > RIVER_WIDTH + room && !on_road(x, z, room)
        };
        city.glass_quarter(&free);
        city.harbor();
        city.hillside(&free);
        city.park(&free);
        city.point();
        city
    }

    fn add(&mut self, parts: &[(Vec3, Vec3, f32, Color)], across: Vec3) {
        for &(center, size, taper, color) in parts {
            self.parts.push(Part {
                center,
                size,
                across,
                taper,
                color,
            });
        }
    }

    /// Towers in the blocks between the streets, tallest toward the middle, some with a narrower crown.
    fn glass_quarter(&mut self, free: &dyn Fn(f32, f32, f32) -> bool) {
        let tones = [0xaab6c1, 0x9eabb7, 0xb5c0c9, 0x93a1ae, 0xa4b1bc];
        for (i, w) in STREETS.windows(2).enumerate() {
            for (j, n) in AVENUES.windows(2).enumerate() {
                let (cx, cz) = ((w[0] + w[1]) / 2.0, (n[0] + n[1]) / 2.0);
                let (i, j) = (i as i32, j as i32);
                let core = (-((cx - 14.0).hypot(cz + 13.0)) / 9.0).exp();
                // A whole block's tower, or four.
                let spots: Vec<(f32, f32, f32)> = if hash(i, j, 1) < 0.3 {
                    vec![(cx, cz, 3.6)]
                } else {
                    [(-1.2, -1.2), (1.2, -1.2), (-1.2, 1.2), (1.2, 1.2)]
                        .iter()
                        .map(|(dx, dz)| (cx + dx, cz + dz, 1.8))
                        .collect()
                };
                for (k, (x, z, side)) in spots.into_iter().enumerate() {
                    let k = k as i32;
                    if !free(x, z, side / 2.0 - 0.6) || hash(i * 7 + k, j, 2) < 0.12 {
                        continue;
                    }
                    let h = 1.5 + (2.0 + 14.0 * core) * (0.4 + 0.6 * hash(i * 7 + k, j, 3));
                    let c = pick(&tones, hash(i * 7 + k, j, 4));
                    let mut parts = vec![([x, h / 2.0, z], [side, h, side], 0.0, c)];
                    if h > 7.0 {
                        let top = h * 0.18;
                        parts.push(([x, h + top / 2.0, z], [side * 0.62, top, side * 0.62], 0.0, c));
                    }
                    self.add(&parts, EAST);
                }
            }
        }
    }

    /// Warehouses along the quay with low pitched roofs, and the piers.
    fn harbor(&mut self) {
        for (k, x) in [-9.0, -5.8, 4.5, 7.7, 10.9, 14.1, 17.3, 21.0, 25.0]
            .into_iter()
            .enumerate()
        {
            let k = k as i32;
            let wide = if x > 19.0 { 3.4 } else { 2.8 };
            let h = 1.1 + 0.6 * hash(k, 0, 5);
            let walls = pick(&[0xaeb4b8, 0xa3aab0, 0xb8bdc0], hash(k, 0, 6));
            let roof = pick(&[0x7b858d, 0x86909a, 0x737d86], hash(k, 0, 7));
            let z = -2.2 + if x > 19.0 { 0.0 } else { 0.4 };
            self.add(
                &[
                    ([x, h / 2.0, z], [wide, h, 2.4], 0.0, walls),
                    ([x, h + 0.35, z], [2.6, 0.7, wide + 0.2], 1.0, roof),
                ],
                SOUTH,
            );
        }
        for x in [-3.5, 6.0, 12.5] {
            self.add(&[([x, -0.08, 4.0], [1.1, 0.3, 7.6], 0.0, color(0x4b5660))], EAST);
        }
        // The ferry terminal at the end of the middle pier.
        self.add(
            &[
                ([6.0, 0.45, 7.2], [2.6, 0.8, 1.6], 0.0, color(0xc9d0d4)),
                ([6.0, 1.05, 7.2], [1.8, 0.4, 2.8], 1.0, color(0x5f8b96)),
            ],
            SOUTH,
        );
    }

    /// Houses over the hill, turned with their lanes, with gardens and trees between.
    fn hillside(&mut self, free: &dyn Fn(f32, f32, f32) -> bool) {
        let walls = [0xc3c9cd, 0xbac1c6, 0xcad0d3];
        let roofs = [0x8a949c, 0x7f8992, 0x939ca3, 0x86868c];
        for i in -17..=-3 {
            for j in -12..=0 {
                let x = i as f32 * 2.1 + (hash(i, j, 8) - 0.5) * 0.5;
                let z = j as f32 * 2.1 - 1.2 + (hash(i, j, 9) - 0.5) * 0.5;
                if x > -6.0 || z < -27.0 || !free(x, z, 0.35) {
                    continue;
                }
                let roll = hash(i, j, 10);
                if roll < 0.22 {
                    self.trees.push(Tree {
                        at: [x, 0.0, z],
                        size: 0.5 + 0.3 * hash(i, j, 11),
                        color: color(if roll < 0.11 { 0x2f5a3d } else { 0x356645 }),
                    });
                    continue;
                }
                let turn = if hash(i, j, 12) < 0.5 { 0.0 } else { 90f32 } + (hash(i, j, 13) - 0.5) * 16.0;
                let (s, c) = turn.to_radians().sin_cos();
                let (w, d, h) = (
                    1.1 + 0.4 * hash(i, j, 14),
                    0.9 + 0.3 * hash(i, j, 15),
                    0.7 + 0.5 * hash(i, j, 16),
                );
                let wall = pick(&walls, hash(i, j, 17));
                let roof = pick(&roofs, hash(i, j, 18));
                let rh = 0.55 + 0.25 * hash(i, j, 19);
                self.add(
                    &[
                        ([x, h / 2.0, z], [w, h, d], 0.0, wall),
                        ([x, h + rh / 2.0, z], [w + 0.2, rh, d + 0.2], 1.0, roof),
                    ],
                    [c, 0.0, s],
                );
            }
        }
    }

    /// Trees along both banks, a boathouse and the old mill.
    fn park(&mut self, free: &dyn Fn(f32, f32, f32) -> bool) {
        for i in -12..=6 {
            for j in -11..=-3 {
                let x = i as f32 * 0.9 + (hash(i, j, 20) - 0.5) * 0.7;
                let z = j as f32 * 2.0 + (hash(i, j, 21) - 0.5) * 1.2;
                if !(-6.5..2.8).contains(&x) || z > -8.0 || !free(x, z, -0.4) || hash(i, j, 22) < 0.35 {
                    continue;
                }
                self.trees.push(Tree {
                    at: [x, 0.0, z],
                    size: 0.55 + 0.4 * hash(i, j, 24),
                    color: pick(&[0x2f5a3d, 0x356645, 0x2a5237, 0x3b6c48], hash(i, j, 23)),
                });
            }
        }
        self.add(
            &[
                ([-5.5, 0.6, -25.5], [2.2, 1.2, 1.8], 0.0, color(0xbcc3c8)),
                ([-5.5, 1.5, -25.5], [2.4, 0.7, 2.0], 1.0, color(0x7f8992)),
                ([-4.7, 1.6, -25.5], [0.4, 2.0, 0.4], 0.0, color(0xa9b0b5)),
            ],
            EAST,
        );
    }

    /// The keeper's cottage and the lighthouse, and pines on the point.
    fn point(&mut self) {
        self.add(
            &[
                ([-19.2, 0.5, 12.6], [1.8, 1.0, 1.3], 0.0, color(0xc6ccd0)),
                ([-19.2, 1.3, 12.6], [2.0, 0.6, 1.5], 1.0, color(0x7f8992)),
            ],
            [0.8, 0.0, -0.6],
        );
        let (x, z) = (-21.5, 15.0);
        self.add(
            &[
                ([x, 2.1, z], [0.9, 4.2, 0.9], 0.3, color(0xd9dcde)),
                ([x, 4.5, z], [0.8, 0.6, 0.8], 0.0, color(0xf2d58a)),
                ([x, 5.0, z], [0.9, 0.4, 0.9], 1.0, color(0x9a4a44)),
            ],
            EAST,
        );
        for (k, (x, z)) in [(-23.0, 11.0), (-18.0, 10.5), (-24.5, 8.0), (-21.0, 9.0)]
            .into_iter()
            .enumerate()
        {
            self.trees.push(Tree {
                at: [x, 0.0, z],
                size: 0.45 + 0.2 * hash(k as i32, 4, 25),
                color: color(0x2f5a3d),
            });
        }
    }
}

/// The streets as a graph: the points where they meet or end, and the stretches between.
struct Roads {
    nodes: Vec<[f32; 2]>,
    edges: Vec<(usize, usize)>,
}

fn cross(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Roads {
    /// The graph of every street and the ferry pier, cut where they cross or one ends on another.
    fn build() -> Roads {
        let mut lines: Vec<Vec<[f32; 2]>> = streets().into_iter().map(|(l, _)| l).collect();
        lines.push(PIER.to_vec());
        let segments: Vec<([f32; 2], [f32; 2])> =
            lines.iter().flat_map(|l| l.windows(2).map(|w| (w[0], w[1]))).collect();
        let mut roads = Roads {
            nodes: Vec::new(),
            edges: Vec::new(),
        };
        for &(p, q) in &segments {
            let r = [q[0] - p[0], q[1] - p[1]];
            let mut cuts = vec![0.0, 1.0];
            for &(a, b) in &segments {
                let s = [b[0] - a[0], b[1] - a[1]];
                let d = cross(r, s);
                if d.abs() < 1e-9 {
                    continue;
                }
                let ap = [a[0] - p[0], a[1] - p[1]];
                let (t, u) = (cross(ap, s) / d, cross(ap, r) / d);
                let edge = -1e-4..=1.0 + 1e-4;
                if edge.contains(&t) && edge.contains(&u) {
                    cuts.push(t.clamp(0.0, 1.0));
                }
            }
            cuts.sort_by(f32::total_cmp);
            let mut last = None;
            for t in cuts {
                let k = roads.node([p[0] + r[0] * t, p[1] + r[1] * t]);
                if let Some(j) = last
                    && j != k
                {
                    roads.edges.push((j, k));
                }
                last = Some(k);
            }
        }
        roads
    }

    /// The node at `p`, added if there's none there.
    fn node(&mut self, p: [f32; 2]) -> usize {
        if let Some(k) = self.nodes.iter().position(|&n| gap(n, p) < 1e-3) {
            return k;
        }
        self.nodes.push(p);
        self.nodes.len() - 1
    }

    /// The nearest point on a street to `p`, and the stretch it's on.
    fn snap(&self, p: [f32; 2]) -> ([f32; 2], usize) {
        let mut best = (f32::INFINITY, p, 0);
        for (k, &(a, b)) in self.edges.iter().enumerate() {
            let (d, q) = nearest(&[self.nodes[a], self.nodes[b]], p[0], p[1]);
            if d < best.0 {
                best = (d, q, k);
            }
        }
        (best.1, best.2)
    }

    /// The shortest way along the streets from `from` to `to`, each first taken to its nearest street: its
    /// points, and its length.
    fn route(&self, from: [f32; 2], to: [f32; 2]) -> (Vec<[f32; 2]>, f32) {
        let ((a, ea), (b, eb)) = (self.snap(from), self.snap(to));
        if ea == eb {
            return (vec![a, b], gap(a, b));
        }
        // The two ends join the graph as nodes on their stretches.
        let n = self.nodes.len();
        let mut points = self.nodes.clone();
        points.extend([a, b]);
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); n + 2];
        let mut link = |i: usize, j: usize| {
            next[i].push(j);
            next[j].push(i);
        };
        for (k, &(i, j)) in self.edges.iter().enumerate() {
            if k == ea {
                link(n, i);
                link(n, j);
            } else if k == eb {
                link(n + 1, i);
                link(n + 1, j);
            } else {
                link(i, j);
            }
        }
        let mut far = vec![f32::INFINITY; n + 2];
        let mut back = vec![usize::MAX; n + 2];
        let mut done = vec![false; n + 2];
        far[n] = 0.0;
        while let Some(i) = (0..n + 2)
            .filter(|&i| !done[i] && far[i].is_finite())
            .min_by(|&i, &j| far[i].total_cmp(&far[j]))
        {
            done[i] = true;
            if i == n + 1 {
                break;
            }
            for &j in &next[i] {
                let d = far[i] + gap(points[i], points[j]);
                if d < far[j] {
                    far[j] = d;
                    back[j] = i;
                }
            }
        }
        if !far[n + 1].is_finite() {
            return (vec![a, b], gap(a, b));
        }
        let mut way = vec![points[n + 1]];
        let mut i = n + 1;
        while back[i] != usize::MAX {
            i = back[i];
            way.push(points[i]);
        }
        way.reverse();
        (way, far[n + 1])
    }
}

/// How far `units` of the map is, as a map says it.
fn spoken(units: f32) -> String {
    let m = units * METERS;
    if m < 1000.0 {
        format!("{} m", ((m / 10.0).round() * 10.0) as u32)
    } else {
        format!("{:.1} km", m / 1000.0)
    }
}

/// Where the waypoint is, what it's called, and the way there.
struct Waypoint {
    at: [f32; 2],
    place: Option<usize>,
    way: Vec<[f32; 2]>,
    length: f32,
    /// When it was set, for the route to draw itself out.
    since: f32,
}

/// Where the press that may become a drag went down, and where the map looked then.
struct Press {
    x: f32,
    y: f32,
    target: Vec3,
    moved: bool,
}

pub struct CityDemo {
    map: Option<NodeId>,
    areas: [Option<NodeId>; 5],
    blips: Vec<Option<NodeId>>,
    keys: [Option<NodeId>; KINDS],
    you: Option<NodeId>,
    flag: Option<NodeId>,
    panel: Option<NodeId>,
    readout: [Option<NodeId>; 3],
    zoom: [Option<NodeId>; 2],
    clear: Option<NodeId>,
    events: EventCursor,
    city: City,
    roads: Roads,
    shown: [bool; KINDS],
    waypoint: Option<Waypoint>,
    /// The camera, and what it eases toward.
    target: Vec3,
    distance: f32,
    goal: (Vec3, f32),
    press: Option<Press>,
    /// How far out it zooms.
    farthest: f32,
    /// Whether it has seen the window's shape, and started where that's best seen from.
    placed: bool,
    time: f32,
    last: f64,
}

impl CityDemo {
    pub fn new(doc: &mut Document) -> CityDemo {
        doc.set_event_log(true);
        let id = |doc: &Document, s: &str| doc.element_by_id(s);
        let demo = CityDemo {
            map: id(doc, "map"),
            areas: std::array::from_fn(|k| id(doc, &format!("area-{k}"))),
            blips: (0..PLACES.len()).map(|k| id(doc, &format!("b-{k}"))).collect(),
            keys: std::array::from_fn(|k| id(doc, &format!("k-{k}"))),
            you: id(doc, "you"),
            flag: id(doc, "flag"),
            panel: id(doc, "route"),
            readout: ["w-name", "w-far", "w-time"].map(|s| id(doc, s)),
            zoom: ["zoom-in", "zoom-out"].map(|s| id(doc, s)),
            clear: id(doc, "clear"),
            events: EventCursor::default(),
            city: City::build(),
            roads: Roads::build(),
            shown: [true; KINDS],
            waypoint: None,
            target: START.0,
            distance: START.1,
            goal: START,
            press: None,
            farthest: FARTHEST,
            placed: false,
            time: 0.0,
            last: 0.0,
        };
        // How far each place is by road, on its card, and how many of each kind the legend counts.
        for (k, place) in PLACES.iter().enumerate() {
            let (_, length) = demo.roads.route(PLAYER, place.at);
            if let Some(n) = id(doc, &format!("d-{k}")) {
                doc.set_text(n, &format!("{} by road", spoken(length)));
            }
        }
        for kind in 0..KINDS {
            let count = PLACES.iter().filter(|p| p.kind == kind).count();
            if let Some(n) = id(doc, &format!("n-{kind}")) {
                doc.set_text(n, &count.to_string());
            }
        }
        demo
    }

    fn camera(&self) -> Camera {
        Camera::orbit(self.target, YAW, PITCH, self.distance).fov_deg(FOV)
    }

    /// The point of the ground under page point (`x`, `y`).
    fn ground(&self, doc: &Document, x: f32, y: f32) -> Option<[f32; 2]> {
        let map = self.map?;
        let (px, py) = doc.point_in(map, x, y)?;
        let r = doc.element_rect(map)?;
        let cam = self.camera();
        let unit = |v: Vec3| {
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
            [v[0] / l, v[1] / l, v[2] / l]
        };
        let times = |a: Vec3, b: Vec3| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let f = unit([
            cam.target[0] - cam.eye[0],
            cam.target[1] - cam.eye[1],
            cam.target[2] - cam.eye[2],
        ]);
        let right = unit(times(f, cam.up));
        let up = times(right, f);
        let focal = r.h / 2.0 / (FOV.to_radians() / 2.0).tan();
        let (sx, sy) = ((px - r.w / 2.0) / focal, (r.h / 2.0 - py) / focal);
        let dir: Vec3 = std::array::from_fn(|i| f[i] + right[i] * sx + up[i] * sy);
        if dir[1] > -1e-4 {
            return None;
        }
        let t = -cam.eye[1] / dir[1];
        Some([cam.eye[0] + dir[0] * t, cam.eye[2] + dir[2] * t])
    }

    /// Zooms by `factor` (under 1 nearer) toward the ground under page point `at`, or the middle.
    fn zoom_by(&mut self, doc: &Document, factor: f32, at: Option<(f32, f32)>) {
        let (target, distance) = self.goal;
        let to = (distance * factor).clamp(NEAREST, self.farthest);
        let mut target = target;
        if let Some(g) = at.and_then(|(x, y)| self.ground(doc, x, y)) {
            let k = to / distance;
            target = [g[0] + (target[0] - g[0]) * k, 0.0, g[1] + (target[2] - g[1]) * k];
        }
        self.goal = (clamped(target), to);
    }

    fn set_waypoint(&mut self, doc: &mut Document, at: [f32; 2], place: Option<usize>) {
        let (way, length) = self.roads.route(PLAYER, at);
        let end = way.last().copied().unwrap_or(at);
        let name = match place {
            Some(k) => PLACES[k].name.to_string(),
            None => {
                let near = (0..AREAS.len())
                    .min_by(|&i, &j| gap(AREAS[i], end).total_cmp(&gap(AREAS[j], end)))
                    .unwrap_or(0);
                format!("Marked spot, {}", AREA_NAMES[near])
            }
        };
        let minutes = ((length * METERS / CAR).round() as u32).max(1);
        for (n, text) in self
            .readout
            .iter()
            .zip([name, spoken(length), format!("{minutes} min by car")])
        {
            if let Some(n) = *n {
                doc.set_text(n, &text);
            }
        }
        self.waypoint = Some(Waypoint {
            at: if place.is_some() { at } else { end },
            place,
            way,
            length,
            since: self.time,
        });
        self.mark(doc);
    }

    fn clear_waypoint(&mut self, doc: &mut Document) {
        self.waypoint = None;
        self.mark(doc);
    }

    /// Shows the waypoint, or that there's none, on the page.
    fn mark(&self, doc: &mut Document) {
        let on = self.waypoint.is_some();
        for n in [self.panel, self.flag].into_iter().flatten() {
            doc.set_class(n, "on", on);
        }
        let target = self.waypoint.as_ref().and_then(|w| w.place);
        for (k, n) in self.blips.iter().enumerate() {
            if let Some(n) = *n {
                doc.set_class(n, "target", target == Some(k));
            }
        }
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                EventKind::Press { x, y } if Some(e.node) == self.map => {
                    self.press = Some(Press {
                        x,
                        y,
                        target: self.goal.0,
                        moved: false,
                    });
                }
                EventKind::Drag { x, y } => {
                    let Some(p) = &mut self.press else { continue };
                    p.moved |= (x - p.x).hypot(y - p.y) > SLOP;
                    if p.moved {
                        // The ground follows the pointer: what's under it at the press stays under it.
                        let (from, to) = (p.target, (p.x, p.y));
                        let h = self.map.and_then(|m| doc.element_rect(m)).map_or(720.0, |r| r.h);
                        let per_px = 2.0 * self.distance * (FOV.to_radians() / 2.0).tan() / h;
                        let (dx, dy) = ((x - to.0) * per_px, (y - to.1) * per_px / PITCH.to_radians().sin());
                        let (s, c) = YAW.to_radians().sin_cos();
                        let moved = [from[0] - dx * c - dy * s, 0.0, from[2] + dx * s - dy * c];
                        self.goal.0 = clamped(moved);
                        self.target = self.goal.0;
                    }
                }
                EventKind::Release => {
                    if let Some(p) = self.press.take()
                        && !p.moved
                        && let Some(g) = self.ground(doc, p.x, p.y)
                    {
                        self.set_waypoint(doc, g, None);
                    }
                }
                EventKind::Wheel { x, y, dy, .. } => {
                    self.zoom_by(doc, (dy * 0.0015).exp(), Some((x, y)));
                }
                EventKind::ContextMenu { .. } => self.clear_waypoint(doc),
                EventKind::Activated => {
                    if let Some(k) = self.blips.iter().position(|n| *n == Some(e.node)) {
                        self.set_waypoint(doc, PLACES[k].at, Some(k));
                    } else if let Some(kind) = self.keys.iter().position(|n| *n == Some(e.node)) {
                        self.shown[kind] = !self.shown[kind];
                        doc.set_class(e.node, "off", !self.shown[kind]);
                        for (k, n) in self.blips.iter().enumerate() {
                            if let Some(n) = *n
                                && PLACES[k].kind == kind
                            {
                                doc.set_class(n, "hidden", !self.shown[kind]);
                            }
                        }
                    } else if Some(e.node) == self.zoom[0] {
                        self.zoom_by(doc, 0.72, None);
                    } else if Some(e.node) == self.zoom[1] {
                        self.zoom_by(doc, 1.0 / 0.72, None);
                    } else if Some(e.node) == self.clear {
                        self.clear_waypoint(doc);
                    }
                }
                _ => {}
            }
        }
    }

    /// The city as the map shows it at `time`.
    fn draw(&self, d: &mut Draw3d<'_>) {
        let city = &self.city;
        d.no_stroke().no_pick();
        // The ground, back to front: the sea, the shallows, the shore, the land, the park, the river, the streets.
        // The sea is the map's background; the shallows and the shore are bands along the coast, so the ground
        // is drawn about once over rather than a layer a band.
        let coast = |width: f32, c: u32| Stroke::world(width).color(color(c)).join(LineJoin::Round);
        d.no_fill().stroke(coast(5.0, 0x0f2436)).polyline(&city.shallows);
        d.no_stroke().fill(color(0x242f37)).polygon(&city.land);
        d.no_fill().stroke(coast(1.8, 0x3a4852)).polyline(&city.shore);
        d.no_stroke();
        d.fill(color(0x23392d)).polygon(&at(&PARK, 0.005));
        d.fill(color(0x0f2436)).polygon(&city.river);
        for (line, width) in streets() {
            let tone = if width >= AVENUE {
                0x46535e
            } else if width >= STREET {
                0x3c4853
            } else {
                0x35414b
            };
            d.fill(color(tone)).polygon(&at(&band(&line, width, 0.0), 0.02));
        }
        for p in &city.parts {
            d.fill(p.color)
                .block(p.center, p.size)
                .along(p.across, [0.0, 1.0, 0.0])
                .taper(p.taper);
        }
        for t in &city.trees {
            let [x, _, z] = t.at;
            d.fill(t.color).sphere([x, t.size, z], World(t.size));
        }
        self.route(d);
    }

    /// The route to the waypoint, drawn out from the player, and rings spreading round the waypoint.
    fn route(&self, d: &mut Draw3d<'_>) {
        let Some(w) = &self.waypoint else { return };
        let violet = Color::rgba(0.66, 0.42, 1.0, 1.0);
        let shown = ((self.time - w.since) / REVEAL).clamp(0.0, 1.0) * w.length;
        let mut points = vec![w.way[0]];
        let mut left = shown;
        for pair in w.way.windows(2) {
            let l = gap(pair[0], pair[1]);
            if l >= left {
                let k = if l > 0.0 { left / l } else { 0.0 };
                points.push([
                    pair[0][0] + (pair[1][0] - pair[0][0]) * k,
                    pair[0][1] + (pair[1][1] - pair[0][1]) * k,
                ]);
                break;
            }
            points.push(pair[1]);
            left -= l;
        }
        let line = at(&points, 0.06);
        let stroke = |width: f32, c: Color| {
            Stroke::world(width)
                .color(c)
                .cap(LineCap::Round)
                .join(LineJoin::Round)
                .hidden(0.45)
        };
        d.no_fill();
        d.stroke(stroke(1.2, Color::rgba(violet.r, violet.g, violet.b, 0.28)))
            .polyline(&line);
        d.stroke(stroke(0.45, violet)).polyline(&line);
        let spread = (self.time * 0.8).fract();
        d.stroke(Stroke::world(0.12).color(Color::rgba(violet.r, violet.g, violet.b, 1.0 - spread)))
            .ring([w.at[0], 0.05, w.at[1]], World(0.6 + 2.2 * spread));
        d.no_stroke();
    }
}

/// `target` kept over the city.
fn clamped(target: Vec3) -> Vec3 {
    [target[0].clamp(-40.0, 36.0), 0.0, target[2].clamp(-36.0, 20.0)]
}

impl crate::samples::App for CityDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(map) = self.map else { return };
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        self.time = time as f32;
        if !self.placed
            && let Some(r) = doc.element_rect(map)
        {
            self.placed = true;
            if r.h > r.w {
                self.goal = START_TALL;
                self.farthest = START_TALL.1;
                (self.target, self.distance) = START_TALL;
            }
        }
        self.input(doc);
        let k = 1.0 - (-dt * 6.0).exp();
        let (target, distance) = self.goal;
        for (v, to) in self.target.iter_mut().zip(target) {
            *v += (to - *v) * k;
        }
        self.distance += (distance - self.distance) * k;
        doc.set_class(map, "far", self.distance > FAR);
        doc.set_class(map, "near", self.distance < NEAR);
        doc.set_camera(map, self.camera());
        doc.draw3d(map, |d| {
            // The moon, high in the south west: the map's light.
            d.light([-0.4, 1.0, 0.5]);
            self.draw(d);
        });
        for (k, n) in self.areas.iter().enumerate() {
            if let Some(n) = *n {
                doc.pin3d(n, map, [AREAS[k][0], 0.0, AREAS[k][1]], (0.5, 0.5));
            }
        }
        for (k, n) in self.blips.iter().enumerate() {
            if let Some(n) = *n {
                let [x, z] = PLACES[k].at;
                doc.pin3d(n, map, [x, 0.4, z], (0.5, 0.5));
            }
        }
        if let Some(n) = self.you {
            doc.pin3d(n, map, [PLAYER[0], 0.1, PLAYER[1]], (0.5, 0.5));
        }
        if let (Some(n), Some(w)) = (self.flag, &self.waypoint) {
            doc.pin3d(n, map, [w.at[0], 0.1, w.at[1]], (0.5, 1.0));
        }
    }
}

//! The city map's 3D: the stage is a box of the page made a 3D view (`Document::set_camera`), and every frame this
//! app draws Saltmere into it (`Document::draw3d`). The sea, the land, the river and the streets are flat
//! polygons, recorded first so they lie under the rest. The buildings are blocks (`Draw3d::block`), the houses'
//! roofs blocks narrowed to a ridge (`Added::taper`), turned along their street (`Added::along`); trees, the
//! lighthouse, boats and cars are blocks, balls and rods. Opaque solids are drawn with depth, so they hide each
//! other right whatever order they're recorded in; the app still records them far to near, since a click picks
//! the last shape drawn under the pointer.
//!
//! The city is laid out once from a seeded hash: towers rise toward the Glass Quarter's middle, houses scatter
//! over the hill with gardens between, warehouses line the harbor. Boats circle the bay and cars run the avenues.
//! It turns slowly on its own until the pointer is on it. Drag to turn it; a click on a building, or a district in
//! the list, flies the camera there and tells its story. The district names are the page's, pinned to the scene
//! (`Document::pin3d`).

use sprig::view3d::{Camera, Color, Draw3d, Vec3, World};
use sprig::{Document, EventCursor, EventKind, NodeId, User};

/// Where the camera looks at the whole city from: its target, distance and pitch.
const WHOLE: (Vec3, f32, f32) = ([-3.0, 0.0, -6.0], 82.0, 44.0);

/// Degrees the view turns per pixel dragged, and a second on its own while it isn't held.
const DRAG_TURN: f32 = 0.35;
const DRIFT: f32 = 3.0;
/// Pixels a press moves before it's a drag rather than a click.
const SLOP: f32 = 4.0;
/// Scene units to meters, for the panel.
const METERS: f32 = 6.0;

struct District {
    name: &'static str,
    text: &'static str,
    /// Where the camera looks when it flies there, how far back it is, and where its label is pinned.
    center: Vec3,
    distance: f32,
    label: Vec3,
}

const DISTRICTS: [District; 5] = [
    District {
        name: "Old Harbor",
        text: "Brick warehouses and the fish market on piers older than the city. The ferries leave from here.",
        center: [4.0, 0.0, -1.0],
        distance: 30.0,
        label: [4.0, 3.0, -2.5],
    },
    District {
        name: "Glass Quarter",
        text: "The towers of the shipping lines and the bay's banks, tallest where the old customs house stood.",
        center: [15.0, 0.0, -13.0],
        distance: 40.0,
        label: [15.0, 12.0, -13.0],
    },
    District {
        name: "Hillside",
        text: "Whitewashed houses under red roofs, lanes too narrow for cars, and a garden behind every other door.",
        center: [-19.0, 0.0, -12.0],
        distance: 36.0,
        label: [-19.0, 3.5, -13.0],
    },
    District {
        name: "Riverside Park",
        text: "Oaks along both banks of the Wend, from the old mill down to the first bridge.",
        center: [-2.0, 0.0, -15.0],
        distance: 28.0,
        label: [-2.0, 3.5, -16.0],
    },
    District {
        name: "Lighthouse Point",
        text: "The spit that shelters the bay, its light turning since 1790, and the keeper's cottage beside it.",
        center: [-20.0, 0.0, 12.0],
        distance: 24.0,
        label: [-21.0, 6.5, 15.0],
    },
];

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

/// The streets: avenues east and west (their z), the Glass Quarter's streets north and south (their x), the
/// hill's lanes (their x), and how wide they are.
const AVENUES: [f32; 4] = [-22.0, -16.0, -10.0, -4.5];
const STREETS: [f32; 5] = [4.0, 10.0, 16.0, 22.0, 28.0];
const LANES: [f32; 3] = [-28.0, -20.0, -13.0];
const ROAD: f32 = 1.0;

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

/// One piece of a building: a block, its top narrowed by `taper`.
#[derive(Clone, Copy)]
struct Part {
    center: Vec3,
    size: Vec3,
    /// The way its width runs, on the ground.
    across: Vec3,
    taper: f32,
    color: Color,
    /// The building it's part of.
    owner: usize,
}

struct Building {
    district: usize,
    height: f32,
    residents: f32,
}

struct Tree {
    at: Vec3,
    height: f32,
    color: Color,
}

/// The city as laid out: what's built, and the ground under it.
struct City {
    parts: Vec<Part>,
    buildings: Vec<Building>,
    trees: Vec<Tree>,
    shallows: Vec<Vec3>,
    land: Vec<Vec3>,
    grass: Vec<Vec3>,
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

/// How far (x, z) is from the line through `points`.
fn distance(points: &[[f32; 2]], x: f32, z: f32) -> f32 {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            (x - a[0] - dx * t).hypot(z - a[1] - dz * t)
        })
        .fold(f32::INFINITY, f32::min)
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

/// The river's banks: down its east side and back up its west.
fn river_outline() -> Vec<[f32; 2]> {
    let half = RIVER_WIDTH / 2.0;
    let mut east = Vec::new();
    let mut west = Vec::new();
    for (i, p) in RIVER.iter().enumerate() {
        let (a, b) = (RIVER[i.saturating_sub(1)], RIVER[(i + 1).min(RIVER.len() - 1)]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dz);
        // Wider toward the mouth.
        let w = half * (1.0 + 0.5 * i as f32 / (RIVER.len() - 1) as f32);
        let n = [-dz / l * w, dx / l * w];
        east.push([p[0] - n[0], p[1] - n[1]]);
        west.push([p[0] + n[0], p[1] + n[1]]);
    }
    west.reverse();
    east.extend(west);
    east
}

fn at(points: &[[f32; 2]], y: f32) -> Vec<Vec3> {
    points.iter().map(|p| [p[0], y, p[1]]).collect()
}

fn on_road(x: f32, z: f32, clear: f32) -> bool {
    let near = |c: f32, v: f32| (v - c).abs() < ROAD / 2.0 + clear;
    AVENUES.iter().any(|&a| near(a, z))
        || (x > 1.0 && STREETS.iter().any(|&s| near(s, x)))
        || (x < -6.0 && LANES.iter().any(|&l| near(l, x)))
}

const EAST: Vec3 = [1.0, 0.0, 0.0];
const SOUTH: Vec3 = [0.0, 0.0, 1.0];

impl City {
    fn build() -> City {
        let land = LAND.to_vec();
        let coast = offset(&land, -1.2);
        let river = river_outline();
        let mut city = City {
            parts: Vec::new(),
            buildings: Vec::new(),
            trees: Vec::new(),
            shallows: at(&offset(&land, 2.5), -0.29),
            land: at(&land, -0.02),
            grass: at(&offset(&land, -0.9), 0.0),
            river: at(&river, 0.01),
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

    fn add(&mut self, district: usize, parts: &[(Vec3, Vec3, f32, Color)], across: Vec3, residents: f32) {
        let owner = self.buildings.len();
        let mut height: f32 = 0.0;
        for &(center, size, taper, color) in parts {
            height = height.max(center[1] + size[1] / 2.0);
            self.parts.push(Part {
                center,
                size,
                across,
                taper,
                color,
                owner,
            });
        }
        self.buildings.push(Building {
            district,
            height,
            residents,
        });
    }

    /// Towers in the blocks between the streets, tallest toward the middle, some with a narrower crown.
    fn glass_quarter(&mut self, free: &dyn Fn(f32, f32, f32) -> bool) {
        let glass = [0x8fb3c9, 0x7f9fb8, 0xa9c3cf, 0x6f8ea8, 0xc4d2d6, 0x9aa9b8].map(color);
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
                    let c = glass[(hash(i * 7 + k, j, 4) * glass.len() as f32) as usize];
                    let mut parts = vec![([x, h / 2.0, z], [side, h, side], 0.0, c)];
                    if h > 7.0 {
                        let top = h * 0.18;
                        parts.push(([x, h + top / 2.0, z], [side * 0.62, top, side * 0.62], 0.0, c));
                    }
                    self.add(1, &parts, EAST, side * side * h * 9.0);
                }
            }
        }
    }

    /// Warehouses along the quay with low pitched roofs, and the piers.
    fn harbor(&mut self) {
        let brick = [0xb5654a, 0xa8583f, 0xc27a52, 0x9c6b4f, 0xc9a074].map(color);
        let roofs = [0x5d4b45, 0x6a5a52, 0x4f5559].map(color);
        for (k, x) in [-9.0, -5.8, 4.5, 7.7, 10.9, 14.1, 17.3, 21.0, 25.0]
            .into_iter()
            .enumerate()
        {
            let k = k as i32;
            let wide = if x > 19.0 { 3.4 } else { 2.8 };
            let h = 1.1 + 0.6 * hash(k, 0, 5);
            let walls = brick[(hash(k, 0, 6) * brick.len() as f32) as usize];
            let roof = roofs[(hash(k, 0, 7) * roofs.len() as f32) as usize];
            let z = -2.2 + if x > 19.0 { 0.0 } else { 0.4 };
            self.add(
                0,
                &[
                    ([x, h / 2.0, z], [wide, h, 2.4], 0.0, walls),
                    ([x, h + 0.35, z], [2.6, 0.7, wide + 0.2], 1.0, roof),
                ],
                SOUTH,
                wide * 2.4 * h * 2.0,
            );
        }
        for x in [-3.5, 6.0, 12.5] {
            self.add(
                0,
                &[([x, -0.08, 4.0], [1.1, 0.3, 7.6], 0.0, color(0x8a7560))],
                EAST,
                0.0,
            );
        }
        // The ferry terminal at the end of the middle pier.
        self.add(
            0,
            &[
                ([6.0, 0.45, 7.2], [2.6, 0.8, 1.6], 0.0, color(0xe8e2d2)),
                ([6.0, 1.05, 7.2], [1.8, 0.4, 2.8], 1.0, color(0x3f7f8c)),
            ],
            SOUTH,
            0.0,
        );
    }

    /// Houses over the hill, turned with their lanes, with gardens and trees between.
    fn hillside(&mut self, free: &dyn Fn(f32, f32, f32) -> bool) {
        let walls = [0xf3efe4, 0xeee4cf, 0xf6f1ea, 0xe9dcc3, 0xf0e6d8].map(color);
        let roofs = [0xc2553a, 0xb3492f, 0xcf6a45, 0xa8442e, 0x9a5a3c].map(color);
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
                        height: 1.2 + hash(i, j, 11),
                        color: color(if roll < 0.11 { 0x4f8a3f } else { 0x5f9a45 }),
                    });
                    continue;
                }
                let turn = if hash(i, j, 12) < 0.5 { 0.0 } else { 90f32 } + (hash(i, j, 13) - 0.5) * 16.0;
                let (s, c) = turn.to_radians().sin_cos();
                let across = [c, 0.0, s];
                let (w, d, h) = (
                    1.1 + 0.4 * hash(i, j, 14),
                    0.9 + 0.3 * hash(i, j, 15),
                    0.7 + 0.5 * hash(i, j, 16),
                );
                let wall = walls[(hash(i, j, 17) * walls.len() as f32) as usize];
                let roof = roofs[(hash(i, j, 18) * roofs.len() as f32) as usize];
                let rh = 0.55 + 0.25 * hash(i, j, 19);
                self.add(
                    2,
                    &[
                        ([x, h / 2.0, z], [w, h, d], 0.0, wall),
                        ([x, h + rh / 2.0, z], [w + 0.2, rh, d + 0.2], 1.0, roof),
                    ],
                    across,
                    w * d * 3.0,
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
                let tone = [0x4c8a3c, 0x5c9a42, 0x6aa84a, 0x467f37][(hash(i, j, 23) * 4.0) as usize];
                self.trees.push(Tree {
                    at: [x, 0.0, z],
                    height: 1.3 + 1.1 * hash(i, j, 24),
                    color: color(tone),
                });
            }
        }
        self.add(
            3,
            &[
                ([-5.5, 0.6, -25.5], [2.2, 1.2, 1.8], 0.0, color(0xd8c7a3)),
                ([-5.5, 1.5, -25.5], [2.4, 0.7, 2.0], 1.0, color(0x6e5543)),
                ([-4.7, 1.6, -25.5], [0.4, 2.0, 0.4], 0.0, color(0xb9a586)),
            ],
            EAST,
            6.0,
        );
    }

    /// The keeper's cottage; the lighthouse itself is drawn each frame, with its light.
    fn point(&mut self) {
        self.add(
            4,
            &[
                ([-19.2, 0.5, 12.6], [1.8, 1.0, 1.3], 0.0, color(0xf2ede2)),
                ([-19.2, 1.3, 12.6], [2.0, 0.6, 1.5], 1.0, color(0x3d5f7a)),
            ],
            [0.8, 0.0, -0.6],
            2.0,
        );
        // The lighthouse, drawn each frame with its light, counts too.
        self.buildings.push(Building {
            district: 4,
            height: 5.0,
            residents: 0.0,
        });
        for (k, (x, z)) in [(-23.0, 11.0), (-18.0, 10.5), (-24.5, 8.0), (-21.0, 9.0)]
            .into_iter()
            .enumerate()
        {
            self.trees.push(Tree {
                at: [x, 0.0, z],
                height: 1.0 + 0.5 * hash(k as i32, 4, 25),
                color: color(0x5d8f48),
            });
        }
    }
}

/// Where the press that may become a drag went down, and the view then.
struct Press {
    x: f32,
    y: f32,
    yaw: f32,
    pitch: f32,
    moved: bool,
}

/// What's recorded each frame among the solids, sorted far to near.
enum Thing {
    Part(usize),
    Tree(usize),
}

pub struct CityDemo {
    stage: Option<NodeId>,
    pins: [Option<NodeId>; 5],
    places: [Option<NodeId>; 6],
    facts: [Option<NodeId>; 5],
    events: EventCursor,
    city: City,
    /// The district looked at, or none for the whole city.
    picked: Option<usize>,
    /// The camera, and what it eases toward.
    yaw: f32,
    pitch: f32,
    distance: f32,
    target: Vec3,
    goal: (Vec3, f32, f32),
    press: Option<Press>,
    last: f64,
}

impl CityDemo {
    pub fn new(doc: &mut Document) -> CityDemo {
        doc.set_event_log(true);
        let id = |doc: &Document, s: &str| doc.element_by_id(s);
        let whole = WHOLE;
        let mut demo = CityDemo {
            stage: id(doc, "stage"),
            pins: std::array::from_fn(|k| id(doc, &format!("pin-{k}"))),
            places: ["go-all", "go-0", "go-1", "go-2", "go-3", "go-4"].map(|s| id(doc, s)),
            facts: ["d-name", "d-text", "d-count", "d-tall", "d-people"].map(|s| id(doc, s)),
            events: EventCursor::default(),
            city: City::build(),
            picked: None,
            yaw: -20.0,
            pitch: whole.2,
            distance: whole.1,
            target: whole.0,
            goal: whole,
            press: None,
            last: 0.0,
        };
        demo.pick(doc, None);
        demo
    }

    fn pick(&mut self, doc: &mut Document, district: Option<usize>) {
        self.picked = district;
        self.goal = match district {
            Some(k) => (DISTRICTS[k].center, DISTRICTS[k].distance, 34.0),
            None => WHOLE,
        };
        for (k, n) in self.places.iter().enumerate() {
            if let Some(n) = *n {
                doc.set_class(n, "on", district.map_or(k == 0, |d| k == d + 1));
            }
        }
        for (k, n) in self.pins.iter().enumerate() {
            if let Some(n) = *n {
                doc.set_class(n, "on", district == Some(k));
            }
        }
        let of = |b: &&Building| district.is_none_or(|d| b.district == d);
        let all: Vec<&Building> = self
            .city
            .buildings
            .iter()
            .filter(of)
            // Not the piers.
            .filter(|b| b.height > 0.5)
            .collect();
        let tall = all.iter().map(|b| b.height).fold(0.0, f32::max) * METERS;
        // Rounded to tens, as a census would, once there are many.
        let people = all.iter().map(|b| b.residents).sum::<f32>().round() as u64;
        let people = if people > 1000 { (people + 5) / 10 * 10 } else { people };
        let (name, text) = match district {
            Some(k) => (DISTRICTS[k].name, DISTRICTS[k].text),
            None => (
                "Saltmere",
                "A harbor town that grew up the river and over the hill. Pick a district to fly there.",
            ),
        };
        let texts = [
            name.to_string(),
            text.to_string(),
            all.len().to_string(),
            format!("{tall:.0} m"),
            grouped(people),
        ];
        for (n, t) in self.facts.iter().zip(texts) {
            if let Some(n) = *n {
                doc.set_text(n, &t);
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
                EventKind::Press { x, y } if Some(e.node) == self.stage => {
                    self.press = Some(Press {
                        x,
                        y,
                        yaw: self.yaw,
                        pitch: self.pitch,
                        moved: false,
                    });
                }
                EventKind::Drag { x, y } => {
                    let Some(p) = &mut self.press else { continue };
                    p.moved |= (x - p.x).hypot(y - p.y) > SLOP;
                    if p.moved {
                        self.yaw = p.yaw - (x - p.x) * DRAG_TURN;
                        self.pitch = (p.pitch + (y - p.y) * DRAG_TURN).clamp(12.0, 80.0);
                        self.goal.2 = self.pitch;
                    }
                }
                EventKind::Release => {
                    if let Some(p) = self.press.take()
                        && !p.moved
                        && let Some(i) = self.stage.and_then(|s| doc.pick3d(s, p.x, p.y))
                    {
                        let district = self.city.buildings[i as usize - 1].district;
                        self.pick(doc, Some(district));
                    }
                }
                EventKind::Activated => {
                    if let Some(k) = self.places.iter().position(|n| *n == Some(e.node)) {
                        self.pick(doc, k.checked_sub(1));
                    }
                }
                _ => {}
            }
        }
    }

    fn camera(&self) -> Camera {
        Camera::orbit(self.target, self.yaw, self.pitch, self.distance).fov_deg(38.0)
    }

    /// The city as `eye` sees it at `time`, the building `hover` is part of brightened.
    fn draw(&self, d: &mut Draw3d<'_>, eye: Vec3, time: f32, hover: Option<usize>) {
        let city = &self.city;
        d.no_stroke().no_pick();
        // The ground, back to front: sea, shallows, sand, grass, the river and the streets.
        d.fill(color(0x3f7fa6)).polygon(&[
            [-150.0, -0.3, -150.0],
            [150.0, -0.3, -150.0],
            [150.0, -0.3, 150.0],
            [-150.0, -0.3, 150.0],
        ]);
        d.fill(color(0x5b9fbe)).polygon(&city.shallows);
        d.fill(color(0xe3d3a6)).polygon(&city.land);
        d.fill(color(0x9cbf72)).polygon(&city.grass);
        d.fill(color(0x4a8db3)).polygon(&city.river);
        d.fill(color(0x6b6f74));
        let (r, y) = (ROAD / 2.0, 0.02);
        for z in AVENUES {
            d.polygon(&[[-36.0, y, z - r], [33.0, y, z - r], [33.0, y, z + r], [-36.0, y, z + r]]);
        }
        for x in STREETS {
            d.polygon(&[[x - r, y, -28.0], [x + r, y, -28.0], [x + r, y, -4.5], [x - r, y, -4.5]]);
        }
        for x in LANES {
            d.polygon(&[[x - r, y, -28.0], [x + r, y, -28.0], [x + r, y, -4.5], [x - r, y, -4.5]]);
        }
        // Solids, far to near, so a click picks the nearest.
        let far = |p: Vec3| {
            let v = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
            v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
        };
        let mut things: Vec<(f32, Thing)> = city
            .parts
            .iter()
            .enumerate()
            .map(|(i, p)| (far(p.center), Thing::Part(i)))
            .collect();
        things.extend(city.trees.iter().enumerate().map(|(i, t)| (far(t.at), Thing::Tree(i))));
        things.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, thing) in things {
            match thing {
                Thing::Part(i) => {
                    let p = &city.parts[i];
                    let b = &city.buildings[p.owner];
                    let mut c = p.color;
                    if self.picked == Some(b.district) {
                        c = mix(c, color(0xffd27a), 0.28);
                    }
                    if hover == Some(p.owner) {
                        c = mix(c, Color::WHITE, 0.3);
                    }
                    d.pick(p.owner as u64 + 1)
                        .fill(c)
                        .block(p.center, p.size)
                        .along(p.across, [0.0, 1.0, 0.0])
                        .taper(p.taper);
                }
                Thing::Tree(i) => {
                    let t = &city.trees[i];
                    let [x, _, z] = t.at;
                    d.no_pick()
                        .fill(color(0x7a5a3e))
                        .capsule([x, 0.0, z], [x, t.height * 0.6, z], World(0.1));
                    d.fill(t.color).sphere([x, t.height, z], World(0.35 + t.height * 0.22));
                }
            }
        }
        d.no_pick();
        self.lighthouse(d, time);
        self.traffic(d, time);
    }

    /// The lighthouse on the point, banded red, and its beam sweeping the bay.
    fn lighthouse(&self, d: &mut Draw3d<'_>, time: f32) {
        let (x, z) = (-21.5, 15.0);
        d.fill(color(0xf4f1ea)).capsule([x, 0.0, z], [x, 4.2, z], World(0.5));
        for y in [1.0, 2.6] {
            d.fill(color(0xc8392b))
                .capsule([x, y, z], [x, y + 0.55, z], World(0.53));
        }
        d.fill(color(0x2f3a44)).capsule([x, 4.6, z], [x, 5.0, z], World(0.46));
        d.fill(color(0xffe08a)).sphere([x, 4.6, z], World(0.36));
        let turn = (time * 40.0) % 360.0;
        d.fill(Color::rgba(1.0, 0.92, 0.6, 0.22))
            .sector([x, 4.6, z], World(18.0), turn, 14.0);
    }

    /// Boats circling the bay, and cars on the avenues.
    fn traffic(&self, d: &mut Draw3d<'_>, time: f32) {
        for (k, (cx, cz, rx, rz, speed, hull)) in [
            (6.0, 13.0, 11.0, 5.0, 0.07, 0xf5f2ea),
            (2.0, 9.0, 6.0, 3.0, -0.11, 0xd8473a),
            (14.0, 10.0, 7.0, 3.5, 0.09, 0x2f4f6f),
        ]
        .into_iter()
        .enumerate()
        {
            let a = time * speed + k as f32 * 2.1;
            let (s, c) = a.sin_cos();
            let at = [cx + rx * c, -0.12, cz + rz * s];
            let ahead = [-rx * s * speed.signum(), 0.0, rz * c * speed.signum()];
            d.fill(color(hull))
                .block(at, [1.8, 0.4, 0.7])
                .along(ahead, [0.0, 1.0, 0.0]);
            let cabin = [at[0] - ahead[0] * 0.04, 0.3, at[2] - ahead[2] * 0.04];
            d.fill(color(0xf1eee6))
                .block(cabin, [0.7, 0.4, 0.5])
                .along(ahead, [0.0, 1.0, 0.0]);
        }
        let cars = [0xd84a3a, 0xf2c14e, 0x3b6ea8, 0xeeeeee, 0x2e3440, 0x5aa06b].map(color);
        for k in 0..12 {
            let road = AVENUES[k % AVENUES.len()];
            let east = k % 2 == 0;
            let lane = if east { 0.28 } else { -0.28 };
            let speed = 2.2 + hash(k as i32, 0, 30) * 1.5;
            let span = 66.0;
            let run = (time * speed + hash(k as i32, 1, 31) * span) % span;
            let x = if east { -34.0 + run } else { 32.0 - run };
            // Over the bridge, a little higher.
            let y = if distance(&RIVER, x, road) < RIVER_WIDTH {
                0.3
            } else {
                0.2
            };
            d.fill(cars[k % cars.len()])
                .block([x, y, road + lane], [0.7, 0.3, 0.35]);
        }
        // The bridges' decks where the avenues cross the river.
        d.fill(color(0x8d8f94));
        for z in AVENUES {
            let x = (0..400)
                .map(|i| -8.0 + i as f32 * 0.02)
                .min_by(|a, b| distance(&RIVER, *a, z).total_cmp(&distance(&RIVER, *b, z)))
                .unwrap_or(0.0);
            d.block([x, 0.08, z], [RIVER_WIDTH * 2.2, 0.16, ROAD + 0.3]);
        }
    }
}

/// `a` mixed with `share` of `b`.
fn mix(a: Color, b: Color, share: f32) -> Color {
    let m = |x: f32, y: f32| x + (y - x) * share;
    Color::rgba(m(a.r, b.r), m(a.g, b.g), m(a.b, b.b), a.a)
}

/// `n` with commas between its thousands.
fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl crate::samples::App for CityDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(stage) = self.stage else { return };
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        self.input(doc);
        // It turns on its own until it's held or the pointer rests on it.
        if self.press.is_none() && doc.hovered(User::FIRST) != Some(stage) {
            self.yaw += DRIFT * dt;
        }
        let k = 1.0 - (-dt * 2.5).exp();
        let (target, distance, pitch) = self.goal;
        for (v, to) in self.target.iter_mut().zip(target) {
            *v += (to - *v) * k;
        }
        self.distance += (distance - self.distance) * k;
        if self.press.is_none() {
            self.pitch += (pitch - self.pitch) * k;
        }
        let cam = self.camera();
        doc.set_camera(stage, cam);
        let hover = doc
            .pointer(User::FIRST)
            .and_then(|p| doc.pick3d(stage, p.x, p.y))
            .map(|i| i as usize - 1);
        let t = time as f32;
        doc.draw3d(stage, |d| {
            // The sun, high in the south west.
            d.light([-0.45, 1.0, 0.55]);
            self.draw(d, cam.eye, t, hover);
        });
        for (k, pin) in self.pins.iter().enumerate() {
            if let Some(pin) = *pin {
                doc.pin3d(pin, stage, DISTRICTS[k].label, (0.5, 1.0));
            }
        }
    }
}

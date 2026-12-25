//! The island's ground: a coast drawn by hand and roughened by noise, mountains along two ridges, a river from a lake
//! down to the bay, flat ground where the city and the towns are, and what each region adds ([`super::regions`]). A scene unit is ten meters, x runs east and z
//! south, and the sea is at height 0.

use std::sync::LazyLock;

use super::plan::RING;
use super::regions::{CINDER, FJORD, channel, cinder, climate, mesas};

/// A point seen from above: x and z.
pub type P = [f32; 2];

/// Half the side of the square of sea the island is in.
pub const HALF: f32 = 640.0;

/// The coast before it's roughened, clockwise from the northwest. Skald Fjord is cut into the north, Gull Bay into the
/// east side between two heads, and the marsh pushes out to sea in the south.
const COAST: [P; 72] = [
    [-452.0, -190.0],
    [-425.0, -262.0],
    [-352.0, -318.0],
    [-268.0, -340.0],
    [-196.0, -312.0],
    [-176.0, -300.0],
    [-166.0, -266.0],
    [-158.0, -228.0],
    [-147.0, -204.0],
    [-136.0, -228.0],
    [-136.0, -266.0],
    [-130.0, -302.0],
    [-112.0, -330.0],
    [-70.0, -362.0],
    [10.0, -372.0],
    [78.0, -340.0],
    [120.0, -292.0],
    [176.0, -300.0],
    [246.0, -326.0],
    [318.0, -296.0],
    [352.0, -238.0],
    [420.0, -204.0],
    [462.0, -146.0],
    [452.0, -74.0],
    [410.0, -34.0],
    [386.0, 6.0],
    [352.0, 26.0],
    [318.0, 14.0],
    [286.0, -14.0],
    [246.0, -20.0],
    [208.0, -6.0],
    [180.0, 22.0],
    [170.0, 58.0],
    [184.0, 94.0],
    [218.0, 116.0],
    [262.0, 122.0],
    [304.0, 116.0],
    [344.0, 122.0],
    [366.0, 156.0],
    [350.0, 204.0],
    [300.0, 236.0],
    [238.0, 244.0],
    [186.0, 274.0],
    [140.0, 306.0],
    [92.0, 312.0],
    [66.0, 342.0],
    [50.0, 390.0],
    [30.0, 424.0],
    [12.0, 414.0],
    [16.0, 372.0],
    [2.0, 334.0],
    [-40.0, 312.0],
    [-62.0, 340.0],
    [-92.0, 380.0],
    [-140.0, 404.0],
    [-196.0, 400.0],
    [-240.0, 372.0],
    [-264.0, 328.0],
    [-286.0, 286.0],
    [-300.0, 232.0],
    [-352.0, 206.0],
    [-404.0, 176.0],
    [-424.0, 122.0],
    [-396.0, 78.0],
    [-352.0, 58.0],
    [-350.0, 26.0],
    [-392.0, 8.0],
    [-438.0, -14.0],
    [-452.0, -58.0],
    [-430.0, -96.0],
    [-440.0, -134.0],
    [-466.0, -160.0],
];

/// Islets off it: where, and how far across.
const ISLETS: [([f32; 2], f32); 10] = [
    ([452.0, 60.0], 26.0),
    ([478.0, 96.0], 12.0),
    // The western isle, Cinder Isle, and the keys.
    ([-546.0, 74.0], 46.0),
    ([-534.0, 120.0], 30.0),
    (CINDER.0, 30.0),
    ([404.0, 240.0], 21.0),
    ([456.0, 288.0], 25.0),
    ([508.0, 334.0], 18.0),
    ([558.0, 384.0], 25.0),
    ([-330.0, 330.0], 18.0),
];

/// The mountains' ridges: their points, how high they stand and how far they reach.
const RIDGES: [(&[P], f32, f32); 4] = [
    (
        &[
            [-360.0, -232.0],
            [-300.0, -196.0],
            [-262.0, -140.0],
            [-214.0, -104.0],
            [-196.0, -40.0],
        ],
        80.0,
        88.0,
    ),
    (&[[-262.0, -140.0], [-190.0, -170.0], [-126.0, -196.0]], 44.0, 66.0),
    (&[[-250.0, 96.0], [-190.0, 128.0], [-120.0, 126.0]], 30.0, 62.0),
    (&[[250.0, -210.0], [318.0, -176.0], [372.0, -120.0]], 24.0, 56.0),
];

/// The river Wend, from the lake to the bay, and what runs into the lake from the mountains; and half its width.
pub const RIVER: [P; 12] = [
    [-168.0, -18.0],
    [-140.0, 4.0],
    [-104.0, 8.0],
    [-70.0, 18.0],
    [-30.0, 44.0],
    [10.0, 48.0],
    [48.0, 74.0],
    [88.0, 78.0],
    [122.0, 62.0],
    [152.0, 66.0],
    [182.0, 64.0],
    [206.0, 62.0],
];
pub const RIVER_HALF: f32 = 2.6;

/// The lake, Hallow Water: its middle and how far it reaches each way.
pub const LAKE: (P, P) = ([-92.0, 12.0], [40.0, 19.0]);

/// Ground made level: where, how far it reaches, and how high it's kept.
pub const LEVEL: [(P, f32, f32); 14] = [
    ([170.0, -40.0], 96.0, 1.6),
    ([110.0, 40.0], 90.0, 1.7),
    ([246.0, 152.0], 36.0, 1.5),
    ([300.0, 194.0], 34.0, 1.4),
    ([406.0, -98.0], 44.0, 2.8),
    ([-104.0, -246.0], 17.0, 10.0),
    ([-544.0, 84.0], 22.0, 2.4),
    ([278.0, -44.0], 56.0, 1.5),
    ([40.0, -300.0], 34.0, 2.6),
    ([-390.0, 118.0], 30.0, 2.2),
    ([-60.0, 270.0], 34.0, 1.8),
    ([-120.0, 58.0], 20.0, 5.2),
    ([328.0, -236.0], 26.0, 3.0),
    ([-240.0, 250.0], 26.0, 2.2),
];

/// A number in [0, 1) that stays the same for the same arguments.
pub fn hash(a: i32, b: i32, salt: u32) -> f32 {
    let mut h =
        (a as u32).wrapping_mul(0x8da6_b343) ^ (b as u32).wrapping_mul(0xd816_3841) ^ salt.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    h = h.wrapping_mul(0x27d4_eb2d);
    h ^= h >> 13;
    (h & 0xff_ffff) as f32 / 16_777_216.0
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 up to `a`, 1 from `b`, eased between.
pub fn step(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ways to go, all round.
static WAYS: LazyLock<[P; 256]> = LazyLock::new(|| {
    std::array::from_fn(|k| {
        let (s, c) = (k as f32 / 256.0 * std::f32::consts::TAU).sin_cos();
        [c, s]
    })
});

/// Smooth noise between -1 and 1, its lumps about a unit across.
pub fn noise(x: f32, z: f32, salt: u32) -> f32 {
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (x - i, z - j);
    let e = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (eu, ev) = (e(u), e(v));
    let (i, j) = (i as i32, j as i32);
    // Slopes at the corners, as Perlin's.
    let g = |di: i32, dj: i32| {
        let [a, b] = WAYS[(hash(i + di, j + dj, salt) * 256.0) as usize];
        a * (u - di as f32) + b * (v - dj as f32)
    };
    lerp(lerp(g(0, 0), g(1, 0), eu), lerp(g(0, 1), g(1, 1), eu), ev) * 1.5
}

/// Noise over noise half its size, `octaves` of it.
pub fn fbm(x: f32, z: f32, octaves: u32, salt: u32) -> f32 {
    let (mut sum, mut amp, mut f) = (0.0, 0.5, 1.0);
    for o in 0..octaves {
        sum += amp * noise(x * f, z * f, salt + o);
        amp *= 0.5;
        f *= 2.03;
    }
    sum
}

pub fn dist(a: P, b: P) -> f32 {
    let (x, z) = (a[0] - b[0], a[1] - b[1]);
    (x * x + z * z).sqrt()
}

/// How far `p` is from segment `ab`, and how far along it the nearest point is, from 0 to 1.
pub fn to_segment(p: P, a: P, b: P) -> (f32, f32) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (dist(p, [a[0] + dx * t, a[1] + dz * t]), t)
}

/// How far `p` is from the line through `points`, and how far along it the nearest point is, in its points.
pub fn to_line(p: P, points: &[P]) -> (f32, f32) {
    // The squares of the distances, whose order is theirs.
    let mut best = (f32::INFINITY, 0.0);
    for (i, w) in points.windows(2).enumerate() {
        let (a, d) = (w[0], [w[1][0] - w[0][0], w[1][1] - w[0][1]]);
        let from = [p[0] - a[0], p[1] - a[1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
        let t = ((from[0] * d[0] + from[1] * d[1]) / l2).clamp(0.0, 1.0);
        let off = [from[0] - d[0] * t, from[1] - d[1] * t];
        let far = off[0] * off[0] + off[1] * off[1];
        if far < best.0 {
            best = (far, i as f32 + t);
        }
    }
    (best.0.sqrt(), best.1)
}

/// A smooth curve through `points`, `n` steps from each to the next.
pub fn curve(points: &[P], n: usize, closed: bool) -> Vec<P> {
    let len = points.len() as i32;
    let at = |i: i32| {
        if closed {
            points[i.rem_euclid(len) as usize]
        } else {
            points[i.clamp(0, len - 1) as usize]
        }
    };
    let spans = if closed { len } else { len - 1 };
    let mut out = Vec::with_capacity(spans as usize * n + 1);
    for i in 0..spans {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push([0, 1].map(|j| {
                0.5 * (2.0 * b[j]
                    + (c[j] - a[j]) * t
                    + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t
                    + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)
            }));
        }
    }
    if !closed {
        out.push(at(len - 1));
    }
    out
}

/// Whether `p` is inside `poly`.
pub fn inside(poly: &[P], p: P) -> bool {
    let mut odd = false;
    let mut b = poly[poly.len() - 1];
    for &a in poly {
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
        b = a;
    }
    odd
}

/// Values at the corners of a grid over the island's square.
pub struct Grid {
    n: usize,
    cell: f32,
    data: Vec<f32>,
}

impl Grid {
    fn new(cell: f32, f: impl Fn(P) -> f32) -> Grid {
        let n = (2.0 * HALF / cell) as usize + 1;
        let at = |i: usize| i as f32 * cell - HALF;
        let data = (0..n * n).map(|k| f([at(k % n), at(k / n)])).collect();
        Grid { n, cell, data }
    }

    fn corner(&self, i: i32, j: i32) -> f32 {
        let n = self.n as i32 - 1;
        self.data[j.clamp(0, n) as usize * self.n + i.clamp(0, n) as usize]
    }

    /// Between its corners in straight lines.
    fn linear(&self, p: P) -> f32 {
        let (x, z) = ((p[0] + HALF) / self.cell, (p[1] + HALF) / self.cell);
        let (i, j) = (x.floor(), z.floor());
        let (u, v) = (x - i, z - j);
        let c = |di, dj| self.corner(i as i32 + di, j as i32 + dj);
        lerp(lerp(c(0, 0), c(1, 0), u), lerp(c(0, 1), c(1, 1), u), v)
    }

    /// Between its corners in smooth curves.
    fn smooth(&self, p: P) -> f32 {
        let (x, z) = ((p[0] + HALF) / self.cell, (p[1] + HALF) / self.cell);
        let (i, j) = (x.floor(), z.floor());
        let w = |t: f32| {
            let (t2, t3) = (t * t, t * t * t);
            [
                0.5 * (-t3 + 2.0 * t2 - t),
                0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
                0.5 * (-3.0 * t3 + 4.0 * t2 + t),
                0.5 * (t3 - t2),
            ]
        };
        let (wx, wz) = (w(x - i), w(z - j));
        let mut sum = 0.0;
        for (b, kz) in wz.into_iter().enumerate() {
            for (a, kx) in wx.into_iter().enumerate() {
                sum += kz * kx * self.corner(i as i32 + a as i32 - 1, j as i32 + b as i32 - 1);
            }
        }
        sum
    }
}

/// The island's ground.
pub struct Land {
    /// How far inland each point is (out to sea, less than 0).
    shore: Grid,
    height: Grid,
    /// The river's curve and the water's height at each of its points.
    pub river: Vec<P>,
    pub river_height: Vec<f32>,
}

/// How high the lake stands.
pub const LAKE_HEIGHT: f32 = 4.6;

/// How far outside the lake's edge `p` is: less than 0 on it.
pub fn to_lake(p: P) -> f32 {
    let (c, r) = LAKE;
    let (x, z) = ((p[0] - c[0]) / r[0], (p[1] - c[1]) / r[1]);
    let wave = 0.16 * fbm(p[0] / 26.0, p[1] / 26.0, 3, 71);
    (x.hypot(z) - 1.0 + wave) * r[0].min(r[1])
}

impl Land {
    pub fn new() -> Land {
        let mut coast = curve(&COAST, 4, true);
        coast.push(coast[0]);
        let mut ring = curve(&RING, 4, true);
        ring.push(ring[0]);
        let smooth = Grid::new(5.0, |p| {
            let d = to_line(p, &coast).0;
            let mut d = if inside(&coast, p) { d } else { -d };
            for (c, r) in ISLETS {
                d = d.max(r - dist(p, c));
            }
            d
        });
        // Roughened: bays and points, then coves, less so along the bay the city's built round.
        let shore = Grid::new(2.5, |p| {
            let d = smooth.linear(p);
            let calm = step(70.0, 170.0, dist(p, [236.0, 50.0]));
            let at = climate(p);
            // The keys are low and round, and the fjord's sides are straight.
            let fjord = step(16.0, 60.0, to_segment(p, FJORD[0], FJORD[1]).0);
            let calm = calm * (1.0 - 0.8 * at.warm) * (1.0 - 0.6 * at.ash) * lerp(0.1, 1.0, fjord);
            let rough = lerp(0.3, 1.0, calm);
            let d =
                d + (fbm(p[0] / 74.0, p[1] / 74.0, 4, 11) * 26.0 + fbm(p[0] / 17.0, p[1] / 17.0, 3, 23) * 7.0) * rough;
            // Channels wind through the marsh, clear of the highway and the towns.
            let wet = step(0.3, 0.6, at.fen);
            if wet == 0.0 || d < 0.0 {
                return d;
            }
            let dry = LEVEL
                .iter()
                .map(|l| dist(p, l.0) - l.1)
                .fold(to_line(p, &ring).0, f32::min);
            lerp(d, d.min(channel(p)), wet * step(5.0, 16.0, dry))
        });
        let river = curve(&RIVER, 8, false);
        let n = river.len() - 1;
        // Down from the hills to the lake, across it, and on down to the sea.
        let river_height: Vec<f32> = (0..=n)
            .map(|k| {
                let t = k as f32 / 8.0;
                if t < 1.2 {
                    lerp(13.0, LAKE_HEIGHT, step(0.0, 1.2, t))
                } else if t < 3.0 {
                    LAKE_HEIGHT
                } else {
                    lerp(LAKE_HEIGHT, 0.0, ((t - 3.0) / 5.6).clamp(0.0, 1.0).powf(0.8))
                }
            })
            .collect();
        let height = Grid::new(2.5, |p| ground(p, shore.linear(p), &river, &river_height, &ring));
        Land {
            shore,
            height,
            river,
            river_height,
        }
    }

    /// How far inland `p` is, as the crow flies to the shore: less than 0 at sea.
    pub fn shore(&self, p: P) -> f32 {
        self.shore.linear(p)
    }

    /// The ground's height at `p`, the seabed's at sea.
    pub fn height(&self, p: P) -> f32 {
        let h = self.height.smooth(p);
        if h > 6.0 {
            // Crags finer than the grid keeps.
            h + fbm(p[0] / 7.3, p[1] / 7.3, 3, 91) * (h - 6.0).min(16.0) * 0.09
        } else {
            h
        }
    }
}

/// The ground's height at `p`, `d` inland.
fn ground(p: P, d: f32, river: &[P], river_height: &[f32], ring: &[P]) -> f32 {
    let [x, z] = p;
    let at = climate(p);
    if d <= 0.0 {
        // A shelf, then the deep.
        let far = [lerp(26.0, 8.0, at.warm), lerp(120.0, 70.0, at.warm)];
        let shelf = (0.05 * -d + 9.0 * step(far[0], far[1], -d)) * (1.0 - 0.3 * at.warm);
        // Deep by the edge of the map, as the sea beyond it is.
        let shelf = lerp(shelf, 20.0, step(566.0, HALF - 4.0, x.abs().max(z.abs())));
        return -shelf * (1.0 + 0.3 * noise(x / 40.0, z / 40.0, 5)) - 0.02;
    }
    // Cliffs on the weather side, west and north; beaches on the others.
    let weather = step(-60.0, -300.0, x + z * 0.35);
    let cliff = (weather + 0.5 * noise(x / 70.0, z / 70.0, 7)).clamp(0.0, 1.0);
    let mut h = 0.03 * d.min(6.0) + 1.5 * (1.0 - (-d / 28.0).exp()) + cliff * 5.0 * (1.0 - (-d / 2.6).exp());
    let inland = step(8.0, 70.0, d);
    h += inland * (2.6 + 6.0 * fbm(x / 96.0, z / 96.0, 4, 31));
    let mut peak = 0f32;
    let warp = 18.0 * fbm(x / 50.0, z / 50.0, 3, 43);
    for (ridge, high, reach) in RIDGES {
        let (far, _) = to_line(p, ridge);
        let t = (1.0 - (far + warp).max(0.0) / reach).clamp(0.0, 1.0);
        peak = peak.max(high * t * t * (3.0 - 2.0 * t));
    }
    // Spurs and gullies.
    let (mut spurs, mut amp, mut f) = (0.0, 0.5, 1.0);
    for o in 0..if peak > 0.0 { 5 } else { 0 } {
        spurs += amp * (1.0 - 1.9 * noise(x / 58.0 * f, z / 58.0 * f, 51 + o).abs());
        amp *= 0.42;
        f *= 2.1;
    }
    h += peak * (0.42 + 0.62 * spurs) * step(0.0, 40.0, d);
    // The fjord's walls.
    let fjord = 1.0 - step(14.0, 52.0, to_segment(p, FJORD[0], FJORD[1]).0);
    h += fjord * 9.0 * (1.0 - (-d / 3.0).exp());
    if at.dry > 0.0 {
        let clear = step(8.0, 20.0, to_line(p, ring).0);
        h = lerp(h, 2.4 + 0.25 * h + mesas(p) * step(8.0, 26.0, d) * clear, at.dry);
    }
    h = lerp(h, 0.5 * h, at.warm);
    h = lerp(h, 0.42, at.fen);
    if at.ash > 0.0 {
        h = lerp(h, 0.4 + cinder(p) * step(0.0, 5.0, d), at.ash);
    }
    let h = h.max(0.05);
    // Level ground for towns.
    let mut level = (0f32, 0f32);
    for (c, r, high) in LEVEL {
        let w = 1.0 - step(r * 0.75, r * 1.5, dist(p, c));
        level = (level.0 + w * high, level.1 + w);
    }
    let w = level.1.min(1.0);
    let mut h = if w > 0.0 {
        let kept = level.0 / level.1 * (1.0 - (-d / 9.0).exp());
        lerp(h, kept + 0.12 * h.min(12.0), w)
    } else {
        h
    };
    // The river's valley and the lake's shore, their beds under the water.
    let (far, along) = to_line(p, river);
    let i = (along as usize).min(river.len() - 2);
    let water = lerp(river_height[i], river_height[i + 1], along - i as f32);
    if far < 60.0 {
        let bank = step(RIVER_HALF * 0.8, RIVER_HALF + 1.2, far) * 0.5;
        let valley = water - 0.3 + bank + 0.012 * (far - RIVER_HALF).max(0.0).powf(2.2);
        h = h.min(valley);
        h = lerp(water - 0.3 + bank, h, step(1.0, 14.0, far));
    }
    let lake = to_lake(p);
    if lake < 30.0 {
        let bed = LAKE_HEIGHT + if lake < 0.0 { lake * 0.2 } else { lake * 0.12 };
        h = lerp(bed, h, step(4.0, 26.0, lake));
    }
    h
}

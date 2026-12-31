//! The island's landmarks: its big bridges, and what stands out of its country, such as lighthouses, wind turbines and
//! the port's cranes. All of it is made of one thing, a straight beam between two points.

use std::collections::HashMap;

use ruin::view3d::Vec3;

use super::land::{Land, P, dist, hash, lerp, to_line};
use super::plan::{BRIDGES, Style};
use super::regions::{RUNWAY, climate};
use super::roads::{Class, Roads, Span};
use super::town::SQUARE;

/// A straight piece from one point to another.
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub ends: [Vec3; 2],
    /// Which way its width goes, and its width and depth.
    pub side: Vec3,
    pub size: P,
    pub color: u32,
    /// Whether it's too thin to draw from far off.
    pub fine: bool,
}

/// The beams in each square of [`SQUARE`] units, by their middles.
pub type Marks = HashMap<(i32, i32), Vec<Beam>>;

const RED: u32 = 0xcf4a2f;
const WHITE: u32 = 0xf0eee6;
const STONE: u32 = 0xcfc8b8;
const STEEL: u32 = 0x8b949a;

#[derive(Default)]
struct Kit {
    marks: Marks,
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| a[k] + b[k])
}

fn up(p: P, y: f32) -> Vec3 {
    [p[0], y, p[1]]
}

impl Kit {
    fn put(&mut self, b: Beam) {
        let key = [0, 2].map(|k| ((b.ends[0][k] + b.ends[1][k]) / 2.0 / SQUARE).floor() as i32);
        self.marks.entry((key[0], key[1])).or_default().push(b);
    }

    fn beam(&mut self, a: Vec3, b: Vec3, side: P, size: P, color: u32) {
        self.put(Beam {
            ends: [a, b],
            side: up(side, 0.0),
            size,
            color,
            fine: false,
        });
    }

    fn wire(&mut self, a: Vec3, b: Vec3, side: P, wide: f32, color: u32) {
        self.put(Beam {
            ends: [a, b],
            side: up(side, 0.0),
            size: [wide, wide],
            color,
            fine: true,
        });
    }

    /// A post standing at `p`, from `low` to `high`.
    fn post(&mut self, p: P, low: f32, high: f32, wide: f32, color: u32) {
        self.beam(up(p, low), up(p, high), [1.0, 0.0], [wide, wide], color);
    }
}

/// A bridge's deck, measured along.
struct Line<'a> {
    points: &'a [Vec3],
    far: Vec<f32>,
}

impl Line<'_> {
    fn new(points: &[Vec3]) -> Line<'_> {
        let mut far = vec![0.0];
        for w in points.windows(2) {
            far.push(far[far.len() - 1] + dist([w[0][0], w[0][2]], [w[1][0], w[1][2]]));
        }
        Line { points, far }
    }

    fn long(&self) -> f32 {
        self.far[self.far.len() - 1]
    }

    /// The deck `s` along it, and the way across it there.
    fn at(&self, s: f32) -> (Vec3, P) {
        let i = self.far.partition_point(|&f| f <= s).clamp(1, self.far.len() - 1);
        let (a, b) = (self.points[i - 1], self.points[i]);
        let l = (self.far[i] - self.far[i - 1]).max(1e-4);
        let t = ((s - self.far[i - 1]) / l).clamp(0.0, 1.0);
        let across = [-(b[2] - a[2]) / l, (b[0] - a[0]) / l];
        ([0, 1, 2].map(|k| lerp(a[k], b[k], t)), across)
    }

    /// How many steps of about `step` it is long.
    fn steps(&self, step: f32) -> usize {
        (self.long() / step).ceil().max(1.0) as usize
    }
}

/// `p` moved `by` across a bridge and `high` up.
fn off(p: Vec3, across: P, by: f32, high: f32) -> Vec3 {
    [p[0] + across[0] * by, p[1] + high, p[2] + across[1] * by]
}

impl Kit {
    /// What the road lies on.
    fn deck(&mut self, line: &Line<'_>, wide: f32, deep: f32, color: u32) {
        let n = line.steps(3.0);
        for k in 0..n {
            let s = |k: usize| line.long() * k as f32 / n as f32;
            let ((a, across), (b, _)) = (line.at(s(k)), line.at(s(k + 1)));
            let down = -deep / 2.0 - 0.06;
            self.beam(
                add(a, [0.0, down, 0.0]),
                add(b, [0.0, down, 0.0]),
                across,
                [wide, deep],
                color,
            );
        }
    }

    /// A suspension bridge: two towers, and cables from bank to bank over them.
    fn hung(&mut self, line: &Line<'_>) {
        let long = line.long();
        self.deck(line, 3.3, 0.55, RED);
        let towers = [0.24, 0.76].map(|t| t * long);
        let tall = 14.5;
        for s in towers {
            let (p, across) = line.at(s);
            let along = [across[1], -across[0]];
            for side in [-1.85, 1.85] {
                let foot = off(p, across, side, 0.0);
                self.beam(
                    [foot[0], -0.5, foot[2]],
                    [foot[0], 1.0, foot[2]],
                    across,
                    [1.5, 2.6],
                    STONE,
                );
                // Each leg is a little slimmer above every strut.
                for (k, (low, high)) in [(1.0 - p[1], 0.0), (0.0, 5.0), (5.0, 9.8), (9.8, tall)]
                    .into_iter()
                    .enumerate()
                {
                    let w = 0.86 - 0.1 * k as f32;
                    self.beam(
                        off(p, across, side, low),
                        off(p, across, side, high),
                        across,
                        [w, w * 1.5],
                        RED,
                    );
                }
            }
            for (y, deep) in [(-0.7, 0.8), (5.0, 0.75), (9.8, 0.7), (tall - 0.4, 0.8)] {
                self.beam(off(p, across, -1.9, y), off(p, across, 1.9, y), along, [0.7, deep], RED);
            }
        }
        let n = line.steps(2.2);
        // How high the cable is over the deck, `s` along.
        let cable = |s: f32| {
            let [a, b] = towers;
            if s < a {
                0.2 + (tall - 0.2) * (s / a).powf(1.5)
            } else if s > b {
                0.2 + (tall - 0.2) * ((long - s) / (long - b)).powf(1.5)
            } else {
                1.0 + (tall - 1.0) * ((s - a) / (b - a) * 2.0 - 1.0).powi(2)
            }
        };
        for side in [-1.85, 1.85] {
            for k in 0..n {
                let s = |k: usize| long * k as f32 / n as f32;
                let ((p, across), (q, _)) = (line.at(s(k)), line.at(s(k + 1)));
                let (a, b) = (off(p, across, side, cable(s(k))), off(q, across, side, cable(s(k + 1))));
                self.beam(a, b, across, [0.26, 0.26], RED);
                if cable(s(k)) > 0.8 {
                    self.wire(a, off(p, across, side, 0.0), across, 0.09, RED);
                }
            }
        }
    }

    /// A bridge hung by straight cables from the tops of two pylons.
    fn stayed(&mut self, line: &Line<'_>) {
        let long = line.long();
        self.deck(line, 2.3, 0.5, WHITE);
        let tall = 12.0;
        for t in [0.3, 0.7] {
            let (p, across) = line.at(t * long);
            let top = add(p, [0.0, tall, 0.0]);
            for side in [-1.6, 1.6] {
                let at = |y: f32| off(p, across, side, y);
                self.beam([at(0.0)[0], -0.5, at(0.0)[2]], at(0.0), across, [0.7, 1.1], WHITE);
                self.beam(at(0.0), top, across, [0.55, 0.9], WHITE);
            }
            self.beam(top, add(top, [0.0, 2.6, 0.0]), across, [0.5, 0.8], WHITE);
            let reach = 0.2 * long;
            for k in 1..=7 {
                let far = reach * k as f32 / 7.0;
                for s in [t * long - far, t * long + far] {
                    let (q, across) = line.at(s);
                    let from = add(top, [0.0, 2.4 - 0.3 * (7 - k) as f32, 0.0]);
                    self.beam(from, off(q, across, 0.0, 0.1), across, [0.13, 0.13], WHITE);
                }
            }
        }
    }

    /// A stone bridge on one great arch.
    fn arch(&mut self, line: &Line<'_>) {
        let long = line.long();
        self.deck(line, 3.2, 0.7, STONE);
        let (from, to) = (0.14 * long, 0.86 * long);
        let n = 16;
        let s = |k: usize| lerp(from, to, k as f32 / n as f32);
        // Out of the water at its ends, up to the deck in its middle.
        let y = |k: usize| {
            let t = k as f32 / n as f32 * 2.0 - 1.0;
            lerp(line.at(s(k)).0[1] - 1.1, 0.4, t.abs().powf(2.2))
        };
        for side in [-1.15, 1.15] {
            for k in 0..n {
                let ((p, across), (q, _)) = (line.at(s(k)), line.at(s(k + 1)));
                let a = off([p[0], y(k), p[2]], across, side, 0.0);
                let b = off([q[0], y(k + 1), q[2]], across, side, 0.0);
                self.beam(a, b, across, [0.6, 0.85], STONE);
                if k % 2 == 0 && p[1] - y(k) > 1.8 {
                    self.beam(a, off(p, across, side, -0.5), across, [0.4, 0.4], STONE);
                }
            }
        }
    }

    /// A low road on piers.
    fn causeway(&mut self, line: &Line<'_>) {
        self.deck(line, 1.9, 0.35, STONE);
        let n = line.steps(4.5);
        for k in 1..n {
            let (p, across) = line.at(line.long() * k as f32 / n as f32);
            for side in [-0.6, 0.6] {
                let foot = off(p, across, side, -0.3);
                self.beam([foot[0], -0.6, foot[2]], foot, across, [0.35, 0.35], STONE);
            }
        }
    }

    fn turbine(&mut self, land: &Land, p: P, turn: f32) {
        let y = land.height(p);
        let hub = up(p, y + 8.4);
        self.beam(up(p, y - 0.3), hub, [1.0, 0.0], [0.34, 0.34], WHITE);
        for k in 0..3 {
            let (s, c) = (turn + k as f32 * std::f32::consts::TAU / 3.0).sin_cos();
            let tip = add(hub, [c * 4.4, s * 4.4, 0.35]);
            self.put(Beam {
                ends: [add(hub, [0.0, 0.0, 0.35]), tip],
                side: [-s, c, 0.0],
                size: [0.34, 0.1],
                color: WHITE,
                fine: false,
            });
        }
    }

    /// A lighthouse in bands of `color` and white.
    fn light(&mut self, land: &Land, p: P, high: f32, color: u32) {
        let y = land.height(p).max(0.0) - 0.3;
        for k in 0..5 {
            let at = |k: usize| y + high * k as f32 / 5.0;
            let tone = if k % 2 == 0 { WHITE } else { color };
            self.post(p, at(k), at(k + 1), 1.25 - 0.13 * k as f32, tone);
        }
        self.post(p, y + high, y + high + 0.15, 1.1, 0x39434a);
        self.post(p, y + high + 0.15, y + high + 0.75, 0.5, 0xffe9a8);
        self.post(p, y + high + 0.75, y + high + 0.95, 0.8, color);
    }

    /// A big wheel at `p`, seen from the south.
    fn wheel(&mut self, land: &Land, p: P) {
        let r = 4.2;
        let hub = up(p, land.height(p) + r + 0.8);
        let at = |k: usize, z: f32| {
            let (s, c) = (k as f32 / 18.0 * std::f32::consts::TAU).sin_cos();
            add(hub, [c * r, s * r, z])
        };
        let tones = [0xf2645a, 0xf7c548, 0x4fb7c4, 0xf08fb0, 0x7fc46a, 0xf0eee6];
        for k in 0..18 {
            for z in [-0.3, 0.3] {
                self.beam(at(k, z), at(k + 1, z), [0.0, 1.0], [0.12, 0.14], WHITE);
            }
            self.wire(hub, at(k, 0.0), [0.0, 1.0], 0.07, WHITE);
            let cab = at(k, 0.0);
            self.beam(
                add(cab, [0.0, -0.6, 0.0]),
                add(cab, [0.0, -0.1, 0.0]),
                [1.0, 0.0],
                [0.5, 0.5],
                tones[k % 6],
            );
        }
        for (x, z) in [(-1.8, -0.6), (1.8, -0.6), (-1.8, 0.6), (1.8, 0.6)] {
            let foot = [p[0] + x, land.height(p) - 0.2, p[1] + z];
            self.beam(foot, add(hub, [0.0, 0.0, z]), [0.0, 1.0], [0.24, 0.24], STEEL);
        }
    }

    /// A crane on the quay at `p`, its arm reaching out along `out`.
    fn crane(&mut self, land: &Land, p: P, out: P, color: u32) {
        let y = land.height(p).max(0.2);
        let side = [-out[1], out[0]];
        let at = |ahead: f32, across: f32, high: f32| {
            [
                p[0] + out[0] * ahead + side[0] * across,
                y + high,
                p[1] + out[1] * ahead + side[1] * across,
            ]
        };
        for (a, s) in [(-0.9, -0.8), (0.9, -0.8), (-0.9, 0.8), (0.9, 0.8)] {
            self.beam(at(a, s, -0.3), at(a, s, 3.6), side, [0.26, 0.26], color);
        }
        for s in [-0.8, 0.8] {
            self.beam(at(-2.4, s * 0.5, 3.7), at(5.2, s * 0.5, 3.7), side, [0.22, 0.3], color);
            self.beam(at(0.6, s * 0.5, 3.7), at(0.6, 0.0, 5.8), side, [0.2, 0.2], color);
        }
        self.wire(at(0.6, 0.0, 5.8), at(5.0, 0.0, 3.8), side, 0.1, color);
        self.wire(at(0.6, 0.0, 5.8), at(-2.3, 0.0, 3.8), side, 0.1, color);
    }

    /// A pump over an oil well.
    fn derrick(&mut self, land: &Land, p: P) {
        let y = land.height(p);
        let top = up(p, y + 4.4);
        for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)] {
            let foot = [p[0] + x, y - 0.2, p[1] + z];
            self.beam(
                foot,
                add(top, [x * 0.2, 0.0, z * 0.2]),
                [1.0, 0.0],
                [0.14, 0.14],
                0x6b4a3c,
            );
        }
        for (k, w) in [(0.3, 1.3), (0.6, 0.85), (0.98, 0.5)] {
            self.beam(
                up([p[0] - w / 2.0, p[1]], y + 4.4 * k),
                up([p[0] + w / 2.0, p[1]], y + 4.4 * k),
                [0.0, 1.0],
                [w, 0.12],
                0x6b4a3c,
            );
        }
    }
}

/// From `p` along `way`, the first point less than `room` from the shore.
fn quay(land: &Land, mut p: P, way: P, room: f32) -> P {
    for _ in 0..200 {
        if land.shore(p) < room {
            break;
        }
        p = [p[0] + way[0] * 0.5, p[1] + way[1] * 0.5];
    }
    p
}

pub fn marks(land: &Land, roads: &Roads) -> Marks {
    let mut kit = Kit::default();
    for Span { bridge, points } in &roads.spans {
        let line = Line::new(points);
        match bridge.map_or(Style::Causeway, |b| BRIDGES[b].style) {
            Style::Hung => kit.hung(&line),
            Style::Stayed => kit.stayed(&line),
            Style::Arch => kit.arch(&line),
            Style::Causeway => kit.causeway(&line),
        }
    }
    // Turbines along the fells, the lighthouses, and the port.
    for k in 0..9 {
        let t = k as f32 / 8.0;
        let p = [
            lerp(-256.0, -128.0, t),
            lerp(104.0, 132.0, (t * 1.6).min(1.0)) + 7.0 * (k % 2) as f32,
        ];
        kit.turbine(land, p, hash(k, 0, 651) * 6.0);
    }
    kit.light(land, [30.0, 407.0], 6.2, RED);
    kit.light(land, quay(land, [326.0, -246.0], [0.0, -1.0], 3.0), 5.0, 0x2f6f9c);
    kit.light(land, [566.0, 392.0], 5.6, 0x2f9c93);
    for (k, x) in [240.0, 252.0, 264.0, 296.0, 308.0].into_iter().enumerate() {
        let p = quay(land, [x, -44.0], [0.0, 1.0], 1.9);
        kit.crane(land, p, [0.0, 1.0], if k < 3 { 0x3d7fb5 } else { 0xd9822b });
    }
    // The resort's wheel, and its pier out over the sea.
    kit.wheel(land, quay(land, [312.0, 200.0], [0.0, 1.0], 4.5));
    let foot = quay(land, [298.0, 200.0], [0.0, 1.0], 0.5);
    let end = [foot[0], foot[1] + 17.0];
    kit.beam(up(foot, 0.7), up(end, 0.7), [1.0, 0.0], [1.3, 0.2], 0xb58f66);
    for k in 1..9 {
        for x in [-0.5, 0.5] {
            let p = [foot[0] + x, foot[1] + 2.0 * k as f32];
            kit.post(p, -0.6, 0.6, 0.16, 0x8a6a4a);
        }
    }
    kit.beam(
        up([end[0], end[1] - 3.0], 1.3),
        up(end, 1.3),
        [1.0, 0.0],
        [2.0, 1.1],
        0xf2c9b4,
    );
    // The airfield's stripes, tower and sheds.
    let [a, b] = RUNWAY;
    let long = dist(a, b);
    let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let side = [-way[1], way[0]];
    let on = |ahead: f32, across: f32| {
        [
            a[0] + way[0] * ahead + side[0] * across,
            a[1] + way[1] * ahead + side[1] * across,
        ]
    };
    let strip = |p: P| up(p, land.height(p) + 0.1);
    let n = 24;
    for k in 0..n {
        let s = |k: usize| long * k as f32 / n as f32;
        kit.beam(
            strip(on(s(k), 0.0)),
            strip(on(s(k + 1), 0.0)),
            side,
            [4.8, 0.08],
            0x666c70,
        );
    }
    let ground = |p: P| up(p, land.height(p) + 0.17);
    let mut s = 3.0;
    while s < long - 5.0 {
        kit.beam(ground(on(s, 0.0)), ground(on(s + 2.2, 0.0)), side, [0.22, 0.06], WHITE);
        s += 4.4;
    }
    let tower = on(long * 0.5, -9.0);
    let y = land.height(tower);
    kit.post(tower, y - 0.2, y + 3.4, 0.8, WHITE);
    kit.post(tower, y + 3.4, y + 4.2, 1.5, 0x34505c);
    kit.post(tower, y + 4.2, y + 4.4, 1.7, WHITE);
    for k in 0..4 {
        let p = on(long * 0.5 + 5.0 + 5.4 * k as f32, -10.0);
        let y = land.height(p);
        let q = [p[0] - side[0] * 4.0, p[1] - side[1] * 4.0];
        kit.beam(up(p, y + 0.8), up(q, y + 0.8), way, [4.2, 2.2], 0xc9cdca);
    }
    for p in [
        [288.0, -262.0],
        [300.0, -268.0],
        [276.0, -254.0],
        [368.0, -196.0],
        [380.0, -190.0],
    ] {
        kit.derrick(land, p);
    }
    // Stones stood on end, long ago.
    for (c, r, n) in [([52.0, 214.0], 3.4, 9), ([-556.0, 58.0], 2.6, 7)] {
        for k in 0..n {
            let (s, cos) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            let p = [c[0] + cos * r, c[1] + s * r];
            let y = land.height(p);
            kit.post(p, y - 0.3, y + 1.1 + 0.6 * hash(k, 0, 652), 0.45, 0x9a9890);
        }
    }
    // Silos, two by two, where the farms are and no road is.
    let big: Vec<&[P]> = (roads.ways.iter())
        .filter(|w| w.class >= Class::Main)
        .map(|w| w.points.as_slice())
        .collect();
    for (i, j) in (-5..6).flat_map(|i| (-8..8).map(move |j| (i, j))) {
        let p = [(i as f32 + hash(i, j, 653)) * 30.0, (j as f32 + hash(i, j, 654)) * 30.0];
        let open = land.shore(p) > 8.0 && land.height(p) < 11.0 && climate(p).farm > 0.7;
        let far = || big.iter().map(|w| to_line(p, w).0).fold(f32::INFINITY, f32::min);
        if open && roads.ground.iter().all(|g| !super::land::inside(g, p)) && (3.0..30.0).contains(&far()) {
            let y = land.height(p);
            for x in [0.0, 1.0] {
                let p = [p[0] + x, p[1]];
                kit.post(p, y - 0.3, y + 2.3, 0.8, 0xd5d8d6);
                kit.post(p, y + 2.3, y + 2.6, 0.55, 0xa9b1b3);
            }
        }
    }
    kit.marks
}

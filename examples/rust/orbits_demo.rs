//! The planet's 3D: the stage is a box of the page made a 3D view (`Document::set_camera`), and every frame this
//! app draws Veyra into it (`Document::draw3d`): the planet and its moons as lit spheres, sorted back to front,
//! each moon with its name set in 3D over it; then the lines, after them: the planet's turning grid, its rings
//! and the moons' orbits. Where a line passes behind a solid, Sprig draws it faded (`Stroke::hidden`), so the
//! grid's far side shows through the planet and an orbit shows where it goes behind it. The buttons fade those
//! parts, leave them out or draw them whole.
//!
//! It turns slowly on its own until the pointer is on it. Drag to turn it; a click picks the moon under the
//! pointer (`Document::pick3d`), and the panel follows it.

use sprig::view3d::{Camera, Color, Draw3d, Px, Stroke, Vec3, World};
use sprig::{Document, EventCursor, EventKind, NodeId, User};

/// Degrees the view turns per pixel dragged, and a second on its own while it isn't held.
const DRAG_TURN: f32 = 0.35;
const DRIFT: f32 = 5.0;
/// Pixels a press moves before it's a drag rather than a click.
const SLOP: f32 = 4.0;
/// The planet's radius, and its axis's tilt from the orbits' plane, in degrees.
const RADIUS: f32 = 2.5;
const TILT: f32 = 24.0;
/// Seconds the planet takes to turn once.
const DAY: f32 = 40.0;

struct Moon {
    name: &'static str,
    kind: &'static str,
    class: &'static str,
    color: u32,
    /// Its orbit's radius and its own, in planet radii and scene units.
    orbit: f32,
    size: f32,
    /// Seconds once round; less than 0 goes the other way.
    period: f32,
    /// The orbit's tilt, in degrees, and where it crosses the planet's plane going up.
    tilt: f32,
    node: f32,
    /// Where it is when the page opens, in degrees round its orbit.
    phase: f32,
}

const MOONS: [Moon; 4] = [
    Moon {
        name: "Ash",
        kind: "Rocky, cratered",
        class: "ash",
        color: 0xc4bcae,
        orbit: 2.3,
        size: 0.42,
        period: 11.0,
        tilt: 6.0,
        node: 30.0,
        phase: 200.0,
    },
    Moon {
        name: "Lumen",
        kind: "Ice shell over an ocean",
        class: "lumen",
        color: 0xd6ecff,
        orbit: 3.0,
        size: 0.55,
        period: 17.0,
        tilt: -14.0,
        node: 120.0,
        phase: 60.0,
    },
    Moon {
        name: "Corvo",
        kind: "Volcanic, tidally heated",
        class: "corvo",
        color: 0xf08a4b,
        orbit: 3.8,
        size: 0.48,
        period: 25.0,
        tilt: 22.0,
        node: 210.0,
        phase: 310.0,
    },
    Moon {
        name: "Pell",
        kind: "Captured, retrograde",
        class: "pell",
        color: 0x9ad18b,
        orbit: 4.7,
        size: 0.36,
        period: -34.0,
        tilt: 38.0,
        node: 300.0,
        phase: 140.0,
    },
];

/// How faded hidden lines are drawn in each of the buttons' modes.
const SHARES: [f32; 3] = [0.28, 0.0, 1.0];

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dist(a: Vec3, b: Vec3) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

/// `v` turned `deg` degrees round unit axis `k`.
fn turn(v: Vec3, k: Vec3, deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1.0 - c)))
}

impl Moon {
    /// Its orbit's plane: the line it crosses the planet's plane on, and the normal.
    fn plane(&self) -> (Vec3, Vec3) {
        let (s, c) = self.node.to_radians().sin_cos();
        let across = [c, 0.0, -s];
        (across, turn([0.0, 1.0, 0.0], across, self.tilt))
    }

    /// Where it is at `time`.
    fn at(&self, time: f32) -> Vec3 {
        let (u, n) = self.plane();
        let w = cross(n, u);
        let a = (self.phase + 360.0 * time / self.period).to_radians();
        let (s, c) = a.sin_cos();
        scale(add(scale(u, c), scale(w, s)), self.orbit * RADIUS)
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

pub struct OrbitsDemo {
    stage: Option<NodeId>,
    modes: [Option<NodeId>; 3],
    ball: Option<NodeId>,
    facts: [Option<NodeId>; 6],
    events: EventCursor,
    /// The hidden lines' mode picked, and the share they're eased to.
    mode: usize,
    share: f32,
    yaw: f32,
    pitch: f32,
    press: Option<Press>,
    picked: usize,
    last: f64,
}

impl OrbitsDemo {
    pub fn new(doc: &mut Document) -> OrbitsDemo {
        doc.set_event_log(true);
        let id = |doc: &Document, s: &str| doc.element_by_id(s);
        let mut demo = OrbitsDemo {
            stage: id(doc, "stage"),
            modes: ["h-faded", "h-gone", "h-shown"].map(|s| id(doc, s)),
            ball: id(doc, "m-ball"),
            facts: ["m-name", "m-kind", "m-orbit", "m-period", "m-tilt", "m-now"].map(|s| id(doc, s)),
            events: EventCursor::default(),
            mode: 0,
            share: SHARES[0],
            yaw: 30.0,
            pitch: 24.0,
            press: None,
            picked: 1,
            last: 0.0,
        };
        demo.pick(doc, 1);
        demo
    }

    fn camera(&self) -> Camera {
        Camera::orbit([0.0; 3], self.yaw, self.pitch, 27.0).fov_deg(40.0)
    }

    fn pick(&mut self, doc: &mut Document, i: usize) {
        self.picked = i;
        let m = &MOONS[i];
        let texts = [
            m.name.to_string(),
            m.kind.to_string(),
            format!("{:.1} radii", m.orbit),
            format!(
                "{:.0} h{}",
                m.period.abs() * 2.0,
                if m.period < 0.0 { " back" } else { "" }
            ),
            format!("{:+.0}°", m.tilt),
        ];
        for (n, t) in self.facts.iter().zip(texts) {
            if let Some(n) = *n {
                doc.set_text(n, &t);
            }
        }
        if let Some(n) = self.ball {
            for k in &MOONS {
                doc.set_class(n, k.class, k.class == m.class);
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
                        self.pitch = (p.pitch + (y - p.y) * DRAG_TURN).clamp(-70.0, 70.0);
                    }
                }
                EventKind::Release => {
                    if let Some(p) = self.press.take()
                        && !p.moved
                        && let Some(i) = self.stage.and_then(|s| doc.pick3d(s, p.x, p.y))
                    {
                        self.pick(doc, i as usize);
                    }
                }
                EventKind::Activated => {
                    if let Some(m) = self.modes.iter().position(|n| *n == Some(e.node)) {
                        self.mode = m;
                        for (k, n) in self.modes.iter().enumerate() {
                            if let Some(n) = *n {
                                doc.set_class(n, "on", k == m);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The scene at `time` as `eye` sees it, `hover` the moon under the pointer.
    fn draw(&self, d: &mut Draw3d<'_>, time: f32, eye: Vec3, hover: Option<usize>) {
        // Stars, far off all round.
        d.no_stroke();
        for i in 0..90u32 {
            let h = |k: u32| {
                // A small integer hash, so the stars scatter rather than fall along a line.
                let mut x = i.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
                x ^= x >> 16;
                x = x.wrapping_mul(0x7feb_352d);
                x ^= x >> 15;
                x = x.wrapping_mul(0x846c_a68b);
                x ^= x >> 16;
                (x >> 8) as f32 / (1u32 << 24) as f32
            };
            let (a, z) = (h(1) * 360.0, h(2) * 2.0 - 1.0);
            let r = (1.0 - z * z).sqrt();
            let (s, c) = a.to_radians().sin_cos();
            d.fill(Color::WHITE.with_alpha(0.25 + 0.5 * h(3)))
                .disc(scale([r * c, z, r * s], 140.0), Px(0.6 + h(4)))
                .facing_camera();
        }
        // The planet and its moons, back to front; each moon's name over it.
        let mut solids: Vec<(f32, Option<usize>)> = vec![(dist(eye, [0.0; 3]), None)];
        for (i, m) in MOONS.iter().enumerate() {
            solids.push((dist(eye, m.at(time)), Some(i)));
        }
        solids.sort_by(|a, b| b.0.total_cmp(&a.0));
        let gold = Color::from_hex(0xf3c969);
        for (_, solid) in solids {
            let Some(i) = solid else {
                d.no_pick().no_stroke().fill(Color::from_hex(0x3f7fb8));
                d.sphere([0.0; 3], World(RADIUS));
                continue;
            };
            let m = &MOONS[i];
            let at = m.at(time);
            d.pick(i as u64).fill(Color::from_hex(m.color));
            if i == self.picked {
                d.stroke(Stroke::px(2.0).color(gold));
            } else if hover == Some(i) {
                d.stroke(Stroke::px(1.5).color(Color::WHITE.with_alpha(0.8)));
            } else {
                d.no_stroke();
            }
            d.sphere(at, World(m.size));
            let ink = if i == self.picked {
                gold
            } else {
                Color::WHITE.with_alpha(0.85)
            };
            d.no_stroke()
                .fill(ink)
                .text(add(at, [0.0, m.size + 0.35, 0.0]), m.name, Px(13.0));
            d.no_pick();
        }
        // The lines, after the solids, so their hidden parts are drawn faded over them.
        d.no_fill();
        let axis = [-TILT.to_radians().sin(), TILT.to_radians().cos(), 0.0];
        let e1 = [TILT.to_radians().cos(), TILT.to_radians().sin(), 0.0];
        let grid = |a: f32| Stroke::px(1.0).color(Color::WHITE.with_alpha(a)).hidden(self.share);
        // Latitudes every 30 degrees, and meridians every 30 turning with the planet.
        d.stroke(grid(0.3));
        for lat in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
            let (s, c) = lat.to_radians().sin_cos();
            d.ring(scale(axis, RADIUS * s), World(RADIUS * c)).normal(axis);
        }
        let spin = 360.0 * time / DAY;
        for k in 0..6 {
            let normal = turn(e1, axis, spin + k as f32 * 30.0);
            d.ring([0.0; 3], World(RADIUS)).normal(normal);
        }
        // The rings, in the planet's plane.
        for (r, w, a) in [(1.4, 2.5, 0.3), (1.55, 4.0, 0.55), (1.72, 3.0, 0.45), (1.86, 1.5, 0.3)] {
            d.stroke(
                Stroke::px(w)
                    .color(Color::from_hex(0xe8d3a8).with_alpha(a))
                    .hidden(self.share),
            )
            .ring([0.0; 3], World(RADIUS * r))
            .normal(axis);
        }
        // The orbits, the picked one brighter.
        for (i, m) in MOONS.iter().enumerate() {
            let (_, n) = m.plane();
            let stroke = if i == self.picked {
                Stroke::px(1.5).color(gold.with_alpha(0.9))
            } else {
                Stroke::px(1.0)
                    .color(Color::from_hex(0x8fb8e8).with_alpha(0.45))
                    .dash(Px(5.0), Px(4.0))
            };
            d.stroke(stroke.hidden(self.share))
                .ring([0.0; 3], World(m.orbit * RADIUS))
                .normal(n);
        }
    }
}

impl crate::samples::App for OrbitsDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(stage) = self.stage else { return };
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        self.input(doc);
        // It turns on its own until it's held or the pointer rests on it.
        if self.press.is_none() && doc.hovered(User::FIRST) != Some(stage) {
            self.yaw += DRIFT * dt;
        }
        self.share += (SHARES[self.mode] - self.share) * (1.0 - (-dt * 8.0).exp());
        let cam = self.camera();
        doc.set_camera(stage, cam);
        let hover = doc
            .pointer(User::FIRST)
            .and_then(|p| doc.pick3d(stage, p.x, p.y))
            .map(|i| i as usize);
        let t = time as f32;
        doc.draw3d(stage, |d| {
            // The sun, off to the left of where the view starts and a little above.
            d.light([-1.0, 0.3, 0.55]);
            self.draw(d, t, cam.eye, hover);
        });
        // Where the picked moon is now, round its orbit from where it crosses the planet's plane going up.
        let m = &MOONS[self.picked];
        if let Some(n) = self.facts[5] {
            let a = (m.phase + 360.0 * t / m.period).rem_euclid(360.0);
            doc.set_text(n, &format!("{a:03.0}°"));
        }
    }
}

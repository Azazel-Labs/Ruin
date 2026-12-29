//! The radar's 3D: the scope and the axis gizmo are boxes of the page made 3D views (`Document::set_camera3d`), and
//! every frame this app draws into them (`Document::draw3d`): range rings and bearing ticks, the sweep and its
//! trail, and each contact on a stalk over the ground with its heading. Lengths in `Px` stay the same on the
//! screen at any distance (the dots, the arrowheads, dashes); `World` lengths are kilometers in the scene and
//! shrink with it.
//!
//! Drag the scope to look round it; a click picks what's under the pointer (`Document::pick3d`), there or in the
//! gizmo, whose axes turn the view to look along them. The list, the readout and the buttons are the page's.

use ruin::view3d::{Camera, Color, Draw3d, Px, Stroke, World};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// The scope's outer ring, in kilometers.
const RANGE: f32 = 30.0;
/// Degrees the sweep turns a second.
const SWEEP: f32 = 72.0;
/// Degrees the view turns per pixel dragged, and turns a second on its own while orbiting.
const DRAG_TURN: f32 = 0.35;
const DRIFT: f32 = 4.0;
/// How much higher than they are contacts are drawn, so their height reads against the scope's width.
const LIFT: f32 = 2.2;
/// Pixels a press moves before it's a drag rather than a click.
const SLOP: f32 = 4.0;
/// The gizmo's pick ids: its axes, east, up and north.
const EAST: u64 = 100;
const UP: u64 = 101;
const NORTH: u64 = 102;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Friend,
    Hostile,
    Unknown,
}

/// A contact flying a circle: round `center` (kilometers east and north), `radius` across, at `speed` degrees a
/// second (counterclockwise when positive), `alt` kilometers up.
struct Contact {
    name: &'static str,
    side: Side,
    center: [f32; 2],
    radius: f32,
    speed: f32,
    phase: f32,
    alt: f32,
}

const CONTACTS: [Contact; 5] = [
    Contact::new("Kestrel 1", Side::Friend, [-6.0, -4.0], 9.0, 9.0, 0.0, 4.2),
    Contact::new("Kestrel 2", Side::Friend, [-6.0, -4.0], 9.0, 9.0, -24.0, 4.0),
    Contact::new("Bandit A", Side::Hostile, [8.0, 10.0], 14.0, -6.0, 140.0, 6.5),
    Contact::new("Bandit B", Side::Hostile, [12.0, 6.0], 11.0, -7.5, 200.0, 2.4),
    Contact::new("Unknown", Side::Unknown, [-14.0, 14.0], 5.0, 4.0, 60.0, 1.2),
];

impl Contact {
    const fn new(
        name: &'static str,
        side: Side,
        center: [f32; 2],
        radius: f32,
        speed: f32,
        phase: f32,
        alt: f32,
    ) -> Contact {
        Contact {
            name,
            side,
            center,
            radius,
            speed,
            phase,
            alt,
        }
    }

    /// Where it is at `time`, in the scene: x east, y up, z south.
    fn at(&self, time: f32) -> [f32; 3] {
        let a = (self.phase + self.speed * time).to_radians();
        let (east, north) = (
            self.center[0] + self.radius * a.cos(),
            self.center[1] + self.radius * a.sin(),
        );
        [east, self.alt * LIFT, -north]
    }

    /// Which way it's flying on the ground, a unit vector in the scene.
    fn way(&self, time: f32) -> [f32; 3] {
        let a = (self.phase + self.speed * time).to_radians();
        let s = self.speed.signum();
        [-a.sin() * s, 0.0, -a.cos() * s]
    }

    fn color(&self) -> Color {
        match self.side {
            Side::Friend => Color::from_hex(0x6cb4ff),
            Side::Hostile => Color::from_hex(0xff7a52),
            Side::Unknown => Color::from_hex(0xe8e2cf),
        }
    }
}

/// A compass bearing (degrees clockwise from north) of a point in the scene.
fn bearing(p: [f32; 3]) -> f32 {
    p[0].atan2(-p[2]).to_degrees().rem_euclid(360.0)
}

/// Where the press that may become a drag went down, and the view then.
struct Press {
    x: f32,
    y: f32,
    yaw: f32,
    pitch: f32,
    moved: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Orbit,
    Top,
    Low,
}

pub struct RadarDemo {
    scope: Option<NodeId>,
    gizmo: Option<NodeId>,
    modes: [(Mode, Option<NodeId>); 3],
    rows: Vec<Option<NodeId>>,
    ranges: Vec<Option<NodeId>>,
    /// The callsigns over the contacts in the scope, pinned to them.
    tags: Vec<Option<NodeId>>,
    track: [Option<NodeId>; 5],
    clock: Option<NodeId>,
    events: EventCursor,
    mode: Mode,
    yaw: f32,
    pitch: f32,
    /// The view eased toward after a button or the gizmo picked one.
    aim: Option<(f32, f32)>,
    press: Option<Press>,
    picked: usize,
    last: f64,
}

impl RadarDemo {
    pub fn new(doc: &mut Document) -> RadarDemo {
        doc.set_event_log(true);
        let id = |doc: &Document, s: &str| doc.element_by_id(s);
        let demo = RadarDemo {
            scope: id(doc, "scope"),
            gizmo: id(doc, "gizmo"),
            modes: [
                (Mode::Orbit, id(doc, "v-orbit")),
                (Mode::Top, id(doc, "v-top")),
                (Mode::Low, id(doc, "v-low")),
            ],
            rows: (0..CONTACTS.len()).map(|i| id(doc, &format!("c{i}"))).collect(),
            ranges: (0..CONTACTS.len()).map(|i| id(doc, &format!("r{i}"))).collect(),
            tags: (0..CONTACTS.len()).map(|i| id(doc, &format!("k{i}"))).collect(),
            track: ["t-name", "t-range", "t-bearing", "t-alt", "t-heading"].map(|s| id(doc, s)),
            clock: id(doc, "clock"),
            events: EventCursor::default(),
            mode: Mode::Orbit,
            yaw: 25.0,
            pitch: 38.0,
            aim: None,
            press: None,
            picked: 0,
            last: 0.0,
        };
        for view in [demo.scope, demo.gizmo].into_iter().flatten() {
            doc.set_camera3d(view, Camera::orbit([0.0; 3], demo.yaw, demo.pitch, 80.0));
        }
        demo
    }

    fn set_mode(&mut self, doc: &mut Document, mode: Mode) {
        self.mode = mode;
        for (m, node) in self.modes {
            if let Some(node) = node {
                doc.set_class(node, "on", m == mode);
            }
        }
        self.aim = match mode {
            Mode::Orbit => Some((self.yaw, 38.0)),
            Mode::Top => Some((self.yaw, 89.0)),
            Mode::Low => Some((self.yaw, 9.0)),
        };
    }

    fn pick(&mut self, doc: &mut Document, k: usize) {
        for (i, node) in self.rows.iter().chain(&self.tags).enumerate() {
            if let Some(node) = *node {
                doc.set_class(node, "picked", i % CONTACTS.len() == k);
            }
        }
        self.picked = k;
    }

    /// Looks along a gizmo's axis: from the east, from above, or from the north.
    fn look_along(&mut self, doc: &mut Document, axis: u64) {
        let aim: (f32, f32) = match axis {
            EAST => (90.0, 0.0),
            UP => (self.yaw, 89.0),
            NORTH => (180.0, 0.0),
            _ => return,
        };
        // The short way round to the yaw asked for.
        let yaw = self.yaw + ((aim.0 - self.yaw + 180.0).rem_euclid(360.0) - 180.0);
        self.mode = Mode::Top;
        for (_, node) in self.modes {
            if let Some(node) = node {
                doc.set_class(node, "on", false);
            }
        }
        self.aim = Some((yaw, aim.1.max(2.0)));
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                EventKind::Press { x, y } if Some(e.node) == self.gizmo => {
                    if let Some(axis) = self.gizmo.and_then(|g| doc.pick3d(g, x, y)) {
                        self.look_along(doc, axis);
                    }
                }
                EventKind::Press { x, y } if Some(e.node) == self.scope => {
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
                        self.pitch = (p.pitch + (y - p.y) * DRAG_TURN).clamp(2.0, 89.0);
                        self.aim = None;
                    }
                }
                EventKind::Release => {
                    if let Some(p) = self.press.take()
                        && !p.moved
                        && let Some(k) = self.scope.and_then(|s| doc.pick3d(s, p.x, p.y))
                    {
                        self.pick(doc, k as usize);
                    }
                }
                EventKind::Activated => {
                    if let Some(&(mode, _)) = self.modes.iter().find(|(_, n)| *n == Some(e.node)) {
                        self.set_mode(doc, mode);
                    } else if let Some(k) = self.rows.iter().position(|r| *r == Some(e.node)) {
                        self.pick(doc, k);
                    }
                }
                _ => {}
            }
        }
    }

    /// The scope at `time`, `hover` the contact under the pointer.
    fn scope(&self, d: &mut Draw3d<'_>, time: f32, hover: Option<usize>) {
        let teal = Color::from_hex(0x4fe0cf);
        let o = [0.0; 3];
        d.no_stroke().fill(teal.with_alpha(0.05)).disc(o, World(RANGE));
        d.no_fill();
        d.stroke(Stroke::px(1.0).color(teal.with_alpha(0.45)).dash(Px(6.0), Px(5.0)));
        for r in [10.0, 20.0] {
            d.ring(o, World(r));
        }
        d.stroke(Stroke::px(1.5).color(teal.with_alpha(0.8)))
            .ring(o, World(RANGE));
        d.stroke(Stroke::px(1.0).color(teal.with_alpha(0.22)));
        d.segment([-RANGE, 0.0, 0.0], [RANGE, 0.0, 0.0]);
        d.segment([0.0, 0.0, -RANGE], [0.0, 0.0, RANGE]);
        // Ticks every ten degrees round the rim, longer every thirty.
        d.stroke(Stroke::px(1.0).color(teal.with_alpha(0.55)));
        for i in 0..36 {
            let a = (i as f32 * 10.0).to_radians();
            let (s, c) = a.sin_cos();
            let inner = if i % 3 == 0 { RANGE - 2.0 } else { RANGE - 1.0 };
            d.segment([s * inner, 0.0, -c * inner], [s * RANGE, 0.0, -c * RANGE]);
        }
        // Range labels inside each ring and the cardinal points outside the rim, lying on the ground, read from
        // the south.
        let (across, up) = ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
        d.no_stroke().fill(teal.with_alpha(0.6));
        for r in [10.0, 20.0, 30.0] {
            d.text([3.2, 0.0, r - 1.1], &format!("{r:.0} km"), World(1.3))
                .along(across, up);
        }
        d.fill(teal.with_alpha(0.85));
        for (letter, [x, z]) in [
            ("N", [0.0, -1.0]),
            ("E", [1.0, 0.0]),
            ("S", [0.0, 1.0]),
            ("W", [-1.0, 0.0]),
        ] {
            // The letter's middle 2.2 units past the rim: its baseline half a cap height below that.
            let at = [x * (RANGE + 2.2), 0.0, z * (RANGE + 2.2) + 0.75];
            d.text(at, letter, World(2.0)).along(across, up);
        }
        // The sweep, clockwise from north, with its trail fading behind it.
        let sweep = (time * SWEEP).rem_euclid(360.0);
        let ccw = 90.0 - sweep;
        d.no_stroke();
        for i in 0..10 {
            let alpha = 0.26 * (1.0 - i as f32 / 10.0);
            d.fill(teal.with_alpha(alpha))
                .sector(o, World(RANGE), ccw + i as f32 * 4.0, 4.0);
        }
        let (s, c) = sweep.to_radians().sin_cos();
        d.no_fill()
            .stroke(Stroke::px(2.0).color(teal))
            .segment(o, [s * RANGE, 0.0, -c * RANGE]);

        for (i, k) in CONTACTS.iter().enumerate() {
            let p = k.at(time);
            let ground = [p[0], 0.0, p[2]];
            let color = k.color();
            // Brightest as the sweep passes over it.
            let since = (sweep - bearing(p)).rem_euclid(360.0) / 360.0;
            let lit = 0.45 + 0.55 * (1.0 - since).powi(3);
            d.no_fill()
                .stroke(Stroke::px(1.0).color(color.with_alpha(0.5)).dash(Px(3.0), Px(3.0)));
            d.segment(ground, p);
            d.stroke(Stroke::px(1.0).color(color.with_alpha(0.6)))
                .ring(ground, World(0.6));
            let w = k.way(time);
            let ahead = [p[0] + w[0] * 4.5, p[1], p[2] + w[2] * 4.5];
            d.stroke(Stroke::px(2.0).color(color.with_alpha(lit)))
                .arrow(p, ahead, Px(9.0));
            if i == self.picked {
                d.stroke(
                    Stroke::px(1.0)
                        .color(Color::WHITE.with_alpha(0.5))
                        .dash(Px(2.0), Px(4.0)),
                );
                d.segment(o, ground);
                d.stroke(Stroke::px(1.5).color(Color::WHITE))
                    .ring(p, Px(13.0))
                    .facing_camera();
            }
            let r = if hover == Some(i) { 9.0 } else { 6.5 };
            d.pick(i as u64)
                .no_stroke()
                .fill(color.with_alpha(lit))
                .disc(p, Px(r))
                .facing_camera();
            d.no_pick();
        }
    }

    fn gizmo(d: &mut Draw3d<'_>) {
        let o = [0.0; 3];
        for (axis, to, hex) in [
            (EAST, [1.0, 0.0, 0.0], 0xff6b6b),
            (UP, [0.0, 1.0, 0.0], 0x7ee07e),
            (NORTH, [0.0, 0.0, -1.0], 0x6ca8ff),
        ] {
            let color = Color::from_hex(hex);
            d.no_fill().stroke(Stroke::px(2.5).color(color)).arrow(o, to, Px(8.0));
            d.pick(axis).no_stroke().fill(color).disc(to, Px(7.0)).facing_camera();
            d.no_pick();
        }
        d.no_stroke()
            .fill(Color::from_hex(0xdfe7ea))
            .disc(o, Px(3.0))
            .facing_camera();
    }

    fn readout(&self, doc: &mut Document, time: f32) {
        for (i, k) in CONTACTS.iter().enumerate() {
            let p = k.at(time);
            if let Some(n) = self.ranges[i] {
                doc.set_text(n, &format!("{:.1} km", p[0].hypot(p[2])));
            }
        }
        let k = &CONTACTS[self.picked];
        let p = k.at(time);
        let w = k.way(time);
        let heading = bearing(w);
        let texts = [
            k.name.to_string(),
            format!("{:.1} km", p[0].hypot(p[2])),
            format!("{:03.0}°", bearing(p)),
            format!("{:.0} m", k.alt * 1000.0),
            format!("{heading:03.0}°"),
        ];
        for (n, t) in self.track.iter().zip(texts) {
            if let Some(n) = *n {
                doc.set_text(n, &t);
            }
        }
        if let Some(n) = self.clock {
            let s = time as u32;
            doc.set_text(n, &format!("{:02}:{:02}", s / 60, s % 60));
        }
    }
}

impl crate::samples::App for RadarDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let (Some(scope), Some(gizmo)) = (self.scope, self.gizmo) else {
            return;
        };
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        self.input(doc);
        // Eased to a view picked; drifting round while orbiting and not held.
        if let Some((yaw, pitch)) = self.aim {
            let k = 1.0 - (-dt * 6.0).exp();
            self.yaw += (yaw - self.yaw) * k;
            self.pitch += (pitch - self.pitch) * k;
            if (yaw - self.yaw).abs() < 0.05 && (pitch - self.pitch).abs() < 0.05 {
                self.aim = None;
            }
        } else if self.mode == Mode::Orbit && self.press.is_none() {
            self.yaw += DRIFT * dt;
        }
        // Closer when low, and far enough from above to see the whole scope.
        let distance = 64.0 + 32.0 * (self.pitch / 89.0).max(0.0).sqrt();
        let eye = Camera::orbit([0.0, 1.0, 0.0], self.yaw, self.pitch, distance);
        doc.set_camera3d(scope, eye.fov_deg(38.0));
        doc.set_camera3d(gizmo, Camera::orbit([0.0; 3], self.yaw, self.pitch, 5.2).fov_deg(30.0));
        let hover = doc
            .pointer(User::FIRST)
            .and_then(|p| doc.pick3d(scope, p.x, p.y))
            .map(|k| k as usize);
        let t = time as f32;
        doc.draw3d(scope, |d| self.scope(d, t, hover));
        doc.draw3d(gizmo, Self::gizmo);
        // Each callsign rides above its contact: markup, pinned to where the contact is seen.
        for (k, tag) in CONTACTS.iter().zip(&self.tags) {
            if let Some(tag) = *tag {
                doc.pin3d(tag, scope, k.at(t), (0.5, 1.0));
            }
        }
        self.readout(doc, t);
    }
}

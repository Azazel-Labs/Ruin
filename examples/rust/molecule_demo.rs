//! The molecule's 3D: the stage is a box of the page made a 3D view (`Document::set_camera3d`), and every frame this
//! app draws caffeine into it (`Document::draw3d`): each atom a lit sphere, each bond two lit capsules, half in
//! each atom's color, a double bond two thinner ones side by side. A 3D view draws opaque solids with depth, so
//! they meet correctly in any order; the app still sorts them back to front, since a click picks the last shape
//! drawn under the pointer. The light rides with the camera, above and to its left. The camera is only turned: it
//! keeps the atoms in view (`Document::fit_camera3d`), backing off as they swell, whatever the stage's size.
//!
//! It turns slowly on its own until the pointer is on it. Drag to turn it; a click picks the atom under the pointer (`Document::pick3d`), and its name is pinned over it
//! (`Document::pin3d`). The buttons ease between ball and stick, space filling and sticks. The panel is the page's.

use ruin::view3d::scene::Shape;
use ruin::view3d::{Camera, Color, Draw3d, Fit, Px, Stroke, Vec3, World};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// Degrees the view turns per pixel dragged, and a second on its own while it isn't held.
const DRAG_TURN: f32 = 0.4;
const DRIFT: f32 = 9.0;
/// Pixels a press moves before it's a drag rather than a click.
const SLOP: f32 = 4.0;
/// How far the floor and its shadow are under the molecule, in ångströms.
const FLOOR: f32 = 4.6;

#[derive(Clone, Copy, PartialEq)]
enum El {
    C,
    N,
    O,
    H,
}

use El::{C, H, N, O};

impl El {
    fn color(self) -> Color {
        match self {
            C => Color::from_hex(0x737b8c),
            N => Color::from_hex(0x4a80ff),
            O => Color::from_hex(0xec4a3e),
            H => Color::from_hex(0xeef1f5),
        }
    }

    fn name(self) -> &'static str {
        match self {
            C => "Carbon",
            N => "Nitrogen",
            O => "Oxygen",
            H => "Hydrogen",
        }
    }

    /// Its radius in each style: ball and stick, space filling (its van der Waals radius) and sticks.
    fn radius(self) -> [f32; 3] {
        match self {
            C => [0.40, 1.70, 0.15],
            N => [0.38, 1.55, 0.15],
            O => [0.38, 1.52, 0.15],
            H => [0.25, 1.10, 0.15],
        }
    }
}

struct Atom {
    name: &'static str,
    el: El,
    at: Vec3,
    ring: &'static str,
}

const fn atom(name: &'static str, el: El, at: Vec3, ring: &'static str) -> Atom {
    Atom { name, el, at, ring }
}

/// Caffeine, in ångströms: the purine rings flat in the xy plane, the methyl groups' hydrogens out of it.
const ATOMS: [Atom; 24] = [
    atom("C5", C, [0.71, 0.442, 0.0], "Both"),
    atom("C6", C, [-0.503, 1.14, 0.0], "Pyrimidine"),
    atom("N1", N, [-1.72, 0.442, 0.0], "Pyrimidine"),
    atom("C2", C, [-1.72, -0.958, 0.0], "Pyrimidine"),
    atom("N3", N, [-0.503, -1.66, 0.0], "Pyrimidine"),
    atom("C4", C, [0.71, -0.958, 0.0], "Both"),
    atom("N7", N, [2.04, 0.875, 0.0], "Imidazole"),
    atom("C8", C, [2.86, -0.258, 0.0], "Imidazole"),
    atom("N9", N, [2.04, -1.39, 0.0], "Imidazole"),
    atom("O2", O, [-2.78, -1.57, 0.0], "Outside them"),
    atom("O6", O, [-0.503, 2.37, 0.0], "Outside them"),
    atom("C1′", C, [-2.99, 1.18, 0.0], "Methyl on N1"),
    atom("C3′", C, [-0.503, -3.13, 0.0], "Methyl on N3"),
    atom("C7′", C, [2.5, 2.27, 0.0], "Methyl on N7"),
    atom("H8", H, [3.94, -0.258, 0.0], "Outside them"),
    atom("H1a", H, [-3.82, 0.469, 0.0], "Outside them"),
    atom("H1b", H, [-3.05, 1.8, 0.89], "Outside them"),
    atom("H1c", H, [-3.05, 1.8, -0.89], "Outside them"),
    atom("H3a", H, [0.011, -3.49, 0.89], "Outside them"),
    atom("H3b", H, [-1.53, -3.49, 0.0], "Outside them"),
    atom("H3c", H, [0.011, -3.49, -0.89], "Outside them"),
    atom("H7a", H, [1.76, 2.89, 0.514], "Outside them"),
    atom("H7b", H, [3.45, 2.34, 0.514], "Outside them"),
    atom("H7c", H, [2.61, 2.62, -1.03], "Outside them"),
];

/// Its bonds: the atoms they join, and whether they're double.
const BONDS: [(usize, usize, bool); 25] = [
    (2, 3, false),
    (3, 4, false),
    (4, 5, false),
    (5, 0, true),
    (0, 1, false),
    (1, 2, false),
    (0, 6, false),
    (6, 7, false),
    (7, 8, true),
    (8, 5, false),
    (3, 9, true),
    (1, 10, true),
    (2, 11, false),
    (4, 12, false),
    (6, 13, false),
    (7, 14, false),
    (11, 15, false),
    (11, 16, false),
    (11, 17, false),
    (12, 18, false),
    (12, 19, false),
    (12, 20, false),
    (13, 21, false),
    (13, 22, false),
    (13, 23, false),
];

/// The atom picked when the page opens: N7.
const FIRST: usize = 6;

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

fn unit(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    if l > 0.0 { scale(a, 1.0 / l) } else { a }
}

/// What's drawn, to be sorted by how far it is from the eye.
enum Part {
    Ball(usize, f32),
    Rod(Vec3, Vec3, f32, El),
}

/// Where the press that may become a drag went down, and the view then.
struct Press {
    x: f32,
    y: f32,
    yaw: f32,
    pitch: f32,
    moved: bool,
}

pub struct MoleculeDemo {
    stage: Option<NodeId>,
    modes: [Option<NodeId>; 3],
    tag: Option<NodeId>,
    tag_name: Option<NodeId>,
    ball: Option<NodeId>,
    facts: [Option<NodeId>; 5],
    events: EventCursor,
    /// The style picked, and how far the drawing has eased to each.
    mode: usize,
    blend: [f32; 3],
    yaw: f32,
    pitch: f32,
    press: Option<Press>,
    picked: usize,
    last: f64,
}

impl MoleculeDemo {
    pub fn new(doc: &mut Document) -> MoleculeDemo {
        doc.set_event_log(true);
        let id = |doc: &Document, s: &str| doc.element_by_id(s);
        let mut demo = MoleculeDemo {
            stage: id(doc, "stage"),
            modes: ["m-balls", "m-fill", "m-sticks"].map(|s| id(doc, s)),
            tag: id(doc, "tag"),
            tag_name: id(doc, "tag-name"),
            ball: id(doc, "a-ball"),
            facts: ["a-name", "a-kind", "a-ring", "a-bonds", "a-depth"].map(|s| id(doc, s)),
            events: EventCursor::default(),
            mode: 0,
            blend: [1.0, 0.0, 0.0],
            yaw: 20.0,
            pitch: 24.0,
            press: None,
            picked: FIRST,
            last: 0.0,
        };
        demo.pick(doc, FIRST);
        demo
    }

    fn camera(&self) -> Camera {
        Camera::orbit([0.0; 3], self.yaw, self.pitch, 15.0).fov_deg(40.0)
    }

    /// What the camera keeps in view: the atoms at the size they're drawn, from the same distance all the way round.
    fn fit(&self) -> Fit {
        let balls = ATOMS.iter().map(|a| Shape::sphere(a.at, World(self.radius(a.el))));
        Fit::shapes(balls).steady().margin(Px(16.0))
    }

    fn pick(&mut self, doc: &mut Document, i: usize) {
        self.picked = i;
        let a = &ATOMS[i];
        let bonds: Vec<&str> = BONDS
            .iter()
            .filter_map(|&(x, y, _)| match () {
                _ if x == i => Some(ATOMS[y].name),
                _ if y == i => Some(ATOMS[x].name),
                _ => None,
            })
            .collect();
        let texts = [
            a.name.to_string(),
            a.el.name().to_string(),
            a.ring.to_string(),
            bonds.join(", "),
        ];
        for (n, t) in self.facts.iter().zip(texts) {
            if let Some(n) = *n {
                doc.set_text(n, &t);
            }
        }
        if let Some(n) = self.tag_name {
            doc.set_text(n, a.name);
        }
        if let Some(n) = self.ball {
            for el in [C, N, O, H] {
                doc.set_class(n, ["C", "N", "O", "H"][el as usize], el == a.el);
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
                        self.pitch = (p.pitch + (y - p.y) * DRAG_TURN).clamp(-10.0, 80.0);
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

    /// An atom's radius as the styles stand.
    fn radius(&self, el: El) -> f32 {
        let r = el.radius();
        (0..3).map(|k| r[k] * self.blend[k]).sum()
    }

    /// The molecule as `eye` sees it: atoms and half bonds, back to front, `hover` the atom under the pointer.
    fn draw(&self, d: &mut Draw3d<'_>, eye: Vec3, hover: Option<usize>) {
        // A soft shadow on the floor, darkest under the middle.
        let floor = [0.0, -FLOOR, 0.0];
        d.no_stroke();
        for (r, a) in [(6.5, 0.05), (5.2, 0.06), (4.0, 0.08), (2.8, 0.1)] {
            d.fill(Color::BLACK.with_alpha(a))
                .disc(floor, World(r))
                .normal([0.0, 1.0, 0.0]);
        }
        // Rods thin out as space filling covers them.
        let rod = 0.13 * self.blend[0] + 0.15 * self.blend[2];
        let mut parts: Vec<(f32, Part)> = Vec::new();
        for (i, a) in ATOMS.iter().enumerate() {
            // By their centers: where balls overlap, the nearer center's is drawn whole over the other.
            parts.push((dist(eye, a.at), Part::Ball(i, self.radius(a.el))));
        }
        if rod > 0.04 {
            for &(i, j, double) in &BONDS {
                let (a, b) = (&ATOMS[i], &ATOMS[j]);
                let mid = scale(add(a.at, b.at), 0.5);
                // A double bond's rods lie side by side in the rings' plane, or square to the line of sight.
                let way = unit(sub(b.at, a.at));
                let side = unit(cross(way, [0.0, 0.0, 1.0]));
                let (offsets, r) = if double && self.blend[2] < 0.5 {
                    (vec![0.13, -0.13], rod * 0.62)
                } else {
                    (vec![0.0], rod)
                };
                for off in offsets {
                    let o = scale(side, off);
                    for (from, el, way) in [(a.at, a.el, way), (b.at, b.el, scale(way, -1.0))] {
                        // From just inside its ball's surface, so a rod drawn after the ball never covers it.
                        let ball = self.radius(el);
                        let skip = (ball * ball - off * off - r * r).max(0.0).sqrt() * 0.92;
                        // Nothing of it shows when the ball reaches past the bond's middle.
                        if skip >= dist(a.at, mid) {
                            continue;
                        }
                        let (p, q) = (add(add(from, o), scale(way, skip)), add(mid, o));
                        parts.push((dist(eye, scale(add(p, q), 0.5)), Part::Rod(p, q, r, el)));
                    }
                }
            }
        }
        parts.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, part) in parts {
            match part {
                Part::Ball(i, r) => {
                    let a = &ATOMS[i];
                    d.pick(i as u64).fill(a.el.color());
                    if i == self.picked {
                        d.stroke(Stroke::px(2.5).color(Color::from_hex(0xf6c46a)));
                    } else if hover == Some(i) {
                        d.stroke(Stroke::px(1.5).color(Color::WHITE.with_alpha(0.8)));
                    } else {
                        d.no_stroke();
                    }
                    d.sphere(a.at, World(r));
                    d.no_pick();
                }
                Part::Rod(p, q, r, el) => {
                    d.no_stroke().fill(el.color()).capsule(p, q, World(r));
                }
            }
        }
    }
}

fn dist(a: Vec3, b: Vec3) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

impl crate::samples::App for MoleculeDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(stage) = self.stage else { return };
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        self.input(doc);
        // It turns on its own until it's held or the pointer rests on it.
        if self.press.is_none() && doc.hovered(User::FIRST) != Some(stage) {
            self.yaw += DRIFT * dt;
        }
        let k = 1.0 - (-dt * 7.0).exp();
        for (m, b) in self.blend.iter_mut().enumerate() {
            let to = if m == self.mode { 1.0 } else { 0.0 };
            *b += (to - *b) * k;
        }
        doc.set_camera3d(stage, self.camera());
        doc.fit_camera3d(stage, self.fit());
        let cam = doc.view3d(stage).map_or(self.camera(), |v| v.camera);
        // The light, above and to the left of the camera and a little in front of it.
        let forward = unit(sub(cam.target, cam.eye));
        let right = unit(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let light = add(add(scale(right, -0.5), scale(up, 0.85)), scale(forward, -1.0));
        let hover = doc
            .pointer(User::FIRST)
            .and_then(|p| doc.pick3d(stage, p.x, p.y))
            .map(|i| i as usize);
        doc.draw3d(stage, |d| {
            d.light(light);
            self.draw(d, cam.eye, hover);
        });
        // The picked atom's name rides just over its ball.
        let a = &ATOMS[self.picked];
        let top = add(a.at, scale(up, self.radius(a.el)));
        if let Some(tag) = self.tag {
            doc.pin3d(tag, stage, top, (0.5, 1.0));
        }
        if let Some(n) = self.facts[4] {
            let depth = dot(sub(a.at, cam.target), forward);
            doc.set_text(n, &format!("{depth:+.2} Å"));
        }
    }
}

//! The planet's 3D: the stage is a box of the page made a 3D view (`Document::set_camera`) showing a scene
//! (`Document::scene3d_mut`), built once: the planet and its moons as lit spheres, each moon a group holding its
//! sphere and its name, and the lines: the planet's grid, its rings and the moons' orbits. Each frame the app only
//! moves what moves: each moon's group along its orbit, and the group of meridians round the planet's axis; it
//! draws nothing itself. Where a line passes behind a solid, Sprig draws it faded (`hidden-line-opacity`), so the
//! grid's far side shows through the planet and an orbit shows where it goes behind it. The buttons fade those
//! parts, leave them out or draw them whole.
//!
//! The planet's color and the picked moon's gold come from the page (`var(--planet)`, `var(--gold)`). It turns
//! slowly on its own until the pointer is on it. Drag to turn it; a click picks the moon under the pointer
//! (`Document::pick_scene3d`), and the panel follows it. The moon under the pointer, and the picked one, are
//! outlined by overrides (`Scene::set_override`), over the moons' own looks.

use sprig::view3d::scene::{Scene, SceneNode, Shape, Style, Transform};
use sprig::view3d::{Camera, Color, Px, Vec3, World};
use sprig::{Document, EventCursor, EventKind, NodeId, User};

/// Degrees the view turns per pixel dragged, and a second on its own while it isn't held.
pub const DRAG_TURN: f32 = 0.35;
pub const DRIFT: f32 = 5.0;
/// Pixels a press moves before it's a drag rather than a click.
pub const SLOP: f32 = 4.0;
/// The planet's radius, and its axis's tilt from the orbits' plane, in degrees.
pub const RADIUS: f32 = 2.5;
pub const TILT: f32 = 24.0;
/// Seconds the planet takes to turn once.
pub const DAY: f32 = 40.0;

pub struct Moon {
    pub name: &'static str,
    pub kind: &'static str,
    pub class: &'static str,
    pub color: u32,
    /// Its orbit's radius and its own, in planet radii and scene units.
    pub orbit: f32,
    pub size: f32,
    /// Seconds once round; less than 0 goes the other way.
    pub period: f32,
    /// The orbit's tilt, in degrees, and where it crosses the planet's plane going up.
    pub tilt: f32,
    pub node: f32,
    /// Where it is when the page opens, in degrees round its orbit.
    pub phase: f32,
}

pub const MOONS: [Moon; 4] = [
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
pub const SHARES: [f32; 3] = [0.28, 0.0, 1.0];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn dist(a: Vec3, b: Vec3) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

/// `v` turned `deg` degrees round unit axis `k`.
pub fn turn(v: Vec3, k: Vec3, deg: f32) -> Vec3 {
    let (s, c) = deg.to_radians().sin_cos();
    add(add(scale(v, c), scale(cross(k, v), s)), scale(k, dot(k, v) * (1.0 - c)))
}

impl Moon {
    /// Its orbit's plane: the line it crosses the planet's plane on, and the normal.
    pub fn plane(&self) -> (Vec3, Vec3) {
        let (s, c) = self.node.to_radians().sin_cos();
        let across = [c, 0.0, -s];
        (across, turn([0.0, 1.0, 0.0], across, self.tilt))
    }

    /// Where it is at `time`.
    pub fn at(&self, time: f32) -> Vec3 {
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

/// A moon's nodes: its group, moved along its orbit, its sphere and name in it, and its orbit.
struct MoonNodes {
    group: SceneNode,
    ball: SceneNode,
    label: SceneNode,
    orbit: SceneNode,
}

/// The scene's nodes the app changes.
struct Nodes {
    /// The planet and the moons' groups, drawn back to front.
    bodies: SceneNode,
    planet: SceneNode,
    moons: Vec<MoonNodes>,
    /// What holds the lines, with their hidden parts' share; the meridians, turning with the planet.
    lines: SceneNode,
    meridians: SceneNode,
}

/// Stroke `color` at `alpha`, `width` pixels wide.
fn stroke(color: Color, alpha: f32, width: f32) -> Style {
    Style::new().stroke(color.with_alpha(alpha)).stroke_width(Px(width))
}

/// The planet's axis, and a direction square to it its meridians turn from.
fn axis() -> (Vec3, Vec3) {
    let (s, c) = TILT.to_radians().sin_cos();
    ([-s, c, 0.0], [c, s, 0.0])
}

/// Builds Veyra's scene: what doesn't move is placed once and for all.
fn build(scene: &mut Scene) -> Nodes {
    let white = Color::WHITE;
    // The sun, off to the left of where the view starts and a little above.
    scene.set_light([-1.0, 0.3, 0.55]);
    // The orbits are dashed, but for the picked moon's.
    scene.set_material(
        "orbit",
        stroke(Color::from_hex(0x8fb8e8), 0.45, 1.0).dash(Px(5.0), Px(4.0)),
    );
    // Stars, far off all round: neither outlined nor picked.
    let stars = scene.add(Shape::group());
    scene.set_property(stars, "stroke", "none").unwrap();
    scene.set_property(stars, "pointer-events", "none").unwrap();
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
        let star = Shape::disc(scale([r * c, z, r * s], 140.0), Px(0.6 + h(4))).facing_camera();
        let star = scene.add_to(stars, star).unwrap();
        scene.set_style(star, Style::new().fill(white.with_alpha(0.25 + 0.5 * h(3))));
    }
    // The planet and its moons, each moon a group holding its sphere and its name over it.
    let bodies = scene.add(Shape::group());
    scene.set_property(bodies, "stroke", "none").unwrap();
    let planet = scene.add_to(bodies, Shape::sphere([0.0; 3], World(RADIUS))).unwrap();
    scene.set_property(planet, "fill", "var(--planet)").unwrap();
    scene.set_property(planet, "pointer-events", "none").unwrap();
    let mut moons = Vec::new();
    // The lines, after the solids, so their hidden parts are drawn faded over them; nothing in them is picked.
    let lines = scene.add(Shape::group());
    scene.set_property(lines, "pointer-events", "none").unwrap();
    let (axis, e1) = axis();
    // Latitudes every 30 degrees, and meridians every 30, in a group that turns with the planet.
    let grid = scene.add_to(lines, Shape::group()).unwrap();
    scene.set_style(grid, stroke(white, 0.3, 1.0));
    for lat in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
        let (s, c) = lat.to_radians().sin_cos();
        scene.add_to(
            grid,
            Shape::ring(scale(axis, RADIUS * s), World(RADIUS * c)).normal(axis),
        );
    }
    let meridians = scene.add_to(grid, Shape::group()).unwrap();
    for k in 0..6 {
        let normal = turn(e1, axis, k as f32 * 30.0);
        scene.add_to(meridians, Shape::ring([0.0; 3], World(RADIUS)).normal(normal));
    }
    // The rings, in the planet's plane.
    for (r, w, a) in [(1.4, 2.5, 0.3), (1.55, 4.0, 0.55), (1.72, 3.0, 0.45), (1.86, 1.5, 0.3)] {
        let ring = scene
            .add_to(lines, Shape::ring([0.0; 3], World(RADIUS * r)).normal(axis))
            .unwrap();
        scene.set_style(ring, stroke(Color::from_hex(0xe8d3a8), a, w));
    }
    // The orbits, each in its moon's plane.
    let orbits = scene.add_to(lines, Shape::group()).unwrap();
    for m in &MOONS {
        let group = scene.add_to(bodies, Shape::group()).unwrap();
        let ball = scene.add_to(group, Shape::sphere([0.0; 3], World(m.size))).unwrap();
        scene.set_name(ball, Some(m.name));
        scene.set_class(ball, "moon", true);
        scene.set_style(ball, Style::new().fill(Color::from_hex(m.color)));
        let label = Shape::text([0.0, m.size + 0.35, 0.0], m.name, Px(13.0));
        let label = scene.add_to(group, label).unwrap();
        scene.set_class(label, "name", true);
        let (_, n) = m.plane();
        let orbit = scene
            .add_to(orbits, Shape::ring([0.0; 3], World(m.orbit * RADIUS)).normal(n))
            .unwrap();
        scene.use_material(orbit, Some("orbit"));
        moons.push(MoonNodes {
            group,
            ball,
            label,
            orbit,
        });
    }
    Nodes {
        bodies,
        planet,
        moons,
        lines,
        meridians,
    }
}

pub struct OrbitsDemo {
    stage: Option<NodeId>,
    modes: [Option<NodeId>; 3],
    ball: Option<NodeId>,
    facts: [Option<NodeId>; 6],
    events: EventCursor,
    nodes: Option<Nodes>,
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
        let stage = id(doc, "stage");
        let nodes = stage.and_then(|s| doc.scene3d_mut(s)).map(build);
        let mut demo = OrbitsDemo {
            stage,
            modes: ["h-faded", "h-gone", "h-shown"].map(|s| id(doc, s)),
            ball: id(doc, "m-ball"),
            facts: ["m-name", "m-kind", "m-orbit", "m-period", "m-tilt", "m-now"].map(|s| id(doc, s)),
            events: EventCursor::default(),
            nodes,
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

    /// The moon whose sphere or name is `node`.
    fn moon_of(&self, node: SceneNode) -> Option<usize> {
        let nodes = self.nodes.as_ref()?;
        nodes.moons.iter().position(|m| m.ball == node || m.label == node)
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
                        && let Some(i) = self
                            .stage
                            .and_then(|s| doc.pick_scene3d(s, p.x, p.y))
                            .and_then(|n| self.moon_of(n))
                    {
                        self.pick(doc, i);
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

    /// Moves what moves to where it is at `time`, as `eye` sees it, `hover` the moon under the pointer.
    fn update(&self, scene: &mut Scene, time: f32, eye: Vec3, hover: Option<usize>) {
        let Some(n) = &self.nodes else { return };
        // The planet and the moons, back to front, each moon's group where it is now.
        let mut bodies: Vec<(f32, SceneNode)> = vec![(dist(eye, [0.0; 3]), n.planet)];
        for (m, nodes) in MOONS.iter().zip(&n.moons) {
            let at = m.at(time);
            scene.set_transform(nodes.group, Transform::translate(at));
            bodies.push((dist(eye, at), nodes.group));
        }
        bodies.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, node) in bodies {
            scene.move_to(node, Some(n.bodies));
        }
        // The picked moon outlined in gold and named in it, the one under the pointer in white.
        for (i, nodes) in n.moons.iter().enumerate() {
            let white = Style::new().fill(Color::WHITE.with_alpha(0.85));
            let (ball, label, orbit) = if i == self.picked {
                let mut ball = Style::new().stroke_width(Px(2.0));
                ball.set("stroke", "var(--gold)").unwrap();
                let mut label = Style::new();
                label.set("fill", "var(--gold)").unwrap();
                // Its orbit brighter, and solid where the others are dashed.
                let mut orbit = Style::new().stroke_width(Px(1.5)).opacity(0.9);
                orbit.set("stroke", "var(--gold)").unwrap();
                orbit.set("stroke-dasharray", "none").unwrap();
                (ball, label, orbit)
            } else if hover == Some(i) {
                (stroke(Color::WHITE, 0.8, 1.5), white, Style::new())
            } else {
                (Style::new(), white, Style::new())
            };
            scene.set_override(nodes.ball, ball);
            scene.set_style(nodes.label, label);
            scene.set_style(nodes.orbit, orbit);
        }
        // The meridians turn with the planet, and the lines' hidden parts are as faded as the mode says.
        let (axis, _) = axis();
        scene.set_transform(n.meridians, Transform::IDENTITY.rotate(axis, 360.0 * time / DAY));
        if let Some(lines) = scene.style_mut(n.lines) {
            lines.hidden_line_opacity = Some(self.share);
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
            .and_then(|p| doc.pick_scene3d(stage, p.x, p.y))
            .and_then(|n| self.moon_of(n));
        let t = time as f32;
        if let Some(scene) = doc.scene3d_mut(stage) {
            self.update(scene, t, cam.eye, hover);
        }
        // Where the picked moon is now, round its orbit from where it crosses the planet's plane going up.
        let m = &MOONS[self.picked];
        if let Some(n) = self.facts[5] {
            let a = (m.phase + 360.0 * t / m.period).rem_euclid(360.0);
            doc.set_text(n, &format!("{a:03.0}°"));
        }
    }
}

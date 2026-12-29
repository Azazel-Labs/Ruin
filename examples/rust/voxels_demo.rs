//! The island of examples/voxels.html: ground made of voxels ([`Voxels`]) that's dug, built on and smoothed by hand.
//!
//! [`Island`] says how deep each point is inside the ground and what's there, from a seed: hills round a bay, a mountain,
//! layers of soil and rock with gold in them, and caves. The app fills the grid with it once and then only changes it
//! where the pointer works: `Document::ray3d` gives the ray under the pointer, `Voxels::hit` where that meets the ground,
//! and `dig`, `build` and `smooth` change it there. Ruin finds the surface again only in the part that changed. The trees
//! stand on whatever is under them, and fall when it's dug away; the sea is a block of glass, so a pit dug below it floods.
//!
//! A drag that starts on the sky, or anywhere with Shift held or the Turn tool, turns the island; two fingers turn, move
//! and zoom it. The tools are radio buttons of the page's, which the app reads.

use ruin::document::Key;
use ruin::view3d::{Camera, Color, Draw3d, Fit, Mesh, Model3d, Stroke, Vec3, Voxel, VoxelHit, Voxels, World};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// The island's box: cells a unit wide, a unit to a meter, the sea at 0.
const CELLS: [usize; 3] = [96, 44, 96];
const LOW: Vec3 = [-48.0, -18.0, -48.0];
/// Degrees it turns per pixel dragged.
const TURN: f32 = 0.35;
/// How fast a brush digs and builds, in brush sizes a second.
const SPEED: f32 = 2.4;
/// How long a press waits before it works the ground, for a second finger to make it a pinch instead.
const WAIT: f32 = 0.07;
const SUN: Vec3 = [0.5, 0.75, 0.55];

/// What the ground is made of: a name, the page's class for it, and its color.
const STUFF: [(&str, &str, u32); 7] = [
    ("Grass", "grass", 0x6f9f45),
    ("Sand", "sand", 0xdcc48a),
    ("Soil", "soil", 0x86613f),
    ("Stone", "stone", 0x8b8f94),
    ("Slate", "slate", 0x5a6070),
    ("Gold", "gold", 0xf0b429),
    ("Snow", "snow", 0xf2f6fa),
];
const GRASS: usize = 0;
const SAND: usize = 1;
const SOIL: usize = 2;
const STONE: usize = 3;
const SLATE: usize = 4;
const GOLD: usize = 5;
const SNOW: usize = 6;

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| a[k] + b[k])
}

fn along(a: Vec3, way: Vec3, by: f32) -> Vec3 {
    [0, 1, 2].map(|k| a[k] + way[k] * by)
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

fn length(a: Vec3) -> f32 {
    a.iter().map(|v| v * v).sum::<f32>().sqrt()
}

/// From 0 at `a` to 1 at `b`, easing in and out.
fn step(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What the ground is before anyone touches it.
struct Island {
    seed: u32,
}

impl Island {
    /// A number from 0 to 1 for a point of a whole-numbered grid.
    fn chance(&self, x: i32, y: i32, z: i32) -> f32 {
        let mut h = self.seed.wrapping_mul(0x9e37_79b9);
        for v in [x, y, z] {
            h = (h ^ v as u32).wrapping_mul(0x85eb_ca6b);
            h ^= h >> 15;
        }
        (h.wrapping_mul(0xc2b2_ae35) >> 8) as f32 / (1 << 24) as f32
    }

    /// Smooth noise from -1 to 1, `size` units from bump to bump.
    fn noise(&self, p: Vec3, size: f32) -> f32 {
        let q = p.map(|v| v / size);
        let c = q.map(|v| v.floor() as i32);
        let t = [0, 1, 2].map(|k| step(0.0, 1.0, q[k] - c[k] as f32));
        let mut sum = 0.0;
        for i in 0..8 {
            let on = [i & 1, i >> 1 & 1, i >> 2];
            let share: f32 = (0..3).map(|k| if on[k] == 1 { t[k] } else { 1.0 - t[k] }).product();
            sum += share * self.chance(c[0] + on[0], c[1] + on[1], c[2] + on[2]);
        }
        sum * 2.0 - 1.0
    }

    /// How high the ground is at `x`, `z`, and how much of that is the mountain.
    fn height(&self, x: f32, z: f32) -> (f32, f32) {
        let at = |size: f32, k: f32| self.noise([x, k, z], size);
        let from = (x + 12.0).hypot(z - 15.0) + at(17.0, 0.5) * 7.0;
        let land = step(56.0, 26.0, from);
        let hills = at(21.0, 90.5) * 3.5 + at(9.0, 40.5) * 1.3;
        let (px, pz) = (x + 15.0 + at(14.0, 7.5) * 4.0, z + 8.0 + at(14.0, 8.5) * 4.0);
        let peak = (-(px * px + pz * pz) / 260.0).exp() * (18.0 + at(6.0, 70.5) * 3.0);
        (-7.0 + land * (11.5 + hills) + peak, peak)
    }

    /// The ground at `p`, where it's `high` and `peak` of that the mountain.
    fn voxel(&self, p: Vec3, (high, peak): (f32, f32)) -> Voxel {
        let down = high - p[1];
        // Rough where it's steep, so the mountain has ledges.
        let mut depth = down * 0.75 + if peak > 2.0 { self.noise(p, 6.5) * 1.6 } else { 0.0 };
        if depth > -2.0 {
            // Caves are where two noises are both near 0: long tunnels. They keep off the shore.
            let (a, b) = (self.noise(p, 15.0), self.noise(add(p, [90.0; 3]), 15.0));
            let wall = (a.hypot(b) - 0.17) * 12.0;
            depth = depth.min(wall.max(4.0 - high.max(0.0)));
        }
        Voxel::new(depth, self.color(p, high, down))
    }

    fn color(&self, p: Vec3, high: f32, down: f32) -> Color {
        let rough = self.noise(p, 7.0);
        let stuff = if down > 4.5 && self.noise(add(p, [0.0, 50.0, 0.0]), 5.0) > 0.5 {
            GOLD
        } else if down < 1.9 && high > 17.0 + rough * 2.0 {
            SNOW
        } else if down < 1.9 && high > 1.6 + rough * 0.4 && high < 13.0 + rough * 2.0 {
            GRASS
        } else if down < 4.0 && high < 1.8 {
            SAND
        } else if down < 5.0 + rough * 1.5 && high < 13.0 {
            SOIL
        } else if p[1] > -7.0 + rough * 1.5 + p[0] * 0.08 {
            STONE
        } else {
            SLATE
        };
        // Rock lies in bands; the rest is a little uneven.
        let shade = match stuff {
            STONE | SLATE => 0.95 + 0.09 * (p[1] * 1.9 + rough * 2.5 + p[0] * 0.15).sin(),
            GOLD => 1.0,
            _ => 0.97 + 0.07 * self.noise(p, 2.7),
        };
        let c = Color::from_hex(STUFF[stuff].2);
        Color::rgba(c.r * shade, c.g * shade, c.b * shade, 1.0)
    }

    fn fill(&self, ground: &mut Voxels) {
        // Points come row by row, x first: each column's height is worked out once a layer.
        let wide = CELLS[0] + 1;
        let place = |k: usize, i: usize| LOW[k] + i as f32;
        let high: Vec<(f32, f32)> = (0..wide * (CELLS[2] + 1))
            .map(|i| self.height(place(0, i % wide), place(2, i / wide)))
            .collect();
        ground.fill(|p| {
            let (x, z) = ((p[0] - LOW[0]).round() as usize, (p[2] - LOW[2]).round() as usize);
            self.voxel(p, high[x + wide * z])
        });
    }
}

/// A tree: where it stands, how big it is, and how fast it's falling.
struct Tree {
    at: Vec3,
    size: f32,
    /// How high the ground under it is, if there's any.
    ground: Option<f32>,
    fall: f32,
}

/// A fir: a trunk, and cones over each other.
fn fir() -> Model3d {
    let cone = |low: f32, high: f32, r: f32, color: u32| {
        let n = 9;
        let (mut points, mut normals, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..n {
            let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            points.extend([[r * c, low, r * s], [0.0, high, 0.0], [0.0, low + 0.15, 0.0]]);
            normals.extend([[c, 0.5, s], [c, 0.5, s], [0.0, -1.0, 0.0]]);
            let (a, b) = (i * 3, (i + 1) % n * 3);
            triangles.extend([[a, a + 1, b], [a, b, a + 2]]);
        }
        let color = vec![Color::from_hex(color); points.len()];
        std::sync::Arc::new(Mesh::new(points, triangles).normals(normals).colors(color).matte())
    };
    Model3d::record(|d| {
        d.light(SUN).no_stroke().fill(Color::from_hex(0x6b4a30));
        d.capsule([0.0, -0.8, 0.0], [0.0, 1.0, 0.0], World(0.28));
        d.fill(Color::WHITE);
        d.mesh(&cone(0.7, 3.0, 1.55, 0x3f7d43));
        d.mesh(&cone(1.8, 4.0, 1.25, 0x4a8c49));
        d.mesh(&cone(2.9, 5.0, 0.9, 0x5a9c50));
    })
}

/// A press on the stage.
struct Press {
    at: [f32; 2],
    /// Whether it turns the island rather than works the ground, and for how long it's been held.
    turns: bool,
    held: f32,
    worked: bool,
}

pub struct VoxelsDemo {
    stage: Option<NodeId>,
    tools: [Option<NodeId>; 4],
    stuffs: [Option<NodeId>; 4],
    size: Option<NodeId>,
    under: [Option<NodeId>; 4],
    events: EventCursor,
    island: Island,
    ground: Voxels,
    fir: Model3d,
    trees: Vec<Tree>,
    /// What it's built with, of [`STUFF`].
    stuff: usize,
    press: Option<Press>,
    /// Which way the ground faces under the pointer, evened out, for the ring drawn there.
    facing: Vec3,
    /// The camera: what it looks at and how many times nearer than it all fits, each easing to where it's going.
    at: [Vec3; 2],
    zoom: [f32; 2],
    yaw: f32,
    pitch: f32,
    last: f64,
}

/// What it turns round: the middle of the island's box, a little low, which clears the tools.
const MIDDLE: Vec3 = [0.0, -8.0, 0.0];
/// What can be built with, as the page's swatches are.
const BUILDS: [usize; 4] = [GRASS, SAND, STONE, GOLD];

impl VoxelsDemo {
    pub fn new(doc: &mut Document) -> VoxelsDemo {
        doc.set_event_log(true);
        let id = |s: &str| doc.element_by_id(s);
        let mut demo = VoxelsDemo {
            stage: id("stage"),
            tools: ["t-dig", "t-build", "t-smooth", "t-turn"].map(id),
            stuffs: ["s-grass", "s-sand", "s-stone", "s-gold"].map(id),
            size: id("size"),
            under: ["under", "under-is", "under-name", "under-high"].map(id),
            events: EventCursor::default(),
            island: Island { seed: 7 },
            ground: Voxels::new(CELLS, 1.0).at(LOW).walls(true),
            fir: fir(),
            trees: Vec::new(),
            stuff: STONE,
            press: None,
            facing: [0.0, 1.0, 0.0],
            at: [MIDDLE; 2],
            zoom: [1.27; 2],
            yaw: 32.0,
            pitch: 30.0,
            last: 0.0,
        };
        demo.settle();
        demo
    }

    /// Makes the island and plants its trees.
    fn settle(&mut self) {
        self.island.fill(&mut self.ground);
        self.trees.clear();
        for i in 0..150 {
            let of = |k: i32| self.island.chance(i, k, 900);
            let (x, z) = (of(0) * 92.0 - 46.0, of(1) * 92.0 - 46.0);
            let high = self.island.height(x, z).0;
            let slope = (self.island.height(x + 1.0, z).0 - high).hypot(self.island.height(x, z + 1.0).0 - high);
            if (2.4..11.0).contains(&high) && slope < 0.7 {
                self.trees.push(Tree {
                    at: [x, high, z],
                    size: 0.65 + of(2) * 0.5,
                    ground: None,
                    fall: 0.0,
                });
            }
        }
        self.root();
        // One over a cave's mouth has nothing under it.
        self.trees
            .retain(|t| t.ground.is_some_and(|g| (g - t.at[1]).abs() < 1.5));
        for t in &mut self.trees {
            t.at[1] = t.ground.unwrap_or(t.at[1]);
        }
    }

    /// Finds the ground under the trees again.
    fn root(&mut self) {
        for t in &mut self.trees {
            // From within the tree, so one in a cave stands on its floor; from over it where it's been buried.
            let from = |up: f32| self.ground.hit(along(t.at, [0.0, 1.0, 0.0], up), [0.0, -1.0, 0.0]);
            let buried = self
                .ground
                .voxel(along(t.at, [0.0, 1.0, 0.0], 1.0))
                .is_some_and(|v| v.depth > 0.0);
            t.ground = from(if buried { 60.0 } else { 1.0 }).map(|h| h.at[1]);
        }
    }

    fn tool(&self, doc: &Document) -> usize {
        let on = |n: &Option<NodeId>| n.is_some_and(|n| doc.checked(n) == Some(true));
        self.tools.iter().position(on).unwrap_or(0)
    }

    /// The brush's radius.
    fn radius(&self, doc: &Document) -> f32 {
        self.size.and_then(|n| doc.range(n)).map_or(5.0, |r| r.3 as f32)
    }

    /// Where on the ground page point `at` is.
    fn on(&self, doc: &Document, at: [f32; 2]) -> Option<VoxelHit> {
        let [eye, way] = doc.ray3d(self.stage?, at[0], at[1])?;
        self.ground.hit(eye, way)
    }

    /// Works the ground under page point `at` for `dt` seconds.
    fn work(&mut self, doc: &Document, at: [f32; 2], dt: f32) {
        let Some(hit) = self.on(doc, at) else { return };
        let r = self.radius(doc);
        // The brush is a ball that reaches just past the surface, so it wears it away a little at a time.
        let past = r - (r * SPEED * dt).min(r);
        match self.tool(doc) {
            0 => self.ground.dig(along(hit.at, hit.normal, past), r),
            1 => {
                let color = Color::from_hex(STUFF[self.stuff].2);
                self.ground.build(along(hit.at, hit.normal, -past), r, color);
            }
            _ => self.ground.smooth(hit.at, r * 1.3, 1.0 - (-dt * 14.0).exp()),
        }
        self.root();
    }

    fn turn(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * TURN;
        self.pitch = (self.pitch + dy * TURN).clamp(4.0, 85.0);
    }

    /// Comes `by` times nearer, to the ground under page point `at`.
    fn nearer(&mut self, doc: &Document, by: f32, at: [f32; 2]) {
        let to = (self.zoom[1] * by).clamp(0.8, 7.0);
        let by = to / self.zoom[1];
        self.zoom[1] = to;
        self.at[1] = if by > 1.0 {
            let on = self.on(doc, at).map_or(self.at[1], |h| h.at);
            mix(self.at[1], on, 1.0 - 1.0 / by)
        } else {
            mix(MIDDLE, self.at[1], by * by)
        };
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                EventKind::Press { x, y } if Some(e.node) == self.stage => {
                    let at = [x, y];
                    let turns = self.tool(doc) == 3 || doc.modifiers(User::FIRST).shift || self.on(doc, at).is_none();
                    self.press = Some(Press {
                        at,
                        turns,
                        held: 0.0,
                        worked: false,
                    });
                }
                EventKind::Drag { x, y } => {
                    if let Some(p) = &mut self.press {
                        let was = std::mem::replace(&mut p.at, [x, y]);
                        if p.turns {
                            self.turn(x - was[0], y - was[1]);
                        }
                    }
                }
                EventKind::Release => {
                    // A click is a short dig.
                    if let Some(p) = self.press.take()
                        && !p.turns
                        && !p.worked
                    {
                        self.work(doc, p.at, 0.2);
                    }
                }
                EventKind::Wheel { x, y, dy, .. } => self.nearer(doc, (-dy * 0.0015).exp(), [x, y]),
                EventKind::Gesture(g) => {
                    self.press = None;
                    self.turn(g.pan.0, g.pan.1);
                    self.yaw += g.rotation;
                    self.nearer(doc, g.scale, [g.x, g.y]);
                }
                EventKind::Key { key, .. } if Some(e.node) == self.stage => match key {
                    Key::Left => self.turn(20.0, 0.0),
                    Key::Right => self.turn(-20.0, 0.0),
                    Key::Up => self.turn(0.0, 12.0),
                    Key::Down => self.turn(0.0, -12.0),
                    Key::PageUp => self.zoom[1] = (self.zoom[1] * 1.25).min(7.0),
                    Key::PageDown => self.nearer(doc, 0.8, [0.0; 2]),
                    _ => {}
                },
                EventKind::Activated if doc.attr(e.node, "id") == Some("new") => {
                    self.island.seed += 1;
                    self.settle();
                }
                _ => {}
            }
        }
        // Picking what to build with picks the tool that does.
        let on = |n: &Option<NodeId>| n.is_some_and(|n| doc.checked(n) == Some(true));
        if let Some(k) = self.stuffs.iter().position(on)
            && BUILDS[k] != self.stuff
        {
            self.stuff = BUILDS[k];
            if let Some(n) = self.tools[1] {
                doc.set_checked(n, true);
            }
        }
    }

    /// Lets the trees fall onto what's under them.
    fn drop_trees(&mut self, dt: f32) {
        for t in &mut self.trees {
            let floor = t.ground.unwrap_or(LOW[1] - 40.0);
            t.fall += 30.0 * dt;
            t.at[1] -= t.fall * dt;
            if t.at[1] <= floor {
                (t.at[1], t.fall) = (floor, 0.0);
            }
        }
        // They don't live under the sea.
        self.trees.retain(|t| t.at[1] > -3.0);
    }

    fn camera(&self, size: [f32; 2]) -> Camera {
        let camera = |at: Vec3, far: f32| Camera::orbit(at, self.yaw, self.pitch, far).fov_deg(30.0);
        let whole = Fit::block(MIDDLE, CELLS.map(|c| c as f32)).steady();
        let c = camera(MIDDLE, 100.0).fitted(size, &whole, &[]);
        let far = length(along(c.eye, c.target, -1.0));
        camera(self.at[0], far / self.zoom[0])
    }

    fn draw(&self, d: &mut Draw3d<'_>, brush: Option<(VoxelHit, f32)>) {
        d.light(SUN);
        d.voxels(&self.ground);
        for t in &self.trees {
            d.model(&self.fir).at(t.at).stretch([t.size; 3]);
        }
        // The sea, a little inside the ground's walls.
        let size = [0, 1, 2].map(|k| if k == 1 { -LOW[1] } else { CELLS[k] as f32 } - 1.0);
        d.no_stroke().fill(Color::from_hex(0x1496c4).with_alpha(0.6));
        d.block([0.0, LOW[1] / 2.0, 0.0], size);
        if let Some((hit, r)) = brush {
            d.no_fill()
                .stroke(Stroke::px(2.0).color(Color::WHITE.with_alpha(0.9)).hidden(0.35));
            d.ring(along(hit.at, self.facing, 0.2), World(r)).normal(self.facing);
        }
    }

    /// Says what's under the pointer.
    fn say(&self, doc: &mut Document, hit: Option<VoxelHit>) {
        let [Some(under), Some(is), Some(name), Some(high)] = self.under else {
            return;
        };
        doc.set_class(under, "on", hit.is_some());
        let Some(hit) = hit else { return };
        let Some(c) = self.ground.voxel(hit.at).map(|v| v.color) else {
            return;
        };
        let off = |hex: u32| {
            let o = Color::from_hex(hex);
            (c.r - o.r).powi(2) + (c.g - o.g).powi(2) + (c.b - o.b).powi(2)
        };
        if let Some(s) = STUFF.iter().min_by(|a, b| off(a.2).total_cmp(&off(b.2))) {
            doc.set_text(name, s.0);
            doc.set_attr(is, "class", Some(s.1));
        }
        doc.set_text(high, &format!("{:.0} m", hit.at[1] + 0.0));
    }
}

impl crate::samples::App for VoxelsDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(stage) = self.stage else { return };
        let dt = (time - self.last).clamp(0.0, 0.05) as f32;
        self.last = time;
        self.input(doc);
        if let Some(p) = &mut self.press
            && !p.turns
        {
            p.held += dt;
            if p.held > WAIT {
                p.worked = true;
                let at = p.at;
                self.work(doc, at, dt);
            }
        }
        self.drop_trees(dt);

        let k = 1.0 - (-dt * 14.0).exp();
        self.at[0] = mix(self.at[0], self.at[1], k);
        self.zoom[0] += (self.zoom[1] - self.zoom[0]) * k;
        let size = doc.element_rect(stage).map_or([1280.0, 720.0], |r| [r.w, r.h]);
        doc.set_camera3d(stage, self.camera(size));

        let turns = self.press.as_ref().is_some_and(|p| p.turns);
        let at = match &self.press {
            Some(p) => Some(p.at),
            None => (doc.pointer(User::FIRST).map(|p| [p.x, p.y])).filter(|_| doc.hovered(User::FIRST) == Some(stage)),
        };
        let hit = at.filter(|_| !turns).and_then(|at| self.on(doc, at));
        if let Some(h) = hit {
            self.facing = mix(self.facing, h.normal, (dt * 12.0).min(1.0));
        }
        doc.set_class(stage, "sky", hit.is_none() || self.tool(doc) == 3);
        doc.set_class(stage, "turning", turns);
        self.say(doc, hit);
        let brush = hit.filter(|_| self.tool(doc) != 3).map(|h| (h, self.radius(doc)));
        doc.draw3d(stage, |d| self.draw(d, brush));
    }
}

//! The loot screen's game: a vault seen from above at a slant, a box of the page made a 3D view
//! (`Document::set_camera3d`) that this app draws into each frame (`Document::draw3d`): the floor, the hero, the
//! packs of foes and what they dropped. The name over each item is a button of the page, made as the item drops
//! (`Document::create_element`) and gone once it's picked up.
//!
//! Where the names go is `loot_labels.rs`, which knows nothing of the page. Each frame the app says where each
//! item is seen (`Document::project3d`), lets the labels that would overlap make room, and moves the buttons there
//! (`Document::set_translate`), which restyles nothing and lays nothing out.
//!
//! Click the ground to walk, and hold to keep walking; click a pack to fight it, or a name to fetch the item. The
//! panel switches to laying the labels out afresh every frame, or not at all, to see what the rules are for.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use ruin::view3d::{Camera, Color, Draw3d, LineCap, Px, Stroke, Vec3, World};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

#[path = "loot_labels.rs"]
pub(crate) mod labels;
use labels::Labels;

/// How the camera looks at the hero: its pitch, how wide it sees, and how near and far it may zoom. It looks from far
/// off through a narrow lens, as these games do, so items hardly shift against each other as it moves.
const PITCH: f32 = 50.0;
const FOV: f32 = 12.0;
const NEAREST: f32 = 48.0;
const FARTHEST: f32 = 145.0;
const START: f32 = 82.0;
/// The vault's floor reaches this far from its middle, and is laid in tiles this wide.
const HALF: f32 = 24.0;
const TILE: f32 = 2.0;
/// How fast the hero walks, and from how far they pick up and strike.
const SPEED: f32 = 8.5;
const REACH: f32 = 0.9;
const STRIKE: f32 = 3.4;
/// Seconds an item flies before it lands, a fallen pack takes to come back, and its burst lasts.
const FLIGHT: f64 = 0.55;
const RETURN: f64 = 6.0;
const BURST: f32 = 0.5;
/// Seconds the camera has been still, and nothing was picked up, before the labels start home, and between two
/// that do.
const STILL: f32 = 0.6;
const AIMING: f64 = 1.2;
const NEXT: f64 = 0.1;
/// The most items on the floor: the oldest plain ones go first.
const MOST: usize = 110;
/// Pixels from the item to its name, and how far a name is from there before a line joins them.
const LIFT: f32 = 14.0;
const FAR_OFF: f32 = 34.0;
/// Pick ids of the packs.
const PACK: u64 = 1;

const PILLARS: [[f32; 2]; 6] = [
    [-9.0, -9.0],
    [9.0, -9.0],
    [-9.0, 9.0],
    [9.0, 9.0],
    [-19.0, 0.0],
    [19.0, 0.0],
];
const FIRES: [[f32; 2]; 4] = [[0.0, -13.0], [13.0, 0.0], [0.0, 13.0], [-13.0, 0.0]];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Gold,
    Blade,
    Armor,
    Ring,
    Potion,
}

/// How rare an item is, which is its row in the filter too.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Rarity {
    Plain,
    Magic,
    Rare,
    Legend,
}

impl Rarity {
    fn class(self) -> &'static str {
        match self {
            Rarity::Plain => "plain",
            Rarity::Magic => "magic",
            Rarity::Rare => "rare",
            Rarity::Legend => "legend",
        }
    }

    fn color(self) -> Color {
        Color::from_hex(match self {
            Rarity::Plain => 0xd8d4cc,
            Rarity::Magic => 0x7d9bff,
            Rarity::Rare => 0xffe066,
            Rarity::Legend => 0xff8a3c,
        })
    }
}

const BASES: [(&str, Kind); 14] = [
    ("Short Sword", Kind::Blade),
    ("War Axe", Kind::Blade),
    ("Bone Dagger", Kind::Blade),
    ("Ash Spear", Kind::Blade),
    ("Flanged Mace", Kind::Blade),
    ("Iron Helm", Kind::Armor),
    ("Ring Mail", Kind::Armor),
    ("Leather Boots", Kind::Armor),
    ("Tower Shield", Kind::Armor),
    ("Plated Gauntlets", Kind::Armor),
    ("Copper Ring", Kind::Ring),
    ("Jade Amulet", Kind::Ring),
    ("Healing Draught", Kind::Potion),
    ("Mana Draught", Kind::Potion),
];
const BEFORE: [&str; 8] = [
    "Jagged",
    "Glowing",
    "Sturdy",
    "Vicious",
    "Frosted",
    "Swift",
    "Blessed",
    "Smoldering",
];
const AFTER: [&str; 8] = [
    "of the Fox",
    "of Embers",
    "of Warding",
    "of the Tide",
    "of Haste",
    "of Thorns",
    "of the Owl",
    "of Marrow",
];
const FIRST: [&str; 8] = ["Grim", "Raven", "Storm", "Blood", "Dusk", "Bitter", "Hollow", "Iron"];
const SECOND: [&str; 3] = ["Fang", "Ward", "Knot"];
const LEGENDS: [(&str, Kind); 7] = [
    ("Emberwake, the Last Oath", Kind::Blade),
    ("Widow's Lantern", Kind::Ring),
    ("Crown of the Drowned King", Kind::Armor),
    ("Thornmother", Kind::Blade),
    ("The Quiet Verdict", Kind::Blade),
    ("Hide of the First Wolf", Kind::Armor),
    ("Nightglass Signet", Kind::Ring),
];

/// Rolls that are the same every time, so the sample is too.
struct Dice(u32);

impl Dice {
    /// From 0 up to 1.
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.roll() * n as f32) as usize).min(n - 1)
    }

    /// A point within `radius` of `at`, evenly spread, and on the floor.
    fn near(&mut self, at: [f32; 2], radius: f32) -> [f32; 2] {
        let (r, a) = (radius * self.roll().sqrt(), self.roll() * TAU);
        open([at[0] + r * a.cos(), at[1] + r * a.sin()])
    }
}

/// An item on the floor, or on its way there, and its name's button.
struct Item {
    key: u32,
    node: NodeId,
    name: String,
    kind: Kind,
    rarity: Rarity,
    /// What a pile of gold is worth.
    gold: u32,
    from: [f32; 2],
    to: [f32; 2],
    born: f64,
    turn: f32,
}

impl Item {
    /// Where it is at `time`: tossed in an arc from where it dropped.
    fn at(&self, time: f64) -> Vec3 {
        let k = ((time - self.born) / FLIGHT).clamp(0.0, 1.0) as f32;
        let mix = |i: usize| self.from[i] + (self.to[i] - self.from[i]) * k;
        [mix(0), 0.2 + 9.0 * k * (1.0 - k), mix(1)]
    }

    fn landed(&self, time: f64) -> bool {
        time >= self.born + FLIGHT
    }
}

/// A pack of foes, and when it fell, if it has.
struct Pack {
    at: [f32; 2],
    foes: Vec<[f32; 2]>,
    fell: Option<f64>,
}

impl Pack {
    fn new(at: [f32; 2], dice: &mut Dice) -> Pack {
        let foes = (0..5)
            .map(|i| {
                let a = i as f32 * 1.257 + dice.roll() * 0.6;
                let r = 0.9 + dice.roll() * 0.8;
                [at[0] + r * a.cos(), at[1] + r * a.sin()]
            })
            .collect();
        Pack { at, foes, fell: None }
    }
}

/// How the labels are laid out, as the panel has it.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Steady,
    Fresh,
    Off,
}

const MODES: [(Mode, &str); 3] = [
    (
        Mode::Steady,
        "Labels keep their place. Only one that would cover another moves, by as little as it can.",
    ),
    (
        Mode::Fresh,
        "All labels are laid out again every frame, the nearest first. Walk around and watch them swap.",
    ),
    (
        Mode::Off,
        "Each label sits right over its item, and over its neighbors.",
    ),
];

/// The panel's buttons.
#[derive(Clone, Copy)]
enum Button {
    Mode(usize),
    Filter(usize),
    Fight,
    Rain,
    Turn(f32),
    Zoom(f32),
}

pub struct LootDemo {
    view: Option<NodeId>,
    lines: [Option<NodeId>; 2],
    buttons: Vec<(Option<NodeId>, Button)>,
    hint: Option<NodeId>,
    counts: [Option<NodeId>; 3],
    purse: Option<NodeId>,
    bag: [Option<NodeId>; 4],
    events: EventCursor,
    dice: Dice,
    labels: Labels,
    items: Vec<Item>,
    keys: u32,
    packs: Vec<Pack>,
    mode: Mode,
    /// The least rare items whose names show.
    least: Rarity,
    hero: [f32; 2],
    facing: f32,
    walking: bool,
    /// Where the hero is going: names clicked, in order; else a pack; else a point of the floor.
    fetch: VecDeque<u32>,
    hunt: Option<usize>,
    walk: Option<[f32; 2]>,
    /// The pointer held down on the floor.
    held: Option<(f32, f32)>,
    /// The camera: what it looks at, its turn and its distance, and what the last two ease to.
    target: [f32; 2],
    yaw: f32,
    distance: f32,
    aim: (f32, f32),
    still: f32,
    picked_up: f64,
    relaxed: f64,
    /// When labels had to move, and how many.
    moves: VecDeque<(f64, usize)>,
    gold: u32,
    taken: VecDeque<(String, Rarity)>,
    last: Option<f64>,
}

impl LootDemo {
    pub fn new(doc: &mut Document) -> LootDemo {
        doc.set_event_log(true);
        let id = |s: &str| doc.element_by_id(s);
        let mut buttons = vec![
            (id("fight"), Button::Fight),
            (id("rain"), Button::Rain),
            (id("turn-l"), Button::Turn(-45.0)),
            (id("turn-r"), Button::Turn(45.0)),
            (id("zoom-in"), Button::Zoom(0.8)),
            (id("zoom-out"), Button::Zoom(1.25)),
        ];
        buttons.extend((0..3).map(|i| (id(&format!("m-{i}")), Button::Mode(i))));
        buttons.extend((0..4).map(|i| (id(&format!("f-{i}")), Button::Filter(i))));
        let mut dice = Dice(0x2f6e_2b3f);
        let packs = [[7.5, -4.0], [-6.0, -5.5], [-14.0, 12.0]].map(|at| Pack::new(at, &mut dice));
        let mut demo = LootDemo {
            view: id("vault"),
            lines: [id("lines"), id("line")],
            buttons,
            hint: id("hint"),
            counts: ["n-labels", "n-over", "n-moved"].map(id),
            purse: id("gold"),
            bag: std::array::from_fn(|i| id(&format!("bag-{i}"))),
            events: EventCursor::default(),
            dice,
            labels: Labels::default(),
            items: Vec::new(),
            keys: 0,
            packs: packs.into(),
            mode: Mode::Steady,
            least: Rarity::Plain,
            hero: [0.0, 2.0],
            facing: 0.6,
            walking: false,
            fetch: VecDeque::new(),
            hunt: None,
            walk: None,
            held: None,
            target: [0.0, 2.0],
            yaw: 45.0,
            distance: START,
            aim: (45.0, START),
            still: 0.0,
            picked_up: f64::MIN,
            relaxed: 0.0,
            moves: VecDeque::new(),
            gold: 0,
            taken: VecDeque::new(),
            last: None,
        };
        // Two packs fell before the page opened.
        for (at, n) in [([0.5, -1.5], 15), ([-3.0, 4.5], 9)] {
            demo.drop_loot(doc, at, 2.4, n, f64::MIN);
        }
        demo
    }

    /// Tosses `n` items from `at` to within `radius` of it, one after another from `time`; those from the start
    /// of time already lie there.
    fn drop_loot(&mut self, doc: &mut Document, at: [f32; 2], radius: f32, n: usize, time: f64) {
        let Some(view) = self.view else { return };
        for i in 0..n {
            let (name, kind, rarity, gold) = self.forge();
            let class = format!("loot air {}{}", rarity.class(), if gold > 0 { " gold" } else { "" });
            let made = doc.create_element(view, None, "button", &[("class", &class)]);
            let Ok(node) = made else { return };
            if doc.create_text(node, None, &name).is_err() {
                return;
            }
            self.keys += 1;
            let item = Item {
                key: self.keys,
                node,
                name,
                kind,
                rarity,
                gold,
                from: at,
                to: self.dice.near(at, radius),
                born: time + 0.05 * i as f64,
                turn: self.dice.roll() * TAU,
            };
            self.items.push(item);
        }
        while self.items.len() > MOST {
            let plain = self.items.iter().position(|i| i.rarity <= Rarity::Magic).unwrap_or(0);
            let gone = self.items.remove(plain);
            self.forget(doc, &gone);
        }
    }

    /// An item's name, kind and rarity, and what it's worth if it's gold.
    fn forge(&mut self) -> (String, Kind, Rarity, u32) {
        let d = &mut self.dice;
        let roll = d.roll();
        if roll < 0.2 {
            let gold = 20 + d.below(480) as u32;
            return (format!("{gold} Gold"), Kind::Gold, Rarity::Plain, gold);
        }
        if roll > 0.94 {
            let (name, kind) = LEGENDS[d.below(LEGENDS.len())];
            return (name.into(), kind, Rarity::Legend, 0);
        }
        if roll < 0.52 {
            let (name, kind) = BASES[d.below(BASES.len())];
            return (name.into(), kind, Rarity::Plain, 0);
        }
        // Draughts, the last two, are always plain.
        let (base, kind) = BASES[d.below(BASES.len() - 2)];
        if roll > 0.8 {
            let second = match kind {
                Kind::Blade => SECOND[0],
                Kind::Armor => SECOND[1],
                _ => SECOND[2],
            };
            let name = format!("{} {second}", FIRST[d.below(FIRST.len())]);
            return (name, kind, Rarity::Rare, 0);
        }
        let name = match d.below(3) {
            0 => format!("{} {base}", BEFORE[d.below(BEFORE.len())]),
            1 => format!("{base} {}", AFTER[d.below(AFTER.len())]),
            _ => format!(
                "{} {base} {}",
                BEFORE[d.below(BEFORE.len())],
                AFTER[d.below(AFTER.len())]
            ),
        };
        (name, kind, Rarity::Magic, 0)
    }

    /// Takes a gone item's label and button away.
    fn forget(&mut self, doc: &mut Document, item: &Item) {
        self.labels.remove(item.key);
        self.fetch.retain(|k| *k != item.key);
        // It's the app's own button, still in the page.
        let _ = doc.remove(item.node);
    }

    fn pick_up(&mut self, doc: &mut Document, key: u32, time: f64) {
        let Some(i) = self.items.iter().position(|i| i.key == key) else {
            return;
        };
        let item = self.items.remove(i);
        self.forget(doc, &item);
        self.picked_up = time;
        if item.gold > 0 {
            self.gold += item.gold;
            if let Some(n) = self.purse {
                doc.set_text(n, &self.gold.to_string());
            }
            return;
        }
        self.taken.push_front((item.name, item.rarity));
        self.taken.truncate(self.bag.len());
        for (n, (name, rarity)) in self.bag.iter().zip(&self.taken) {
            if let Some(n) = *n {
                doc.set_text(n, name);
                doc.set_attr(n, "class", Some(rarity.class()));
            }
        }
    }

    fn camera(&self) -> Camera {
        let [x, z] = self.target;
        Camera::orbit([x, 0.5, z], self.yaw, PITCH, self.distance).fov_deg(FOV)
    }

    /// The point of the floor under page point (`x`, `y`).
    fn floor(&self, doc: &Document, x: f32, y: f32) -> Option<[f32; 2]> {
        let view = self.view?;
        let (px, py) = doc.point_in(view, x, y)?;
        let r = doc.element_rect(view)?;
        let cam = self.camera();
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        let (down, level) = PITCH.to_radians().sin_cos();
        // The way it looks, and the screen's right and up, for a camera that orbits.
        let (f, right, up) = (
            [-sin * level, -down, -cos * level],
            [cos, 0.0, -sin],
            [-sin * down, level, -cos * down],
        );
        let focal = r.h / 2.0 / (FOV.to_radians() / 2.0).tan();
        let (sx, sy) = ((px - r.w / 2.0) / focal, (r.h / 2.0 - py) / focal);
        let dir: Vec3 = std::array::from_fn(|i| f[i] + right[i] * sx + up[i] * sy);
        if dir[1] > -1e-4 {
            return None;
        }
        let t = -cam.eye[1] / dir[1];
        Some(open([cam.eye[0] + dir[0] * t, cam.eye[2] + dir[2] * t]))
    }

    fn input(&mut self, doc: &mut Document, time: f64) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                EventKind::Press { x, y } if Some(e.node) == self.view => {
                    self.fetch.clear();
                    self.walk = None;
                    self.hunt = self.pack_at(doc, x, y);
                    self.held = self.hunt.is_none().then_some((x, y));
                }
                EventKind::Drag { x, y } if self.held.is_some() => self.held = Some((x, y)),
                EventKind::Release => self.held = None,
                EventKind::Wheel { dy, .. } => self.zoom((dy * 0.0012).exp()),
                EventKind::Activated => {
                    if let Some(item) = self.items.iter().find(|i| i.node == e.node) {
                        (self.hunt, self.walk) = (None, None);
                        if !self.fetch.contains(&item.key) {
                            self.fetch.push_back(item.key);
                            doc.set_class(item.node, "wanted", true);
                        }
                    } else if let Some(&(_, b)) = self.buttons.iter().find(|(n, _)| *n == Some(e.node)) {
                        self.press(doc, b, time);
                    }
                }
                _ => {}
            }
        }
    }

    fn zoom(&mut self, by: f32) {
        self.aim.1 = (self.aim.1 * by).clamp(NEAREST, FARTHEST);
    }

    /// The standing pack under page point (`x`, `y`).
    fn pack_at(&self, doc: &Document, x: f32, y: f32) -> Option<usize> {
        let id = doc.pick3d(self.view?, x, y)?;
        let i = id.checked_sub(PACK)? as usize;
        self.packs.get(i).filter(|p| p.fell.is_none()).map(|_| i)
    }

    fn press(&mut self, doc: &mut Document, button: Button, time: f64) {
        match button {
            Button::Mode(i) => {
                self.mode = MODES[i].0;
                self.moves.clear();
                if let Some(n) = self.hint {
                    doc.set_text(n, MODES[i].1);
                }
            }
            Button::Filter(i) => {
                self.least = [Rarity::Plain, Rarity::Magic, Rarity::Rare, Rarity::Legend][i];
            }
            Button::Fight => {
                let far = |p: &Pack| gap(p.at, self.hero);
                let standing = self.packs.iter().enumerate().filter(|(_, p)| p.fell.is_none());
                self.hunt = standing.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(i, _)| i);
                self.fetch.clear();
                self.walk = None;
            }
            Button::Rain => self.drop_loot(doc, self.hero, 6.5, 30, time),
            Button::Turn(by) => self.aim.0 += by,
            Button::Zoom(by) => self.zoom(by),
        }
        for (n, b) in &self.buttons {
            let on = match *b {
                Button::Mode(i) => MODES[i].0 == self.mode,
                Button::Filter(i) => i == self.least as usize,
                _ => continue,
            };
            if let Some(n) = *n {
                doc.set_class(n, "on", on);
            }
        }
    }

    /// Walks the hero, who picks up and fights as they get there, and brings packs back.
    fn play(&mut self, doc: &mut Document, time: f64, dt: f32) {
        if let Some((x, y)) = self.held {
            self.walk = self.floor(doc, x, y).or(self.walk);
        }
        let fetched = |s: &LootDemo| {
            let key = *s.fetch.front()?;
            Some((s.items.iter().find(|i| i.key == key)?.to, REACH))
        };
        let goal = fetched(self)
            .or_else(|| self.hunt.map(|i| (self.packs[i].at, STRIKE)))
            .or_else(|| self.walk.map(|p| (p, 0.05)));
        self.walking = false;
        if let Some((to, reach)) = goal {
            let left = gap(to, self.hero);
            if left > reach {
                let step = (SPEED * dt).min(left - reach + 0.01);
                let way = [(to[0] - self.hero[0]) / left, (to[1] - self.hero[1]) / left];
                self.facing = way[0].atan2(way[1]);
                self.walking = dt > 0.0;
                self.hero = [self.hero[0] + way[0] * step, self.hero[1] + way[1] * step];
            }
            if gap(to, self.hero) <= reach + 0.02 {
                if let Some(key) = self.fetch.pop_front() {
                    self.pick_up(doc, key, time);
                } else if let Some(i) = self.hunt.take() {
                    self.fell(doc, i, time);
                } else {
                    self.walk = None;
                }
            }
        }
        // Round the pillars and the fires rather than through them: out to the rim, and along it toward the goal.
        if let (true, Some((to, _))) = (self.walking, goal) {
            for (p, r) in posts() {
                let out = [self.hero[0] - p[0], self.hero[1] - p[1]];
                if gap(p, self.hero) < r {
                    let side = out[0] * (to[1] - p[1]) - out[1] * (to[0] - p[0]);
                    let turn = (SPEED * dt / r).copysign(side);
                    let (s, c) = (out[1].atan2(out[0]) + turn).sin_cos();
                    self.hero = [p[0] + r * c, p[1] + r * s];
                }
            }
        }
        for i in 0..self.packs.len() {
            if self.packs[i].fell.is_some_and(|t| time > t + RETURN) {
                let mut at = self.hero;
                for _ in 0..20 {
                    at = self.dice.near([0.0; 2], HALF - 4.0);
                    let clear = posts().all(|(p, _)| gap(p, at) > 3.0);
                    if clear && gap(at, self.hero) > 7.0 {
                        break;
                    }
                }
                self.packs[i] = Pack::new(at, &mut self.dice);
            }
        }
    }

    /// Pack `i` falls, and drops what it had.
    fn fell(&mut self, doc: &mut Document, i: usize, time: f64) {
        self.packs[i].fell = Some(time);
        let n = 9 + self.dice.below(5);
        self.drop_loot(doc, self.packs[i].at, 2.6, n, time);
    }

    /// Eases the camera after the hero; it's still when it hardly moves.
    fn follow(&mut self, dt: f32) {
        let (was, k) = ((self.target, self.yaw, self.distance), 1.0 - (-dt * 6.0).exp());
        for (v, to) in self.target.iter_mut().zip(self.hero) {
            *v += (to - *v) * k;
        }
        self.yaw += (self.aim.0 - self.yaw) * k;
        self.distance += (self.aim.1 - self.distance) * k;
        let moved = gap(was.0, self.target) + (was.1 - self.yaw).abs() * 0.1 + (was.2 - self.distance).abs();
        self.still = if moved > 0.004 { 0.0 } else { self.still + dt };
    }

    /// Lays the names out over the items, and moves their buttons there.
    fn place(&mut self, doc: &mut Document, view: NodeId, time: f64, dt: f32) {
        for item in &self.items {
            // Its size, once it's been laid out: the frame after it's made.
            let size = doc.element_rect(item.node).map(|r| [r.w, r.h]);
            let shows = item.landed(time) && item.rarity >= self.least;
            let seen = doc.project3d(view, item.at(time));
            let (Some(size), Some((x, y)), true) = (size, seen, shows) else {
                self.labels.remove(item.key);
                continue;
            };
            let home = [x - size[0] / 2.0, y - size[1] - LIFT];
            if self.labels.get(item.key).is_some() {
                self.labels.set_home(item.key, home);
            } else {
                self.labels.add(item.key, size, home);
            }
        }
        let moved = match self.mode {
            Mode::Steady => {
                let aiming = doc
                    .hovered(User::FIRST)
                    .is_some_and(|n| self.items.iter().any(|i| i.node == n));
                let calm = self.still > STILL && !aiming && time > self.picked_up + AIMING;
                if calm && time > self.relaxed + NEXT {
                    self.labels.relax();
                    self.relaxed = time;
                }
                self.labels.settle()
            }
            Mode::Fresh => {
                let r = doc.element_rect(view).map_or([0.0; 2], |r| [r.w / 2.0, r.h / 2.0]);
                self.labels.sort_again(r)
            }
            Mode::Off => {
                self.labels.stack();
                0
            }
        };
        self.labels.glide(dt);
        if moved > 0 {
            self.moves.push_back((time, moved));
        }
        while self.moves.front().is_some_and(|m| m.0 < time - 1.0) {
            self.moves.pop_front();
        }
        for item in &self.items {
            let label = self.labels.get(item.key);
            if let Some(l) = label {
                let [x, y] = l.at();
                doc.set_translate(item.node, Some((x, y)));
            }
            doc.set_class(item.node, "air", label.is_none());
        }
        self.join(doc, view, time);
        let counts = [
            self.labels.iter().count(),
            self.labels.overlaps(),
            self.moves.iter().map(|m| m.1).sum(),
        ];
        for (n, count) in self.counts.iter().zip(counts) {
            if let Some(n) = *n {
                doc.set_text(n, &count.to_string());
            }
        }
    }

    /// Joins the labels that are far from their items to them: a faint line each, and a bright one for the label
    /// under the pointer.
    fn join(&self, doc: &mut Document, view: NodeId, time: f64) {
        let hovered = doc.hovered(User::FIRST);
        let (mut all, mut one) = (String::new(), String::new());
        for item in &self.items {
            let hot = hovered == Some(item.node);
            let Some(l) = self.labels.get(item.key) else { continue };
            let Some((x, y)) = doc.project3d(view, item.at(time)) else {
                continue;
            };
            let ([left, top], [w, h]) = (l.at(), l.size);
            // From the label's edge nearest the item.
            let from = [x.clamp(left, left + w), y.clamp(top, top + h)];
            if hot || (y - from[1]).hypot(x - from[0]) > FAR_OFF {
                let line = format!("M{:.1} {:.1} L{x:.1} {y:.1} ", from[0], from[1]);
                let lines = if hot { &mut one } else { &mut all };
                lines.push_str(&line);
            }
        }
        for (n, d) in self.lines.iter().zip([all, one]) {
            if let Some(n) = *n {
                doc.set_attr(n, "d", Some(if d.is_empty() { "M0 0" } else { &d }));
            }
        }
    }

    /// The vault at `time`, with pack `over` and item `hot` under the pointer.
    fn draw(&self, d: &mut Draw3d<'_>, time: f64, over: Option<usize>, hot: Option<NodeId>) {
        let t = time as f32;
        d.no_pick().no_stroke();
        floor(d, t);
        for (i, p) in self.packs.iter().enumerate() {
            match p.fell {
                None => foes(d, p, i, t, over == Some(i)),
                Some(at) => burst(d, p, (time - at) as f32 / BURST),
            }
        }
        d.no_pick();
        if let Some([x, z]) = self.walk {
            let ring = Stroke::px(1.5).color(Color::from_hex(0xd8c8a0).with_alpha(0.7));
            d.no_fill().stroke(ring).ring([x, 0.03, z], World(0.35));
            d.no_stroke();
        }
        for item in &self.items {
            if time >= item.born {
                thing(d, item, item.at(time), t, hot == Some(item.node));
            }
        }
        self.hero(d, t);
    }

    fn hero(&self, d: &mut Draw3d<'_>, t: f32) {
        let [x, z] = self.hero;
        let (s, c) = self.facing.sin_cos();
        let step = if self.walking { (t * 13.0).sin() } else { 0.0 };
        let y = if self.walking { 0.06 * step.abs() } else { 0.0 };
        // A point `ahead` of the hero, `right` of them and `up` from the floor.
        let at = |ahead: f32, right: f32, up: f32| -> Vec3 {
            [x + s * ahead + c * right, y + up, z + c * ahead - s * right]
        };
        let hex = Color::from_hex;
        d.fill(Color::rgba(0.0, 0.0, 0.0, 0.4)).disc([x, 0.02, z], World(0.75));
        d.fill(hex(0x2c3340));
        d.capsule(at(0.25 * step, 0.17, 0.15), at(0.0, 0.15, 0.75), World(0.13));
        d.capsule(at(-0.25 * step, -0.17, 0.15), at(0.0, -0.15, 0.75), World(0.13));
        d.fill(hex(0x5f7390))
            .capsule(at(0.0, 0.0, 0.85), at(0.0, 0.0, 1.35), World(0.32));
        d.fill(hex(0x8a2f2a))
            .capsule(at(-0.3, 0.0, 0.6), at(-0.2, 0.0, 1.45), World(0.2));
        d.fill(hex(0x9fb0c4));
        d.sphere(at(0.0, 0.36, 1.5), World(0.2));
        d.sphere(at(0.0, -0.36, 1.5), World(0.2));
        d.fill(hex(0xd9b08c)).sphere(at(0.05, 0.0, 1.9), World(0.24));
        d.fill(hex(0x6d5a48)).sphere(at(-0.04, 0.0, 1.97), World(0.24));
        d.fill(hex(0xd5dce6))
            .capsule(at(0.2, 0.5, 1.0), at(1.25, 0.5, 1.45), World(0.06));
        d.fill(hex(0x8a6a3c))
            .capsule(at(0.3, 0.34, 1.04), at(0.3, 0.66, 1.04), World(0.05));
    }
}

/// The distance between two points of the floor.
fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// What stands in the way, and how far from its middle the hero stays.
fn posts() -> impl Iterator<Item = ([f32; 2], f32)> {
    PILLARS
        .into_iter()
        .map(|p| (p, 1.4))
        .chain(FIRES.into_iter().map(|p| (p, 1.0)))
}

/// `p`, moved to where the hero can stand: inside the walls, and clear of the pillars and the fires.
fn open(p: [f32; 2]) -> [f32; 2] {
    let mut p = p.map(|v| v.clamp(1.5 - HALF, HALF - 1.5));
    for (post, r) in posts() {
        let (d, clear) = (gap(p, post), r + 0.2);
        if d < clear {
            let way = if d > 1e-3 {
                [(p[0] - post[0]) / d, (p[1] - post[1]) / d]
            } else {
                [0.0, 1.0]
            };
            p = [post[0] + way[0] * clear, post[1] + way[1] * clear];
        }
    }
    p
}

/// The floor's stones, the walls round it, the pillars and the fires.
fn floor(d: &mut Draw3d<'_>, t: f32) {
    let hex = Color::from_hex;
    let square = |x: f32, z: f32, w: f32, y: f32| {
        [
            [x - w, y, z - w],
            [x + w, y, z - w],
            [x + w, y, z + w],
            [x - w, y, z + w],
        ]
    };
    d.light([-0.5, 1.0, 0.35]);
    d.fill(hex(0x25211f)).polygon(&square(0.0, 0.0, HALF, 0.0));
    // A third of the stones are lighter or darker than the rest.
    let across = (HALF / TILE) as i32;
    for i in -across..across {
        for j in -across..across {
            let mut dice = Dice(((i + 40) as u32 * 7919) ^ ((j + 40) as u32 * 104_729) ^ 0x5bd1);
            dice.roll();
            let roll = dice.roll();
            let tone = match roll {
                r if r < 0.12 => 0x2f2a27,
                r if r < 0.24 => 0x1e1b1a,
                r if r < 0.3 => 0x33291f,
                _ => continue,
            };
            let mid = |k: i32| (k as f32 + 0.5) * TILE;
            d.fill(hex(tone)).polygon(&square(mid(i), mid(j), TILE / 2.0, 0.004));
        }
    }
    let seam = Stroke::world(0.05).color(hex(0x141110));
    let cells = (2 * across) as u16;
    d.no_fill().stroke(seam).grid(
        [-HALF, 0.006, -HALF],
        [TILE, 0.0, 0.0],
        [0.0, 0.0, TILE],
        [cells, cells],
    );
    d.no_stroke();
    // Firelight on the stones, wider and fainter.
    for (i, [x, z]) in FIRES.into_iter().enumerate() {
        let flicker = 1.0 + 0.05 * (t * 7.0 + i as f32 * 2.1).sin() * (t * 4.3 + i as f32).cos();
        for r in [5.2, 3.8, 2.6, 1.6] {
            d.fill(Color::rgba(1.0, 0.45, 0.12, 0.045))
                .disc([x, 0.01, z], World(r * flicker));
        }
    }
    for side in [-1.0, 1.0] {
        let at = side * (HALF + 0.4);
        d.fill(hex(0x3a332e));
        d.block([at, 0.35, 0.0], [0.8, 0.7, 2.0 * HALF + 1.6]);
        d.block([0.0, 0.35, at], [2.0 * HALF, 0.7, 0.8]);
    }
    for [x, z] in PILLARS {
        d.fill(Color::rgba(0.0, 0.0, 0.0, 0.35)).disc([x, 0.012, z], World(1.5));
        d.fill(hex(0x453c35)).block([x, 0.2, z], [1.9, 0.4, 1.9]);
        d.fill(hex(0x554a41)).block([x, 1.3, z], [1.2, 1.8, 1.2]).taper(0.15);
        d.fill(hex(0x3d352f))
            .block([x + 0.2, 2.3, z - 0.1], [0.8, 0.3, 0.9])
            .taper(0.5);
    }
    for (i, [x, z]) in FIRES.into_iter().enumerate() {
        let lick = |k: f32| (t * (6.0 + k) + i as f32 * 1.7 + k).sin();
        d.fill(hex(0x4a4039)).block([x, 0.35, z], [0.9, 0.7, 0.9]);
        d.fill(hex(0xff7a2a))
            .sphere([x, 0.95, z], World(0.34 + 0.03 * lick(0.0)));
        d.fill(hex(0xffb347))
            .sphere([x + 0.06 * lick(1.0), 1.28, z + 0.05 * lick(2.0)], World(0.22));
        d.fill(hex(0xffe08a))
            .sphere([x + 0.09 * lick(3.0), 1.55 + 0.05 * lick(2.0), z], World(0.11));
    }
}

/// Pack `i`, standing: bright under the pointer.
fn foes(d: &mut Draw3d<'_>, pack: &Pack, i: usize, t: f32, over: bool) {
    let (body, head) = if over {
        (0xb04438, 0xe07060)
    } else {
        (0x6e2a2a, 0x94403a)
    };
    for (k, [x, z]) in pack.foes.iter().copied().enumerate() {
        let bob = 0.07 * (t * 3.0 + k as f32 * 1.9).sin();
        d.no_pick()
            .fill(Color::rgba(0.0, 0.0, 0.0, 0.4))
            .disc([x, 0.02, z], World(0.55));
        d.pick(PACK + i as u64);
        d.fill(Color::from_hex(body))
            .capsule([x, 0.4, z], [x, 0.95 + bob, z], World(0.34));
        d.fill(Color::from_hex(head)).sphere([x, 1.4 + bob, z], World(0.28));
        d.fill(Color::from_hex(0xe8dcc0));
        d.capsule([x - 0.2, 1.55 + bob, z], [x - 0.34, 1.85 + bob, z], World(0.05));
        d.capsule([x + 0.2, 1.55 + bob, z], [x + 0.34, 1.85 + bob, z], World(0.05));
    }
}

/// A pack's end, `k` of the way through.
fn burst(d: &mut Draw3d<'_>, pack: &Pack, k: f32) {
    if !(0.0..1.0).contains(&k) {
        return;
    }
    let red = Color::from_hex(0xff5a3c).with_alpha(1.0 - k);
    for [x, z] in pack.foes.iter().copied() {
        d.no_fill().stroke(Stroke::world(0.12).color(red));
        d.ring([x, 0.05, z], World(0.3 + 1.3 * k));
        d.no_stroke().fill(red);
        for s in 0..5 {
            let a = s as f32 * 1.257 + x;
            let r = 0.2 + 1.5 * k;
            let y = 0.8 + 3.0 * k * (1.0 - k);
            d.sphere([x + r * a.cos(), y, z + r * a.sin()], World(0.12 * (1.0 - k) + 0.01));
        }
    }
    d.no_stroke();
}

/// An item at `at`, `hot` while its name is under the pointer.
fn thing(d: &mut Draw3d<'_>, item: &Item, at: Vec3, t: f32, hot: bool) {
    let [x, y, z] = at;
    let glow = item.rarity.color();
    let hex = Color::from_hex;
    if item.rarity >= Rarity::Rare {
        d.fill(glow.with_alpha(0.12)).disc([x, 0.015, z], World(0.75));
        d.fill(glow.with_alpha(0.14)).disc([x, 0.016, z], World(0.45));
    }
    if hot {
        d.no_fill().stroke(Stroke::px(2.0).color(Color::WHITE));
        d.ring([x, 0.04, z], World(0.62));
        d.no_stroke();
    }
    let (s, c) = item.turn.sin_cos();
    let along = |k: f32, side: f32| [x + s * k + c * side, y, z + c * k - s * side];
    match item.kind {
        Kind::Gold => {
            for (k, a) in [(0.0, 0.0f32), (0.16, 0.4), (0.16, 2.5), (0.17, 4.6)] {
                let coin = [x + k * a.cos(), y - 0.1, z + k * a.sin()];
                d.fill(hex(0xe8b83a)).sphere(coin, World(0.12));
            }
        }
        Kind::Blade => {
            d.fill(hex(0xc3ccd8))
                .capsule(along(-0.1, 0.0), along(0.6, 0.0), World(0.06));
            d.fill(hex(0x7a5a34))
                .capsule(along(-0.4, 0.0), along(-0.14, 0.0), World(0.06));
            d.fill(glow)
                .capsule(along(-0.12, -0.17), along(-0.12, 0.17), World(0.05));
        }
        Kind::Armor => {
            d.fill(hex(0x77808e))
                .block([x, y, z], [0.6, 0.34, 0.5])
                .along([s, 0.0, c], [0.0, 1.0, 0.0])
                .taper(0.3);
            d.fill(glow).sphere([x, y + 0.2, z], World(0.09));
        }
        Kind::Ring => {
            d.no_fill().stroke(Stroke::world(0.07).color(hex(0xe2c36a)));
            d.ring([x, y, z], World(0.2));
            d.no_stroke().fill(glow).sphere(along(0.2, 0.0), World(0.09));
        }
        Kind::Potion => {
            let tone = if item.name.starts_with("Mana") {
                0x3f6fe0
            } else {
                0xd03a3a
            };
            d.fill(hex(tone)).sphere([x, y + 0.02, z], World(0.2));
            d.fill(hex(0xcbbf9f))
                .capsule([x, y + 0.2, z], [x, y + 0.32, z], World(0.06));
        }
    }
    // A legend's light, up from where it lies.
    if item.rarity == Rarity::Legend {
        let beat = 0.85 + 0.15 * (t * 3.0 + item.turn).sin();
        for k in 0..7 {
            let alpha = 0.42 * beat * (1.0 - k as f32 / 7.0);
            let beam = Stroke::world(0.16).color(glow.with_alpha(alpha)).cap(LineCap::Butt);
            d.stroke(beam)
                .segment([x, 0.7 * k as f32, z], [x, 0.7 * (k + 1) as f32, z]);
        }
        d.stroke(Stroke::new(Px(1.5)).color(glow.with_alpha(0.7)));
        d.no_fill()
            .ring([x, 0.03, z], World(0.5 + 0.35 * (t * 0.8 + item.turn).fract()));
        d.no_stroke();
    }
}

impl crate::samples::App for LootDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(view) = self.view else { return };
        let dt = (time - self.last.unwrap_or(time)).clamp(0.0, 0.1) as f32;
        self.last = Some(time);
        self.input(doc, time);
        self.play(doc, time, dt);
        self.follow(dt);
        doc.set_camera3d(view, self.camera());
        let over = doc
            .pointer(User::FIRST)
            .filter(|_| doc.hovered(User::FIRST) == Some(view))
            .and_then(|p| self.pack_at(doc, p.x, p.y));
        let hot = doc.hovered(User::FIRST);
        doc.draw3d(view, |d| self.draw(d, time, over, hot));
        self.place(doc, view, time, dt);
    }
}

//! Emberfall: a game's HUD and pause menu, with the game simulated under it. The HUD is a page of markup and
//! CSS (`examples/hud.html` and `hud.css`); this app plays the encounter and keeps the HUD up to date every frame,
//! as a game's UI code would.
//!
//! Everything moves on the paths Sprig makes cheap. Radar blips, foes, bar fills and damage-number spawns are
//! placed with `Document::set_translate`, which restyles and lays out nothing. Damage numbers, embers, the rift,
//! the kill feed and toasts animate on the GPU's clock: the app only starts them, by switching a class. Numbers
//! and labels change with `set_text`, a few states with classes, and the combat log is a `VirtualList` of
//! thousands of lines with a screenful of rows. The readout in the corner counts what the app changed this frame,
//! and measures what the frame cost; ×4 and ×16 multiply blips, foes, embers and hits to show it holding up.
//!
//! Esc (or B on a gamepad, or the Menu button) pauses and opens the menu: tabs, sliders, switches and
//! drop-downs, all reachable with the arrow keys or a d-pad.

use std::collections::VecDeque;
use std::fmt::Write as _;

#[path = "hud_game.rs"]
mod game;
#[path = "hud_menu.rs"]
mod menu;

use sprig::{ClassId, Document, Event, EventCursor, EventKind, FocusFrom, Key, NodeId, Template, User, VirtualList};

/// The HUD's markup and style sheet: the page `examples/hud.html` opens as a still.
const PAGE: &str = include_str!("../hud.html");
const CSS: &str = include_str!("../hud.css");

/// How much is going on at each stress level: blips on the radar, foes in the field, embers in the air, damage
/// numbers that can be on screen at once, and hits a second.
struct Level {
    blips: usize,
    foes: usize,
    embers: usize,
    numbers: usize,
    hits: f32,
}

const LEVELS: [Level; 3] = [
    Level {
        blips: 150,
        foes: 7,
        embers: 70,
        numbers: 48,
        hits: 7.0,
    },
    Level {
        blips: 600,
        foes: 16,
        embers: 280,
        numbers: 96,
        hits: 16.0,
    },
    Level {
        blips: 2400,
        foes: 32,
        embers: 1120,
        numbers: 192,
        hits: 36.0,
    },
];

const FOE_HTML: &str = r#"<div class="foe"><div class="glow"></div><div class="body"></div><div class="eyes"></div><div class="plate"><div class="name">Hollow Wraith <b>38</b></div><div class="bar"><div class="trail"></div><div class="fill foe-hp"></div></div></div></div>"#;
const KILL_HTML: &str = r#"<div class="kill"><span class="k">Rook</span><svg viewBox="0 0 24 24"><path d="M19.5 2.5 22 2l-.5 2.5L10.5 15.5l-2-2zM4.5 14.5l5 5-1.4 1.4-1.6-1.6L3.4 22 2 20.6l2.7-3.1-1.6-1.6z"/></svg><span class="v">Hollow Wraith</span></div>"#;
const FOE_NAMES: [&str; 5] = ["Hollow Wraith", "Rift Stalker", "Ember Shade", "Voidling", "Ashen Husk"];
const HEROES: [&str; 4] = ["Kaela", "Bram", "Isolde", "Rook"];

/// The ability bar: name, cooldown, cast time, mana cost and what it does.
#[derive(Clone, Copy, PartialEq)]
enum Effect {
    Hit(f32),
    Shield,
    Heal,
    Dash,
    Nova,
}

const ABILITIES: [(&str, f32, f32, f32, Effect); 8] = [
    ("Blade Rush", 4.0, 0.0, 8.0, Effect::Hit(1.0)),
    ("Aegis", 18.0, 0.0, 15.0, Effect::Shield),
    ("Ember Burst", 9.0, 0.8, 18.0, Effect::Hit(1.8)),
    ("Arc Lance", 6.0, 1.2, 14.0, Effect::Hit(1.5)),
    ("Mend", 12.0, 1.0, 20.0, Effect::Heal),
    ("Gale Step", 8.0, 0.0, 6.0, Effect::Dash),
    ("Rift Sight", 30.0, 0.0, 10.0, Effect::Hit(2.4)),
    ("Starfall", 45.0, 2.0, 35.0, Effect::Nova),
];

/// A small, fixed-seed random number generator: the encounter plays the same way each time it's opened.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// The classes the app switches, registered once.
struct Classes {
    a: ClassId,
    b: ClassId,
    crit: ClassId,
    heal: ClassId,
    taken: ClassId,
    dead: ClassId,
    target: ClassId,
    on: ClassId,
    low: ClassId,
    done: ClassId,
    wide: ClassId,
    warn: ClassId,
    oom: ClassId,
    ready_a: ClassId,
    ready_b: ClassId,
    used: ClassId,
    enraged: ClassId,
    hit: ClassId,
    mine: ClassId,
}

impl Classes {
    fn new(doc: &mut Document) -> Classes {
        let mut c = |name| doc.class(name).expect("a class name");
        Classes {
            a: c("a"),
            b: c("b"),
            crit: c("crit"),
            heal: c("heal"),
            taken: c("taken"),
            dead: c("dead"),
            target: c("target"),
            on: c("on"),
            low: c("low"),
            done: c("done"),
            wide: c("wide"),
            warn: c("warn"),
            oom: c("oom"),
            ready_a: c("ready-a"),
            ready_b: c("ready-b"),
            used: c("used"),
            enraged: c("enraged"),
            hit: c("hit"),
            mine: c("mine"),
        }
    }
}

/// Writes to the page, counting what each write changed: the readout's "changed" figure.
#[derive(Default)]
struct Writer {
    changed: usize,
}

impl Writer {
    fn translate(&mut self, doc: &mut Document, node: NodeId, x: f32, y: f32) {
        let round = |v: f32| (v * 8.0).round() / 8.0;
        self.changed += usize::from(doc.set_translate(node, Some((round(x), round(y)))));
    }
    fn text(&mut self, doc: &mut Document, node: NodeId, text: &str) {
        self.changed += usize::from(doc.set_text(node, text));
    }
    fn class(&mut self, doc: &mut Document, node: NodeId, class: ClassId, on: bool) {
        self.changed += usize::from(doc.set_class_id(node, class, on).unwrap_or(false));
    }
    fn attr(&mut self, doc: &mut Document, node: NodeId, name: &str, value: Option<&str>) {
        self.changed += usize::from(doc.set_attr(node, name, value));
    }
}

/// The element with `id`, which the HUD's markup has.
fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap_or_else(|| panic!("the HUD has #{id}"))
}

/// The first element under `node` with class `class`.
fn find(doc: &mut Document, node: NodeId, class: &str) -> NodeId {
    let class = doc.class(class).expect("a class name");
    let tree = doc.tree();
    tree.descendants(node)
        .find(|&n| tree.element(n).is_some() && doc.has_class_id(n, class).unwrap_or(false))
        .expect("the markup has it")
}

/// Every element under `node` with class `class`, in order.
fn find_all(doc: &mut Document, node: NodeId, class: &str) -> Vec<NodeId> {
    let class = doc.class(class).expect("a class name");
    let tree = doc.tree();
    tree.descendants(node)
        .filter(|&n| tree.element(n).is_some() && doc.has_class_id(n, class).unwrap_or(false))
        .collect()
}

/// `n` with thousands separators.
fn thousands(out: &mut String, n: u32) {
    let digits = n.to_string();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
}

/// A bar: its fill eases to the value, and its trail waits a moment, then follows damage down.
struct Bar {
    track: NodeId,
    fill: NodeId,
    trail: NodeId,
    value: f32,
    shown: f32,
    trailing: f32,
    hold: f32,
}

impl Bar {
    fn new(doc: &mut Document, track: NodeId, value: f32) -> Bar {
        Bar {
            track,
            fill: find(doc, track, "fill"),
            trail: find(doc, track, "trail"),
            value,
            shown: value,
            trailing: value,
            hold: 0.0,
        }
    }

    fn set(&mut self, value: f32) {
        let value = value.clamp(0.0, 1.0);
        if value < self.value - 0.0001 {
            self.hold = 0.45;
        }
        self.value = value;
    }

    fn step(&mut self, doc: &mut Document, w: &mut Writer, dt: f32) {
        let gap = self.value - self.shown;
        self.shown = if gap.abs() < 0.0008 {
            self.value
        } else {
            self.shown + gap * (1.0 - (-dt * 12.0).exp())
        };
        if self.shown >= self.trailing {
            self.trailing = self.shown;
        } else if self.hold > 0.0 {
            self.hold -= dt;
        } else {
            self.trailing = (self.trailing - dt * 0.45).max(self.shown);
        }
        let width = doc.element_rect(self.track).map_or(0.0, |r| r.w);
        w.translate(doc, self.fill, (self.shown - 1.0) * width, 0.0);
        w.translate(doc, self.trail, (self.trailing - 1.0) * width, 0.0);
    }
}

/// A foe in the field: where it is (as fractions of the screen), its nameplate's bar and its health.
struct Foe {
    node: NodeId,
    bar: Bar,
    x: f32,
    y: f32,
    vx: f32,
    phase: f32,
    depth: usize,
    hp: f32,
    max: f32,
    name: usize,
    dead_for: Option<f32>,
}

/// Where foe `f` is drawn, in page pixels, on a page `w` by `h`: deeper bands are farther up the floor.
fn foe_at(f: &Foe, (w, h): (f32, f32)) -> (f32, f32) {
    let band = [(0.6, 0.03), (0.645, 0.045), (0.7, 0.045)][f.depth];
    let y = band.0 + band.1 * f.y + 0.006 * (f.phase * 1.3).sin();
    (f.x * w, y * h)
}

/// A blip on the radar, in meters from the player.
struct Blip {
    node: NodeId,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    moves: bool,
}

/// A damage number of the pool, and which copy of its animation it last played.
struct Number {
    node: NodeId,
    flip: bool,
    born: f32,
}

/// An ability's slot and its cooldown.
struct Slot {
    node: NodeId,
    sweep: NodeId,
    count: NodeId,
    left: f32,
    /// What the sweep and count last showed, to write them only when they change.
    degrees: i32,
    tenths: i32,
    flip: bool,
    used_for: f32,
}

/// A party member's frame.
struct Member {
    node: NodeId,
    hp: Bar,
    mp: Bar,
    health: f32,
    mana: f32,
}

/// A line of the combat log: when, who, what they did, and to what or how much. Every part has text: a row of
/// the log's list keeps its text nodes, and an empty one would have none.
struct Line {
    time: u32,
    who: &'static str,
    what: String,
    amount: String,
    kind: &'static str,
}

/// What the menu holds: its parts, by id.
struct Menu {
    root: NodeId,
    open: bool,
    closing: f32,
    tabs: [NodeId; 3],
    panes: [NodeId; 3],
    resume: NodeId,
    settings: NodeId,
    restart: NodeId,
    selects: Vec<NodeId>,
    picker_open: bool,
    /// Each pane's rows, in order, with the control each holds: the arrow keys walk the rows and adjust their
    /// controls, as a game's settings do with a d-pad.
    rows: [Vec<(NodeId, Option<NodeId>)>; 3],
}

pub struct HudDemo {
    rng: Rng,
    c: Classes,
    cursor: EventCursor,
    events: Vec<Event>,
    w: Writer,
    text: String,
    last: f64,
    clock: f32,
    started: bool,
    level: usize,

    app: NodeId,
    game: NodeId,
    hud: NodeId,
    scene_size: (f32, f32),
    rift: NodeId,

    foes_layer: NodeId,
    foe_template: Template,
    foes: Vec<Foe>,
    target: usize,
    numbers_layer: NodeId,
    numbers: Vec<Number>,
    next_number: usize,
    embers_layer: NodeId,
    embers: Vec<NodeId>,
    blips_layer: NodeId,
    blips: Vec<Blip>,
    fixed_blips: Vec<(NodeId, f32, f32)>,
    compass: Vec<(NodeId, f32, f32)>,
    heading: f32,
    rotate: bool,
    /// The HUD's scale the menu sets, and what's set on the page: that, fitted to the page's width.
    hud_scale: f32,
    hud_scale_set: f32,

    hp: Bar,
    shield: Bar,
    mana: Bar,
    health: f32,
    shield_v: f32,
    mana_v: f32,
    hp_text: NodeId,
    hp_track: NodeId,
    orbs: [(NodeId, NodeId); 2],
    buffs: [(NodeId, f32, f32); 4],
    party: Vec<Member>,

    boss: NodeId,
    boss_bar: Bar,
    boss_hp: f32,
    boss_text: NodeId,
    phase: NodeId,
    enrage: NodeId,
    enrage_left: f32,
    boss_attack: f32,
    rift_hit: f32,
    victory: Option<f32>,

    slots: Vec<Slot>,
    casting: Option<(usize, f32)>,
    cast: NodeId,
    cast_bar: Bar,
    cast_name: NodeId,
    cast_time: NodeId,
    think: f32,
    xp: Bar,
    xp_v: f32,
    xp_text: NodeId,
    player_level: u32,
    level_badge: NodeId,

    crosshair: NodeId,
    hitmark: NodeId,
    hit_flip: bool,
    fire: f32,
    wide_for: f32,
    hurt: NodeId,
    hurt_flip: bool,

    feed: NodeId,
    kill_template: Template,
    kills: VecDeque<(NodeId, f32)>,
    defeated: u32,

    goals: Vec<(NodeId, NodeId, Bar)>,
    anchors: u32,
    shards: u32,
    shard_timer: f32,

    toast: NodeId,
    toast_kind: NodeId,
    toast_text: NodeId,
    toast_flip: bool,
    toast_age: f32,
    toasts: VecDeque<(&'static str, String)>,

    log: NodeId,
    log_list: Option<VirtualList>,
    /// Whether the log follows its newest line, and where following last left it scrolled: the user scrolling up
    /// from there stops it, and scrolling back to the bottom starts it again.
    follow: bool,
    pinned: f32,
    lines: Vec<Line>,
    hit_budget: f32,

    clock_text: NodeId,
    minute: i32,
    played: NodeId,
    defeated_text: NodeId,

    menu: Menu,
    /// What takes focus when it can: shown, and laid out.
    focus_next: Option<NodeId>,
    hud_buttons: Vec<NodeId>,
    scale_buttons: [NodeId; 3],

    perf: Perf,
}

/// The performance readout: what the last frames cost, and what the app changed.
struct Perf {
    ms: NodeId,
    label: NodeId,
    elements: NodeId,
    changed: NodeId,
    animated: NodeId,
    fps: NodeId,
    graph: Vec<NodeId>,
    scale_label: NodeId,
    split: NodeId,
    /// The stages' times summed since the numbers were last shown, and over how many frames: app, style,
    /// animate, layout, paint, the rest of the update.
    stages: [f64; 6],
    frames: u32,
    samples: VecDeque<f32>,
    intervals: VecDeque<f32>,
    host: Option<(f64, f64)>,
    /// The app's own time last frame, in seconds.
    app_secs: f64,
    count: usize,
    count_stale: bool,
    counted_at: f32,
    shown_at: f32,
    graph_max: f32,
}

#[cfg(not(target_arch = "wasm32"))]
fn stopwatch() -> Option<std::time::Instant> {
    Some(std::time::Instant::now())
}

/// WebAssembly has no clock in `std`: the web playground measures the frame instead (see `App::timing`).
#[cfg(target_arch = "wasm32")]
fn stopwatch() -> Option<std::time::Instant> {
    None
}

impl HudDemo {
    /// Puts the HUD's markup and style sheet on the page and finds its parts.
    pub fn new(doc: &mut Document) -> HudDemo {
        doc.set_event_log(true);
        doc.set_update_timing(true);
        doc.set_stylesheet("hud.css", CSS);
        let body = sprig::components::body(doc);
        let start = PAGE.find("<body>").expect("the page has a body") + "<body>".len();
        let end = PAGE.rfind("</body>").expect("the page has a body");
        doc.insert_html(body, None, &PAGE[start..end])
            .expect("the body takes markup");
        let c = Classes::new(doc);

        let bar = |doc: &mut Document, name: &str, v: f32| {
            let n = id(doc, name);
            Bar::new(doc, n, v)
        };
        let party = (0..3)
            .map(|i| {
                let node = id(doc, &format!("m{i}"));
                let bars = find_all(doc, node, "bar");
                Member {
                    node,
                    hp: Bar::new(doc, bars[0], 1.0),
                    mp: Bar::new(doc, bars[1], 0.8),
                    health: 1.0,
                    mana: 0.8,
                }
            })
            .collect();
        let slots_node = id(doc, "slots");
        let slots = find_all(doc, slots_node, "slot")
            .into_iter()
            .map(|node| Slot {
                node,
                sweep: find(doc, node, "cd"),
                count: {
                    // The count starts empty: a text node for it to write.
                    let count = find(doc, node, "cdt");
                    doc.create_text(count, None, "").expect("the count takes text");
                    count
                },
                left: 0.0,
                degrees: -1,
                tenths: -1,
                flip: false,
                used_for: 0.0,
            })
            .collect::<Vec<_>>();
        let goals = (0..3)
            .map(|i| {
                let node = id(doc, &format!("g{i}"));
                let count = find(doc, node, "count");
                let track = find(doc, node, "bar");
                (node, count, Bar::new(doc, track, 0.0))
            })
            .collect();
        let compass_node = id(doc, "compass");
        let letters: Vec<NodeId> = doc.tree().children(compass_node).collect();
        let compass = letters
            .into_iter()
            .filter(|&n| doc.tree().element(n).is_some())
            .zip([(0.0, -78.0), (78.0, 0.0), (0.0, 78.0), (-78.0, 0.0)])
            .map(|(n, (x, y))| (n, x, y))
            .collect();
        let selects = ["display", "quality", "stress", "speakers"]
            .map(|s| id(doc, s))
            .to_vec();
        let menu = Menu {
            root: id(doc, "menu"),
            open: false,
            closing: 0.0,
            tabs: ["tab-graphics", "tab-audio", "tab-controls"].map(|s| id(doc, s)),
            panes: ["pane-graphics", "pane-audio", "pane-controls"].map(|s| id(doc, s)),
            resume: id(doc, "resume"),
            settings: id(doc, "go-settings"),
            restart: id(doc, "quit"),
            selects,
            picker_open: false,
            rows: ["pane-graphics", "pane-audio", "pane-controls"].map(|s| {
                let pane = id(doc, s);
                find_all(doc, pane, "row")
                    .into_iter()
                    .map(|row| {
                        let tree = doc.tree();
                        let control = tree.descendants(row).find(|&n| {
                            tree.element(n)
                                .is_some_and(|e| matches!(doc.atoms().name(e.tag), "input" | "select"))
                        });
                        (row, control)
                    })
                    .collect()
            }),
        };
        let scale_buttons = ["x1", "x4", "x16"].map(|s| id(doc, s));
        let mut hud_buttons: Vec<NodeId> = slots.iter().map(|s| s.node).collect();
        hud_buttons.extend(scale_buttons);
        hud_buttons.push(id(doc, "open-menu"));
        let graph = id(doc, "graph");
        let scale_label = doc
            .create_element(graph, None, "span", &[("class", "gmax")])
            .expect("the graph takes children");
        doc.create_text(scale_label, None, "4 ms").expect("a label takes text");
        let bars = (0..64)
            .map(|_| {
                doc.create_element(graph, None, "i", &[])
                    .expect("the graph takes children")
            })
            .collect();
        let perf = Perf {
            ms: id(doc, "ms"),
            label: id(doc, "ms-label"),
            elements: id(doc, "elements"),
            changed: id(doc, "changed"),
            animated: id(doc, "animated"),
            fps: id(doc, "fps"),
            graph: bars,
            scale_label,
            split: id(doc, "split"),
            stages: [0.0; 6],
            frames: 0,
            samples: VecDeque::new(),
            intervals: VecDeque::new(),
            host: None,
            app_secs: 0.0,
            count: 0,
            count_stale: true,
            counted_at: 0.0,
            shown_at: -1.0,
            graph_max: 4.0,
        };
        let foe_template = doc.template(FOE_HTML).expect("a foe is one element");
        let kill_template = doc.template(KILL_HTML).expect("a kill is one element");
        let hp_track = id(doc, "p-hp");
        let orb = |doc: &mut Document, name: &str| {
            let n = id(doc, name);
            (find(doc, n, "liquid"), find(doc, n, "amount"))
        };
        let orbs = [orb(doc, "orb-hp"), orb(doc, "orb-mp")];
        let buffs = [
            (id(doc, "buff0"), 12.0, 20.0),
            (id(doc, "buff1"), 8.0, 15.0),
            (id(doc, "buff2"), 30.0, 45.0),
            (id(doc, "buff3"), 5.0, 9.0),
        ];
        let cast = id(doc, "cast");
        let cast_track = find(doc, cast, "bar");
        let blips_layer = id(doc, "blips");
        let mut demo = HudDemo {
            rng: Rng(0x5eed_cafe_f00d_1234),
            cursor: EventCursor::default(),
            events: Vec::new(),
            w: Writer::default(),
            text: String::new(),
            last: 0.0,
            clock: 0.0,
            started: false,
            level: 0,
            app: id(doc, "app"),
            game: id(doc, "game"),
            hud: id(doc, "hud"),
            scene_size: (0.0, 0.0),
            rift: id(doc, "rift"),
            foes_layer: id(doc, "foes"),
            foe_template,
            foes: Vec::new(),
            target: 0,
            numbers_layer: id(doc, "numbers"),
            numbers: Vec::new(),
            next_number: 0,
            embers_layer: id(doc, "embers"),
            embers: Vec::new(),
            blips_layer,
            blips: Vec::new(),
            fixed_blips: Vec::new(),
            compass,
            heading: 0.0,
            rotate: true,
            hud_scale: 1.0,
            hud_scale_set: 1.0,
            hp: bar(doc, "p-hp", 0.84),
            shield: bar(doc, "p-sh", 0.75),
            mana: bar(doc, "p-mp", 0.72),
            health: 0.84,
            shield_v: 0.75,
            mana_v: 72.0,
            hp_text: find(doc, hp_track, "val"),
            hp_track,
            orbs,
            buffs,
            party,
            boss: id(doc, "boss"),
            boss_bar: bar(doc, "b-hp", 1.0),
            boss_hp: 1.0,
            boss_text: {
                let b = id(doc, "b-hp");
                find(doc, b, "val")
            },
            phase: id(doc, "phase"),
            enrage: id(doc, "enrage"),
            enrage_left: 300.0,
            boss_attack: 3.0,
            rift_hit: 0.0,
            victory: None,
            slots,
            casting: None,
            cast,
            cast_bar: Bar::new(doc, cast_track, 0.0),
            cast_name: id(doc, "cast-name"),
            cast_time: id(doc, "cast-time"),
            think: 0.6,
            xp: bar(doc, "xp", 0.68),
            xp_v: 68_240.0,
            xp_text: id(doc, "xp-text"),
            player_level: 42,
            level_badge: id(doc, "level"),
            crosshair: id(doc, "crosshair"),
            hitmark: id(doc, "hitmark"),
            hit_flip: false,
            fire: 0.4,
            wide_for: 0.0,
            hurt: id(doc, "hurt"),
            hurt_flip: false,
            feed: id(doc, "feed"),
            kill_template,
            kills: VecDeque::new(),
            defeated: 0,
            goals,
            anchors: 0,
            shards: 0,
            shard_timer: 2.0,
            toast: id(doc, "toast"),
            toast_kind: id(doc, "toast-kind"),
            toast_text: id(doc, "toast-text"),
            toast_flip: false,
            toast_age: 99.0,
            toasts: VecDeque::new(),
            log: id(doc, "log"),
            log_list: None,
            follow: true,
            pinned: 0.0,
            lines: Vec::new(),
            hit_budget: 0.0,
            clock_text: id(doc, "clock"),
            minute: -1,
            played: id(doc, "played"),
            defeated_text: id(doc, "defeated"),
            menu,
            focus_next: None,
            hud_buttons,
            scale_buttons,
            perf,
            c,
        };
        demo.fixed_blips(doc);
        demo.set_level(doc, 0);
        // A few abilities start cooling down, as if the fight were already on.
        for (i, left) in [(1, 9.0), (3, 2.5), (6, 21.0), (7, 33.0)] {
            demo.slots[i].left = left;
        }
        demo.say("Objective", "Seal the Rift");
        demo.log_line("System", "Entered".into(), "Emberfall Rift".into(), "sys");
        demo
    }

    /// The radar's blips that don't scale: the party, the rift's anchors and the boss.
    fn fixed_blips(&mut self, doc: &mut Document) {
        let spots = [
            ("blip ally", -14.0, 22.0),
            ("blip ally", 18.0, 30.0),
            ("blip ally", 6.0, -26.0),
            ("blip goal", -58.0, -40.0),
            ("blip goal", 62.0, -48.0),
            ("blip goal", -40.0, 58.0),
            ("blip goal", 70.0, 44.0),
            ("blip boss", 0.0, -72.0),
        ];
        for (class, x, y) in spots {
            let node = doc
                .create_element(self.blips_layer, None, "i", &[("class", class)])
                .expect("the radar takes blips");
            self.fixed_blips.push((node, x, y));
        }
    }

    /// Grows or shrinks what scales with the stress level: blips, foes, embers and the damage-number pool.
    fn set_level(&mut self, doc: &mut Document, level: usize) {
        self.level = level;
        let want = &LEVELS[level];
        while self.blips.len() > want.blips {
            let b = self.blips.pop().expect("not empty");
            let _ = doc.remove(b.node);
        }
        while self.blips.len() < want.blips {
            let loot = self.rng.f() < 0.22;
            let (r, a) = (95.0 * self.rng.f().sqrt(), self.rng.range(0.0, std::f32::consts::TAU));
            let node = doc
                .create_element(
                    self.blips_layer,
                    None,
                    "i",
                    &[("class", if loot { "blip loot" } else { "blip" })],
                )
                .expect("the radar takes blips");
            let speed = if loot { 0.0 } else { self.rng.range(4.0, 14.0) };
            let dir = self.rng.range(0.0, std::f32::consts::TAU);
            self.blips.push(Blip {
                node,
                x: r * a.cos(),
                y: r * a.sin(),
                vx: speed * dir.cos(),
                vy: speed * dir.sin(),
                moves: !loot,
            });
        }
        while self.foes.len() > want.foes {
            let f = self.foes.pop().expect("not empty");
            let _ = doc.remove(f.node);
        }
        while self.foes.len() < want.foes {
            let node = doc
                .insert_template(self.foes_layer, None, &self.foe_template)
                .expect("the field takes foes");
            let track = find(doc, node, "bar");
            let depth = self.foes.len() % 3;
            let name = self.rng.below(FOE_NAMES.len());
            let label = find(doc, node, "name");
            doc.set_text(label, &format!("{} ", FOE_NAMES[name]));
            doc.set_class(node, ["far", "mid", "near"][depth], true);
            let max = 9_000.0 + 3_000.0 * depth as f32;
            self.foes.push(Foe {
                node,
                bar: Bar::new(doc, track, 1.0),
                x: self.rng.range(0.06, 0.78),
                y: self.rng.f(),
                vx: self.rng.range(-0.05, 0.05),
                phase: self.rng.range(0.0, 6.0),
                depth,
                hp: max,
                max,
                name,
                dead_for: None,
            });
        }
        self.target = self.target.min(self.foes.len() - 1);
        while self.embers.len() > want.embers {
            let e = self.embers.pop().expect("not empty");
            let _ = doc.remove(e);
        }
        while self.embers.len() < want.embers {
            let size = self.rng.range(2.0, 5.0);
            self.text.clear();
            let _ = write!(
                self.text,
                "left: {:.1}%; width: {size:.1}px; height: {size:.1}px; animation-duration: {:.2}s; animation-delay: -{:.2}s",
                self.rng.range(-5.0, 100.0),
                self.rng.range(5.0, 11.0),
                self.rng.range(0.0, 11.0)
            );
            let node = doc
                .create_element(
                    self.embers_layer,
                    None,
                    "i",
                    &[("class", "ember"), ("style", &self.text)],
                )
                .expect("the scene takes embers");
            self.embers.push(node);
        }
        while self.numbers.len() > want.numbers {
            let n = self.numbers.pop().expect("not empty");
            let _ = doc.remove(n.node);
        }
        while self.numbers.len() < want.numbers {
            let node = doc
                .create_element(self.numbers_layer, None, "div", &[("class", "num")])
                .expect("the scene takes numbers");
            doc.create_text(node, None, "0").expect("a number takes text");
            self.numbers.push(Number {
                node,
                flip: false,
                born: -9.0,
            });
        }
        self.next_number %= self.numbers.len();
        for (i, &b) in self.scale_buttons.iter().enumerate() {
            doc.set_class_id(b, self.c.on, i == level).expect("a button");
            doc.set_class(b, "hot", i == level && level == 2);
        }
        let _ = doc.set_value(self.menu.selects[2], ["Off", "×4", "×16"][level]);
        self.perf.count_stale = true;
    }

    /// Runs the game and its HUD for a frame, before the page's update.
    pub fn frame(&mut self, doc: &mut Document, time: f64) {
        let start = stopwatch();
        let dt = ((time - self.last) as f32).clamp(0.0, 0.1);
        let interval = (time - self.last) as f32;
        self.last = time;
        self.w.changed = 0;
        if let Some(r) = doc.element_rect(self.app) {
            self.scene_size = (r.w, r.h);
        }
        self.input(doc);
        self.started |= doc.current().is_some();
        // Keys reach the app through the focused element: the scene's, or the menu's. What the menu shows only
        // takes focus once it's laid out, a frame after it opens.
        if let Some(n) = self.focus_next {
            if doc.focus(User::FIRST, Some(n), FocusFrom::Keyboard) {
                self.focus_next = None;
            }
        } else if self.started && doc.focused(User::FIRST).is_none() {
            let n = if self.menu.open { self.menu.resume } else { self.game };
            doc.focus(User::FIRST, Some(n), FocusFrom::Script);
        }
        self.step_menu(doc, dt);
        let play = if self.menu.open { 0.0 } else { dt };
        self.clock += play;
        self.simulate(doc, play);
        self.draw(doc, play, dt);
        self.step_log(doc);
        self.readout(doc, interval, start);
    }

    /// Queues a toast.
    fn say(&mut self, kind: &'static str, text: &str) {
        self.toasts.push_back((kind, text.to_owned()));
    }

    fn log_line(&mut self, who: &'static str, what: String, amount: String, kind: &'static str) {
        self.lines.push(Line {
            time: self.clock as u32,
            who,
            what,
            amount,
            kind,
        });
    }

    /// Brings the HUD up to date with the game: what moves moves, and what changed is written.
    fn draw(&mut self, doc: &mut Document, play: f32, dt: f32) {
        // The HUD is laid out for a page 1280 pixels wide, and scales down with a narrower one.
        let fit = (self.scene_size.0 / 1280.0).clamp(0.68, 1.0);
        let scale = (self.hud_scale * fit * 100.0).round() / 100.0;
        if scale != self.hud_scale_set && self.scene_size.0 > 0.0 {
            self.hud_scale_set = scale;
            self.text.clear();
            let _ = write!(self.text, "--hud-scale: {scale}");
            self.w.attr(doc, self.app, "style", Some(&self.text));
        }
        let c = &self.c;
        let w = &mut self.w;
        // Foes and their nameplates.
        for f in &mut self.foes {
            let (x, y) = foe_at(f, self.scene_size);
            w.translate(doc, f.node, x, y);
            f.bar.step(doc, w, dt);
        }
        // The radar: blips wander, and the world turns around the player when the minimap rotates.
        let (sin, cos) = if self.rotate {
            (-self.heading).sin_cos()
        } else {
            (0.0, 1.0)
        };
        let k = 0.86;
        for b in &mut self.blips {
            if b.moves && play > 0.0 {
                b.x += b.vx * play;
                b.y += b.vy * play;
                let r = b.x.hypot(b.y);
                if r > 95.0 {
                    // Back toward the middle, off at an angle.
                    let (nx, ny) = (b.x / r, b.y / r);
                    let dot = b.vx * nx + b.vy * ny;
                    b.vx -= 2.0 * dot * nx;
                    b.vy -= 2.0 * dot * ny;
                    b.x = nx * 95.0;
                    b.y = ny * 95.0;
                }
            }
            w.translate(doc, b.node, (b.x * cos - b.y * sin) * k, (b.x * sin + b.y * cos) * k);
        }
        for &(node, x, y) in &self.fixed_blips {
            w.translate(doc, node, (x * cos - y * sin) * k, (x * sin + y * cos) * k);
        }
        for &(node, x, y) in &self.compass {
            w.translate(doc, node, x * cos - y * sin - x, x * sin + y * cos - y);
        }
        // The player, the party and the boss.
        self.hp.set(self.health);
        self.shield.set(self.shield_v);
        self.mana.set(self.mana_v / 100.0);
        for bar in [&mut self.hp, &mut self.shield, &mut self.mana] {
            bar.step(doc, w, dt);
        }
        w.class(doc, self.hp_track, c.low, self.health < 0.3);
        self.text.clear();
        thousands(&mut self.text, (self.hp.shown * 10_000.0).round() as u32);
        self.text.push_str(" / 10,000");
        w.text(doc, self.hp_text, &self.text);
        for (k, (liquid, amount)) in self.orbs.iter().enumerate() {
            let v = if k == 0 { self.hp.shown } else { self.mana.shown };
            let size = doc.element_rect(*liquid).map_or(62.0, |r| r.h);
            w.translate(doc, *liquid, 0.0, (1.0 - v) * size);
            self.text.clear();
            let _ = write!(self.text, "{}%", (v * 100.0).round());
            w.text(doc, *amount, &self.text);
        }
        for &(node, left, _) in &self.buffs {
            self.text.clear();
            let _ = write!(self.text, "{}", left.ceil() as u32);
            w.text(doc, node, &self.text);
        }
        for m in &mut self.party {
            m.hp.set(m.health);
            m.mp.set(m.mana);
            m.hp.step(doc, w, dt);
            m.mp.step(doc, w, dt);
            w.class(doc, m.node, c.low, m.health < 0.3);
        }
        self.boss_bar.set(self.boss_hp);
        self.boss_bar.step(doc, w, dt);
        self.text.clear();
        let _ = write!(self.text, "{:.1}%", self.boss_bar.shown * 100.0);
        w.text(doc, self.boss_text, &self.text);
        self.text.clear();
        let e = self.enrage_left.ceil() as u32;
        let _ = write!(self.text, "{}:{:02}", e / 60, e % 60);
        w.text(doc, self.enrage, &self.text);
        w.class(
            doc,
            self.boss,
            c.enraged,
            self.enrage_left == 0.0 || self.boss_hp < 0.33,
        );
        w.class(doc, self.rift, c.hit, self.rift_hit > 0.0);
        // Abilities: the cooldown sweeps and counts, and which can't be paid for.
        for (i, s) in self.slots.iter_mut().enumerate() {
            let (_, cooldown, _, cost, _) = ABILITIES[i];
            let degrees = if s.left > 0.0 {
                ((1.0 - s.left / cooldown) * 360.0).round() as i32
            } else {
                -1
            };
            if degrees != s.degrees {
                if degrees < 0 {
                    w.attr(doc, s.sweep, "style", None);
                    s.flip = !s.flip;
                    w.class(doc, s.node, c.ready_a, s.flip);
                    w.class(doc, s.node, c.ready_b, !s.flip);
                } else {
                    self.text.clear();
                    let _ = write!(
                        self.text,
                        "background: conic-gradient(rgba(4, 6, 18, 0) 0deg {degrees}deg, rgba(255, 214, 140, 0.75) {degrees}deg {}deg, rgba(4, 6, 18, 0.74) {}deg)",
                        degrees + 2,
                        degrees + 2
                    );
                    w.attr(doc, s.sweep, "style", Some(&self.text));
                }
                s.degrees = degrees;
            }
            let tenths = if s.left > 0.0 { (s.left * 10.0).ceil() as i32 } else { 0 };
            if tenths != s.tenths {
                self.text.clear();
                if tenths > 0 && tenths < 100 {
                    let _ = write!(self.text, "{:.1}", tenths as f32 / 10.0);
                } else if tenths >= 100 {
                    let _ = write!(self.text, "{}", (tenths + 9) / 10);
                }
                w.text(doc, s.count, &self.text);
                s.tenths = tenths;
            }
            w.class(doc, s.node, c.oom, self.mana_v < cost);
            w.class(doc, s.node, c.used, s.used_for > 0.0);
        }
        // The cast bar.
        w.class(doc, self.cast, c.on, self.casting.is_some());
        if let Some((i, left)) = self.casting {
            let total = ABILITIES[i].2;
            self.cast_bar.set(1.0 - left / total);
            self.text.clear();
            let _ = write!(self.text, "{:.1} s", left.max(0.0));
            w.text(doc, self.cast_time, &self.text);
        }
        self.cast_bar.step(doc, w, dt);
        // Experience.
        self.xp.set(self.xp_v / 100_000.0);
        self.xp.step(doc, w, dt);
        self.text.clear();
        thousands(&mut self.text, self.xp_v as u32);
        self.text.push_str(" / 100,000 XP");
        w.text(doc, self.xp_text, &self.text);
        // The crosshair.
        self.wide_for -= dt;
        w.class(doc, self.crosshair, c.wide, self.wide_for > 0.0);
        // Objectives.
        let progress = [
            (self.anchors as f32 / 4.0, format!("{}/4", self.anchors)),
            (self.shards as f32 / 20.0, format!("{}/20", self.shards)),
            (1.0 - self.boss_hp, format!("{:.0}%", (1.0 - self.boss_hp) * 100.0)),
        ];
        for ((node, count, bar), (v, text)) in self.goals.iter_mut().zip(progress) {
            bar.set(v);
            bar.step(doc, w, dt);
            w.text(doc, *count, &text);
            w.class(doc, *node, c.done, v >= 1.0);
        }
        // Kills leave the feed as they fade.
        while self.kills.front().is_some_and(|&(_, at)| self.clock - at > 6.0) {
            let (node, _) = self.kills.pop_front().expect("not empty");
            let _ = doc.remove(node);
        }
        // Toasts, one at a time.
        if self.toast_age > 3.5
            && let Some((kind, text)) = self.toasts.pop_front()
        {
            self.toast_age = 0.0;
            self.toast_flip = !self.toast_flip;
            w.text(doc, self.toast_kind, kind);
            w.text(doc, self.toast_text, &text);
            w.class(doc, self.toast, c.a, self.toast_flip);
            w.class(doc, self.toast, c.b, !self.toast_flip);
        }
        // The time of day, a game minute every two seconds.
        let minute = (21 * 60 + 47) + (self.clock / 2.0) as i32;
        if minute != self.minute {
            self.minute = minute;
            self.text.clear();
            let _ = write!(
                self.text,
                "Dusk · {:02}:{:02} · {}, {}",
                (minute / 60) % 24,
                minute % 60,
                412 + (self.heading * 30.0) as i32,
                88 + (self.clock * 0.2) as i32 % 40
            );
            w.text(doc, self.clock_text, &self.text);
        }
    }

    /// The combat log: lines added since the last frame go to the list, which follows the newest unless the
    /// user scrolled up to read.
    fn step_log(&mut self, doc: &mut Document) {
        if self.log_list.is_none() {
            if doc.current().is_none() {
                return;
            }
            match VirtualList::new(doc, self.log, self.lines.len()) {
                Ok(list) => self.log_list = Some(list),
                Err(_) => return,
            }
        }
        let Self {
            log_list,
            lines,
            w,
            follow,
            pinned,
            ..
        } = self;
        let list = log_list.as_mut().expect("made above");
        let scroller = list.scroller();
        let offset = doc.scroll_offset(scroller).1;
        let range = doc.scroll_range(scroller).map_or(0.0, |r| r.1);
        if *follow && offset < *pinned - 1.0 {
            *follow = false;
        } else if !*follow && offset >= range - 1.0 {
            *follow = true;
        }
        if lines.len() > 4_000 {
            lines.drain(..1_000);
            list.remove(doc, 0, 1_000);
        }
        if list.count() != lines.len() {
            list.set_count(doc, lines.len());
        }
        // Scrolling reaches as far as the last layout did: a frame behind the newest line, which the next one shows.
        if *follow {
            list.scroll_to_item(doc, lines.len());
            *pinned = doc.scroll_offset(scroller).1;
        }
        let mut time = String::new();
        list.sync(doc, |doc, row, item| {
            let line = &lines[item];
            time.clear();
            let _ = write!(time, "{:02}:{:02}", line.time / 60, line.time % 60);
            w.text(doc, row.texts[0], &time);
            w.text(doc, row.texts[1], line.who);
            w.text(doc, row.texts[2], &line.what);
            w.text(doc, row.texts[3], &line.amount);
            let class = match line.kind {
                "" => "line",
                "mine" => "line mine",
                "crit" => "line crit",
                "heal" => "line heal",
                "hurt" => "line hurt",
                _ => "line sys",
            };
            w.attr(doc, row.node, "class", Some(class));
        });
    }

    /// The readout: what the last frame cost and what this one changed.
    fn readout(&mut self, doc: &mut Document, interval: f32, start: Option<std::time::Instant>) {
        let p = &mut self.perf;
        // What the last frame cost: the host's measure where it gives one (the web playground: the app and the
        // update, and the drawing), else the app's own time and the document's update.
        let (ms, label) = match p.host {
            Some((update, draw)) => (update + draw, "ms to update and draw a frame"),
            None => (
                p.app_secs * 1000.0 + doc.update_timings().total.as_secs_f64() * 1000.0,
                "ms to update the UI a frame",
            ),
        };
        let measured = start.is_some() || p.host.is_some();
        let t = doc.update_timings();
        let stages = [
            p.app_secs,
            t.style.as_secs_f64(),
            t.animate.as_secs_f64(),
            t.layout.as_secs_f64(),
            t.paint.as_secs_f64(),
            t.other().as_secs_f64(),
        ];
        for (sum, v) in p.stages.iter_mut().zip(stages) {
            *sum += v;
        }
        p.frames += 1;
        if self.started {
            p.samples.push_back(ms as f32);
            if p.samples.len() > p.graph.len() {
                p.samples.pop_front();
            }
            if interval > 0.0 {
                p.intervals.push_back(interval);
                if p.intervals.len() > 30 {
                    p.intervals.pop_front();
                }
            }
        }
        let w = &mut self.w;
        // The graph scrolls: each bar shows a frame, the newest on the right.
        let peak = p.samples.iter().fold(0.0f32, |a, &b| a.max(b));
        let max = [1.0, 2.0, 4.0, 8.0, 16.0, 33.0, 66.0]
            .into_iter()
            .find(|&m| peak <= m)
            .unwrap_or(100.0);
        if max != p.graph_max {
            p.graph_max = max;
            doc.set_text(p.scale_label, &format!("{max} ms"));
        }
        let offset = p.graph.len() - p.samples.len();
        for (k, &bar) in p.graph.iter().enumerate() {
            let v = k
                .checked_sub(offset)
                .and_then(|s| p.samples.get(s))
                .copied()
                .unwrap_or(0.0);
            let h = (v / max).min(1.0) * 30.0;
            w.translate(doc, bar, k as f32 * 4.0, 30.0 - h);
            w.class(doc, bar, self.c.warn, v > 8.0);
        }
        let now = self.last as f32;
        if p.count_stale || now - p.counted_at > 1.0 {
            p.count_stale = false;
            p.counted_at = now;
            let tree = doc.tree();
            p.count = tree
                .descendants(tree.root())
                .filter(|&n| tree.element(n).is_some())
                .count();
        }
        // The numbers four times a second, averaged, so they can be read.
        if now - p.shown_at >= 0.25 || p.shown_at < 0.0 {
            p.shown_at = now;
            let n = p.samples.len().min(15);
            let avg = p.samples.iter().rev().take(n).fold(0.0, |a, b| a + b) / n.max(1) as f32;
            let measured = measured && n > 0;
            let text = if measured {
                format!("{avg:.2}")
            } else {
                "–".to_owned()
            };
            doc.set_text(p.ms, &text);
            doc.set_text(p.label, label);
            let mut t = String::new();
            thousands(&mut t, p.count as u32);
            doc.set_text(p.elements, &t);
            t.clear();
            thousands(&mut t, w.changed as u32);
            doc.set_text(p.changed, &t);
            let live = self.numbers.iter().filter(|n| self.clock - n.born < 1.2).count();
            let animated = 9 + 2 * self.foes.len() + self.embers.len() + live + self.kills.len();
            t.clear();
            thousands(&mut t, animated as u32);
            doc.set_text(p.animated, &t);
            let avg = p.intervals.iter().fold(0.0, |a, b| a + b) / p.intervals.len().max(1) as f32;
            t.clear();
            if avg > 0.0 {
                let _ = write!(t, "{:.0} fps", 1.0 / avg);
            }
            doc.set_text(p.fps, &t);
            // Where the time went: the app's frame and the update's stages, measured here; the web playground's
            // update and drawing, measured by the page around them.
            t.clear();
            let frames = f64::from(p.frames.max(1));
            match p.host {
                Some((update, draw)) => _ = write!(t, "update {update:.2} · draw {draw:.2}"),
                None if measured => {
                    let [app, style, animate, layout, paint, other] = p.stages.map(|s| s * 1000.0 / frames);
                    let _ = write!(
                        t,
                        "app {app:.2} · style {style:.2} · anim {animate:.2} · layout {layout:.2} · paint {paint:.2} · rest {other:.2}"
                    );
                }
                None => {}
            }
            doc.set_text(p.split, &t);
            p.stages = [0.0; 6];
            p.frames = 0;
        }
        p.app_secs = start.map_or(0.0, |s| s.elapsed().as_secs_f64());
    }
}

impl super::App for HudDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        HudDemo::frame(self, doc, time);
    }

    fn timing(&mut self, update_ms: f64, draw_ms: f64) {
        self.perf.host = Some((update_ms, draw_ms));
    }
}

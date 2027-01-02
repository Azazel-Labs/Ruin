//! The editor of examples/level-editor.html: a courtyard whose things are picked, moved, turned and scaled with a gizmo.
//!
//! The level is a list of [`Thing`]s, each a [`Model3d`] and a [`Transform`]. Every frame the app draws them, then hands
//! the picked ones' transforms to [`Gizmos`] in the same breath: `GizmoFrame::transforms` draws the gizmo, moves them
//! while it's dragged and says when a drag ends, which is when an undo step is kept. `Document::gizmo_input` says what
//! the pointer is doing, and `Draw3d::pick` with `Document::pick3d` what was clicked. `Document::orbit3d` turns the
//! camera with what no handle takes. The camp's zone is a [`Prism`]: its corners, walls and height are dragged, and
//! Delete takes the corner pressed last out of it.

use ruin::document::Key;
use ruin::view3d::gizmo::{
    BoxHandles, Gizmos, HandleShape, HandleStyle, Phase, Prism, PrismGizmo, Space, StepsWhen, Tool, TransformGizmo,
};
use ruin::view3d::scene::Transform;
use ruin::view3d::{Color, Draw3d, Model3d, Orbit, Stroke, Vec3, World};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// The gizmo that shapes a zone.
const ZONE: u64 = 4;

/// Toward the sun, from over the shoulder of who looks.
const SUN: Vec3 = [0.35, 0.8, 0.75];

/// What an edit changes of a thing, and undo puts back.
#[derive(Clone, PartialEq)]
struct State {
    at: Transform,
    /// How far its light reaches.
    light: Option<f32>,
    /// The box that sets it off when a player walks in, in its own axes.
    trigger: Option<[Vec3; 2]>,
    /// The part of the yard it marks out, in its own axes.
    zone: Option<Prism>,
}

struct Thing {
    name: String,
    model: Model3d,
    now: State,
}

/// Some things as they were before an edit and after it.
struct Edited {
    things: Vec<usize>,
    before: Vec<State>,
    after: Vec<State>,
}

pub struct LevelEditorDemo {
    stage: Option<NodeId>,
    tools: [(Tool, Option<NodeId>); 4],
    spaces: [(Space, Option<NodeId>); 2],
    snap: Option<NodeId>,
    undo: Option<NodeId>,
    redo: Option<NodeId>,
    rows: Vec<Option<NodeId>>,
    numbers: [[Option<NodeId>; 3]; 3],
    title: Option<NodeId>,
    events: EventCursor,

    things: Vec<Thing>,
    /// What's picked, the last picked at the end.
    picked: Vec<usize>,
    gizmos: Gizmos,
    gizmo: TransformGizmo,
    done: Vec<Edited>,
    undone: Vec<Edited>,

    look: Orbit,
    /// What's picked as it was when the drag under way began.
    held: Option<Vec<State>>,
    /// Whether a box is being dragged over what to pick.
    boxing: bool,
}

fn hex(c: u32) -> Color {
    Color::from_hex(c)
}

/// The models, their feet at the origin.
fn models() -> [Model3d; 7] {
    let tower = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke()
            .fill(hex(0xc4bdaf))
            .block([0.0, 2.0, 0.0], [2.2, 4.0, 2.2]);
        d.fill(hex(0xd8d1c2)).block([0.0, 4.15, 0.0], [2.7, 0.3, 2.7]);
        for (x, z) in [
            (-1.0, -1.0),
            (0.0, -1.0),
            (1.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 1.0),
        ] {
            d.block([x * 1.1, 4.55, z * 1.1], [0.5, 0.5, 0.5]);
        }
        d.fill(hex(0x4b3a2c)).block([0.0, 0.75, 1.1], [0.9, 1.5, 0.08]);
    });
    let wall = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke()
            .fill(hex(0xbab3a6))
            .block([0.0, 0.7, 0.0], [4.0, 1.4, 0.5]);
        d.fill(hex(0xd2cbbd)).block([0.0, 1.48, 0.0], [4.2, 0.16, 0.7]);
    });
    let crate_box = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke()
            .fill(hex(0xd79a58))
            .block([0.0, 0.5, 0.0], [0.94, 0.94, 0.94]);
        d.fill(hex(0xab753e));
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            d.block([x * 0.44, 0.5, z * 0.44], [0.13, 1.0, 0.13]);
        }
        for y in [0.06, 0.94] {
            d.block([0.0, y, 0.0], [1.0, 0.12, 1.0]);
        }
    });
    let tree = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke().fill(hex(0x6d4d33));
        d.capsule([0.0, 0.1, 0.0], [0.0, 1.4, 0.0], World(0.14));
        d.fill(hex(0x4f8a4a)).sphere([0.0, 2.0, 0.0], World(0.85));
        d.fill(hex(0x5c9c54)).sphere([0.35, 2.55, 0.2], World(0.6));
    });
    let lamp = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke().fill(hex(0x34383f));
        d.capsule([0.0, 0.05, 0.0], [0.0, 2.3, 0.0], World(0.06));
        d.block([0.0, 0.08, 0.0], [0.45, 0.16, 0.45]);
        d.fill(hex(0xffdf8a)).sphere([0.0, 2.45, 0.0], World(0.22));
    });
    let steps = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke().fill(hex(0xcac3b6));
        for i in 0..4 {
            let h = 0.25 * (4 - i) as f32;
            d.block([0.0, h / 2.0, 0.4 * i as f32], [1.6, h, 0.4]);
        }
    });
    let flag = Model3d::record(|d| {
        d.light(SUN);
        d.no_stroke().fill(hex(0x8a8f98));
        d.capsule([0.0, 0.05, 0.0], [0.0, 1.9, 0.0], World(0.05));
        d.fill(hex(0x4a90ff)).block([0.36, 1.68, 0.0], [0.66, 0.42, 0.04]);
    });
    [tower, wall, crate_box, tree, lamp, steps, flag]
}

fn level() -> Vec<Thing> {
    let [tower, wall, crate_box, tree, lamp, steps, flag] = models();
    let at = |x: f32, z: f32| Transform::translate([x, 0.0, z]);
    let up = [0.0, 1.0, 0.0];
    let camp = [[0.4, -0.2], [3.6, -0.2], [3.6, 1.0], [2.0, 1.0], [2.0, 2.1], [0.4, 2.1]];
    [
        ("Tower", &tower, at(-4.0, -3.5)),
        ("Wall", &wall, at(-0.6, -4.2)),
        ("Wall 2", &wall, at(3.8, -4.2)),
        ("Wall 3", &wall, at(-4.6, 0.4).rotate(up, 90.0)),
        ("Steps", &steps, at(-1.4, -0.6).rotate(up, 25.0)),
        ("Crate", &crate_box, at(1.8, 0.6).rotate(up, 20.0)),
        ("Crate 2", &crate_box, at(3.0, 0.2)),
        (
            "Small crate",
            &crate_box,
            Transform::translate([2.9, 1.0, 0.2]).rotate(up, 35.0).scale(0.7),
        ),
        ("Tree", &tree, at(4.6, -1.8)),
        ("Lamp", &lamp, at(0.0, 2.6)),
        ("Camp", &flag, at(1.2, 2.2)),
    ]
    .into_iter()
    .map(|(name, model, at)| Thing {
        name: name.to_string(),
        model: model.clone(),
        now: State {
            at,
            light: (name == "Lamp").then_some(3.0),
            trigger: (name == "Steps").then_some([[-1.2, 0.0, -0.4], [1.2, 1.6, 2.4]]),
            zone: (name == "Camp").then(|| Prism::new(camp.map(|[x, z]| [x, 0.0, z]), 1.2)),
        },
    })
    .collect()
}

impl LevelEditorDemo {
    pub fn new(doc: &mut Document) -> LevelEditorDemo {
        doc.set_event_log(true);
        let things = level();
        let list = doc.element_by_id("things");
        let rows = (things.iter())
            .map(|t| {
                let row = doc.create_element(list?, None, "button", &[]).ok()?;
                doc.create_text(row, None, &t.name).ok()?;
                Some(row)
            })
            .collect();
        let id = |s: &str| doc.element_by_id(s);
        let mut demo = LevelEditorDemo {
            stage: id("stage"),
            tools: [
                (Tool::Move, id("t-move")),
                (Tool::Rotate, id("t-rotate")),
                (Tool::Scale, id("t-scale")),
                (Tool::All, id("t-all")),
            ],
            spaces: [(Space::World, id("s-world")), (Space::Local, id("s-local"))],
            snap: id("snap"),
            undo: id("undo"),
            redo: id("redo"),
            rows,
            numbers: ["p", "r", "c"].map(|r| [0, 1, 2].map(|i| id(&format!("{r}{i}")))),
            title: id("name"),
            events: EventCursor::default(),
            things,
            picked: Vec::new(),
            gizmos: Gizmos::default(),
            gizmo: TransformGizmo::default(),
            done: Vec::new(),
            undone: Vec::new(),
            look: Orbit::new([0.0, 0.9, -0.8], 28.0, 27.0, 17.0)
                .fov_deg(40.0)
                .pitches(3.0, 88.0)
                .distances(4.0, 60.0),
            held: None,
            boxing: false,
        };
        if let Some(stage) = demo.stage {
            doc.set_camera3d(stage, demo.look.camera());
        }
        demo.pick(doc, Some(5), false);
        demo
    }

    /// Picks thing `k`, or nothing. With `more` it's added to what's picked, or taken from it.
    fn pick(&mut self, doc: &mut Document, k: Option<usize>, more: bool) {
        let had = k.is_some_and(|k| self.picked.contains(&k));
        if more {
            self.picked.retain(|p| Some(*p) != k);
        } else {
            self.picked.clear();
        }
        if !(more && had) {
            self.picked.extend(k);
        }
        for (i, row) in self.rows.iter().enumerate() {
            if let Some(row) = *row {
                doc.set_class(row, "on", self.picked.contains(&i));
            }
        }
    }

    /// Takes back the last edit, or with `again` the last one taken back.
    fn undo(&mut self, again: bool) {
        let (from, to) = match again {
            true => (&mut self.undone, &mut self.done),
            false => (&mut self.done, &mut self.undone),
        };
        let Some(edit) = from.pop() else { return };
        let was = if again { &edit.after } else { &edit.before };
        for (k, at) in edit.things.iter().zip(was) {
            self.things[*k].now = at.clone();
        }
        to.push(edit);
    }

    /// Takes the picked corner out of the zone that's shown.
    fn remove_corner(&mut self) {
        let (Some(&k), Some(corner)) = (self.picked.last(), self.gizmos.picked_corner(ZONE)) else {
            return;
        };
        let before = self.things[k].now.clone();
        if let Some(zone) = &mut self.things[k].now.zone
            && zone.remove(corner).changed()
        {
            self.gizmos.pick_corner(ZONE, None);
            self.undone.clear();
            self.done.push(Edited {
                things: vec![k],
                before: vec![before],
                after: vec![self.things[k].now.clone()],
            });
        }
    }

    fn letter(&mut self, text: &str) {
        match text {
            "w" => self.gizmo.tool = Tool::Move,
            "e" => self.gizmo.tool = Tool::Rotate,
            "r" => self.gizmo.tool = Tool::Scale,
            "t" => self.gizmo.tool = Tool::All,
            "x" if self.gizmo.space == Space::World => self.gizmo.space = Space::Local,
            "x" => self.gizmo.space = Space::World,
            "z" => self.undo(false),
            "y" => self.undo(true),
            _ => {}
        }
    }

    fn click(&mut self, doc: &mut Document, node: NodeId) {
        let is = |n: Option<NodeId>| n == Some(node);
        if let Some(&(tool, _)) = self.tools.iter().find(|t| is(t.1)) {
            self.gizmo.tool = tool;
        } else if let Some(&(space, _)) = self.spaces.iter().find(|s| is(s.1)) {
            self.gizmo.space = space;
        } else if is(self.snap) {
            self.gizmo.steps.when = match self.gizmo.steps.when {
                StepsWhen::Held => StepsWhen::NotHeld,
                StepsWhen::NotHeld => StepsWhen::Held,
            };
        } else if is(self.undo) || is(self.redo) {
            self.undo(is(self.redo));
        } else if let Some(k) = self.rows.iter().position(|r| is(*r)) {
            let more = doc.modifiers(User::FIRST).shift;
            self.pick(doc, Some(k), more);
        }
    }

    fn input(&mut self, doc: &mut Document) {
        for e in self.events.read(doc).to_vec() {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                EventKind::Key { key: Key::Escape, .. } if !self.gizmos.cancel() => self.pick(doc, None, false),
                EventKind::Key {
                    key: Key::Delete | Key::Backspace,
                    ..
                } if !self.gizmos.busy() => self.remove_corner(),
                EventKind::Text { text, .. } if !self.gizmos.busy() => self.letter(&text),
                EventKind::Activated => self.click(doc, e.node),
                _ => {}
            }
        }
    }

    fn draw(things: &[Thing], picked: &[usize], d: &mut Draw3d<'_>) {
        d.light(SUN)
            .no_stroke()
            .fill(hex(0x7f9a68))
            .block([0.0, -0.1, 0.0], [18.0, 0.2, 16.0]);
        d.no_fill().stroke(Stroke::px(1.0).color(Color::BLACK.with_alpha(0.22)));
        d.grid([-9.0, 0.02, -8.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [18, 16]);
        for (k, t) in things.iter().enumerate() {
            d.pick(k as u64).model(&t.model).placed(t.now.at);
        }
        // Each zone, seen through, its outline on the ground.
        d.no_pick();
        for t in things {
            if let Some(zone) = &t.now.zone {
                let at = t.now.at;
                let [floor, top] = [0.03, zone.height]
                    .map(|y| -> Vec<Vec3> { (zone.points.iter().map(|p| at.put([p[0], p[1] + y, p[2]]))).collect() });
                let lift = [0, 1, 2].map(|i| top[0][i] - floor[0][i]);
                d.no_stroke().fill(hex(0x4a90ff).with_alpha(0.16)).prism(&floor, lift);
                d.no_fill().stroke(Stroke::px(1.0).color(hex(0x4a90ff).with_alpha(0.6)));
                d.polygon(&floor);
            }
        }
        // A frame round each picked thing, the last one's brighter, faded where the scene is in front of it.
        d.no_pick().no_fill();
        for &k in picked {
            let last = picked.last() == Some(&k);
            let color = hex(0xffd23f).with_alpha(if last { 0.95 } else { 0.5 });
            d.stroke(Stroke::px(1.5).color(color));
            d.wire_bounds(things[k].model.bounds(), &things[k].now.at);
        }
    }

    /// Shows on the page what's picked and how it's worked on.
    fn page(&self, doc: &mut Document) {
        let on = |doc: &mut Document, n: Option<NodeId>, class: &str, on: bool| {
            if let Some(n) = n {
                doc.set_class(n, class, on);
            }
        };
        for (tool, n) in self.tools {
            on(doc, n, "on", tool == self.gizmo.tool);
        }
        for (space, n) in self.spaces {
            on(doc, n, "on", space == self.gizmo.space);
        }
        on(doc, self.snap, "on", self.gizmo.steps.when == StepsWhen::NotHeld);
        on(doc, self.stage, "sizing", self.gizmos.hovered().is_some());
        on(doc, self.stage, "held", self.gizmos.busy());
        for (n, any) in [(self.undo, !self.done.is_empty()), (self.redo, !self.undone.is_empty())] {
            if let Some(n) = n {
                doc.set_attr(n, "disabled", (!any).then_some(""));
            }
        }
        let last = self.picked.last().map(|k| &self.things[*k]);
        let name = match (last, self.picked.len()) {
            (None, _) => "Nothing picked".to_string(),
            (Some(t), 1) => t.name.clone(),
            (Some(_), n) => format!("{n} things"),
        };
        if let Some(n) = self.title {
            doc.set_text(n, &name);
        }
        let rows = last.map(|t| [t.now.at.translate, t.now.at.degrees(), t.now.at.scale]);
        for (r, row) in self.numbers.iter().enumerate() {
            for (i, n) in row.iter().enumerate() {
                let text = rows.map_or("–".to_string(), |v| match r {
                    // No minus before a zero.
                    1 => format!("{:.0}°", v[r][i].round() + 0.0),
                    _ => format!("{:.2}", (v[r][i] * 100.0).round() / 100.0 + 0.0),
                });
                if let Some(n) = *n {
                    doc.set_text(n, &text);
                }
            }
        }
    }
}

impl crate::samples::App for LevelEditorDemo {
    fn frame(&mut self, doc: &mut Document, _time: f64) {
        self.input(doc);
        let Some((stage, input)) = self.stage.and_then(|s| Some((s, doc.gizmo_input(s, User::FIRST)?))) else {
            return;
        };
        let shift = doc.modifiers(User::FIRST).shift;
        let before: Vec<State> = self.picked.iter().map(|k| self.things[*k].now.clone()).collect();
        let mut now = before.clone();
        let mut at: Vec<Transform> = now.iter().map(|s| s.at).collect();
        let (things, picked, gizmos, gizmo) = (&self.things, &self.picked, &mut self.gizmos, &self.gizmo);
        let mut done = false;
        let boxing = self.boxing;
        let mut boxed = None;
        doc.draw3d(stage, |d| {
            Self::draw(things, picked, d);
            let mut g = gizmos.frame(d, &input);
            // The light and the trigger of the last one picked, each with its own handles.
            if let Some(last) = now.last_mut() {
                let style = HandleStyle {
                    color: hex(0xffdf8a),
                    ..HandleStyle::default()
                };
                if let Some(light) = &mut last.light {
                    let [x, y, z] = last.at.translate;
                    done |= g.radius(1, [x, y + 2.45, z], light, &style).phase == Phase::Ended;
                }
                let style = HandleStyle {
                    shape: HandleShape::Cube,
                    color: hex(0x7fe0c8),
                    ..HandleStyle::default()
                };
                if let Some(trigger) = &mut last.trigger {
                    done |= g.bounds_by(2, &last.at, trigger, BoxHandles::All, &style).phase == Phase::Ended;
                }
                if let Some(zone) = &mut last.zone {
                    let gizmo = PrismGizmo {
                        style: HandleStyle {
                            shape: HandleShape::Dot,
                            color: hex(0x9cc4ff),
                            ..style
                        },
                        ..PrismGizmo::default()
                    };
                    done |= g.prism(ZONE, &last.at, zone, &gizmo).phase == Phase::Ended;
                }
            }
            done |= g.transforms(0, &mut at, gizmo).phase == Phase::Ended;
            if shift || boxing {
                boxed = g.marquee(3, hex(0xffd23f));
            }
        });
        for (s, at) in now.iter_mut().zip(at) {
            s.at = at;
        }
        for (k, s) in self.picked.iter().zip(&now) {
            self.things[*k].now = s.clone();
        }
        // An undo step goes from what they were when the drag began, not from the last frame.
        if self.gizmos.busy() && self.held.is_none() {
            self.held = Some(before);
        }
        if !self.gizmos.busy()
            && let Some(before) = self.held.take()
            && done
            && before != now
        {
            self.undone.clear();
            self.done.push(Edited {
                things: self.picked.clone(),
                before,
                after: now,
            });
        }
        if let Some(m) = boxed.filter(|m| m.phase == Phase::Ended && !m.click()) {
            for k in 0..self.things.len() {
                let t = &self.things[k];
                if !self.picked.contains(&k) && m.touches(t.model.bounds(), &t.now.at) {
                    self.pick(doc, Some(k), true);
                }
            }
        }
        // What a handle took isn't a click on the scene or a turn of the camera, nor is a box once it's more than a click.
        self.boxing = boxed.is_some_and(|m| m.phase != Phase::Ended);
        if self.gizmos.busy() && !boxed.is_some_and(|m| m.click()) {
            doc.leave_orbit3d(stage, User::FIRST);
        } else if let Some((x, y)) = doc.orbit3d(stage, User::FIRST, &mut self.look).click {
            let k = doc.pick3d(stage, x, y).map(|id| id as usize);
            self.pick(doc, k.filter(|k| *k < self.things.len()), shift);
        }
        self.page(doc);
    }
}

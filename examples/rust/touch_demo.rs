//! The game of examples/touch-controls.html, played with touch controls: a yard to run and jump around in, gems to
//! pick up and balls to throw at targets.
//!
//! What a thumb does comes as a gamepad's state does (`Document::touch_pad`), with how far it looked around beside it
//! (`Document::take_look`) and its taps and pinches as events (`Document::take_touch_event`). The game has no code
//! for where the controls are, how big they are or which kind of stick moves it: that's the page's, and the player's.

use ruin::view3d::{Camera, Color, Draw3d, Vec3, World};
use ruin::{Document, EventCursor, EventKind, NodeId, PadAxis, PadButton, TouchEventKind, User};

/// Half the yard's width.
const YARD: f32 = 16.0;
const SUN: Vec3 = [0.5, 0.8, 0.35];
/// Meters a second, walking and running, and what a jump starts with against what pulls it down.
const WALK: f32 = 4.6;
const RUN: f32 = 8.2;
const JUMP: f32 = 7.4;
const FALL: f32 = 19.0;
const THROW: f32 = 34.0;
/// Seconds between balls while the button's held.
const AGAIN: f32 = 0.22;
/// Degrees the camera turns for each pixel a finger moves.
const TURN: f32 = 0.32;
const SIZE: f32 = 0.38;
const BACK: f32 = 5.6;

/// The boxes in the yard: where each stands and its size.
const BOXES: [([f32; 2], Vec3); 7] = [
    ([-5.0, -4.0], [3.0, 1.0, 3.0]),
    ([-7.6, -6.4], [2.6, 2.0, 2.6]),
    ([5.5, -7.0], [5.0, 1.0, 2.0]),
    ([8.4, 1.5], [2.0, 1.2, 6.0]),
    ([-9.0, 5.0], [2.0, 1.0, 5.0]),
    ([1.0, 8.5], [6.0, 1.0, 2.0]),
    ([0.0, -12.0], [8.0, 1.6, 2.4]),
];
const GEMS: [Vec3; 9] = [
    [-5.0, 1.8, -4.0],
    [-7.6, 2.8, -6.4],
    [5.5, 1.8, -7.0],
    [8.4, 2.0, 1.5],
    [-9.0, 1.8, 5.0],
    [1.0, 1.8, 8.5],
    [0.0, 2.4, -12.0],
    [3.0, 0.8, -2.0],
    [-2.0, 0.8, 3.5],
];
/// The targets: where each hangs, and how far it swings.
const TARGETS: [(Vec3, f32); 5] = [
    ([-3.0, 3.0, -14.0], 2.5),
    ([4.0, 4.2, -13.0], 3.5),
    ([13.0, 3.0, -4.0], 3.0),
    ([-13.0, 3.6, 0.0], 3.0),
    ([6.0, 3.2, 13.0], 4.0),
];
const TARGET: f32 = 0.7;

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| a[k] + b[k])
}

fn times(a: Vec3, by: f32) -> Vec3 {
    a.map(|v| v * by)
}

fn far(a: Vec3, b: Vec3) -> f32 {
    [0, 1, 2].map(|k| (a[k] - b[k]).powi(2)).iter().sum::<f32>().sqrt()
}

fn toward(a: Vec3, b: Vec3) -> Vec3 {
    let d = far(a, b).max(1e-4);
    [0, 1, 2].map(|k| (b[k] - a[k]) / d)
}

struct Ball {
    at: Vec3,
    way: Vec3,
    left: f32,
}

pub struct TouchDemo {
    world: Option<NodeId>,
    aim: Option<NodeId>,
    gems: Option<NodeId>,
    hits: Option<NodeId>,
    tip: Option<NodeId>,
    controls: Option<NodeId>,
    events: EventCursor,
    paused: bool,
    /// The player: where the feet are, how fast it goes up, and which way it faces, in degrees.
    at: Vec3,
    rise: f32,
    facing: f32,
    /// The camera, behind the player's shoulder.
    yaw: f32,
    pitch: f32,
    back: f32,
    /// Seconds each gem and target is still gone.
    gem_gone: [f32; GEMS.len()],
    target_gone: [f32; TARGETS.len()],
    balls: Vec<Ball>,
    reload: f32,
    score: [u32; 2],
    was_jumping: bool,
    last: f64,
    clock: f32,
}

impl TouchDemo {
    pub fn new(doc: &mut Document) -> TouchDemo {
        doc.set_event_log(true);
        let id = |s: &str| doc.element_by_id(s);
        TouchDemo {
            world: id("world"),
            aim: id("aim"),
            gems: id("gems"),
            hits: id("hits"),
            tip: id("tip"),
            controls: id("move"),
            events: EventCursor::default(),
            paused: false,
            at: [0.0, 0.0, 5.0],
            rise: 0.0,
            facing: 0.0,
            yaw: 0.0,
            pitch: 14.0,
            back: BACK,
            gem_gone: [0.0; GEMS.len()],
            target_gone: [0.0; TARGETS.len()],
            balls: Vec::new(),
            reload: 0.0,
            score: [0; 2],
            was_jumping: false,
            last: 0.0,
            clock: 0.0,
        }
    }

    /// The page's own buttons: the menu, and arranging the controls.
    fn menu(&mut self, doc: &mut Document) {
        let Some(body) = doc.body() else { return };
        for e in self.events.read(doc).to_vec() {
            if e.kind != EventKind::Activated {
                continue;
            }
            let id = doc.attr(e.node, "id").unwrap_or("").to_owned();
            match id.as_str() {
                "resume" => self.pause(doc, false),
                "arrange" => {
                    self.pause(doc, false);
                    doc.set_class(body, "arranging", true);
                    doc.set_touch_editing(true);
                }
                "reset" => _ = doc.set_touch_places(&[]),
                "done" => {
                    doc.set_touch_editing(false);
                    doc.set_class(body, "arranging", false);
                }
                _ => {}
            }
        }
        if !self.paused {
            return;
        }
        let picked = |id: &str| doc.element_by_id(id).is_some_and(|n| doc.checked(n) == Some(true));
        let themes = ["neon", "candy"].map(|theme| (theme, picked(&format!("t-{theme}"))));
        let kind = ["dpad", "fixed", "follow"]
            .into_iter()
            .find(|k| picked(&format!("m-{k}")));
        for (theme, on) in themes {
            doc.set_class(body, theme, on);
        }
        // What moves the player is one element, which is whichever kind of control its attributes say.
        if let Some(node) = self.controls {
            let kind = kind.unwrap_or("floating");
            let stick = kind != "dpad";
            doc.set_attr(node, "touch-control", Some(if stick { "left-stick" } else { "dpad" }));
            doc.set_attr(node, "touch-origin", stick.then_some(kind));
        }
    }

    fn pause(&mut self, doc: &mut Document, on: bool) {
        self.paused = on;
        if let Some(body) = doc.body() {
            doc.set_class(body, "paused", on);
        }
    }

    /// Reads the controls and moves everything on by `dt` seconds.
    fn play(&mut self, doc: &mut Document, dt: f32) {
        let pad = doc.touch_pad(User::FIRST);
        // The camera goes just as far as the finger, whatever the frame rate.
        let (dx, dy) = doc.take_look(User::FIRST);
        self.yaw -= dx * TURN;
        self.pitch = (self.pitch + dy * TURN).clamp(-12.0, 70.0);
        while let Some(e) = doc.take_touch_event() {
            match e.kind {
                TouchEventKind::Gesture(g) => self.back = (self.back / g.scale).clamp(3.0, 12.0),
                TouchEventKind::Tap { count: 2, .. } => (self.yaw, self.pitch) = (self.facing, 14.0),
                TouchEventKind::Pad {
                    button: PadButton::Start,
                    down: true,
                } => self.pause(doc, true),
                TouchEventKind::Down => {
                    if let Some(tip) = self.tip {
                        doc.set_class(tip, "gone", true);
                    }
                }
                _ => {}
            }
        }

        // The stick or the d-pad, whichever the page has, turned by the camera.
        let key = |less, more| f32::from(u8::from(pad.is_down(more))) - f32::from(u8::from(pad.is_down(less)));
        let mut x = pad.axis(PadAxis::LeftX) + key(PadButton::Left, PadButton::Right);
        let mut y = pad.axis(PadAxis::LeftY) + key(PadButton::Up, PadButton::Down);
        let long = x.hypot(y).max(1.0);
        (x, y) = (x / long, y / long);
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        let go = [x * cos + y * sin, 0.0, -x * sin + y * cos];
        let locked = self.controls.is_some_and(|n| doc.has_custom_state(n, "locked"));
        let speed = if locked || pad.is_down(PadButton::West) {
            RUN
        } else {
            WALK
        };
        self.at = add(self.at, times(go, speed * dt));
        if x.hypot(y) > 0.01 {
            let to = (-go[0]).atan2(-go[2]).to_degrees();
            let turn = (to - self.facing + 180.0).rem_euclid(360.0) - 180.0;
            self.facing += turn * (1.0 - (-dt * 14.0).exp());
        }

        let floor = self.stand();
        let standing = self.at[1] <= floor + 0.001 && self.rise <= 0.0;
        let jumping = pad.is_down(PadButton::South);
        if standing {
            (self.at[1], self.rise) = (floor, 0.0);
            if jumping && !self.was_jumping {
                self.rise = JUMP;
            }
        } else {
            self.rise -= FALL * dt;
        }
        self.was_jumping = jumping;
        self.at[1] = (self.at[1] + self.rise * dt).max(floor);

        for (gone, gem) in self.gem_gone.iter_mut().zip(GEMS) {
            *gone -= dt;
            if *gone <= 0.0 && far(add(self.at, [0.0, 0.8, 0.0]), gem) < 1.0 {
                (*gone, self.score[0]) = (6.0, self.score[0] + 1);
            }
        }

        self.reload -= dt;
        if pad.is_down(PadButton::RightTrigger) && self.reload <= 0.0 {
            self.reload = AGAIN;
            let hand = add(self.at, [cos * 0.35, 1.15, -sin * 0.35]);
            let way = toward(hand, self.aimed().0);
            self.balls.push(Ball {
                at: hand,
                way,
                left: 1.4,
            });
            self.facing = self.yaw;
        }
        for ball in &mut self.balls {
            // In steps shorter than a target, so that none is flown through between two frames.
            for _ in 0..4 {
                ball.at = add(ball.at, times(ball.way, THROW * dt / 4.0));
                for (i, gone) in self.target_gone.iter_mut().enumerate() {
                    if *gone <= 0.0 && ball.left > 0.0 && far(ball.at, target(i, self.clock)) < TARGET + 0.15 {
                        (*gone, ball.left, self.score[1]) = (2.0, 0.0, self.score[1] + 1);
                    }
                }
            }
            ball.left -= dt;
        }
        self.balls.retain(|b| b.left > 0.0 && b.at[1] > 0.0);
        self.target_gone.iter_mut().for_each(|g| *g -= dt);
        self.clock += dt;
    }

    /// Keeps the player in the yard and out of the boxes, and says how high the ground under it is.
    fn stand(&mut self) -> f32 {
        let mut floor: f32 = 0.0;
        for ([bx, bz], size) in BOXES {
            let (dx, dz) = (self.at[0] - bx, self.at[2] - bz);
            let (wide, deep) = (size[0] / 2.0 + SIZE, size[2] / 2.0 + SIZE);
            if dx.abs() >= wide || dz.abs() >= deep {
                continue;
            }
            if self.at[1] >= size[1] - 0.15 {
                floor = floor.max(size[1]);
            } else if wide - dx.abs() < deep - dz.abs() {
                self.at[0] = bx + wide.copysign(dx);
            } else {
                self.at[2] = bz + deep.copysign(dz);
            }
        }
        for k in [0, 2] {
            self.at[k] = self.at[k].clamp(SIZE - YARD, YARD - SIZE);
        }
        floor
    }

    /// What the camera looks at: beside the player's head, so that the aim isn't on their back.
    fn shoulder(&self) -> Vec3 {
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        add(self.at, [cos * 0.8, 1.6, -sin * 0.8])
    }

    /// What the middle of the screen is over: a target there, or a point far along.
    fn aimed(&self) -> (Vec3, bool) {
        let ((sin, cos), (up, flat)) = (self.yaw.to_radians().sin_cos(), self.pitch.to_radians().sin_cos());
        let way = [-sin * flat, -up, -cos * flat];
        let from = self.shoulder();
        for (i, gone) in self.target_gone.iter().enumerate() {
            let at = target(i, self.clock);
            let along: f32 = (0..3).map(|k| (at[k] - from[k]) * way[k]).sum();
            // A little wider than it is: thumbs aim less finely than a mouse.
            if *gone <= 0.0 && along > 0.0 && far(add(from, times(way, along)), at) < TARGET * 1.6 {
                // Where it will be when a ball gets there.
                return (target(i, self.clock + along / THROW), true);
            }
        }
        (add(from, times(way, 40.0)), false)
    }

    fn draw(&self, d: &mut Draw3d<'_>) {
        let hex = Color::from_hex;
        d.light(SUN).no_stroke();
        // The yard is flat tiles: a floor that reaches under the camera, which a block can't.
        const TILE: f32 = 4.0;
        for i in 0..64 {
            let (x, z) = ((i % 8) as f32 * TILE - YARD, (i / 8) as f32 * TILE - YARD);
            d.fill(hex(if (i % 8 + i / 8) % 2 == 0 { 0x6a9a63 } else { 0x5f8e5b }));
            d.polygon(&[
                [x, 0.0, z],
                [x + TILE, 0.0, z],
                [x + TILE, 0.0, z + TILE],
                [x, 0.0, z + TILE],
            ]);
        }
        for (i, ([x, z], size)) in BOXES.into_iter().enumerate() {
            d.fill(hex([0xc9825a, 0x7f9fc4, 0xd9b36a][i % 3]));
            d.block([x, size[1] / 2.0, z], size);
        }
        for (i, gem) in GEMS.into_iter().enumerate() {
            if self.gem_gone[i] <= 0.0 {
                let bob = (self.clock * 2.4 + i as f32).sin() * 0.1;
                let turn = self.clock * 90.0 + i as f32 * 40.0;
                d.fill(hex(0xffc93c))
                    .block(add(gem, [0.0, bob, 0.0]), [0.32; 3])
                    .turn([0.0, 1.0, 0.0], turn);
            }
        }
        for (i, gone) in self.target_gone.iter().enumerate() {
            let at = target(i, self.clock);
            if *gone <= 0.0 {
                d.fill(hex(0xe8574a)).sphere(at, World(TARGET));
                self.shadow(d, at, TARGET * 0.8);
            } else if *gone > 1.7 {
                let k = (2.0 - gone) / 0.3;
                d.fill(hex(0xffd9a0).with_alpha(1.0 - k))
                    .sphere(at, World(TARGET * (1.0 + k)));
            }
        }
        for b in &self.balls {
            d.fill(hex(0xfff3c4)).sphere(b.at, World(0.15));
        }

        // The player: a body, a head and a scarf that shows which way it faces.
        self.shadow(d, self.at, 0.45);
        let (sin, cos) = self.facing.to_radians().sin_cos();
        let up = |y: f32, ahead: f32| add(self.at, [-sin * ahead, y, -cos * ahead]);
        d.fill(hex(0x3f6fd8)).capsule(up(0.38, 0.0), up(0.95, 0.0), World(0.36));
        d.fill(hex(0xf2c7a0)).sphere(up(1.5, 0.0), World(0.29));
        d.fill(hex(0xf0583f)).capsule(up(1.2, 0.0), up(1.1, -0.55), World(0.11));
        d.fill(hex(0x20242e))
            .capsule(up(1.54, 0.24), up(1.54, 0.25), World(0.09));
    }

    /// The shadow of something at `at`, on what's right under it.
    fn shadow(&self, d: &mut Draw3d<'_>, at: Vec3, wide: f32) {
        let over = |[x, z]: [f32; 2], s: Vec3| (at[0] - x).abs() < s[0] / 2.0 && (at[2] - z).abs() < s[2] / 2.0;
        let under = BOXES.iter().filter(|(p, s)| over(*p, *s) && at[1] >= s[1] - 0.2);
        let floor = under.map(|(_, s)| s[1]).fold(0.0, f32::max);
        d.fill(Color::BLACK.with_alpha(0.3))
            .disc([at[0], floor + 0.02, at[2]], World(wide));
    }
}

/// Where target `i` hangs at `time`.
fn target(i: usize, time: f32) -> Vec3 {
    let (at, swing) = TARGETS[i];
    let by = (time * 0.9 + i as f32 * 1.7).sin() * swing;
    if i.is_multiple_of(2) {
        add(at, [by, 0.0, 0.0])
    } else {
        add(at, [0.0, by * 0.3, by])
    }
}

impl crate::samples::App for TouchDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(world) = self.world else { return };
        let dt = (time - self.last).clamp(0.0, 0.05) as f32;
        self.last = time;
        self.menu(doc);
        if !self.paused && !doc.touch_editing() {
            self.play(doc, dt);
        }
        let camera = Camera::orbit(self.shoulder(), self.yaw, self.pitch, self.back);
        doc.set_camera3d(world, camera.fov_deg(58.0));
        doc.draw3d(world, |d| self.draw(d));
        if let Some(aim) = self.aim {
            doc.set_class(aim, "on", self.aimed().1);
        }
        for (node, n) in [self.gems, self.hits].into_iter().zip(self.score) {
            if let Some(node) = node {
                doc.set_text(node, &n.to_string());
            }
        }
    }
}

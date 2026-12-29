//! An open-world game's map screen for examples/city.html: the island of Saltmere, all of it one 3D view, from the sea
//! around it down to a street.
//!
//! [`land`], [`regions`], [`plan`], [`roads`], [`town`] and [`marks`] make the island from a fixed seed: its ground, what
//! each part of it is like, its roads, its buildings and its bridges. [`tiles`] turns it into models
//! ([`ruin::view3d::Model3d`]), which the GPU keeps: the ground in squares, coarse ones far off and finer ones nearer,
//! and what's built in squares of its own. [`view`] picks the ones a camera needs and makes a few a frame. The page's
//! names and icons are elements pinned to their places, which make room for each other ([`labels`]). [`nav`] finds the
//! way to a waypoint and drives a car along it; the small map seen while driving is a second view of the same models.

use ruin::document::{Document, EventCursor, EventKind, FocusFrom, Key, PadButton, User};
use ruin::dom::NodeId;
use ruin::view3d::{Color, Draw3d, Length, LineCap, LineJoin, Stroke, Vec3};

#[path = "city_demo/built.rs"]
mod built;
#[path = "city_demo/hand.rs"]
mod hand;
#[path = "city_demo/labels.rs"]
mod labels;
#[path = "city_demo/land.rs"]
mod land;
#[path = "city_demo/marks.rs"]
mod marks;
#[path = "city_demo/nav.rs"]
mod nav;
#[path = "city_demo/places.rs"]
mod places;
#[path = "city_demo/plan.rs"]
mod plan;
#[path = "city_demo/regions.rs"]
mod regions;
#[path = "city_demo/roads.rs"]
mod roads;
#[path = "city_demo/tiles.rs"]
mod tiles;
#[path = "city_demo/town.rs"]
mod town;
#[path = "city_demo/trace.rs"]
mod trace;
#[path = "city_demo/view.rs"]
mod view;

use hand::Hand;
use labels::Labels;
use land::{HALF, P, dist, lerp};
use nav::{Car, METERS, Move, Nav, Route, spoken};
use places::{PLACES, SORTS, START};
use roads::Class;
use tiles::World;
use view::{Look, Models, NEAREST, Sight, tilt};

/// How much faster than its road's speed the car drives: it's a game.
const HURRY: f32 = 1.6;
/// How far a press moves before it's a drag.
const SLOP: f32 = 5.0;
/// The camera behind the car, and the small map's over it.
const CHASE: (f32, f32) = (13.0, 24.0);
const MINI: (f32, f32) = (105.0, 58.0);
/// How many models a frame may make: the ground of one square takes a few milliseconds.
const MAKES: usize = 1;

/// The route's color, and its edge's.
const ROUTE: u32 = 0xff7d4d;
const ROUTE_EDGE: u32 = 0x5b1f10;

/// Where the player's going.
struct Trip {
    place: Option<usize>,
    /// Where it was put, which may be off the road the route ends on.
    at: P,
    name: String,
    route: Route,
    /// The route as it lies on the ground: its points, and how far along each is.
    laid: Vec<(Vec3, f32)>,
    /// How far along it the car is.
    done: f32,
    since: f64,
}

/// A press that may become a drag: where it went down, and the ground under it then.
struct Press {
    at: [f32; 2],
    ground: P,
    moved: bool,
}

/// The page's elements that change as it runs.
struct Page {
    body: Option<NodeId>,
    map: Option<NodeId>,
    mini: Option<NodeId>,
    you: Option<NodeId>,
    flag: Option<NodeId>,
    mini_you: Option<NodeId>,
    north: Option<NodeId>,
}

pub struct CityDemo {
    page: Page,
    labels: Labels,
    hand: Hand,
    events: EventCursor,
    world: World,
    nav: Nav,
    models: Models,
    car: Car,
    trip: Option<Trip>,
    /// Where the camera is, and what it's easing to.
    look: Look,
    goal: Look,
    /// How far the 3D is in, from 0 for a flat map to 1, and whether it's wanted.
    depth: f32,
    raised: bool,
    driving: bool,
    /// The ground kept under a point of the view while it zooms.
    hold: Option<([f32; 2], P)>,
    press: Option<Press>,
    /// Where the pointer was last while it turns the map, and how far it's gone since its press.
    turning: Option<f32>,
    turned: f32,
    /// Which way it's steered by the page's buttons or the arrow keys, and until when.
    steer: (f32, f64),
    /// Since when the car's been off the route.
    lost: Option<f64>,
    farthest: f32,
    placed: bool,
    /// Whether it opens on the whole island, however big the view is.
    whole: bool,
    with_pad: bool,
    size: [f32; 2],
    time: f64,
    last: f64,
    said: f64,
}

/// Turns `a` toward `b`, in degrees, by share `k`, the short way round.
fn toward(a: f32, b: f32, k: f32) -> f32 {
    let d = (b - a + 540.0).rem_euclid(360.0) - 180.0;
    a + d * k
}

/// The way the camera's turned to look the way `way` points.
fn yaw_of(way: P) -> f32 {
    (-way[0]).atan2(-way[1]).to_degrees()
}

fn text(doc: &mut Document, id: &str, s: &str) {
    if let Some(n) = doc.element_by_id(id) {
        doc.set_text(n, s);
    }
}

fn class(doc: &mut Document, id: &str, class: &str, on: bool) {
    if let Some(n) = doc.element_by_id(id) {
        doc.set_class(n, class, on);
    }
}

/// How long `seconds` of driving is, as a sat nav says it.
fn minutes(seconds: f32) -> String {
    let s = seconds / HURRY;
    if s < 60.0 {
        format!("{} sec", ((s / 5.0).ceil() * 5.0).max(5.0) as u32)
    } else {
        format!("{} min", (s / 60.0).round() as u32)
    }
}

impl CityDemo {
    pub fn new(doc: &mut Document) -> CityDemo {
        doc.set_event_log(true);
        let hand = Hand::default();
        hand.define(doc);
        let world = World::new();
        let nav = Nav::new(&world.roads);
        let id = |s: &str| doc.element_by_id(s);
        let page = Page {
            body: id("map").and_then(|m| doc.tree().node(m).parent()),
            map: id("map"),
            mini: id("mini"),
            you: id("you"),
            flag: id("flag"),
            mini_you: id("mini-you"),
            north: id("north"),
        };
        // The page can say where it opens: x, z, how far off and which way it looks.
        let given: Vec<f32> = (page.map)
            .and_then(|m| doc.attr(m, "data-look"))
            .map(|s| s.split_whitespace().filter_map(|v| v.parse().ok()).collect())
            .unwrap_or_default();
        let look = Look {
            at: [
                given.first().copied().unwrap_or(-8.0),
                given.get(1).copied().unwrap_or(14.0),
            ],
            far: given.get(2).copied().unwrap_or(1900.0),
            yaw: given.get(3).copied().unwrap_or(0.0),
            pitch: 89.0,
            rise: 0.0,
        };
        let whole = given.len() < 3;
        let spot = nav.snap(&world.roads, START, Class::Highway).map(|s| s.0);
        let car = Car::new(&world.roads, spot.unwrap_or(nav::Spot { edge: 0, along: 0.0 }));
        let labels = Labels::new(doc, page.map, &world, car.at);
        let mut demo = CityDemo {
            page,
            labels,
            hand,
            events: EventCursor::default(),
            world,
            nav,
            models: Models::new(),
            car,
            trip: None,
            look,
            goal: look,
            depth: 1.0,
            raised: true,
            driving: false,
            hold: None,
            press: None,
            turning: None,
            turned: 0.0,
            steer: (0.0, 0.0),
            lost: None,
            farthest: 1900.0,
            placed: false,
            whole,
            with_pad: false,
            size: [1280.0, 720.0],
            time: 0.0,
            last: 0.0,
            said: -1.0,
        };
        demo.car.high = demo.high(&demo.car);
        demo
    }

    /// How high the car's road is under it.
    fn high(&self, car: &Car) -> f32 {
        let way = self.world.roads.edges[car.edge as usize].way;
        self.world.road_height(way, car.at)
    }

    fn sight(&self) -> Sight {
        let ground = if self.driving || self.look.far < 40.0 {
            // Behind the car it follows the road, bridges and all.
            let near = 1.0 - land::step(6.0, 40.0, dist(self.look.at, self.car.at));
            let land = self.world.land.height(self.look.at).max(0.0);
            lerp(land, self.car.high, near)
        } else {
            self.world.land.height(self.look.at).max(0.0)
        };
        Sight::new(&self.look, ground, self.size)
    }

    /// The point of the map view that page point (`x`, `y`) is.
    fn in_map(&self, doc: &Document, x: f32, y: f32) -> Option<[f32; 2]> {
        let (px, py) = doc.point_in(self.page.map?, x, y)?;
        Some([px, py])
    }

    /// Zooms by `factor`, under 1 for nearer, about point `at` of the view.
    fn zoom_by(&mut self, factor: f32, at: Option<[f32; 2]>) {
        let to = (self.goal.far * factor).clamp(NEAREST, self.farthest);
        self.goal.far = to;
        let at = at.unwrap_or(self.size.map(|v| v / 2.0));
        self.hold = self.sight().ground(&self.world, at).map(|g| (at, g));
    }

    /// Looks at `at` from no farther than `far` off.
    fn go_to(&mut self, at: P, far: f32) {
        self.hold = None;
        self.goal.at = at;
        self.goal.far = self.goal.far.min(far).max(NEAREST);
    }

    /// Finds the way to `at`, a place's or a spot on the map.
    fn set_waypoint(&mut self, doc: &mut Document, at: P, place: Option<usize>) {
        let Some((to, _, off)) = self.nav.stop(&self.world.roads, at) else {
            return;
        };
        let way = self.world.roads.edges[to.edge as usize].way;
        let name = match place {
            Some(k) => PLACES[k].name.to_owned(),
            None if off < 12.0 => self.world.roads.ways[way as usize].name.clone(),
            None => self.district(at).to_owned(),
        };
        let from = self.car.spot(&self.world.roads);
        let parked = self.car.speed < 0.05;
        let moving = (!parked).then_some(self.car.toward);
        let Some(route) = self.nav.route(&self.world.roads, from, to, moving, &name) else {
            return;
        };
        // Parked the wrong way round, it turns round first.
        if parked {
            let edge = self.world.roads.edges[self.car.edge as usize];
            let ahead = edge.ends[usize::from(to.along >= from.along)];
            if route.nodes.first().copied().unwrap_or(ahead) != self.car.toward {
                self.car.turn_back(&self.world.roads);
            }
        }
        self.trip = Some(Trip {
            place,
            at,
            name,
            laid: self.world.laid(&route),
            route,
            done: 0.0,
            since: self.time,
        });
        self.lost = None;
        self.show_trip(doc);
    }

    fn clear_waypoint(&mut self, doc: &mut Document) {
        self.trip = None;
        self.show_trip(doc);
    }

    /// The district or the stretch of country `at` is in.
    fn district(&self, at: P) -> &'static str {
        labels::district(&self.world, at)
    }

    /// Fills in the waypoint's card and the list of turns to it.
    fn show_trip(&mut self, doc: &mut Document) {
        let on = self.trip.is_some();
        class(doc, "card", "on", on);
        if let Some(b) = self.page.body {
            doc.set_class(b, "picking", on);
        }
        if let Some(n) = self.page.flag {
            doc.set_class(n, "on", self.trip.as_ref().is_some_and(|t| t.place.is_none()));
        }
        self.labels.pick(doc, self.trip.as_ref().and_then(|t| t.place));
        let Some(t) = &self.trip else { return };
        let (kind, about) = match t.place {
            Some(k) => (SORTS[PLACES[k].sort].name, PLACES[k].about.to_owned()),
            None => ("Waypoint", self.district(t.at).to_owned()),
        };
        text(doc, "w-kind", kind);
        text(doc, "w-name", &t.name);
        text(doc, "w-about", &about);
        text(doc, "w-far", &spoken(t.route.length()));
        text(doc, "w-time", &minutes(t.route.seconds()));
        labels::steps(doc, &t.route);
    }

    fn set_driving(&mut self, doc: &mut Document, on: bool) {
        if self.driving == on {
            return;
        }
        self.driving = on;
        self.hold = None;
        self.press = None;
        if let Some(b) = self.page.body {
            doc.set_class(b, "driving", on);
        }
        class(doc, "tab-drive", "on", on);
        class(doc, "tab-map", "on", !on);
        if on {
            self.raised = true;
        } else {
            // Back up over where the car is.
            self.goal = Look {
                at: self.car.at,
                far: 260.0,
                yaw: 0.0,
                pitch: 0.0,
                rise: 0.0,
            };
        }
        self.focus_map(doc);
    }

    /// Gives the map the focus, for the arrow keys and the gamepad.
    fn focus_map(&self, doc: &mut Document) {
        doc.focus(User::FIRST, self.page.map, FocusFrom::Script);
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                // The compass turns the map as it's dragged, and so does the map with Shift held.
                EventKind::Press { x, .. } if !self.driving && self.turns(doc, e.node) => {
                    (self.turning, self.turned) = (Some(x), 0.0);
                }
                EventKind::Drag { x, .. } if self.turning.is_some() => {
                    let by = x - self.turning.replace(x).unwrap_or(x);
                    self.turned += by.abs();
                    self.hold = None;
                    self.look.yaw += by * 0.5;
                    self.goal.yaw = self.look.yaw;
                }
                EventKind::Release if self.turning.is_some() => self.turning = None,
                EventKind::Press { x, y } if Some(e.node) == self.page.map && !self.driving => {
                    self.with_pad = false;
                    if let Some(at) = self.in_map(doc, x, y)
                        && let Some(ground) = self.sight().ground(&self.world, at)
                    {
                        self.hold = None;
                        self.goal.at = self.look.at;
                        self.goal.far = self.look.far;
                        self.press = Some(Press {
                            at,
                            ground,
                            moved: false,
                        });
                    }
                }
                EventKind::Drag { x, y } => {
                    let Some(at) = self.in_map(doc, x, y) else { continue };
                    if let Some(p) = &mut self.press {
                        p.moved |= (at[0] - p.at[0]).hypot(at[1] - p.at[1]) > SLOP;
                        if p.moved {
                            // The ground follows the pointer: what's under it at the press stays under it.
                            self.hold = Some((at, p.ground));
                        }
                    }
                }
                EventKind::Release => {
                    if let Some(p) = self.press.take() {
                        self.hold = None;
                        if !p.moved {
                            self.set_waypoint(doc, p.ground, None);
                        }
                    }
                }
                EventKind::Wheel { x, y, dy, .. } if !self.driving => {
                    let at = self.in_map(doc, x, y);
                    self.zoom_by((dy * 0.0017).exp(), at);
                }
                EventKind::Gesture(g) if !self.driving => {
                    // Two fingers: what the first one pressed was no tap.
                    (self.press, self.hold) = (None, None);
                    let Some(at) = self.in_map(doc, g.x, g.y) else { continue };
                    let was = [at[0] - g.pan.0, at[1] - g.pan.1];
                    if let Some(ground) = self.sight().ground(&self.world, was) {
                        let far = (self.look.far / g.scale.max(0.05)).clamp(NEAREST, self.farthest);
                        (self.look.far, self.goal.far) = (far, far);
                        self.look.yaw += g.rotation;
                        self.goal.yaw = self.look.yaw;
                        self.tilted(1.0);
                        self.keep(at, ground);
                    }
                }
                EventKind::ContextMenu { .. } => self.clear_waypoint(doc),
                EventKind::Key { key, shift } if Some(e.node) == self.page.map => self.key(key, shift),
                EventKind::Activated => self.activated(doc, e.node),
                _ => {}
            }
        }
        if self.turning.is_none() {
            self.turned = 0.0;
        }
    }

    /// Whether a drag that starts on `node` turns the map.
    fn turns(&self, doc: &Document, node: NodeId) -> bool {
        let compass = [Some(node), doc.tree().node(node).parent()].contains(&self.page.north);
        compass || (Some(node) == self.page.map && doc.modifiers(User::FIRST).shift)
    }

    fn key(&mut self, key: Key, shift: bool) {
        let to = match key {
            Key::Left if shift && !self.driving => return self.goal.yaw += 15.0,
            Key::Right if shift && !self.driving => return self.goal.yaw -= 15.0,
            Key::Left => [-1.0, 0.0],
            Key::Right => [1.0, 0.0],
            Key::Up => [0.0, -1.0],
            Key::Down => [0.0, 1.0],
            Key::PageUp => return self.zoom_by(0.7, None),
            Key::PageDown => return self.zoom_by(1.0 / 0.7, None),
            _ => return,
        };
        if self.driving {
            if to[0] != 0.0 {
                self.steer = (to[0], self.time + 2.5);
            }
        } else {
            self.pan(to, 0.12);
        }
    }

    /// Moves the map by `by`, in shares `k` of what it shows.
    fn pan(&mut self, by: P, k: f32) {
        self.hold = None;
        let (s, c) = self.look.yaw.to_radians().sin_cos();
        let l = self.look.far * 0.6 * k;
        self.goal.at = [
            self.goal.at[0] + (by[0] * c + by[1] * s) * l,
            self.goal.at[1] + (by[1] * c - by[0] * s) * l,
        ];
    }

    fn activated(&mut self, doc: &mut Document, node: NodeId) {
        if let Some(k) = self.labels.place(node) {
            self.set_waypoint(doc, PLACES[k].at, Some(k));
            // One picked from the list may be anywhere: go there.
            if self.labels.listed(node) {
                self.go_to(PLACES[k].at, 240.0);
            }
            return;
        }
        if self.labels.activated(doc, node, self.car.at) {
            return;
        }
        let id = doc.attr(node, "id").unwrap_or_default().to_owned();
        match id.as_str() {
            "zoom-in" => self.zoom_by(0.6, None),
            "zoom-out" => self.zoom_by(1.0 / 0.6, None),
            // Let go of after a turn, it's no click.
            "north" if self.turned > SLOP => {}
            "north" => self.goal.yaw = 0.0,
            "flat" => self.raise(doc),
            "me" => self.go_to(self.car.at, 160.0),
            "clear" => self.clear_waypoint(doc),
            "go" | "tab-drive" => self.set_driving(doc, true),
            "tab-map" | "stop" => self.set_driving(doc, false),
            "steer-left" => self.steer = (-1.0, self.time + 2.5),
            "steer-right" => self.steer = (1.0, self.time + 2.5),
            _ if Some(node) == self.page.mini => self.set_driving(doc, false),
            _ => {}
        }
    }

    /// Flattens the map, or raises it again.
    fn raise(&mut self, doc: &mut Document) {
        self.raised = !self.raised;
        text(doc, "flat", if self.raised { "2D" } else { "3D" });
    }

    /// What the gamepad does this frame.
    fn pad(&mut self, doc: &mut Document, dt: f32) {
        let held = self.hand.take();
        self.with_pad |= held.used;
        for b in held.pressed {
            match b {
                PadButton::South if !self.driving => {
                    let middle = self.size.map(|v| v / 2.0);
                    if let Some(g) = self.sight().ground(&self.world, middle) {
                        // The icon under the reticle, if there's one.
                        let reach = self.look.far * 0.02;
                        let near = labels::nearest(g).filter(|n| n.1 < reach).map(|n| n.0);
                        self.set_waypoint(doc, near.map_or(g, |k| PLACES[k].at), near);
                    }
                }
                PadButton::East => self.set_driving(doc, false),
                PadButton::West => self.clear_waypoint(doc),
                PadButton::North => self.set_driving(doc, !self.driving),
                PadButton::LeftStick => self.go_to(self.car.at, 160.0),
                PadButton::RightStick => self.raise(doc),
                _ => {}
            }
        }
        if self.driving {
            if held.left[0].abs() > 0.4 {
                self.steer = (held.left[0].signum(), self.time + 0.1);
            }
            return;
        }
        if held.left != [0.0; 2] {
            self.pan(held.left, dt * 1.5);
        }
        self.goal.yaw -= held.right[0] * 90.0 * dt;
        let zoom = f32::from(held.zoom[0]) - f32::from(held.zoom[1]);
        if zoom != 0.0 {
            self.goal.far = (self.goal.far * (zoom * 1.7 * dt).exp()).clamp(NEAREST, self.farthest);
        }
    }

    /// Drives the car on, and keeps the route to where it is.
    fn drive(&mut self, doc: &mut Document, dt: f32) {
        let steer = if self.time < self.steer.1 { self.steer.0 } else { 0.0 };
        let roads = &self.world.roads;
        // It slows for the end, and stops there.
        let left = self.trip.as_ref().map(|t| t.route.length() - t.done);
        let most = if self.driving {
            HURRY * left.map_or(1.0, |l| (l / 5.0).clamp(0.12, 1.0))
        } else {
            0.0
        };
        let passed = self
            .car
            .drive(roads, dt, most, steer, self.trip.as_ref().map(|t| &t.route));
        if steer != 0.0 && !passed.is_empty() {
            self.steer.1 = 0.0;
        }
        let high = self.high(&self.car);
        self.car.high = lerp(self.car.high, high, 1.0 - (-dt * 9.0).exp());
        let Some(t) = &mut self.trip else { return };
        let edge = roads.edges[self.car.edge as usize];
        let ahead = edge.length - self.car.gone;
        let next = t.route.nodes.iter().position(|&n| n == self.car.toward);
        let ends = t.route.end.filter(|e| e.edge == self.car.edge);
        let done = match (next, ends) {
            (_, Some(end)) => {
                let here = self.car.spot(roads).along;
                Some(t.route.length() - (end.along - here).abs() * edge.length)
            }
            (Some(k), None) => Some((t.route.far[k + 1] - ahead).max(0.0)),
            _ => None,
        };
        match done {
            Some(d) => {
                t.done = d;
                self.lost = None;
                if self.driving && t.route.length() - d < 0.35 {
                    self.clear_waypoint(doc);
                    self.set_driving(doc, false);
                }
            }
            None => {
                // Off the route: a moment later there's another.
                let since = *self.lost.get_or_insert(self.time);
                if self.time - since > 0.7 {
                    let (at, place) = (t.at, t.place);
                    self.set_waypoint(doc, at, place);
                    if let Some(t) = &mut self.trip {
                        t.since = self.time - 10.0;
                    }
                }
            }
        }
    }

    /// Tilts and raises the map for how far off it is, by share `k` of the way there.
    fn tilted(&mut self, k: f32) {
        let (pitch, rise) = if self.driving {
            (CHASE.1, 1.0)
        } else {
            (
                lerp(89.0, tilt(self.look.far), self.depth),
                view::rise(self.look.far) * self.depth,
            )
        };
        self.look.pitch = lerp(self.look.pitch, pitch, k);
        self.look.rise = lerp(self.look.rise, rise, k);
    }

    /// Moves the map so `ground` is under point `at` of the view.
    fn keep(&mut self, at: [f32; 2], ground: P) {
        for _ in 0..3 {
            if let Some(now) = self.sight().ground(&self.world, at) {
                self.look.at = [
                    self.look.at[0] + ground[0] - now[0],
                    self.look.at[1] + ground[1] - now[1],
                ];
            }
        }
        self.look.at = self.look.at.map(|v| v.clamp(-HALF, HALF));
        self.goal.at = self.look.at;
    }

    /// Moves the camera on toward where it's going.
    fn ease(&mut self, dt: f32) {
        let k = |rate: f32| 1.0 - (-dt * rate).exp();
        self.depth = lerp(self.depth, f32::from(self.raised), k(7.0));
        if self.driving {
            self.goal.at = self.car.at;
            self.goal.far = CHASE.0;
            self.goal.yaw = yaw_of(self.car.way);
        }
        self.goal.at = self.goal.at.map(|v| v.clamp(-HALF, HALF));
        // Zooming in a long way, it gets over the place before it comes down to it.
        let apart = dist(self.look.at, self.goal.at) / self.look.far;
        let down = if self.goal.far < self.look.far {
            1.0 / (1.0 + apart * 6.0)
        } else {
            1.0
        };
        let near = self.driving && self.look.far < CHASE.0 * 1.6;
        let far = lerp(
            self.look.far.ln(),
            self.goal.far.ln(),
            k(if near { 3.0 } else { 6.0 }) * down,
        );
        self.look.far = far.exp();
        let at = k(if near { 14.0 } else { 6.5 });
        self.look.at = [0, 1].map(|i| lerp(self.look.at[i], self.goal.at[i], at));
        self.look.yaw = toward(self.look.yaw, self.goal.yaw, k(if near { 2.6 } else { 5.0 }));
        self.tilted(k(9.0));
        if let Some((at, ground)) = self.hold {
            self.keep(at, ground);
            if self.press.is_none() && (self.look.far / self.goal.far - 1.0).abs() < 0.002 {
                self.hold = None;
            }
        }
    }

    /// The route to the waypoint, from the car on, lying on roads risen by `rise`.
    fn draw_route(&self, d: &mut Draw3d<'_>, look: &Look, wide: f32) {
        let Some(t) = &self.trip else { return };
        let total = t.route.length();
        let shown = ((self.time - t.since) as f32 / 0.8).clamp(0.0, 1.0);
        let end = lerp(t.done, total, 1.0 - (1.0 - shown).powi(3));
        // Far off, only the points that show.
        let gap = look.far * 0.0035;
        let lift = 0.42 + look.far * 0.0008;
        let mut line: Vec<Vec3> = Vec::new();
        let mut last = f32::NEG_INFINITY;
        let from = [self.car.at[0], self.car.high, self.car.at[1]];
        let ahead = t.laid.iter().filter(|p| p.1 > t.done + 0.3);
        for (k, (p, far)) in std::iter::once(&(from, t.done)).chain(ahead).enumerate() {
            if *far > end {
                break;
            }
            if k == 0 || far - last > gap || *far + 1e-3 >= total {
                line.push([p[0], p[1] * look.rise.max(0.02) + lift, p[2]]);
                last = *far;
            }
        }
        if line.len() < 2 {
            return;
        }
        // Seen through what's in front of it, but not through the car it starts under.
        let through = if self.driving && look.far < 60.0 { 0.0 } else { 0.4 };
        let stroke = |px: f32, world: f32, c: u32| {
            Stroke::world(world)
                .at_least(px * wide)
                .color(Color::from_hex(c))
                .cap(LineCap::Round)
                .join(LineJoin::Round)
                .hidden(through)
        };
        d.no_fill();
        d.stroke(stroke(8.0, 1.15, ROUTE_EDGE)).polyline(&line);
        d.stroke(stroke(5.0, 0.8, ROUTE)).polyline(&line);
        // The rest of the way is on foot.
        if shown >= 1.0
            && let Some((end, _)) = t.laid.last()
        {
            let up = |p: P, h: f32| [p[0], h * look.rise.max(0.02) + lift, p[1]];
            let from = [end[0], end[2]];
            // As far apart on screen from any height.
            let n = (dist(from, t.at) / (look.far * 0.012)).ceil().clamp(1.0, 80.0) as usize;
            d.no_stroke().fill(Color::from_hex(ROUTE));
            for i in 1..n {
                let p = [0, 1].map(|k| lerp(from[k], t.at[k], i as f32 / n as f32));
                d.disc(up(p, self.world.land.height(p).max(0.0)), Length::Px(2.6 * wide));
            }
        }
        d.no_stroke();
    }

    /// The player's car.
    fn draw_car(&self, d: &mut Draw3d<'_>) {
        let c = &self.car;
        let (w, r) = (c.way, [-c.way[1], c.way[0]]);
        let y = c.high * self.look.rise + 0.22;
        let mut part = |ahead: f32, side: f32, up: f32, size: Vec3, taper: f32, color: u32| {
            let at = [
                c.at[0] + w[0] * ahead + r[0] * side,
                y + up,
                c.at[1] + w[1] * ahead + r[1] * side,
            ];
            d.fill(Color::from_hex(color))
                .block(at, size)
                .along([r[0], 0.0, r[1]], [0.0, 1.0, 0.0])
                .taper(taper);
        };
        for (a, s) in [(0.3, 0.2), (0.3, -0.2), (-0.3, 0.2), (-0.3, -0.2)] {
            part(a, s, 0.05, [0.07, 0.14, 0.17], 0.0, 0x20262b);
        }
        part(0.0, 0.0, 0.13, [0.42, 0.15, 1.0], 0.0, 0xe8573a);
        part(-0.07, 0.0, 0.27, [0.38, 0.15, 0.52], 0.3, 0x2c3b45);
        for s in [0.14, -0.14] {
            part(-0.5, s, 0.15, [0.1, 0.05, 0.02], 0.0, 0xff4530);
            part(0.5, s, 0.14, [0.1, 0.05, 0.02], 0.0, 0xfff2cf);
        }
    }

    /// Everything on the page that says how things are now.
    fn say(&mut self, doc: &mut Document) {
        let minutes_now = 17 * 60 + 42 + (self.time / 8.0) as u32;
        text(
            doc,
            "clock",
            &format!("{:02}:{:02}", minutes_now / 60 % 24, minutes_now % 60),
        );
        if self.driving {
            let on = self.world.roads.edges[self.car.edge as usize].way;
            let name = self.world.roads.ways[on as usize].name.clone();
            text(doc, "on-road", &name);
            text(
                doc,
                "speed",
                &format!("{}", (self.car.speed * METERS * 3.6).round() as u32),
            );
            class(doc, "again", "on", self.lost.is_some());
            class(doc, "next", "idle", self.trip.is_none());
            class(doc, "left", "idle", self.trip.is_none());
            let Some(t) = &self.trip else { return };
            let (_, i) = t.route.at(t.done);
            let time = t.route.seconds() - t.route.time[i.min(t.route.time.len() - 1)];
            text(doc, "left-time", &minutes(time));
            text(doc, "left-far", &spoken(t.route.length() - t.done));
            let mut ahead = t.route.turns.iter().filter(|n| n.at > t.done + 0.2);
            if let Some(n) = ahead.next() {
                text(doc, "next-far", &spoken(n.at - t.done));
                text(doc, "next-road", &n.onto);
                if let Some(a) = doc.element_by_id("next-turn") {
                    doc.set_attr(a, "class", Some(&format!("turn {}", n.what.class())));
                }
                let then = ahead.next().map_or(String::new(), |n| {
                    let to = if n.what == Move::Arrive { "arrive" } else { &n.onto };
                    format!("then {to}")
                });
                text(doc, "next-then", &then);
            }
            return;
        }
        // The street and the district under the pointer, or the reticle.
        let pointer = doc.pointer(User::FIRST).filter(|_| !self.with_pad);
        let at = pointer
            .and_then(|p| self.in_map(doc, p.x, p.y))
            .unwrap_or(self.size.map(|v| v / 2.0));
        if let Some(g) = self.sight().ground(&self.world, at) {
            let on = self.nav.snap(&self.world.roads, g, Class::Highway);
            let reach = (self.look.far * 0.012).max(1.5);
            let street = on.filter(|s| s.2 < reach && self.look.far < 900.0).map(|s| {
                let way = self.world.roads.edges[s.0.edge as usize].way;
                self.world.roads.ways[way as usize].name.clone()
            });
            let place = self.district(g);
            text(doc, "street", street.as_deref().unwrap_or(place));
            text(
                doc,
                "district",
                if street.is_some() {
                    place
                } else {
                    labels::ground(&self.world, g)
                },
            );
        }
        text(doc, "area", self.district(self.look.at));
    }
}

impl crate::samples::App for CityDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(map) = self.page.map else { return };
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        (self.last, self.time) = (time, time);
        if let Some(r) = doc.element_rect(map) {
            self.size = [r.w.max(1.0), r.h.max(1.0)];
            // From far enough off, the whole island fits whichever way the window is.
            let tall = 2.0 * (view::FOV.to_radians() / 2.0).tan();
            self.farthest = (960.0 / tall).max(1250.0 / tall * self.size[1] / self.size[0]);
            if !self.placed {
                self.placed = true;
                if self.whole {
                    self.look.far = self.farthest;
                }
                self.tilted(1.0);
                self.goal = self.look;
                self.focus_map(doc);
            }
        }
        self.input(doc);
        self.pad(doc, dt);
        self.drive(doc, dt);
        self.ease(dt);

        let sight = self.sight();
        let mini = Look {
            at: self.car.at,
            far: MINI.0,
            yaw: yaw_of(self.car.way),
            pitch: MINI.1,
            rise: 0.35,
        };
        let mini_view = (self.page.mini.filter(|_| self.driving))
            .and_then(|m| Some((m, doc.element_rect(m)?)))
            .map(|(m, r)| (m, Sight::new(&mini, self.car.high, [r.w.max(1.0), r.h.max(1.0)])));
        self.models.begin();
        let shown = self.models.sighted(&sight);
        let mini_shown = mini_view.as_ref().map(|(_, s)| self.models.sighted(s));
        // The first picture is whole, and one drawn while time stands still; after it, a few models a frame.
        let first = self.said < 0.0 || time == self.said;
        let made = self.models.make(&self.world, if first { usize::MAX } else { MAKES });
        let shown = if made && first {
            self.models.sighted(&sight)
        } else {
            shown
        };
        doc.set_camera3d(map, sight.camera);
        doc.draw3d(map, |d| {
            self.models.draw_ground(d, &shown, &sight);
            self.models.draw_built(d, &shown, &sight);
            self.draw_route(d, &self.look, 1.0);
            if self.look.far < 60.0 {
                self.draw_car(d);
            }
        });
        if let (Some((m, s)), Some(shown)) = (mini_view, mini_shown) {
            doc.set_camera3d(m, s.camera);
            doc.draw3d(m, |d| {
                self.models.draw_ground(d, &shown, &s);
                self.models.draw_built(d, &shown, &s);
                self.draw_route(d, &mini, 0.9);
            });
            if let Some(y) = self.page.mini_you {
                doc.pin3d(y, m, [self.car.at[0], self.car.high * 0.35, self.car.at[1]], (0.5, 0.5));
            }
        }

        let rise = sight.rise;
        self.labels
            .place_all(doc, map, &self.world, &self.look, rise, self.driving);
        if let Some(n) = self.page.you {
            doc.pin3d(
                n,
                map,
                [self.car.at[0], self.car.high * rise, self.car.at[1]],
                (0.5, 0.5),
            );
            doc.set_class(n, "gone", self.look.far < 60.0);
            if let Some(i) = doc.element_by_id("you-way") {
                let turn = yaw_of(self.car.way) - self.look.yaw;
                let _ = doc.set_style(i, "transform", Some(&format!("rotate({:.0}deg)", -turn)));
            }
        }
        if let (Some(n), Some(t)) = (self.page.flag, &self.trip) {
            let high = self.world.land.height(t.at).max(0.0) * rise;
            doc.pin3d(n, map, [t.at[0], high, t.at[1]], (0.5, 1.0));
        }
        // The compass points north.
        if let Some(n) = doc.element_by_id("needle") {
            let _ = doc.set_style(n, "transform", Some(&format!("rotate({:.0}deg)", self.look.yaw)));
        }
        if let Some(b) = self.page.body {
            doc.set_class(b, "with-pad", self.with_pad);
        }
        // Words change slower than pictures.
        if first || time - self.said > 0.12 {
            self.said = time;
            self.say(doc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The places are where they say: on the ground or a bridge, and all of them reached by road from where the car
    /// starts, but those on water, which are as near as a road goes.
    #[test]
    fn every_place_can_be_driven_to() {
        let world = World::new();
        let nav = Nav::new(&world.roads);
        let from = nav.snap(&world.roads, START, Class::Highway).unwrap().0;
        let mut wrong = Vec::new();
        for p in &PLACES {
            let (to, _, off) = nav.stop(&world.roads, p.at).unwrap();
            let route = nav.route(&world.roads, from, to, None, p.name);
            let (shore, sort) = (world.land.shore(p.at), SORTS[p.sort].class);
            let bridge = world.roads.spans.iter().flat_map(|s| &s.points);
            let on = bridge.map(|b| dist([b[0], b[2]], p.at)).fold(f32::INFINITY, f32::min) < 3.0;
            let afloat = matches!(sort, "travel" | "sight") && shore < 0.0;
            let far = if sort == "sight" { 70.0 } else { 9.0 };
            if route.is_none() || !(shore > 0.4 || on || afloat) || (!afloat && off > far) {
                wrong.push(format!(
                    "{}: shore {shore:.1}, road {off:.1}, way {}",
                    p.name,
                    route.is_some()
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        // The four big bridges are there, over the water.
        for (k, b) in plan::BRIDGES.iter().enumerate() {
            let span = world.roads.spans.iter().find(|s| s.bridge == Some(k));
            assert!(span.is_some_and(|s| s.points.len() > 8), "{:?}", b.style);
            assert!(world.land.shore(b.at) < 0.0, "{:?}", b.style);
        }
    }
}

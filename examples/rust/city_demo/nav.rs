//! The sat nav: the quickest way by road from one place to another, what to do at each of its turns, and a car that
//! drives it.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use super::land::{P, dist, lerp, to_segment};
use super::roads::{Class, Edge, Roads};
use super::trace::between;

/// Meters in a scene unit.
pub const METERS: f32 = 10.0;

/// A place on a road: the edge, and how far along it from its first end, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub edge: u32,
    pub along: f32,
}

/// What a turn asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Ahead,
    BearLeft,
    BearRight,
    Left,
    Right,
    Back,
    Arrive,
}

impl Move {
    /// The class of its arrow on the page.
    pub fn class(self) -> &'static str {
        match self {
            Move::Ahead => "ahead",
            Move::BearLeft => "bear-left",
            Move::BearRight => "bear-right",
            Move::Left => "left",
            Move::Right => "right",
            Move::Back => "back",
            Move::Arrive => "arrive",
        }
    }

    /// How it's said, before the road's name.
    pub fn words(self) -> &'static str {
        match self {
            Move::Ahead => "Continue on",
            Move::BearLeft => "Bear left on",
            Move::BearRight => "Bear right on",
            Move::Left => "Turn left on",
            Move::Right => "Turn right on",
            Move::Back => "Turn around on",
            Move::Arrive => "Arrive at",
        }
    }
}

/// Something to do on the way, how far along it, and the road it leads onto.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub at: f32,
    pub what: Move,
    pub onto: String,
}

/// A way from one place to another.
#[derive(Clone, Debug, Default)]
pub struct Route {
    pub points: Vec<P>,
    /// How far along the way each point is, and how many seconds' drive.
    pub far: Vec<f32>,
    pub time: Vec<f32>,
    /// The road each stretch between two points is on.
    pub ways: Vec<u32>,
    /// The nodes it goes through, in order.
    pub nodes: Vec<u32>,
    pub turns: Vec<Turn>,
    /// Where on the roads it ends.
    pub end: Option<Spot>,
}

impl Route {
    pub fn length(&self) -> f32 {
        self.far.last().copied().unwrap_or(0.0)
    }

    pub fn seconds(&self) -> f32 {
        self.time.last().copied().unwrap_or(0.0)
    }

    /// The point `far` along it, and which of its points is next.
    pub fn at(&self, far: f32) -> (P, usize) {
        let i = self
            .far
            .partition_point(|&f| f < far)
            .clamp(1, self.points.len().max(2) - 1);
        let (Some(&a), Some(&b)) = (self.points.get(i - 1), self.points.get(i)) else {
            return (self.points.first().copied().unwrap_or([0.0; 2]), i);
        };
        let l = (self.far[i] - self.far[i - 1]).max(1e-6);
        (between(a, b, ((far - self.far[i - 1]) / l).clamp(0.0, 1.0)), i)
    }
}

/// Finds places on the roads, and ways between them.
pub struct Nav {
    /// The edges by the squares they pass through.
    near: HashMap<(i32, i32), Vec<u32>>,
}

const CELL: f32 = 12.0;

/// The way from `a` to `b`, one unit long.
fn heading(a: P, b: P) -> P {
    let l = dist(a, b).max(1e-6);
    [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
}

/// How far right `b` is of `a`, in degrees: less than 0 to its left.
pub fn turned(a: P, b: P) -> f32 {
    (a[0] * b[1] - a[1] * b[0])
        .atan2(a[0] * b[0] + a[1] * b[1])
        .to_degrees()
}

impl Nav {
    pub fn new(roads: &Roads) -> Nav {
        let mut near: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (e, edge) in roads.edges.iter().enumerate() {
            if roads.at[edge.ends[0] as usize].is_empty() {
                continue;
            }
            let [a, b] = edge.ends.map(|n| roads.nodes[n as usize]);
            let steps = (dist(a, b) / CELL * 2.0).ceil().max(1.0) as i32;
            for k in 0..=steps {
                let p = between(a, b, k as f32 / steps as f32);
                let list = near.entry(square(p)).or_default();
                if list.last() != Some(&(e as u32)) {
                    list.push(e as u32);
                }
            }
        }
        Nav { near }
    }

    /// The place on a road nearest to `p`, of roads up to `biggest`, and how far off it is.
    pub fn snap(&self, roads: &Roads, p: P, biggest: Class) -> Option<(Spot, P, f32)> {
        let (i, j) = square(p);
        let mut best: Option<(Spot, P, f32)> = None;
        for ring in 0..24i32 {
            for (di, dj) in (-ring..=ring).flat_map(|a| (-ring..=ring).map(move |b| (a, b))) {
                if di.abs().max(dj.abs()) != ring {
                    continue;
                }
                for &e in self.near.get(&(i + di, j + dj)).into_iter().flatten() {
                    let edge = roads.edges[e as usize];
                    if roads.ways[edge.way as usize].class > biggest {
                        continue;
                    }
                    let [a, b] = edge.ends.map(|n| roads.nodes[n as usize]);
                    let (d, t) = to_segment(p, a, b);
                    if best.is_none_or(|b| d < b.2) {
                        best = Some((Spot { edge: e, along: t }, between(a, b, t), d));
                    }
                }
            }
            // Nothing farther out can be nearer.
            if best.is_some_and(|b| b.2 < ring as f32 * CELL) {
                break;
            }
        }
        best
    }

    /// Where to stop for `p`: the nearest road but a highway, unless `p` is on the highway, as a bridge is.
    pub fn stop(&self, roads: &Roads, p: P) -> Option<(Spot, P, f32)> {
        self.snap(roads, p, Class::Highway)
            .filter(|s| s.2 < 3.0)
            .or_else(|| self.snap(roads, p, Class::Main))
    }

    /// The quickest way from `from` to `to`. A car that's `moving` toward one of its edge's ends goes on that way.
    pub fn route(&self, roads: &Roads, from: Spot, to: Spot, moving: Option<u32>, name: &str) -> Option<Route> {
        let point = |s: Spot| {
            let [a, b] = roads.edges[s.edge as usize].ends.map(|n| roads.nodes[n as usize]);
            between(a, b, s.along)
        };
        let cost = |e: &Edge| e.length / roads.ways[e.way as usize].class.speed();
        let goal = roads.edges[to.edge as usize];
        let (n, end) = (roads.nodes.len(), point(to));
        let mut best = vec![f32::INFINITY; n];
        let mut back: Vec<Option<u32>> = vec![None; n];
        let mut open: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
        // As whole thousandths of a second, which sort; no road's faster than the highway.
        let mark = |c: f32, p: P| ((c + dist(p, end) / Class::Highway.speed()) * 1000.0) as u32;
        let start = roads.edges[from.edge as usize];
        for (k, share) in [(0, from.along), (1, 1.0 - from.along)] {
            let node = start.ends[k];
            if moving.is_none_or(|m| m == node) {
                best[node as usize] = cost(&start) * share;
                open.push(Reverse((mark(best[node as usize], roads.nodes[node as usize]), node)));
            }
        }
        // Straight there, when both are on one stretch and the car isn't going the other way.
        let ahead = if to.along >= from.along { 1 } else { 0 };
        let direct = from.edge == to.edge && moving.is_none_or(|m| m == start.ends[ahead]);
        let mut nodes: Vec<u32> = Vec::new();
        if !direct {
            let last = |c: &[f32]| {
                [(0, to.along), (1, 1.0 - to.along)]
                    .map(|(k, share)| (c[goal.ends[k] as usize] + cost(&goal) * share, goal.ends[k]))
                    .into_iter()
                    .fold((f32::INFINITY, 0), |a, b| if b.0 < a.0 { b } else { a })
            };
            while let Some(Reverse((_, node))) = open.pop() {
                let so_far = best[node as usize];
                if last(&best).0 < so_far {
                    break;
                }
                for &e in &roads.at[node as usize] {
                    let edge = &roads.edges[e as usize];
                    let other = edge.ends[usize::from(edge.ends[0] == node)];
                    let c = so_far + cost(edge);
                    if c < best[other as usize] {
                        best[other as usize] = c;
                        back[other as usize] = Some(node);
                        open.push(Reverse((mark(c, roads.nodes[other as usize]), other)));
                    }
                }
            }
            let (total, mut node) = last(&best);
            if !total.is_finite() {
                return None;
            }
            nodes.push(node);
            while let Some(b) = back[node as usize] {
                nodes.push(b);
                node = b;
                if nodes.len() > n {
                    return None;
                }
            }
            nodes.reverse();
        }
        Some(self.told(roads, point(from), start.way, nodes, (to, end, goal.way), name))
    }

    /// The route through `nodes`, with its turns.
    fn told(&self, roads: &Roads, from: P, on: u32, nodes: Vec<u32>, to: (Spot, P, u32), name: &str) -> Route {
        let mut points = vec![from];
        points.extend(nodes.iter().map(|&n| roads.nodes[n as usize]));
        points.push(to.1);
        // The road each stretch is on.
        let mut ways = vec![on];
        ways.extend(nodes.windows(2).map(|w| {
            let edges = roads.at[w[0] as usize].iter().map(|&e| &roads.edges[e as usize]);
            let joins = |e: &&Edge| e.ends.contains(&w[1]);
            let quick = |a: &&Edge, b: &&Edge| a.length.total_cmp(&b.length);
            edges.filter(joins).min_by(quick).map_or(on, |e| e.way)
        }));
        ways.push(to.2);
        let (mut far, mut time) = (vec![0.0], vec![0.0]);
        for (w, way) in points.windows(2).zip(&ways) {
            let l = dist(w[0], w[1]);
            far.push(far[far.len() - 1] + l);
            time.push(time[time.len() - 1] + l / roads.ways[*way as usize].class.speed());
        }
        let mut route = Route {
            points,
            far,
            time,
            nodes,
            ways,
            turns: Vec::new(),
            end: Some(to.0),
        };
        let ways = &route.ways.clone();
        let total = route.length();
        for i in 1..route.points.len() - 1 {
            let (was, now) = (&roads.ways[ways[i - 1] as usize], &roads.ways[ways[i] as usize]);
            let node = route.points[i];
            let at = route.far[i];
            // Which way it goes a little before and a little after, past the kinks of a junction.
            let into = heading(route.at((at - 1.6).max(0.0)).0, node);
            let out = heading(node, route.at((at + 1.6).min(total)).0);
            let bend = turned(into, out);
            let renamed = was.name != now.name;
            // A bend in the road isn't a turn: only where another road goes on.
            let choice = roads.at[route.nodes[i - 1] as usize].len() > 2;
            let what = match bend {
                b if b.abs() > 155.0 => Move::Back,
                b if b > 48.0 => Move::Right,
                b if b < -48.0 => Move::Left,
                b if b > 18.0 => Move::BearRight,
                b if b < -18.0 => Move::BearLeft,
                _ => Move::Ahead,
            };
            let told = match what {
                Move::Ahead => renamed && now.class >= Class::Avenue,
                Move::BearLeft | Move::BearRight => renamed && choice,
                _ => choice || what == Move::Back,
            };
            let close = route.turns.last().is_some_and(|t| at - t.at < 1.2);
            if told && !close {
                route.turns.push(Turn {
                    at,
                    what,
                    onto: now.name.clone(),
                });
            }
        }
        route.turns.push(Turn {
            at: total,
            what: Move::Arrive,
            onto: name.to_owned(),
        });
        route
    }
}

fn square(p: P) -> (i32, i32) {
    ((p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32)
}

/// The player's car. It keeps to the roads: at a junction it goes the way it's steered, or on along the route, or
/// else as straight on as the roads allow.
#[derive(Clone, Debug)]
pub struct Car {
    /// The stretch it's on, and the end it's driving to.
    pub edge: u32,
    pub toward: u32,
    /// How far it is from the end it came from.
    pub gone: f32,
    pub speed: f32,
    /// Where it is, and which way it points, as they're drawn: eased round corners.
    pub at: P,
    pub way: P,
    pub high: f32,
}

impl Car {
    pub fn new(roads: &Roads, spot: Spot) -> Car {
        let edge = roads.edges[spot.edge as usize];
        let [a, b] = edge.ends.map(|n| roads.nodes[n as usize]);
        Car {
            edge: spot.edge,
            toward: edge.ends[1],
            gone: edge.length * spot.along,
            speed: 0.0,
            at: between(a, b, spot.along),
            way: heading(a, b),
            high: 0.0,
        }
    }

    pub fn spot(&self, roads: &Roads) -> Spot {
        let edge = roads.edges[self.edge as usize];
        let share = (self.gone / edge.length).clamp(0.0, 1.0);
        Spot {
            edge: self.edge,
            along: if self.toward == edge.ends[1] {
                share
            } else {
                1.0 - share
            },
        }
    }

    /// Where it is on its road.
    fn place(&self, roads: &Roads) -> (P, P) {
        let edge = roads.edges[self.edge as usize];
        let from = edge.ends[usize::from(self.toward == edge.ends[0])];
        let (a, b) = (roads.nodes[from as usize], roads.nodes[self.toward as usize]);
        (between(a, b, (self.gone / edge.length).clamp(0.0, 1.0)), heading(a, b))
    }

    /// Turns it round where it is.
    pub fn turn_back(&mut self, roads: &Roads) {
        let edge = roads.edges[self.edge as usize];
        self.toward = edge.ends[usize::from(self.toward == edge.ends[0])];
        self.gone = edge.length - self.gone;
        self.speed = 0.0;
    }

    /// Drives on for `dt` seconds at up to `most` times the road's speed, steered by `steer` (left is less than 0).
    /// The nodes it passed, for the route to be followed by.
    pub fn drive(&mut self, roads: &Roads, dt: f32, most: f32, steer: f32, route: Option<&Route>) -> Vec<u32> {
        let class = roads.ways[roads.edges[self.edge as usize].way as usize].class;
        let to = class.speed() * most;
        let pull = if to > self.speed { 1.4 } else { 4.5 };
        self.speed += (to - self.speed).clamp(-pull * dt, pull * dt);
        self.gone += self.speed * dt;
        let mut passed = Vec::new();
        while self.gone >= roads.edges[self.edge as usize].length {
            let node = self.toward;
            let left = self.gone - roads.edges[self.edge as usize].length;
            let into = self.place(roads).1;
            // The way the route goes on from here.
            let next = route.and_then(|r| {
                let k = r.nodes.iter().position(|&n| n == node)?;
                let last = r.end.map(|e| roads.edges[e.edge as usize].ends);
                r.nodes.get(k + 1).copied().or_else(|| {
                    let e = last?;
                    Some(e[usize::from(e[0] == node)])
                })
            });
            let score = |e: u32| {
                let edge = roads.edges[e as usize];
                let other = edge.ends[usize::from(edge.ends[0] == node)];
                let bend = turned(into, heading(roads.nodes[node as usize], roads.nodes[other as usize]));
                let back = if e == self.edge { 1000.0 } else { 0.0 };
                if steer.abs() > 0.4 {
                    return back + (bend - steer.signum() * 80.0).abs();
                }
                if next == Some(other) {
                    return -1.0;
                }
                back + bend.abs()
            };
            let Some(&e) = (roads.at[node as usize].iter()).min_by(|&&a, &&b| score(a).total_cmp(&score(b))) else {
                self.gone = roads.edges[self.edge as usize].length;
                self.speed = 0.0;
                break;
            };
            let edge = roads.edges[e as usize];
            self.edge = e;
            self.toward = edge.ends[usize::from(edge.ends[0] == node)];
            self.gone = left;
            passed.push(node);
            if passed.len() > 32 {
                break;
            }
        }
        let (at, way) = self.place(roads);
        let k = 1.0 - (-dt * 7.0).exp();
        self.at = [
            lerp(self.at[0], at[0], k.max(0.35)),
            lerp(self.at[1], at[1], k.max(0.35)),
        ];
        let w = [lerp(self.way[0], way[0], k), lerp(self.way[1], way[1], k)];
        let l = w[0].hypot(w[1]);
        self.way = if l > 0.05 { [w[0] / l, w[1] / l] } else { way };
        passed
    }
}

/// How far `units` of the map is, as a sat nav says it.
pub fn spoken(units: f32) -> String {
    let m = units * METERS;
    match m {
        m if m < 95.0 => format!("{} m", ((m / 10.0).round() * 10.0) as u32),
        m if m < 995.0 => format!("{} m", ((m / 50.0).round() * 50.0) as u32),
        m => format!("{:.1} km", m / 1000.0),
    }
}

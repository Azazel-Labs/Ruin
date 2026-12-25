//! The island's roads, laid out from the choices in [`super::plan`]: the city's quarters each have a grid of their own,
//! turned its own way, and an avenue where they meet; the towns have a few streets; and the country roads find their
//! own way over the hills. They cross in a graph a route is found on.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use ruin::view3d::Vec3;

use super::land::{HALF, Land, P, RIVER_HALF, curve, dist, hash, inside, lerp, to_lake, to_line, to_segment};
use super::plan::{BOUNDS, BRIDGES, CITY, CROSSINGS, Kind, LINKS, QUARTERS, Quarter, RING, SPUR, Style, WORDS};
use super::trace::{between, contours, crossing, cut, dense, long, simplify, stretches};

/// What kind of road it is, the smallest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// A park's: walked, not driven.
    Path,
    Lane,
    Street,
    Avenue,
    Main,
    Highway,
}

impl Class {
    /// How wide it is.
    pub fn width(self) -> f32 {
        match self {
            Class::Path => 0.42,
            Class::Lane => 0.62,
            Class::Street => 0.9,
            Class::Avenue => 1.3,
            Class::Main => 1.5,
            Class::Highway => 2.6,
        }
    }

    /// How fast it's driven, in units a second: a unit is ten meters.
    pub fn speed(self) -> f32 {
        match self {
            Class::Path => 0.15,
            Class::Lane => 0.8,
            Class::Street => 1.1,
            Class::Avenue => 1.5,
            Class::Main => 2.2,
            Class::Highway => 3.4,
        }
    }
}

/// A road as it's drawn.
pub struct Way {
    pub class: Class,
    pub name: String,
    pub points: Vec<P>,
    /// How high its deck is at each point where it's a bridge; empty for one on the ground.
    pub deck: Vec<f32>,
}

/// A stretch of road between two of the graph's nodes.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub ends: [u32; 2],
    pub way: u32,
    pub length: f32,
}

/// A long bridge: which of [`BRIDGES`] it is, if any, and its deck.
pub struct Span {
    pub bridge: Option<usize>,
    pub points: Vec<Vec3>,
}

pub struct Roads {
    pub ways: Vec<Way>,
    pub spans: Vec<Span>,
    pub nodes: Vec<P>,
    pub edges: Vec<Edge>,
    /// The edges at each node: none at one the highway doesn't reach.
    pub at: Vec<Vec<u32>>,
    /// The quarters' own ground, a polygon each.
    pub ground: Vec<Vec<P>>,
}

/// The ground of quarter `i`: of the city, all that's nearer to its middle than to any other's.
fn ground_of(i: usize) -> Vec<P> {
    let q = &QUARTERS[i];
    if q.reach > 0.0 {
        return (0..14)
            .map(|k| {
                let a = k as f32 / 14.0 * std::f32::consts::TAU;
                let r = q.reach * (0.82 + 0.4 * hash(k, i as i32, 3));
                [q.at[0] + a.cos() * r, q.at[1] + a.sin() * r]
            })
            .collect();
    }
    let mut poly = BOUNDS.to_vec();
    for (j, o) in QUARTERS[..CITY].iter().enumerate() {
        if j != i {
            let mid = between(q.at, o.at, 0.5);
            let to = [q.at[0] - o.at[0], q.at[1] - o.at[1]];
            poly = cut(&poly, |p| (p[0] - mid[0]) * to[0] + (p[1] - mid[1]) * to[1]);
        }
    }
    poly
}

fn named(k: usize, class: Class) -> String {
    let word = WORDS[(k * 29 + 11) % WORDS.len()];
    let kinds: &[&str] = match class {
        Class::Path => &["Walk"],
        Class::Lane => &["Lane", "Close", "Row"],
        Class::Street => &["Street", "Street", "Place"],
        Class::Avenue => &["Avenue", "Boulevard"],
        Class::Main => &["Road"],
        Class::Highway => &["Highway"],
    };
    format!("{word} {}", kinds[(k / WORDS.len() + k) % kinds.len()])
}

/// The grid country roads find their way on.
struct Trail {
    n: i32,
    height: Vec<f32>,
    wet: Vec<bool>,
    river: Vec<bool>,
    /// Those with a road.
    road: Vec<bool>,
}

const TRAIL: f32 = 7.0;

/// The steps a country road takes from one square to another.
const STEPS: [(i32, i32); 16] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (1, -1),
    (-1, -1),
    (2, 1),
    (1, 2),
    (-2, 1),
    (-1, 2),
    (2, -1),
    (1, -2),
    (-2, -1),
    (-1, -2),
];

impl Trail {
    fn new(land: &Land, river: &[P]) -> Trail {
        let n = (2.0 * HALF / TRAIL) as i32 + 1;
        let points: Vec<P> = (0..n * n).map(|k| Trail::point(n, k)).collect();
        let wet = |p: &P| land.shore(*p) < 4.5 || to_lake(*p) < 3.0;
        Trail {
            n,
            height: points.iter().map(|&p| land.height(p)).collect(),
            wet: points.iter().map(wet).collect(),
            river: points.iter().map(|&p| to_line(p, river).0 < 7.0).collect(),
            road: vec![false; points.len()],
        }
    }

    fn point(n: i32, k: i32) -> P {
        [(k % n) as f32 * TRAIL - HALF, (k / n) as f32 * TRAIL - HALF]
    }

    fn nearest(&self, p: P) -> i32 {
        let k = p.map(|v| ((v + HALF) / TRAIL).round() as i32);
        k[1] * self.n + k[0]
    }

    /// The cheapest way from `a` to `b`: along what's level, round water, and by roads there are already.
    fn find(&self, a: P, b: P) -> Vec<i32> {
        let (from, to) = (self.nearest(a), self.nearest(b));
        let goal = Trail::point(self.n, to);
        let guess = |k: i32| dist(Trail::point(self.n, k), goal) * 0.4;
        let size = (self.n * self.n) as usize;
        let (mut best, mut back) = (vec![f32::INFINITY; size], vec![-1; size]);
        let mut open = BinaryHeap::new();
        best[from as usize] = 0.0;
        open.push(Reverse(((guess(from) * 64.0) as u32, from)));
        while let Some(Reverse((c, k))) = open.pop() {
            if k == to {
                break;
            }
            if c > ((best[k as usize] + guess(k)) * 64.0) as u32 + 1 {
                continue;
            }
            for (di, dj) in STEPS {
                let (i, j) = (k % self.n + di, k / self.n + dj);
                if i < 0 || j < 0 || i >= self.n || j >= self.n {
                    continue;
                }
                let m = j * self.n + i;
                if self.wet[m as usize] && m != to {
                    continue;
                }
                let l = ((di * di + dj * dj) as f32).sqrt() * TRAIL;
                let slope = (self.height[m as usize] - self.height[k as usize]) / l;
                let mut cost = l * (1.0 + 60.0 * slope * slope);
                if self.road[m as usize] && self.road[k as usize] {
                    cost = l * 0.4;
                } else if self.river[m as usize] {
                    cost += 10.0;
                }
                let c = best[k as usize] + cost;
                if c < best[m as usize] {
                    best[m as usize] = c;
                    back[m as usize] = k;
                    open.push(Reverse((((c + guess(m)) * 64.0) as u32, m)));
                }
            }
        }
        let mut out = vec![to];
        let mut k = to;
        while back[k as usize] >= 0 {
            k = back[k as usize];
            out.push(k);
        }
        out.reverse();
        out
    }
}

/// The ways as they're laid out.
#[derive(Default)]
struct Ways {
    list: Vec<Way>,
}

impl Ways {
    fn add(&mut self, class: Class, name: Option<&str>, points: Vec<P>) {
        let name = name.map_or_else(|| named(self.list.len(), class), str::to_string);
        self.list.push(Way {
            class,
            name,
            points,
            deck: Vec::new(),
        });
    }

    /// The point of them nearest to `p`.
    fn onto(&self, p: P) -> P {
        let mut best = (f32::INFINITY, p);
        for s in self.list.iter().flat_map(|w| w.points.windows(2)) {
            let (d, t) = to_segment(p, s[0], s[1]);
            if d < best.0 {
                best = (d, between(s[0], s[1], t));
            }
        }
        best.1
    }

    /// The highway and the country's roads.
    fn country(&mut self, land: &Land, river: &[P]) {
        let mut ring = curve(&RING, 8, true);
        ring.push(ring[0]);
        self.add(Class::Highway, Some("Island Highway"), ring);
        self.add(Class::Highway, Some("Saltmere Freeway"), curve(&SPUR, 8, false));
        for (name, points) in CROSSINGS {
            self.add(Class::Main, Some(name), curve(points, 6, false));
        }
        let mut trail = Trail::new(land, river);
        for p in self.list.iter().flat_map(|w| dense(&w.points, 3.0)) {
            let k = trail.nearest(p);
            trail.road[k as usize] = true;
        }
        for (a, b) in LINKS {
            let path = trail.find(a, b);
            // Where it takes a road there is already it's that road; the rest is new.
            let on: Vec<bool> = path.iter().map(|&k| trail.road[k as usize]).collect();
            let mut from = 0;
            while from + 1 < path.len() {
                if on[from] && on[from + 1] {
                    from += 1;
                    continue;
                }
                let mut to = from + 1;
                while to + 1 < path.len() && !on[to] {
                    to += 1;
                }
                let points: Vec<P> = path[from..=to].iter().map(|&k| Trail::point(trail.n, k)).collect();
                let mut points = curve(&simplify(&points, 3.0), 5, false);
                let last = points.len() - 1;
                for (end, taken) in [(0, on[from]), (last, on[to])] {
                    if taken {
                        points[end] = self.onto(points[end]);
                    }
                }
                self.add(Class::Main, None, points);
                from = to;
            }
            for k in path {
                trail.road[k as usize] = true;
            }
        }
    }

    /// The city's: a road round its water and avenues where its quarters meet.
    fn avenues(&mut self, ground: &[Vec<P>], dry: &dyn Fn(P) -> f32) {
        for line in contours([0.0, -160.0], [400.0, 230.0], 3.0, dry) {
            let line = curve(&simplify(&line, 0.7), 3, false);
            for s in stretches(&line, 0.0, |p| inside(&BOUNDS, p)) {
                self.add(Class::Avenue, None, simplify(&s, 0.1));
            }
        }
        for (i, poly) in ground[..CITY].iter().enumerate() {
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                let mid = between(a, b, 0.5);
                // Each side is drawn once, by the first of the two quarters it's between; the city's edge has none.
                let own = dist(mid, QUARTERS[i].at);
                let across = (0..CITY).find(|&j| j != i && (dist(mid, QUARTERS[j].at) - own).abs() < 0.05);
                if across.is_none_or(|j| j < i) || dist(a, b) < 1.0 {
                    continue;
                }
                for s in stretches(&[a, b], 9.0, |p| dry(p) >= 0.0) {
                    self.add(Class::Avenue, None, simplify(&s, 0.1));
                }
            }
        }
    }

    /// The streets of quarter `i`.
    fn streets(&mut self, i: usize, poly: &[P], dry: &dyn Fn(P) -> f32) {
        let q = &QUARTERS[i];
        if q.kind == Kind::Park {
            return;
        }
        let reach = poly.iter().map(|&p| dist(p, q.at)).fold(0.0, f32::max);
        let ok = |p: P| inside(poly, p) && dry(p) >= 0.0 && to_lake(p) > 2.5;
        for along in [true, false] {
            let [step, across] = if along { [q.block[1], q.block[0]] } else { q.block };
            let (n, m) = ((reach / step) as i32 + 1, (reach / across) as i32 + 1);
            for k in -n..=n {
                let line: Vec<P> = (-m * 2..=m * 2)
                    .map(|s| {
                        let (s, k) = (s as f32 / 2.0, k as f32);
                        if along { q.map(s, k) } else { q.map(k, s) }
                    })
                    .collect();
                let bridge = if hash(k, i as i32, 17) < 0.3 { 10.0 } else { 0.0 };
                let class = match q.kind {
                    Kind::Homes | Kind::Town if along => Class::Lane,
                    _ => Class::Street,
                };
                for s in stretches(&line, bridge, ok) {
                    for s in gaps(&s, q, along) {
                        self.add(class, None, simplify(&s, 0.12));
                    }
                }
            }
        }
    }
}

/// A street of quarter `q` with a block missing here and there, so not every one runs through.
fn gaps(line: &[P], q: &Quarter, along: bool) -> Vec<Vec<P>> {
    let share = match q.kind {
        Kind::Homes => 0.16,
        Kind::Town => 0.2,
        Kind::Works => 0.22,
        Kind::Center | Kind::Resort => 0.05,
        _ => 0.1,
    };
    // Which block a point is in along it, and which of the quarter's streets it's on.
    let block = |p: P| {
        let (s, c) = q.turn.to_radians().sin_cos();
        let d = [p[0] - q.at[0], p[1] - q.at[1]];
        let u = (d[0] * c + d[1] * s) / q.block[0];
        let v = (d[1] * c - d[0] * s) / q.block[1];
        if along {
            (u, v.round() as i32)
        } else {
            (v, u.round() as i32)
        }
    };
    let mut out: Vec<Vec<P>> = vec![Vec::new()];
    for p in dense(line, 1.0) {
        let (u, row) = block(p);
        let gone = hash(u.floor() as i32, row, 41 + u32::from(along)) < share;
        let Some(run) = out.last_mut() else { break };
        if !gone {
            run.push(p);
        } else if !run.is_empty() {
            run.push(p);
            out.push(Vec::new());
        }
    }
    out.retain(|l| long(l) > 3.0);
    out
}

/// Gives way `w` a deck where it's a bridge: over the river and the sea, from bank to bank. The long ones are added to
/// `spans`.
fn deck(land: &Land, river: &[P], w: &mut Way, spans: &mut Vec<Span>) {
    let over = |p: P| land.shore(p) < 0.6 || to_line(p, river).0 < RIVER_HALF + 0.8;
    let points = dense(&w.points, 2.0);
    let wet: Vec<bool> = points.iter().map(|&p| over(p)).collect();
    if !wet.contains(&true) {
        return;
    }
    let mut high: Vec<f32> = points.iter().map(|&p| land.height(p)).collect();
    let mut i = 0;
    while i < points.len() {
        if !wet[i] {
            i += 1;
            continue;
        }
        while i < points.len() && wet[i] {
            i += 1;
        }
        let (mut from, mut to) = (i, i.min(points.len() - 1));
        while from > 0 && wet[from - 1] {
            from -= 1;
        }
        from = from.saturating_sub(1);
        let mut arch = 0.5;
        let over = &points[from..=to];
        let bridge = BRIDGES.iter().position(|b| over.iter().any(|&p| dist(p, b.at) < 4.0));
        let big = bridge.is_some() || (w.class >= Class::Main && long(over) > 14.0);
        if let Some(b) = bridge {
            // It climbs over land to its ends.
            arch = BRIDGES[b].high;
            let more = if BRIDGES[b].style == Style::Arch { 3 } else { 7 };
            from = from.saturating_sub(more);
            to = (to + more).min(points.len() - 1);
        } else if big {
            arch = 0.7;
        }
        let (a, b) = (high[from].max(0.4), high[to].max(0.4));
        for (k, h) in high[from..=to].iter_mut().enumerate() {
            let t = k as f32 / (to - from).max(1) as f32;
            let deck = lerp(a, b, t) + arch * (1.0 - (2.0 * t - 1.0).powi(2));
            *h = if bridge.is_some() { h.max(deck) } else { deck };
        }
        if big {
            let deck = (points[from..=to].iter().zip(&high[from..=to])).map(|(p, h)| [p[0], *h, p[1]]);
            spans.push(Span {
                bridge,
                points: deck.collect(),
            });
        }
    }
    w.points = points;
    w.deck = high;
}

impl Roads {
    pub fn new(land: &Land) -> Roads {
        let river = simplify(&land.river, 0.4);
        // How far a point is from water, less the room a road along it takes: less than 0 where a street can't be.
        let dry = |p: P| (land.shore(p) - 3.4).min(to_line(p, &river).0 - RIVER_HALF - 1.4);
        let ground: Vec<Vec<P>> = (0..QUARTERS.len()).map(ground_of).collect();
        let mut ways = Ways::default();
        ways.country(land, &river);
        ways.avenues(&ground, &dry);
        for (i, poly) in ground.iter().enumerate() {
            ways.streets(i, poly, &dry);
        }
        let mut spans = Vec::new();
        for w in &mut ways.list {
            deck(land, &river, w, &mut spans);
        }
        let mut roads = Roads {
            ways: ways.list,
            spans,
            nodes: Vec::new(),
            edges: Vec::new(),
            at: Vec::new(),
            ground,
        };
        roads.cross();
        roads.join();
        roads
    }

    /// Finds where the ways cross and meet: the graph's nodes and edges.
    fn cross(&mut self) {
        // Each stretch of a way by the squares it's in.
        let mut near: HashMap<(i32, i32), Vec<(u32, u32)>> = HashMap::new();
        let squares = |a: P, b: P, room: f32| {
            let of = |v: f32| (v / 8.0).floor() as i32;
            let x = of(a[0].min(b[0]) - room)..=of(a[0].max(b[0]) + room);
            let z = of(a[1].min(b[1]) - room)..=of(a[1].max(b[1]) + room);
            x.flat_map(move |i| z.clone().map(move |j| (i, j)))
        };
        for (w, way) in self.ways.iter().enumerate() {
            for (s, p) in way.points.windows(2).enumerate() {
                for q in squares(p[0], p[1], 0.0) {
                    near.entry(q).or_default().push((w as u32, s as u32));
                }
            }
        }
        let mut found: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (w, way) in self.ways.iter().enumerate() {
            // How far along it, in its points, its bends are and something meets it.
            let mut stops: Vec<f32> = (0..way.points.len()).map(|i| i as f32).collect();
            for (s, p) in way.points.windows(2).enumerate() {
                let (a, b) = (p[0], p[1]);
                let lists = squares(a, b, 1.0).filter_map(|q| near.get(&q));
                let mut others: Vec<(u32, u32)> = lists.flatten().copied().collect();
                others.sort_unstable();
                others.dedup();
                for (o, t) in others.into_iter().filter(|(o, _)| *o as usize != w) {
                    let other = &self.ways[o as usize];
                    let t = t as usize;
                    let (c, d) = (other.points[t], other.points[t + 1]);
                    // The highway goes over what isn't as big as an avenue.
                    let small = way.class.min(other.class);
                    if way.class.max(other.class) == Class::Highway && small < Class::Avenue {
                        continue;
                    }
                    stops.extend(crossing(a, b, c, d).map(|k| s as f32 + k));
                    // An end of the other on it.
                    for (e, is_end) in [(c, t == 0), (d, t + 2 == other.points.len())] {
                        let (far, k) = to_segment(e, a, b);
                        if is_end && far < 0.9 {
                            stops.push(s as f32 + k);
                        }
                    }
                }
            }
            stops.sort_unstable_by(f32::total_cmp);
            let mut last: Option<u32> = None;
            for at in stops {
                let i = (at as usize).min(way.points.len() - 2);
                let p = between(way.points[i], way.points[i + 1], at - i as f32);
                let node = node(&mut self.nodes, &mut found, p);
                if let Some(l) = last.filter(|l| *l != node) {
                    self.edges.push(Edge {
                        ends: [l, node],
                        way: w as u32,
                        length: dist(self.nodes[l as usize], self.nodes[node as usize]).max(0.01),
                    });
                }
                last = Some(node);
            }
        }
    }

    /// Lists the edges at each node, but for those that can't be reached from the highway.
    fn join(&mut self) {
        self.at = vec![Vec::new(); self.nodes.len()];
        for (e, edge) in self.edges.iter().enumerate() {
            for n in edge.ends {
                self.at[n as usize].push(e as u32);
            }
        }
        let mut reached = vec![false; self.nodes.len()];
        let mut open = vec![0u32];
        reached[0] = true;
        while let Some(n) = open.pop() {
            for &e in &self.at[n as usize] {
                for m in self.edges[e as usize].ends {
                    if !std::mem::replace(&mut reached[m as usize], true) {
                        open.push(m);
                    }
                }
            }
        }
        for (list, reached) in self.at.iter_mut().zip(reached) {
            if !reached {
                list.clear();
            }
        }
    }
}

/// The node at `p`: one within reach of it, or a new one.
fn node(nodes: &mut Vec<P>, found: &mut HashMap<(i32, i32), Vec<u32>>, p: P) -> u32 {
    let [i, j] = p.map(|v| (v / 2.0).floor() as i32);
    for (di, dj) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))) {
        for &n in found.get(&(i + di, j + dj)).into_iter().flatten() {
            if dist(nodes[n as usize], p) < 0.9 {
                return n;
            }
        }
    }
    nodes.push(p);
    let n = nodes.len() as u32 - 1;
    found.entry((i, j)).or_default().push(n);
    n
}

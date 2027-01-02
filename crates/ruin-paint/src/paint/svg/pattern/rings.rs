//! Shapes as closed rings of lines and curves, which can be cut to a tile: a fill's subpaths, and what a stroke covers.
//! Curves stay curves, so that a pattern has few edges and is as round when it's zoomed as the shape it was made of.

use crate::paint::edges::curve::{quad_deriv, quad_point};
use crate::paint::vector::{LineCap, LineJoin, Path, Point, Seg, Stroke};
use std::f32::consts::PI;

/// A corner of a ring, and the control point of the curve from it to the next corner, if that isn't a line.
pub(super) type Corner = (Point, Option<Point>);

/// Corners one after another, the last joined to the first.
pub(super) type Ring = Vec<Corner>;

/// The most a piece of a curve turns, in radians: its offset is then a curve like it, to a thousandth of the stroke.
const MOST_TURN: f32 = 0.4;

/// How many times a curve is halved to turn less than that.
const MOST_HALVES: u32 = 7;

/// How many more edges may be made of a pattern's shapes. What's repeated, as by dashes or a `use`, takes little to write.
pub(super) struct Room(pub(super) usize);

impl Room {
    /// Takes `n` of them, or all there are and `None`: then the tiles are drawn one by one.
    pub(super) fn take(&mut self, n: usize) -> Option<()> {
        let left = self.0.checked_sub(n);
        self.0 = left.unwrap_or(0);
        left.map(|_| ())
    }

    pub(super) fn is_used_up(&self) -> bool {
        self.0 == 0
    }
}

fn add(p: Point, d: Point, k: f32) -> Point {
    [p[0] + d[0] * k, p[1] + d[1] * k]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: Point, b: Point) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// `v` one long; `None` when it has no length.
fn unit(v: Point) -> Option<Point> {
    let l = v[0].hypot(v[1]);
    (l > 0.0 && l.is_finite()).then(|| [v[0] / l, v[1] / l])
}

/// The subpaths of `path`, and whether each is closed. One that isn't has its end as its last corner. Cubic curves are
/// quadratic ones, no further than `near` from them. `None` when there's no `room` for them.
pub(super) fn subpaths(path: &Path, near: f32, room: &mut Room) -> Option<Vec<(Ring, bool)>> {
    room.take(path.segs().len())?;
    let mut out = Vec::new();
    let mut ring: Ring = Vec::new();
    let (mut start, mut at) = ([0.0; 2], [0.0; 2]);
    for s in path.segs() {
        match *s {
            Seg::Move(p) => {
                if !ring.is_empty() {
                    ring.push((at, None));
                    out.push((std::mem::take(&mut ring), false));
                }
                (start, at) = (p, p);
            }
            Seg::Line(p) => {
                ring.push((at, None));
                at = p;
            }
            Seg::Quad(c, p) => {
                ring.push((at, Some(c)));
                at = p;
            }
            Seg::Cubic(c1, c2, p) => {
                // How far a cubic is from its quadratic: a cube in how much of it there is.
                let bend = |i: usize| p[i] - 3.0 * c2[i] + 3.0 * c1[i] - at[i];
                let far = bend(0).hypot(bend(1)) * 3.0f32.sqrt() / 36.0;
                let n = (far / near).powf(1.0 / 3.0).ceil().clamp(1.0, 32.0) as usize;
                room.take(n - 1)?;
                let on = |t: f32| {
                    let u = 1.0 - t;
                    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    [0, 1].map(|i| a * at[i] + b * c1[i] + c * c2[i] + d * p[i])
                };
                let along = |t: f32| {
                    let u = 1.0 - t;
                    let (a, b, c) = (3.0 * u * u, 6.0 * u * t, 3.0 * t * t);
                    [0, 1].map(|i| a * (c1[i] - at[i]) + b * (c2[i] - c1[i]) + c * (p[i] - c2[i]))
                };
                let mut from = at;
                for k in 1..=n {
                    let (t, u) = ((k - 1) as f32 / n as f32, k as f32 / n as f32);
                    let to = if k == n { p } else { on(u) };
                    // Halfway between what each end's direction says.
                    let (a, b) = (add(from, along(t), (u - t) / 2.0), add(to, along(u), (t - u) / 2.0));
                    ring.push((from, Some([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])));
                    from = to;
                }
                at = p;
            }
            Seg::Close => {
                if at != start {
                    ring.push((at, None));
                }
                if !ring.is_empty() {
                    out.push((std::mem::take(&mut ring), true));
                }
                at = start;
            }
        }
    }
    if !ring.is_empty() {
        ring.push((at, None));
        out.push((ring, false));
    }
    Some(out)
}

/// A piece of a stroke's line, with the way it goes at each end.
#[derive(Clone, Copy)]
struct Piece {
    from: Point,
    control: Option<Point>,
    to: Point,
    ways: [Point; 2],
}

/// `from`, `control`, `to` in pieces that turn little.
fn pieces(from: Point, control: Option<Point>, to: Point, halves: u32, out: &mut Vec<Piece>) -> Option<()> {
    let Some(c) = control else {
        let way = unit(sub(to, from))?;
        out.push(Piece {
            from,
            control,
            to,
            ways: [way; 2],
        });
        return Some(());
    };
    let ways = [unit(sub(c, from)), unit(sub(to, c))];
    if let [Some(a), Some(b)] = ways
        && dot(a, b) > MOST_TURN.cos()
    {
        out.push(Piece {
            from,
            control,
            to,
            ways: [a, b],
        });
        return Some(());
    }
    if halves == 0 {
        return None;
    }
    let half = quad_point(from, c, to, 0.5);
    let way = quad_deriv(from, c, to, 0.5);
    let (a, b) = (add(half, way, -0.25), add(half, way, 0.25));
    pieces(from, Some(a), half, halves - 1, out)?;
    pieces(half, Some(b), to, halves - 1, out)
}

/// What `s` covers along `path`, as rings that share whole edges where one goes on in the next. `None` for a stroke this
/// doesn't draw: one with dashes, a dot with no length, or a curve that's tighter than half the stroke's width. Nor for one there's no `room` for.
pub(super) fn stroked(path: &Path, s: &Stroke, near: f32, room: &mut Room) -> Option<Vec<Ring>> {
    let hw = s.width / 2.0;
    if s.dash.is_some() || hw.is_nan() || hw <= 0.0 {
        return None;
    }
    let mut out = Vec::new();
    for (ring, closed) in subpaths(path, near, room)? {
        let n = ring.len();
        let mut line = Vec::new();
        for i in 0..if closed { n } else { n - 1 } {
            let (from, control) = ring[i];
            let to = ring[(i + 1) % n].0;
            if from != to || control.is_some_and(|c| c != from) {
                let had = line.len();
                pieces(from, control, to, MOST_HALVES, &mut line)?;
                // Six corners each.
                room.take((line.len() - had) * 6)?;
            }
        }
        // A line there and back has ends, and one with no length is a dot.
        if line.is_empty() || (closed && line.len() < 3) {
            return None;
        }
        let n = line.len();
        for i in 0..if closed { n } else { n - 1 } {
            let (a, b) = (line[i].ways[1], line[(i + 1) % n].ways[0]);
            if cross(a, b).abs() < 1e-3 && dot(a, b) > 0.0 {
                // One goes on in the other.
                line[(i + 1) % n].ways[0] = a;
            } else {
                join(line[i].to, [a, b], s, hw, &mut out);
                room.take(out.last().map_or(0, Vec::len))?;
            }
        }
        for p in &line {
            out.push(body(p, hw)?);
        }
        if !closed {
            let (first, last) = (line[0], line[n - 1]);
            cap(first.from, [-first.ways[0][0], -first.ways[0][1]], s.cap, hw, &mut out);
            cap(last.to, last.ways[1], s.cap, hw, &mut out);
        }
    }
    Some(out)
}

/// What a piece covers, `hw` to each side of it.
fn body(p: &Piece, hw: f32) -> Option<Ring> {
    let [n0, n1] = p.ways.map(|d| [-d[1] * hw, d[0] * hw]);
    let side = |k: f32| {
        let (a, b) = (add(p.from, n0, k), add(p.to, n1, k));
        // Where the curve is tighter than that, this side of it goes backward.
        let on = sub(b, a);
        (dot(on, p.ways[0]) > 0.0 && dot(on, p.ways[1]) > 0.0).then_some(())?;
        let turn = cross(p.ways[0], p.ways[1]);
        let control = match p.control {
            Some(_) if turn.abs() > 1e-3 => {
                let along = cross(on, p.ways[1]) / turn;
                (along > 0.0).then_some(())?;
                Some(add(a, p.ways[0], along))
            }
            _ => None,
        };
        Some((a, control, b))
    };
    let ((a, left, b), (d, right, c)) = (side(1.0)?, side(-1.0)?);
    Some(vec![
        (a, left),
        (b, None),
        (p.to, None),
        (c, right),
        (d, None),
        (p.from, None),
    ])
}

/// The corner at `p`, where a line that went the first of `ways` goes the second, as [`crate::paint::vector::stroke`] has
/// it: the wedge on the outer side.
fn join(p: Point, ways: [Point; 2], s: &Stroke, hw: f32, out: &mut Vec<Ring>) {
    let [d0, d1] = ways;
    let [n0, n1] = ways.map(|d| [-d[1] * hw, d[0] * hw]);
    let side = if dot(n0, d1) > 0.0 { -1.0 } else { 1.0 };
    let (q0, q1) = (add(p, n0, side), add(p, n1, side));
    let mut ring = vec![(p, None), (q0, None)];
    match s.join {
        LineJoin::Round => {
            let angle = |q: Point| (q[1] - p[1]).atan2(q[0] - p[0]);
            let from = angle(q0);
            let mut sweep = (angle(q1) - from).rem_euclid(2.0 * PI);
            let outside = (d0[1] - d1[1]).atan2(d0[0] - d1[0]);
            if (from + sweep / 2.0 - outside).cos() < 0.0 {
                sweep -= 2.0 * PI;
            }
            ring.pop();
            arc(p, hw, q0, from, sweep, &mut ring);
        }
        LineJoin::Miter => {
            // The miter's length over the stroke width is 1 / sin(half the angle between the lines).
            let ratio = 1.0 / ((1.0 + dot(d0, d1)) / 2.0).max(0.0).sqrt();
            let middle = unit([n0[0] + n1[0], n0[1] + n1[1]]);
            if let Some(middle) = middle.filter(|_| ratio <= s.miter_limit) {
                ring.push((add(p, middle, side * hw * ratio), None));
            }
        }
        LineJoin::Bevel => {}
    }
    ring.push((q1, None));
    out.push(ring);
}

/// What's past the end `p` of a line that goes `way` there.
fn cap(p: Point, way: Point, cap: LineCap, hw: f32, out: &mut Vec<Ring>) {
    let n = [-way[1] * hw, way[0] * hw];
    let (a, b) = (add(p, n, 1.0), add(p, n, -1.0));
    let mut ring = vec![(p, None)];
    match cap {
        LineCap::Butt => return,
        LineCap::Square => ring.extend([(a, None), (add(a, way, hw), None), (add(b, way, hw), None)]),
        LineCap::Round => arc(p, hw, a, n[1].atan2(n[0]), -PI, &mut ring),
    }
    ring.push((b, None));
    out.push(ring);
}

/// The curves of an arc around `p`, from `first` at the angle `from`, up to where it ends.
fn arc(p: Point, r: f32, first: Point, from: f32, sweep: f32, ring: &mut Ring) {
    let steps = (sweep.abs() / MOST_TURN).ceil().max(1.0);
    let step = sweep / steps;
    let at = |angle: f32, r: f32| {
        let (sin, cos) = angle.sin_cos();
        [p[0] + r * cos, p[1] + r * sin]
    };
    for k in 0..steps as usize {
        let angle = from + step * k as f32;
        let corner = if k == 0 { first } else { at(angle, r) };
        ring.push((corner, Some(at(angle + step / 2.0, r / (step / 2.0).cos()))));
    }
}

/// The part of `ring` whose coordinate `axis` is past `at`, toward `side` (1 or -1). What's beyond is brought to the
/// edge, so windings inside stay as they were.
pub(super) fn cut(ring: &[Corner], axis: usize, at: f32, side: f32) -> Ring {
    let past = |p: Point| (p[axis] - at) * side;
    if ring
        .iter()
        .all(|(p, c)| past(*p) >= 0.0 && c.is_none_or(|c| past(c) >= 0.0))
    {
        return ring.to_vec();
    }
    // The edges, in two or three where they cross, and whether each is inside.
    let mut parts: Vec<(Point, Option<Point>, Point, bool)> = Vec::with_capacity(ring.len() + 4);
    for (i, &(a, control)) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()].0;
        let Some(c) = control else {
            let (da, db) = (past(a), past(b));
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                let other = 1 - axis;
                let mut p = [at; 2];
                p[other] = a[other] + (b[other] - a[other]) * (da / (da - db));
                parts.extend([(a, None, p, da > 0.0), (p, None, b, db > 0.0)]);
            } else {
                parts.push((a, None, b, da + db >= 0.0));
            }
            continue;
        };
        let (mut from, mut start) = (a, 0.0);
        let mut until = |t: f32, end: bool| {
            let mut to = quad_point(a, c, b, t);
            match end {
                true => to = b,
                false => to[axis] = at,
            }
            // The control of a part: where the directions at its ends meet.
            let way = quad_deriv(a, c, b, start);
            let control = match start == 0.0 && end {
                true => c,
                false => add(quad_point(a, c, b, start), way, (t - start) / 2.0),
            };
            let inside = past(quad_point(a, c, b, (start + t) / 2.0)) >= 0.0;
            parts.push((from, Some(control), to, inside));
            (from, start) = (to, t);
        };
        crossings([a, c, b].map(|p| f64::from(p[axis]) - f64::from(at))).for_each(|t| until(t, false));
        until(1.0, true);
    }
    let mut out = Ring::new();
    for (i, &(a, c, b, inside)) in parts.iter().enumerate() {
        if inside {
            out.push((a, c));
            if !parts[(i + 1) % parts.len()].3 {
                out.push((b, None));
            }
        }
    }
    out
}

/// Where a curve of these three values is 0, between its ends, in order.
fn crossings([a, c, b]: [f64; 3]) -> impl Iterator<Item = f32> {
    let (x, y) = (a - 2.0 * c + b, a - c);
    // x t² - 2 y t + a = 0, each root worked out the way that loses no digits.
    let root = (y * y - x * a).sqrt();
    let q = if y < 0.0 { y - root } else { y + root };
    let (s, t) = (q / x, a / q);
    let inside = |t: f64| (t > 1e-5 && t < 1.0 - 1e-5).then_some(t as f32);
    let (first, second) = if s < t { (s, t) } else { (t, s) };
    [inside(first), inside(second).filter(|_| first != second)]
        .into_iter()
        .flatten()
}

/// Twice the area in the ring, with its controls as corners.
pub(super) fn area(ring: &[Corner]) -> f32 {
    crate::paint::vector::signed_area(&corners(ring))
}

/// The ring the other way around.
pub(super) fn turned(ring: &[Corner]) -> Ring {
    let n = ring.len();
    (0..n).map(|i| (ring[(n - i) % n].0, ring[n - 1 - i].1)).collect()
}

/// Its corners and controls, in order.
pub(super) fn corners(ring: &[Corner]) -> Vec<Point> {
    ring.iter().flat_map(|&(p, c)| std::iter::once(p).chain(c)).collect()
}

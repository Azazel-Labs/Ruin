//! An [`Outline`] with thickness: the triangles of a letter, an icon or a border as a solid thing, with its front edge
//! sloped so that it catches the light.

use super::{Contour, FillRule, Outline};
use crate::fx::Polyline;
use crate::paint::vector::{self, IDENTITY, PathBuilder, Polylines};

/// A point, or a way: as `f64`, since lines that nearly touch have to be told apart.
type P = [f64; 2];

/// Triangles for a renderer to draw. [`Outline::solid`] makes them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Solid {
    /// Where each corner is: x and y in the outline's own units, and z from 0 at the back to 1 at the front, to scale to
    /// any thickness.
    pub places: Vec<[f32; 3]>,
    /// Which way the surface faces at each, one long. On the slope it's halfway between the side's and the front's,
    /// whatever the thickness.
    pub normals: Vec<[f32; 3]>,
    /// Three corners a triangle, counterclockwise seen from outside where x goes right, y up and z towards the eye. A
    /// box's or a path's y goes down, so placed on a page theirs turn the other way.
    pub triangles: Vec<[u32; 3]>,
}

/// How far up the side the slope begins.
const SLOPE: f32 = 0.75;
/// Straight lines each curve becomes.
const STEPS: usize = 10;

impl Outline {
    /// It with thickness. Its front's edge slopes in by `bevel`, in its own units, and by less in corners too tight for
    /// that; 0 leaves the edge square. A line with a width ([`Outline::stroke`]) is as wide as that, with square ends.
    ///
    /// It takes a moment (up to a few milliseconds), so make it once for each [`key`](super::Shape::key), on a
    /// thread the frame doesn't wait for: an outline needs no document.
    pub fn solid(&self, bevel: f32) -> Solid {
        let mut lines: Vec<Vec<P>> = self.contours.iter().map(flat).collect();
        let mut rule = self.rule;
        if self.stroke > 0.0 {
            lines = stroked(&self.contours, &lines, self.stroke);
            rule = FillRule::NonZero;
        }
        lines.retain(|l| l.len() > 2);
        let rims = unite(&lines, rule);
        let fronts = moved_in(&rims, f64::from(bevel.max(0.0)));
        let mut made = Solid::default();
        for (rim, front) in rims.iter().zip(&fronts) {
            made.side(rim, front);
        }
        made.face(&fronts, 1.0);
        made.face(&rims, 0.0);
        made
    }
}

impl Solid {
    fn corner(&mut self, [x, y]: P, z: f32, [nx, ny]: P, up: f32) -> u32 {
        let long = (nx as f32).hypot(ny as f32).hypot(up).max(1e-12);
        self.places.push([x as f32, y as f32, z]);
        self.normals.push([nx as f32 / long, ny as f32 / long, up / long]);
        self.places.len() as u32 - 1
    }

    fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.triangles.extend([[a, b, c], [a, c, d]]);
    }

    /// The side below one line, and the slope from there to the front.
    fn side(&mut self, rim: &[P], front: &[P]) {
        let n = rim.len();
        // Smooth around a curve, and sharp where two sides meet at more than a small angle.
        let facing = |own: usize, other: usize| {
            let (own, other) = (out_of(rim, own), out_of(rim, other));
            if dot(own, other) > 0.8 {
                unit(add(own, other))
            } else {
                own
            }
        };
        for i in 0..n {
            let j = (i + 1) % n;
            let (na, nb) = (facing(i, (i + n - 1) % n), facing(i, j));
            let wall = [
                self.corner(rim[i], 0.0, na, 0.0),
                self.corner(rim[j], 0.0, nb, 0.0),
                self.corner(rim[j], SLOPE, nb, 0.0),
                self.corner(rim[i], SLOPE, na, 0.0),
            ];
            self.quad(wall);
            let slope = [
                self.corner(rim[i], SLOPE, na, 1.0),
                self.corner(rim[j], SLOPE, nb, 1.0),
                self.corner(front[j], 1.0, nb, 1.0),
                self.corner(front[i], 1.0, na, 1.0),
            ];
            self.quad(slope);
        }
    }

    /// The flat inside of the lines, at `z`: the front, or the back.
    fn face(&mut self, lines: &[Vec<P>], z: f32) {
        let up = if z > 0.0 { 1.0 } else { -1.0 };
        let first = self.places.len() as u32;
        for &p in lines.iter().flatten() {
            self.corner(p, z, [0.0; 2], up);
        }
        for [a, b, c] in fill(lines) {
            let (b, c) = if z > 0.0 { (b, c) } else { (c, b) };
            self.triangles.push([first + a, first + b, first + c]);
        }
    }
}

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn times(a: P, by: f64) -> P {
    [a[0] * by, a[1] * by]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// More than 0 when `b` is to the left of `a`.
fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn length(a: P) -> f64 {
    a[0].hypot(a[1])
}

fn unit(a: P) -> P {
    times(a, 1.0 / length(a).max(1e-300))
}

/// More than 0 when `c` is to the left of the line from `a` to `b`.
fn side_of(a: P, b: P, c: P) -> f64 {
    cross(sub(b, a), sub(c, a))
}

/// Whether two lines cross, somewhere other than at their ends.
fn across(a: P, b: P, c: P, d: P) -> bool {
    side_of(a, b, c) * side_of(a, b, d) < 0.0 && side_of(c, d, a) * side_of(c, d, b) < 0.0
}

/// Which way is out of a line that has its inside to the left, at its side `i`.
fn out_of(line: &[P], i: usize) -> P {
    let [x, y] = unit(sub(line[(i + 1) % line.len()], line[i]));
    [y, -x]
}

/// A contour as straight lines, around and back to its start.
fn flat(contour: &Contour) -> Vec<P> {
    let wide = |[x, y]: [f32; 2]| [f64::from(x), f64::from(y)];
    let mut line: Vec<P> = contour.points.first().map(|&p| wide(p)).into_iter().collect();
    for curve in contour.curves() {
        let [a, b, c, d] = curve.map(wide);
        let bend = side_of(a, d, b).abs() + side_of(a, d, c).abs();
        let straight = bend < 1e-6 * dot(sub(d, a), sub(d, a));
        for step in if straight { STEPS } else { 1 }..=STEPS {
            let t = step as f64 / STEPS as f64;
            let s = 1.0 - t;
            let (ab, cd) = (
                add(times(a, s * s * s), times(b, 3.0 * s * s * t)),
                add(times(c, 3.0 * s * t * t), times(d, t * t * t)),
            );
            line.push(add(ab, cd));
        }
    }
    line.dedup_by(|a, b| length(sub(*a, *b)) < 1e-6);
    while line.len() > 1 && length(sub(line[0], line[line.len() - 1])) < 1e-6 {
        line.pop();
    }
    line
}

/// What a line `width` wide along the contours covers, as closed lines that all go around the same way.
fn stroked(contours: &[Contour], lines: &[Vec<P>], width: f32) -> Vec<Vec<P>> {
    let mut path = PathBuilder::new();
    for (contour, line) in contours.iter().zip(lines) {
        let points: Vec<_> = line.iter().map(|p| p.map(|v| v as f32)).collect();
        path.polyline(&points, Polyline::when(contour.closed));
    }
    let (mut along, mut around) = (Polylines::default(), Polylines::default());
    vector::flatten(&path.finish(), &IDENTITY, &IDENTITY, &mut along);
    let stroke = vector::Stroke {
        width,
        ..Default::default()
    };
    // As finely as a hundred steps across the line needs.
    vector::stroke(&along, &stroke, 100.0 / width, &mut around);
    let polygon = |i: usize| {
        let mut line: Vec<P> = around.get(i).0.iter().map(|p| p.map(f64::from)).collect();
        line.dedup();
        if area(&line) < 0.0 {
            line.reverse();
        }
        line
    };
    (0..around.len()).map(polygon).collect()
}

/// The area a closed line goes around: more than 0 when that's to its left.
fn area(line: &[P]) -> f64 {
    let next = line.iter().cycle().skip(1);
    line.iter().zip(next).map(|(&a, &b)| cross(a, b)).sum::<f64>() / 2.0
}

/// Closed lines around what `lines` fill, none of which cross, with the inside to the left of each. A variable font's
/// letters are often shapes laid over each other, and some lines cross themselves.
fn unite(lines: &[Vec<P>], rule: FillRule) -> Vec<Vec<P>> {
    let sides: Vec<[P; 2]> = lines
        .iter()
        .flat_map(|l| l.iter().zip(l.iter().cycle().skip(1)).map(|(&a, &b)| [a, b]))
        .filter(|[a, b]| a != b)
        .collect();
    let mut around = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for [[x, y], _] in &sides {
        around = [
            around[0].min(*x),
            around[1].min(*y),
            around[2].max(*x),
            around[3].max(*y),
        ];
    }
    let size = (around[2] - around[0]).max(around[3] - around[1]);
    if sides.is_empty() || size <= 0.0 {
        return Vec::new();
    }
    let (snap, beside) = (size * 1e-7, size * 1e-5);
    let mut points: Vec<P> = Vec::new();
    let mut point_at = |p: P| {
        let has = points.iter().position(|q| length(sub(*q, p)) <= snap);
        has.unwrap_or_else(|| {
            points.push(p);
            points.len() - 1
        })
    };

    // Where each side is met by the others, from its start to its end.
    let mut met: Vec<Vec<(f64, usize)>> = sides
        .iter()
        .map(|[a, b]| vec![(0.0, point_at(*a)), (1.0, point_at(*b))])
        .collect();
    for (i, &[a, b]) in sides.iter().enumerate() {
        let along = sub(b, a);
        for (j, &[c, d]) in sides.iter().enumerate() {
            if i == j {
                continue;
            }
            let (to, other) = (sub(c, a), sub(d, c));
            // Another's start on this one.
            let t = dot(to, along) / dot(along, along);
            if t > 0.0 && t < 1.0 && length(sub(times(along, t), to)) <= snap {
                met[i].push((t, point_at(c)));
            }
            let turn = cross(along, other);
            if j < i || turn.abs() < 1e-12 * size * size {
                continue;
            }
            let (t, u) = (cross(to, other) / turn, cross(to, along) / turn);
            if t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0 {
                let p = point_at(add(a, times(along, t)));
                met[i].push((t, p));
                met[j].push((u, p));
            }
        }
    }

    // The pieces with the inside on one side only are its edge.
    let inside = |p: P| {
        let mut winds = 0i32;
        for &[a, b] in &sides {
            if (a[1] <= p[1]) != (b[1] <= p[1]) {
                let left = side_of(a, b, p);
                winds += i32::from(b[1] > a[1] && left > 0.0) - i32::from(b[1] < a[1] && left < 0.0);
            }
        }
        match rule {
            FillRule::NonZero => winds != 0,
            FillRule::EvenOdd => winds & 1 != 0,
        }
    };
    let mut edge: Vec<(usize, usize)> = Vec::new();
    for on in &mut met {
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in on.windows(2) {
            let (a, b) = (pair[0].1, pair[1].1);
            if a == b {
                continue;
            }
            let [x, y] = unit(sub(points[b], points[a]));
            let (middle, left) = (times(add(points[a], points[b]), 0.5), times([-y, x], beside));
            match (inside(add(middle, left)), inside(sub(middle, left))) {
                (true, false) => edge.push((a, b)),
                (false, true) => edge.push((b, a)),
                _ => {}
            }
        }
    }
    edge.sort_unstable();
    edge.dedup();

    let mut from: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    for (a, b) in edge {
        from[a].push(b);
    }
    let mut made = Vec::new();
    for first in 0..points.len() {
        while !from[first].is_empty() {
            let (mut line, mut at, mut way) = (Vec::new(), first, [0.0; 2]);
            while !from[at].is_empty() && (line.is_empty() || at != first) {
                // Where two loops touch, the sharpest turn to the left stays in this one.
                let turn = |&next: &usize| {
                    let to = sub(points[next], points[at]);
                    cross(way, to).atan2(dot(way, to))
                };
                let best = (0..from[at].len())
                    .max_by(|&a, &b| turn(&from[at][a]).total_cmp(&turn(&from[at][b])))
                    .unwrap_or(0);
                let next = from[at].swap_remove(best);
                line.push(points[at]);
                way = sub(points[next], points[at]);
                at = next;
            }
            if line.len() > 2 && at == first {
                made.push(line);
            }
        }
    }
    made
}

/// The lines moved in by `by`. In a tight corner, or beside a side shorter than that, a moved line would fold over
/// itself or cross another, and a front filled along it be torn: there it moves less, down to not at all.
fn moved_in(lines: &[Vec<P>], by: f64) -> Vec<Vec<P>> {
    let mut far: Vec<Vec<f64>> = lines
        .iter()
        .map(|line| (0..line.len()).map(|i| room(lines, line, i, by)).collect())
        .collect();
    for round in 0.. {
        let moved: Vec<Vec<P>> = lines
            .iter()
            .zip(&far)
            .map(|(line, far)| {
                let n = line.len();
                let corner = |i: usize| {
                    let after = out_of(line, i);
                    let middle = unit(add(out_of(line, (i + n - 1) % n), after));
                    sub(line[i], times(middle, far[i] / dot(middle, after).max(0.6)))
                };
                (0..n).map(corner).collect()
            })
            .collect();
        let sides: Vec<(usize, usize)> = (0..lines.len())
            .flat_map(|l| (0..lines[l].len()).map(move |i| (l, i)))
            .collect();
        let ends = |of: &[Vec<P>], (l, i): (usize, usize)| [of[l][i], of[l][(i + 1) % of[l].len()]];
        let mut tight = vec![false; sides.len()];
        for (k, &side) in sides.iter().enumerate() {
            let ([a, b], [c, d]) = (ends(lines, side), ends(&moved, side));
            tight[k] |= dot(sub(b, a), sub(d, c)) < 0.0;
            for (m, &other) in sides.iter().enumerate().skip(k + 1) {
                let [e, f] = ends(&moved, other);
                if across(c, d, e, f) {
                    (tight[k], tight[m]) = (true, true);
                }
            }
        }
        if !tight.contains(&true) {
            return moved;
        }
        // Not moved at all, no line crosses another.
        if round == 40 {
            return lines.to_vec();
        }
        let mut ease = vec![Vec::new(); lines.len()];
        for (&(l, i), _) in sides.iter().zip(&tight).filter(|t| *t.1) {
            ease[l].extend([i, (i + 1) % lines[l].len()]);
        }
        for (far, mut corners) in far.iter_mut().zip(ease) {
            corners.sort_unstable();
            corners.dedup();
            for i in corners {
                far[i] = if round < 6 { far[i] / 2.0 } else { 0.0 };
            }
        }
    }
    unreachable!()
}

/// How far corner `i` of a line can move in, up to `by`: not quite halfway to what's across from it.
fn room(lines: &[Vec<P>], line: &[P], i: usize, by: f64) -> f64 {
    let from = line[i];
    let into = times(
        unit(add(out_of(line, (i + line.len() - 1) % line.len()), out_of(line, i))),
        -1.0,
    );
    let mut room = by;
    for other in lines {
        for (&a, &b) in other.iter().zip(other.iter().cycle().skip(1)) {
            let (to, along) = (sub(a, from), sub(b, a));
            let turn = cross(into, along);
            if a == from || b == from || turn.abs() < 1e-12 {
                continue;
            }
            let (far, at) = (cross(to, along) / turn, cross(to, into) / turn);
            if far > 0.0 && (0.0..=1.0).contains(&at) {
                room = room.min(far * 0.45);
            }
        }
    }
    room
}

/// Triangles that fill the lines, none of which cross, with the inside to the left of each: three corners each,
/// counterclockwise, counted through all the lines.
fn fill(lines: &[Vec<P>]) -> Vec<[u32; 3]> {
    let points: Vec<P> = lines.iter().flatten().copied().collect();
    let mut first = 0;
    let (mut outer, mut holes) = (Vec::new(), Vec::new());
    for line in lines {
        let ring: Vec<usize> = (first..first + line.len()).collect();
        first += line.len();
        let size = area(line);
        if size > 0.0 {
            outer.push((size, ring))
        } else {
            holes.push(ring)
        }
    }
    // Each hole is in the smallest line around it.
    outer.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut inside: Vec<Vec<Vec<usize>>> = vec![Vec::new(); outer.len()];
    for hole in holes {
        let around = |ring: &[usize]| {
            let within = hole.iter().filter(|&&k| within(&points, ring, points[k])).count();
            within * 2 > hole.len()
        };
        if let Some(k) = outer.iter().position(|(_, ring)| around(ring)) {
            inside[k].push(hole);
        }
    }
    let mut made = Vec::new();
    for ((_, mut ring), mut holes) in outer.into_iter().zip(inside) {
        // The rightmost first: nothing but the outer line is to its right.
        let right = |ring: &[usize]| ring.iter().map(|&k| points[k][0]).fold(f64::MIN, f64::max);
        holes.sort_by(|a, b| right(b).total_cmp(&right(a)));
        while !holes.is_empty() {
            let hole = holes.remove(0);
            join(&points, &mut ring, &hole, &holes);
        }
        clip(&points, ring, &mut made);
    }
    made
}

/// Whether `p` is inside a closed line.
fn within(points: &[P], ring: &[usize], p: P) -> bool {
    let next = ring.iter().cycle().skip(1);
    let crossed = ring.iter().zip(next).filter(|&(&a, &b)| {
        let (a, b) = (points[a], points[b]);
        (a[1] <= p[1]) != (b[1] <= p[1]) && (side_of(a, b, p) > 0.0) == (b[1] > a[1])
    });
    crossed.count() % 2 == 1
}

/// Whether `p` is on the inside of the line's corner `b`, between its sides from `a` and to `c`.
fn in_corner([a, b, c]: [P; 3], p: P) -> bool {
    let (left_in, left_out) = (side_of(a, b, p) > 0.0, side_of(b, c, p) > 0.0);
    if side_of(a, b, c) >= 0.0 {
        left_in && left_out
    } else {
        left_in || left_out
    }
}

/// Makes a hole part of the line around it, by a cut from its rightmost corner to the nearest corner that sees it.
fn join(points: &[P], ring: &mut Vec<usize>, hole: &[usize], others: &[Vec<usize>]) {
    let Some(start) = (0..hole.len()).max_by(|&a, &b| points[hole[a]][0].total_cmp(&points[hole[b]][0])) else {
        return;
    };
    let from = points[hole[start]];
    let n = ring.len();
    let mut near: Vec<usize> = (0..n).collect();
    let far = |i: usize| length(sub(points[ring[i]], from));
    near.sort_by(|&a, &b| far(a).total_cmp(&far(b)));
    let crosses = |line: &[usize], to: P| {
        let next = line.iter().cycle().skip(1);
        line.iter()
            .zip(next)
            .any(|(&a, &b)| across(from, to, points[a], points[b]))
    };
    let sees = |&&i: &&usize| {
        let corner = [(i + n - 1) % n, i, (i + 1) % n].map(|k| points[ring[k]]);
        in_corner(corner, from)
            && !crosses(ring, corner[1])
            && !crosses(hole, corner[1])
            && !others.iter().any(|o| crosses(o, corner[1]))
    };
    let at = near.iter().find(sees).or(near.first()).copied().unwrap_or(0);
    let cut = hole[start..].iter().chain(&hole[..=start]).copied();
    let cut: Vec<usize> = cut.chain([ring[at]]).collect();
    ring.splice(at + 1..at + 1, cut);
}

/// Cuts a line's corners off, one triangle at a time, until none is left.
fn clip(points: &[P], mut ring: Vec<usize>, made: &mut Vec<[u32; 3]>) {
    let at = |k: usize| points[k];
    while ring.len() > 3 {
        let n = ring.len();
        let corner = |i: usize| [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
        // The roundest corner whose triangle has none of the others in it. Thin ones would leave thinner ones.
        let mut best: Option<(f64, usize)> = None;
        for i in 0..n {
            let [a, b, c] = corner(i).map(at);
            let twice = side_of(a, b, c);
            if twice <= 0.0 {
                continue;
            }
            let longest = [sub(b, a), sub(c, b), sub(a, c)]
                .map(|s| dot(s, s))
                .into_iter()
                .fold(0.0, f64::max);
            let round = twice / longest;
            if best.is_some_and(|(r, _)| r >= round) {
                continue;
            }
            let holds = |&k: &usize| {
                let p = at(k);
                p != a
                    && p != b
                    && p != c
                    && side_of(a, b, p) >= 0.0
                    && side_of(b, c, p) >= 0.0
                    && side_of(c, a, p) >= 0.0
            };
            if !ring.iter().any(holds) {
                best = Some((round, i));
            }
        }
        // Only flat corners are left, or lines that touch: the flattest goes, with no area to miss.
        let i = best.map_or_else(
            || {
                let flat = |i: usize| {
                    let [a, b, c] = corner(i).map(at);
                    side_of(a, b, c).abs()
                };
                (0..n).min_by(|&a, &b| flat(a).total_cmp(&flat(b))).unwrap_or(0)
            },
            |b| b.1,
        );
        made.push(corner(i).map(|k| k as u32));
        ring.remove(i);
    }
    if let [a, b, c] = ring[..] {
        made.push([a, b, c].map(|k| k as u32));
    }
}

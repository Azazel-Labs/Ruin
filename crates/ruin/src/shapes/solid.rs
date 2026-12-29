//! An [`Outline`] with thickness: the triangles of a letter, an icon or a border as a solid thing, with its front edge
//! sloped so that it catches the light.

use ruin_css::sort::Sort as _;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::{Contour, FillRule, Outline};
use crate::fx::Polyline;
use crate::paint::vector::{self, IDENTITY, PathBuilder, Polylines};
use near::{Bands, Points};

mod near;

pub(crate) use near::Work;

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
    /// It takes longer the more curves there are, up to a few milliseconds for a hundred, and a line with a width takes
    /// several times that. So make it once for each [`key`](super::Shape::key), on a thread the frame doesn't wait for: an
    /// outline needs no document. An outline with far more in it than a letter or an icon, such as a line that crosses
    /// itself thousands of times, is too much: its solid is empty.
    pub fn solid(&self, bevel: f32) -> Solid {
        self.solid_in(bevel, &mut Work::new()).unwrap_or_default()
    }

    /// The same, or nothing when it takes more than what's left of `work`.
    pub(crate) fn solid_in(&self, bevel: f32, work: &mut Work) -> Option<Solid> {
        let curves: usize = self.contours.iter().map(|c| c.points.len() / 3).sum();
        work.spend(curves.saturating_mul(STEPS))?;
        let mut lines: Vec<Vec<P>> = self.contours.iter().map(flat).collect();
        let mut rule = self.rule;
        if self.stroke > 0.0 {
            lines = stroked(&self.contours, &lines, self.stroke);
            rule = FillRule::NonZero;
        }
        lines.retain(|l| l.len() > 2 && l.iter().flatten().all(|v| v.is_finite()));
        let rims = unite(&lines, rule, work)?;
        let fronts = moved_in(&rims, f64::from(bevel.max(0.0)), work)?;
        let mut made = Solid::default();
        for (rim, front) in rims.iter().zip(&fronts) {
            made.side(rim, front);
        }
        made.face(&fronts, 1.0, work)?;
        made.face(&rims, 0.0, work)?;
        Some(made)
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
    fn face(&mut self, lines: &[Vec<P>], z: f32, work: &mut Work) -> Option<()> {
        let up = if z > 0.0 { 1.0 } else { -1.0 };
        let first = self.places.len() as u32;
        for &p in lines.iter().flatten() {
            self.corner(p, z, [0.0; 2], up);
        }
        for [a, b, c] in fill(lines, work)? {
            let (b, c) = if z > 0.0 { (b, c) } else { (c, b) };
            self.triangles.push([first + a, first + b, first + c]);
        }
        Some(())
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

/// From the lower to the higher of the values at `axis` of some points.
fn reach<const N: usize>(of: [P; N], axis: usize) -> [f64; 2] {
    let each = |[low, high]: [f64; 2], p: P| [low.min(p[axis]), high.max(p[axis])];
    of.into_iter().fold([f64::MAX, f64::MIN], each)
}

/// Whether two reaches have something in common, or are no more than `by` apart.
fn meet(a: [f64; 2], b: [f64; 2], by: f64) -> bool {
    a[0] - by <= b[1] && b[0] - by <= a[1]
}

/// The two ends of each side of closed lines.
fn sides_of(lines: &[Vec<P>]) -> impl Iterator<Item = [P; 2]> {
    lines
        .iter()
        .flat_map(|l| l.iter().zip(l.iter().cycle().skip(1)).map(|(&a, &b)| [a, b]))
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
fn unite(lines: &[Vec<P>], rule: FillRule, work: &mut Work) -> Option<Vec<Vec<P>>> {
    let sides: Vec<[P; 2]> = sides_of(lines).filter(|[a, b]| a != b).collect();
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
        return Some(Vec::new());
    }
    let (snap, beside) = (size * 1e-7, size * 1e-5);
    let mut points = Points::new(snap);
    let reaches = |axis: usize| -> Vec<[f64; 2]> { sides.iter().map(|&s| reach(s, axis)).collect() };
    let (wide, high) = (reaches(0), reaches(1));
    let bands = Bands::new(&high, work)?;

    // Where each side is met by the others, from its start to its end.
    let mut met: Vec<Vec<(f64, usize)>> = Vec::with_capacity(sides.len());
    for &[a, b] in &sides {
        met.push(vec![(0.0, points.at(a, work)?), (1.0, points.at(b, work)?)]);
    }
    let mut others = Vec::new();
    for (i, &[a, b]) in sides.iter().enumerate() {
        let along = sub(b, a);
        let near = [high[i][0] - 2.0 * snap, high[i][1] + 2.0 * snap];
        others.clear();
        others.extend(
            bands
                .between(near, work)?
                .filter(|&j| j != i && meet(wide[i], wide[j], 2.0 * snap)),
        );
        others.sort_unstable();
        for &j in &others {
            let [c, d] = sides[j];
            let (to, other) = (sub(c, a), sub(d, c));
            // Another's start on this one.
            let t = dot(to, along) / dot(along, along);
            if t > 0.0 && t < 1.0 && length(sub(times(along, t), to)) <= snap {
                met[i].push((t, points.at(c, work)?));
            }
            let turn = cross(along, other);
            if j < i || turn.abs() < 1e-12 * size * size {
                continue;
            }
            let (t, u) = (cross(to, other) / turn, cross(to, along) / turn);
            if t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0 {
                // It makes both sides longer to go through, and takes room.
                work.spend(70)?;
                let p = points.at(add(a, times(along, t)), work)?;
                met[i].push((t, p));
                met[j].push((u, p));
            }
        }
    }

    let points = points.all;

    // Whether each of two points is inside, in one look at the sides.
    let mut inside = |two: [P; 2]| {
        let mut winds = [0i32; 2];
        let around = |winds: &mut i32, side: usize, p: P| {
            let [a, b] = sides[side];
            if (a[1] <= p[1]) != (b[1] <= p[1]) {
                let left = side_of(a, b, p);
                *winds += i32::from(b[1] > a[1] && left > 0.0) - i32::from(b[1] < a[1] && left < 0.0);
            }
        };
        for side in bands.between(reach(two, 1), work)? {
            around(&mut winds[0], side, two[0]);
            around(&mut winds[1], side, two[1]);
        }
        Some(winds.map(|winds| match rule {
            FillRule::NonZero => winds != 0,
            FillRule::EvenOdd => winds & 1 != 0,
        }))
    };
    // The pieces with the inside on one side only are its edge.
    let mut edge: Vec<(usize, usize)> = Vec::new();
    for on in &mut met {
        on.order_by(|a, b| a.0.total_cmp(&b.0));
        for pair in on.windows(2) {
            let (a, b) = (pair[0].1, pair[1].1);
            if a == b {
                continue;
            }
            let [x, y] = unit(sub(points[b], points[a]));
            let (middle, left) = (times(add(points[a], points[b]), 0.5), times([-y, x], beside));
            match inside([add(middle, left), sub(middle, left)])? {
                [true, false] => edge.push((a, b)),
                [false, true] => edge.push((b, a)),
                _ => {}
            }
        }
    }
    edge.sort_unstable();
    edge.dedup();

    let mut from: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    // How many more pieces leave a point than come to it.
    let mut leave = vec![0isize; points.len()];
    for (a, b) in edge {
        from[a].push(b);
        leave[a] += 1;
        leave[b] -= 1;
    }
    // Where lines run almost together, such as at the joins of a wide one along a curve, `beside` can be past a sliver
    // between them, and a piece of the edge be missed. What's left ends there, and goes on at the nearest start.
    let open = |way: isize| -> Vec<usize> {
        let of = |k: usize| std::iter::repeat_n(k, (leave[k] * way).max(0) as usize);
        (0..points.len()).flat_map(of).collect()
    };
    let (ends, mut starts) = (open(-1), open(1));
    work.spend(ends.len().saturating_mul(starts.len()))?;
    for end in ends {
        let far = |&k: &usize| length(sub(points[k], points[end]));
        let near = (0..starts.len()).min_by(|&a, &b| far(&starts[a]).total_cmp(&far(&starts[b])));
        if let Some(k) = near.filter(|&k| far(&starts[k]) < 100.0 * beside) {
            from[end].push(starts.swap_remove(k));
        }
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
                work.spend(from[at].len())?;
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
    Some(made)
}

/// The lines moved in by `by`. In a tight corner, or beside a side shorter than that, a moved line would fold over
/// itself or cross another, and a front filled along it be torn: there it moves less, down to not at all.
fn moved_in(lines: &[Vec<P>], by: f64, work: &mut Work) -> Option<Vec<Vec<P>>> {
    let sides: Vec<[P; 2]> = sides_of(lines).collect();
    let high: Vec<[f64; 2]> = sides.iter().map(|&s| reach(s, 1)).collect();
    let bands = Bands::new(&high, work)?;
    // No corner is further than this from what's across from it.
    let whole = |axis: usize| {
        let each = |[low, high]: [f64; 2], p: &P| [low.min(p[axis]), high.max(p[axis])];
        let [low, high] = lines.iter().flatten().fold([f64::MAX, f64::MIN], each);
        high - low
    };
    let size = whole(0) + whole(1);
    let mut far: Vec<Vec<f64>> = Vec::with_capacity(lines.len());
    for line in lines {
        let of = (0..line.len()).map(|i| room(&sides, &bands, size, line, i, by, work));
        far.push(of.collect::<Option<_>>()?);
    }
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
        let new: Vec<[P; 2]> = sides_of(&moved).collect();
        let high: Vec<[f64; 2]> = new.iter().map(|&s| reach(s, 1)).collect();
        let bands = Bands::new(&high, work)?;
        let mut tight = vec![false; sides.len()];
        for (k, (&[a, b], &[c, d])) in sides.iter().zip(&new).enumerate() {
            tight[k] |= dot(sub(b, a), sub(d, c)) < 0.0;
            let wide = reach([c, d], 0);
            for m in bands.between(high[k], work)?.filter(|&m| m > k) {
                let [e, f] = new[m];
                if meet(wide, reach([e, f], 0), 0.0) && across(c, d, e, f) {
                    (tight[k], tight[m]) = (true, true);
                }
            }
        }
        if !tight.contains(&true) {
            return Some(moved);
        }
        // Not moved at all, no line crosses another.
        if round == 40 {
            return Some(lines.to_vec());
        }
        let mut tight = tight.into_iter();
        for far in &mut far {
            let n = far.len();
            let own = tight.by_ref().take(n).enumerate().filter(|t| t.1);
            let mut corners: Vec<usize> = own.flat_map(|(i, _)| [i, (i + 1) % n]).collect();
            corners.sort_unstable();
            corners.dedup();
            for i in corners {
                far[i] = if round < 6 { far[i] / 2.0 } else { 0.0 };
            }
        }
    }
    unreachable!()
}

/// How far corner `i` of a line can move in, up to `by`: not quite halfway to what's across from it. Nothing in the
/// outline is further away than `size`.
fn room(sides: &[[P; 2]], bands: &Bands, size: f64, line: &[P], i: usize, by: f64, work: &mut Work) -> Option<f64> {
    let from = line[i];
    let into = times(
        unit(add(out_of(line, (i + line.len() - 1) % line.len()), out_of(line, i))),
        -1.0,
    );
    let mut room = by.min(size);
    let furthest = add(from, times(into, (room / 0.45).min(size) * 1.001));
    for side in bands.between(reach([from, furthest], 1), work)? {
        let [a, b] = sides[side];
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
    Some(room)
}

/// Triangles that fill the lines, none of which cross, with the inside to the left of each: three corners each,
/// counterclockwise, counted through all the lines.
fn fill(lines: &[Vec<P>], work: &mut Work) -> Option<Vec<[u32; 3]>> {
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
    outer.order_by(|a, b| a.0.total_cmp(&b.0));
    let mut inside: Vec<Vec<Vec<usize>>> = vec![Vec::new(); outer.len()];
    if !holes.is_empty() {
        // The sides of the outer lines, each with its line's number.
        let next = |ring: &Vec<usize>| {
            ring.iter()
                .copied()
                .cycle()
                .skip(1)
                .take(ring.len())
                .collect::<Vec<_>>()
        };
        let sides: Vec<([P; 2], usize)> = outer
            .iter()
            .enumerate()
            .flat_map(|(o, (_, ring))| ring.iter().zip(next(ring)).map(move |(&a, b)| ([a, b], o)))
            .map(|(side, o)| (side.map(|k| points[k]), o))
            .collect();
        let high: Vec<[f64; 2]> = sides.iter().map(|s| reach(s.0, 1)).collect();
        let bands = Bands::new(&high, work)?;
        let mut odd = vec![false; outer.len()];
        let mut crossed: Vec<usize> = Vec::new();
        for hole in holes {
            work.spend(outer.len())?;
            // How many of its corners are in each: those that a line from the corner to one side crosses an odd number of
            // times.
            let mut within = vec![0usize; outer.len()];
            for &k in &hole {
                let p = points[k];
                for &side in bands.at(p[1], work)? {
                    let ([a, b], o) = sides[side as usize];
                    if (a[1] <= p[1]) != (b[1] <= p[1]) && (side_of(a, b, p) > 0.0) == (b[1] > a[1]) {
                        odd[o] = !odd[o];
                        crossed.push(o);
                    }
                }
                for o in crossed.drain(..) {
                    within[o] += usize::from(std::mem::take(&mut odd[o]));
                }
            }
            if let Some(k) = within.iter().position(|&n| n * 2 > hole.len()) {
                inside[k].push(hole);
            }
        }
    }
    let mut made = Vec::new();
    for ((_, mut ring), holes) in outer.into_iter().zip(inside) {
        // The rightmost first: nothing but the outer line is to its right.
        let right = |ring: &[usize]| ring.iter().map(|&k| points[k][0]).fold(f64::MIN, f64::max);
        let mut holes: Vec<_> = holes.into_iter().map(|h| (right(&h), h)).collect();
        holes.order_by(|a, b| b.0.total_cmp(&a.0));
        let holes: Vec<Vec<usize>> = holes.into_iter().map(|h| h.1).collect();
        for (i, hole) in holes.iter().enumerate() {
            join(&points, &mut ring, hole, &holes[i + 1..], work)?;
        }
        clip(&points, &ring, &mut made, work)?;
    }
    Some(made)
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
fn join(points: &[P], ring: &mut Vec<usize>, hole: &[usize], others: &[Vec<usize>], work: &mut Work) -> Option<()> {
    let start = (0..hole.len()).max_by(|&a, &b| points[hole[a]][0].total_cmp(&points[hole[b]][0]))?;
    let from = points[hole[start]];
    let n = ring.len();
    // About what sorting them costs.
    work.spend(n * 8)?;
    let mut near: Vec<(f64, usize)> = (0..n).map(|i| (length(sub(points[ring[i]], from)), i)).collect();
    near.order_by(|a, b| a.0.total_cmp(&b.0));
    let crosses = |line: &[usize], to: P| {
        let next = line.iter().cycle().skip(1);
        line.iter()
            .zip(next)
            .any(|(&a, &b)| across(from, to, points[a], points[b]))
    };
    let looks = n + hole.len() + others.iter().map(Vec::len).sum::<usize>();
    let mut at = near[0].1;
    for &(_, i) in &near {
        work.spend(1)?;
        let corner = [(i + n - 1) % n, i, (i + 1) % n].map(|k| points[ring[k]]);
        if !in_corner(corner, from) {
            continue;
        }
        work.spend(looks)?;
        let to = corner[1];
        if !crosses(ring, to) && !crosses(hole, to) && !others.iter().any(|o| crosses(o, to)) {
            at = i;
            break;
        }
    }
    let cut = hole[start..].iter().chain(&hole[..=start]).copied();
    let cut: Vec<usize> = cut.chain([ring[at]]).collect();
    ring.splice(at + 1..at + 1, cut);
    Some(())
}

/// A line whose corners are cut off one by one.
struct Ring<'a> {
    points: &'a [P],
    ring: &'a [usize],
    /// The places before and after each in what's left.
    around: Vec<[usize; 2]>,
    gone: Vec<bool>,
    bands: Bands,
    /// The corners that can go, the roundest last. One counts only with its newest number.
    free: BinaryHeap<(u64, Reverse<usize>, u32)>,
    number: Vec<u32>,
    /// The corners whose triangle holds each: they're looked at again once it's gone.
    held: Vec<Vec<(usize, u32)>>,
}

impl Ring<'_> {
    fn corner(&self, i: usize) -> [P; 3] {
        let [before, after] = self.around[i];
        [before, i, after].map(|k| self.points[self.ring[k]])
    }

    /// Finds out whether corner `i` can go, which is when none of the others is in its triangle.
    fn look(&mut self, i: usize, work: &mut Work) -> Option<()> {
        self.number[i] += 1;
        let [a, b, c] = self.corner(i);
        let twice = side_of(a, b, c);
        if twice <= 0.0 {
            return Some(());
        }
        let wide = reach([a, b, c], 0);
        let holds = |&k: &usize| {
            let p = self.points[self.ring[k]];
            !self.gone[k]
                && (wide[0]..=wide[1]).contains(&p[0])
                && p != a
                && p != b
                && p != c
                && side_of(a, b, p) >= 0.0
                && side_of(b, c, p) >= 0.0
                && side_of(c, a, p) >= 0.0
        };
        let held = self.bands.between(reach([a, b, c], 1), work)?.find(holds);
        if let Some(k) = held {
            self.held[k].push((i, self.number[i]));
        } else {
            let sides = [sub(b, a), sub(c, b), sub(a, c)].map(|s| dot(s, s));
            // More than 0, where a number's bits are in the order of its size.
            let round = twice / sides.into_iter().fold(0.0, f64::max);
            self.free.push((round.to_bits(), Reverse(i), self.number[i]));
        }
        Some(())
    }

    /// The corner to cut next: the roundest that can go. Thin ones would leave thinner ones. When only flat corners are
    /// left, or lines that touch, the flattest goes, with no area to miss.
    fn next(&mut self, work: &mut Work) -> Option<usize> {
        while let Some((_, Reverse(i), number)) = self.free.pop() {
            if !self.gone[i] && self.number[i] == number {
                return Some(i);
            }
        }
        work.spend(self.ring.len())?;
        let flat = |&i: &usize| {
            let [a, b, c] = self.corner(i);
            side_of(a, b, c).abs()
        };
        let left = (0..self.ring.len()).filter(|&i| !self.gone[i]);
        left.min_by(|a, b| flat(a).total_cmp(&flat(b)))
    }
}

/// Cuts a line's corners off, one triangle at a time, until none is left.
fn clip(points: &[P], ring: &[usize], made: &mut Vec<[u32; 3]>, work: &mut Work) -> Option<()> {
    let n = ring.len();
    let high: Vec<[f64; 2]> = ring.iter().map(|&k| [points[k][1]; 2]).collect();
    let mut left = Ring {
        points,
        ring,
        around: (0..n).map(|i| [(i + n - 1) % n, (i + 1) % n]).collect(),
        gone: vec![false; n],
        bands: Bands::new(&high, work)?,
        free: BinaryHeap::with_capacity(n),
        number: vec![0; n],
        held: vec![Vec::new(); n],
    };
    if n > 3 {
        for i in 0..n {
            left.look(i, work)?;
        }
    }
    for _ in 3..n {
        let i = left.next(work)?;
        let [before, after] = left.around[i];
        made.push([before, i, after].map(|k| ring[k] as u32));
        left.gone[i] = true;
        left.around[before][1] = after;
        left.around[after][0] = before;
        left.look(before, work)?;
        left.look(after, work)?;
        for (held, number) in std::mem::take(&mut left.held[i]) {
            if !left.gone[held] && left.number[held] == number {
                left.look(held, work)?;
            }
        }
    }
    if let Some(i) = left.gone.iter().position(|gone| !gone).filter(|_| n > 2) {
        let [before, after] = left.around[i];
        made.push([i, after, before].map(|k| ring[k] as u32));
    }
    Some(())
}

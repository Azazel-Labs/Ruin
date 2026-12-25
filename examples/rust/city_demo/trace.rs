//! Lines on the ground: thinned out, kept to where something holds, traced where something changes, cut and crossed.

use std::collections::{HashMap, HashSet};

use super::land::{P, dist, lerp, to_segment};

pub fn between(a: P, b: P, t: f32) -> P {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}

pub fn long(line: &[P]) -> f32 {
    line.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// `line` with points no more than `gap` apart.
pub fn dense(line: &[P], gap: f32) -> Vec<P> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let n = (dist(w[0], w[1]) / gap).ceil().max(1.0) as usize;
        out.extend((0..n).map(|k| between(w[0], w[1], k as f32 / n as f32)));
    }
    out.extend(line.last());
    out
}

/// `points` without those that hardly bend it: within `room` of the line without them.
pub fn simplify(points: &[P], room: f32) -> Vec<P> {
    fn go(points: &[P], room: f32, out: &mut Vec<P>) {
        let n = points.len();
        let far = (1..n.saturating_sub(1))
            .map(|i| (to_segment(points[i], points[0], points[n - 1]).0, i))
            .fold((0.0, 0), |m, d| if d.0 > m.0 { d } else { m });
        if far.0 > room {
            go(&points[..=far.1], room, out);
            go(&points[far.1..], room, out);
        } else {
            out.push(points[0]);
        }
    }
    let mut out = Vec::new();
    if points.len() > 1 {
        go(points, room, &mut out);
    }
    out.extend(points.last());
    out
}

/// The stretches of `line` where `ok` holds, each ended where it stops holding; gaps no longer than `bridge` are
/// crossed.
pub fn stretches(line: &[P], bridge: f32, ok: impl Fn(P) -> bool) -> Vec<Vec<P>> {
    let line = dense(line, 1.2);
    let on: Vec<bool> = line.iter().map(|&p| ok(p)).collect();
    // Where it changes between two of the points.
    let edge = |i: usize, j: usize| {
        let (mut a, mut b) = (line[i], line[j]);
        for _ in 0..8 {
            let m = between(a, b, 0.5);
            if ok(m) { a = m } else { b = m }
        }
        a
    };
    let mut out: Vec<Vec<P>> = Vec::new();
    let mut i = 0;
    while i < line.len() {
        if !on[i] {
            i += 1;
            continue;
        }
        let from = i;
        // The last point it holds at before a gap too long to cross.
        let mut to = i;
        while i < line.len() && (on[i] || long(&line[to..=i]) <= bridge) {
            if on[i] {
                to = i;
            }
            i += 1;
        }
        let mut run = Vec::new();
        if from > 0 {
            run.push(edge(from, from - 1));
        }
        run.extend(&line[from..=to]);
        if to + 1 < line.len() {
            run.push(edge(to, to + 1));
        }
        if long(&run) > 4.0 {
            out.push(run);
        }
        i = to + 1;
    }
    out
}

/// The lines along which `f` is 0 in the box from `lo` to `hi`, traced on squares `cell` across.
pub fn contours(lo: P, hi: P, cell: f32, f: impl Fn(P) -> f32) -> Vec<Vec<P>> {
    let (w, h) = (((hi[0] - lo[0]) / cell) as i32, ((hi[1] - lo[1]) / cell) as i32);
    let at = |i: i32, j: i32| [lo[0] + i as f32 * cell, lo[1] + j as f32 * cell];
    let v: Vec<f32> = (0..=h)
        .flat_map(|j| (0..=w).map(move |i| (i, j)))
        .map(|(i, j)| f(at(i, j)))
        .collect();
    let v = |i: i32, j: i32| v[(j * (w + 1) + i) as usize];
    // Each crossing is on a side of the grid: across from (i, j), or down from it.
    type Side = (i32, i32, bool);
    let mut next: HashMap<Side, Vec<Side>> = HashMap::new();
    for (j, i) in (0..h).flat_map(|j| (0..w).map(move |i| (j, i))) {
        let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| v(i, j) > 0.0);
        let sides = [(i, j, true), (i + 1, j, false), (i, j + 1, true), (i, j, false)];
        let on: Vec<Side> = (0..4).filter(|&k| c[k] != c[(k + 1) % 4]).map(|k| sides[k]).collect();
        for pair in on.chunks_exact(2) {
            next.entry(pair[0]).or_default().push(pair[1]);
            next.entry(pair[1]).or_default().push(pair[0]);
        }
    }
    // The ends of open lines first, then what's left: closed ones.
    let mut starts: Vec<Side> = next.keys().copied().collect();
    starts.sort_unstable_by_key(|s| (next[s].len(), *s));
    let point = |(i, j, across): Side| {
        let (i1, j1) = if across { (i + 1, j) } else { (i, j + 1) };
        let (ka, kb) = (v(i, j), v(i1, j1));
        between(at(i, j), at(i1, j1), ka / (ka - kb))
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for start in starts {
        if !seen.insert(start) {
            continue;
        }
        let mut line = vec![point(start)];
        let mut s = start;
        while let Some(&n) = next[&s].iter().find(|n| !seen.contains(*n)) {
            seen.insert(n);
            line.push(point(n));
            s = n;
        }
        if next[&s].contains(&start) && line.len() > 3 {
            line.push(line[0]);
        }
        out.push(line);
    }
    out
}

/// Cuts convex `poly` to where `keep` is at least 0: a line's side, given as how far past it a point is.
pub fn cut(poly: &[P], keep: impl Fn(P) -> f32) -> Vec<P> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ka, kb) = (keep(a), keep(b));
        if ka >= 0.0 {
            out.push(a);
        }
        if (ka >= 0.0) != (kb >= 0.0) {
            out.push(between(a, b, ka / (ka - kb)));
        }
    }
    out
}

/// Where `ab` and `cd` cross, as how far along `ab`.
pub fn crossing(a: P, b: P, c: P, d: P) -> Option<f32> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let k = r[0] * s[1] - r[1] * s[0];
    if k.abs() < 1e-6 {
        return None;
    }
    let q = [c[0] - a[0], c[1] - a[1]];
    let t = (q[0] * s[1] - q[1] * s[0]) / k;
    let u = (q[0] * r[1] - q[1] * r[0]) / k;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some(t)
}

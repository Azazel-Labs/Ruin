//! Shapes as outlines of cubic segments, and the shape modifiers that remake them: round corners, offset paths,
//! pucker and bloat, and zig-zags. Each works as ThorVG 1.1.4's does (the suite's reference), on the shape in its
//! own coordinates, in the order the modifiers come after it.

use super::*;

/// A cubic segment from where the one before ends. A line has its control points at its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cub {
    pub(crate) c1: Point,
    pub(crate) c2: Point,
    pub(crate) p: Point,
    /// Drawn as a line: only a modifier's first shape tells lines from curves that happen to be straight.
    pub(crate) line: bool,
}

/// One closed or open run of segments: `segs[from..to]` of its outline, from `start`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Contour {
    pub(crate) start: Point,
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) closed: bool,
}

/// A path as contours of cubic segments, kept to fill again.
#[derive(Clone, Debug, Default)]
pub(crate) struct Outline {
    pub(crate) contours: Vec<Contour>,
    pub(crate) segs: Vec<Cub>,
}

pub(crate) fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

pub(crate) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

pub(crate) fn lerp(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

pub(crate) fn len(a: Point) -> f32 {
    a[0].hypot(a[1])
}

/// Whether two points are the same, to within float noise.
pub(crate) fn same(a: Point, b: Point) -> bool {
    (a[0] - b[0]).abs() <= 1e-6 && (a[1] - b[1]).abs() <= 1e-6
}

impl Outline {
    pub(crate) fn clear(&mut self) {
        self.contours.clear();
        self.segs.clear();
    }

    /// Where the outline is now: the end of its last segment, or its last contour's start.
    pub(crate) fn last(&self) -> Point {
        match self.contours.last() {
            Some(c) if c.to > c.from => self.segs[c.to - 1].p,
            Some(c) => c.start,
            None => [0.0; 2],
        }
    }

    pub(crate) fn move_to(&mut self, p: Point) {
        let n = self.segs.len();
        self.contours.push(Contour {
            start: p,
            from: n,
            to: n,
            closed: false,
        });
    }

    pub(crate) fn push(&mut self, c1: Point, c2: Point, p: Point) {
        self.push_seg(Cub { c1, c2, p, line: false });
    }

    /// A straight segment, as a cubic.
    pub(crate) fn line_to(&mut self, p: Point) {
        let from = self.last();
        self.push(from, p, p);
    }

    pub(crate) fn push_seg(&mut self, s: Cub) {
        if self.contours.is_empty() {
            self.move_to([0.0; 2]);
        }
        self.segs.push(s);
        let n = self.segs.len();
        if let Some(c) = self.contours.last_mut() {
            c.to = n;
        }
    }

    pub(crate) fn close(&mut self) {
        if let Some(c) = self.contours.last_mut() {
            c.closed = true;
        }
    }

    /// Reads `path`. Lines stay lines unless `curves`, when they're straight cubics, as a Lottie path's are.
    pub(crate) fn read(&mut self, path: &Path, curves: bool) {
        self.clear();
        let mut at = [0.0; 2];
        for s in path.segs() {
            match *s {
                Seg::Move(p) => {
                    self.move_to(p);
                    at = p;
                }
                Seg::Line(p) => {
                    self.push_seg(Cub {
                        c1: at,
                        c2: p,
                        p,
                        line: !curves,
                    });
                    at = p;
                }
                Seg::Quad(c, p) => {
                    self.push(lerp(at, c, 2.0 / 3.0), lerp(p, c, 2.0 / 3.0), p);
                    at = p;
                }
                Seg::Cubic(c1, c2, p) => {
                    self.push(c1, c2, p);
                    at = p;
                }
                Seg::Close => {
                    self.close();
                    if let Some(c) = self.contours.last() {
                        at = c.start;
                    }
                }
            }
        }
    }

    pub(crate) fn write(&self, b: &mut PathBuilder) {
        for c in &self.contours {
            b.move_to(c.start);
            let mut at = c.start;
            for s in &self.segs[c.from..c.to] {
                if s.line || (same(s.c1, at) && same(s.c2, s.p)) {
                    b.line_to(s.p);
                } else {
                    b.cubic_to(s.c1, s.c2, s.p);
                }
                at = s.p;
            }
            if c.closed {
                b.close();
            }
        }
    }
}

/// How far round corners reach along each side of a corner.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Reach {
    /// Up to this radius, or half the side.
    Radius(f32),
    /// This fraction of each side (a star's or polygon's corners, which ThorVG rounds a little less).
    Fraction(f32),
}

/// Rounds `a`'s sharp corners into `b`: where a vertex has no tangents and a segment follows, it's cut back
/// along both sides and joined by a curve through the corner's control points.
pub(crate) fn round(a: &Outline, b: &mut Outline, reach: Reach) {
    b.clear();
    // How far along a side of length `l` its corner is cut back, over the side.
    let cut = |l: f32| match reach {
        _ if l <= 0.0 => 0.0,
        Reach::Radius(r) => (l * 0.5).min(r) / l,
        Reach::Fraction(t) => 2.0 * t,
    };
    for c in &a.contours {
        let segs = &a.segs[c.from..c.to];
        b.move_to(c.start);
        let first = b.segs.len();
        // Where the last corner rounded ended, which the next segment leaves from without a tangent.
        let mut rounded: Option<Point> = None;
        let mut prev = c.start;
        for (j, s) in segs.iter().enumerate() {
            let curr = s.p;
            let straight = same(s.c1, prev) && same(s.c2, curr);
            let next = segs.get(j + 1);
            // A corner cut back from `prev` and toward `toward`, joined through its control points.
            let corner = |b: &mut Outline, toward: Point, line: bool| {
                let from = lerp(curr, prev, cut(len(sub(prev, curr))));
                let to = lerp(curr, toward, cut(len(sub(toward, curr))));
                if line {
                    b.line_to(from);
                } else {
                    b.push(rounded.unwrap_or(s.c1), from, from);
                }
                b.push(lerp(from, curr, 0.5), lerp(to, curr, 0.5), to);
                to
            };
            let to = match next {
                Some(n) if straight && same(n.c1, curr) => Some(corner(b, n.p, true)),
                None if straight && c.closed => {
                    let toward = segs.first().map_or(c.start, |s| s.c2);
                    let to = corner(b, toward, true);
                    // The contour now starts where its last corner ends.
                    let k = b.contours.len() - 1;
                    let start = b.contours[k].start;
                    if let Some(s) = b.segs.get_mut(first)
                        && same(s.c1, start)
                    {
                        s.c1 = to;
                    }
                    b.contours[k].start = to;
                    Some(to)
                }
                Some(n) if !straight && same(s.c2, curr) && same(n.c1, curr) => Some(corner(b, n.p, false)),
                _ => None,
            };
            if to.is_none() {
                b.push(rounded.unwrap_or(s.c1), s.c2, s.p);
            }
            rounded = to;
            prev = curr;
        }
        if c.closed {
            b.close();
        }
    }
}

/// Puckers (`amount` below 0) or bloats (above) `a` into `b`: its vertices move toward the center of its points,
/// by `amount` percent of the way, and its control points as far the other way, so its sides bow out or in.
pub(crate) fn pucker(a: &Outline, b: &mut Outline, amount: f32) {
    b.clear();
    // The center: the mean of each segment's points (a line's two ends, a curve's four), the closing side too.
    let (mut sum, mut count) = ([0.0f32; 2], 0.0f32);
    let mut add = |p: Point| {
        sum = [sum[0] + p[0], sum[1] + p[1]];
        count += 1.0;
    };
    for c in &a.contours {
        let mut at = c.start;
        for s in &a.segs[c.from..c.to] {
            add(at);
            if !s.line {
                add(s.c1);
                add(s.c2);
            }
            add(s.p);
            at = s.p;
        }
        if c.closed && !same(at, c.start) {
            add(at);
            add(c.start);
        }
    }
    let center = if count > 0.0 {
        [sum[0] / count, sum[1] / count]
    } else {
        [0.0; 2]
    };
    let t = amount / 100.0;
    let toward = |p: Point| lerp(p, center, t);
    let away = |p: Point| lerp(p, center, -t);
    for c in &a.contours {
        b.move_to(toward(c.start));
        let mut at = c.start;
        for s in &a.segs[c.from..c.to] {
            let (c1, c2) = if s.line { (at, s.p) } else { (s.c1, s.c2) };
            b.push(away(c1), away(c2), toward(s.p));
            at = s.p;
        }
        if c.closed {
            if !same(at, c.start) {
                b.push(away(at), away(c.start), toward(c.start));
            }
            b.close();
        }
    }
}

/// A zig-zag ridge: where it peaks, and its in and out control points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ridge {
    v: Point,
    i: Point,
    o: Point,
}

/// Zig-zags `a` into `b`: `ridges` ridges along each segment, between ridges at the vertices, `amp` out to
/// either side in turn; sharp, or smooth (`smooth`), curving through each.
pub(crate) fn zigzag(a: &Outline, b: &mut Outline, amp: f32, ridges: u32, smooth: bool, w: &mut Vec<Ridge>) {
    b.clear();
    let freq = ridges as f32;
    // A ridge at `at`, out to the left of `dir` (by `sign`), with tangents `back` and `on` long along it.
    let ridge = |at: Point, dir: Point, sign: f32, back: f32, on: f32| {
        let l = len(dir);
        if l < f32::EPSILON {
            return Ridge { v: at, i: at, o: at };
        }
        let unit = [dir[0] / l, dir[1] / l];
        let v = [at[0] - unit[1] * sign * amp, at[1] + unit[0] * sign * amp];
        Ridge {
            v,
            i: sub(v, [unit[0] * back, unit[1] * back]),
            o: [v[0] + unit[0] * on, v[1] + unit[1] * on],
        }
    };
    for c in &a.contours {
        // The contour's vertices and the control points on either side of them, absolute.
        let segs = &a.segs[c.from..c.to];
        let n0 = segs.len() + 1;
        let vert = |k: usize| if k == 0 { c.start } else { segs[k - 1].p };
        let into = |k: usize| {
            if k == 0 {
                c.start
            } else if segs[k - 1].line {
                segs[k - 1].p
            } else {
                segs[k - 1].c2
            }
        };
        let out_of = |k: usize| match segs.get(k) {
            Some(s) if !s.line => s.c1,
            _ => vert(k),
        };
        // A closed contour back where it started counts that vertex once, coming in as the last did.
        let dup = c.closed && n0 > 1 && same(vert(n0 - 1), c.start);
        let n = if dup { n0 - 1 } else { n0 };
        let into = |k: usize| if dup && k == 0 { into(n0 - 1) } else { into(k) };
        if n < 2 {
            continue;
        }
        let sides = if c.closed { n } else { n - 1 };
        w.clear();
        let corner = |k: usize, sign: f32, w: &mut Vec<Ridge>| {
            let k = k % n;
            let (prev, next) = ((k + n - 1) % n, (k + 1) % n);
            let (back, on) = if smooth {
                (
                    len(sub(vert(prev), vert(k))) / ((freq + 1.0) * 2.0),
                    len(sub(vert(next), vert(k))) / ((freq + 1.0) * 2.0),
                )
            } else {
                (0.0, 0.0)
            };
            w.push(ridge(vert(k), sub(vert(next), vert(prev)), sign, back, on));
        };
        let mut sign = 1.0;
        corner(0, sign, w);
        for k in 0..sides {
            sign = -sign;
            if ridges > 0 {
                let (p0, p1, p2, p3) = (vert(k), out_of(k), into((k + 1) % n), vert((k + 1) % n));
                let reach = if smooth {
                    len(sub(p3, p0)) / ((freq + 1.0) * 2.0)
                } else {
                    0.0
                };
                for r in 0..ridges {
                    let t = (r + 1) as f32 / (freq + 1.0);
                    w.push(ridge(
                        cubic_at(p0, p1, p2, p3, t),
                        cubic_tangent(p0, p1, p2, p3, t),
                        sign,
                        reach,
                        reach,
                    ));
                    sign = -sign;
                }
            }
            corner(k + 1, sign, w);
        }
        b.move_to(w[0].v);
        for k in 1..w.len() {
            b.push(w[k - 1].o, w[k].i, w[k].v);
        }
        if c.closed {
            b.close();
        }
    }
}

pub(crate) fn cubic_at(p0: Point, p1: Point, p2: Point, p3: Point, t: f32) -> Point {
    let a = lerp(lerp(p0, p1, t), lerp(p1, p2, t), t);
    let b = lerp(lerp(p1, p2, t), lerp(p2, p3, t), t);
    lerp(a, b, t)
}

pub(crate) fn cubic_tangent(p0: Point, p1: Point, p2: Point, p3: Point, t: f32) -> Point {
    let u = 1.0 - t;
    let (a, b, c, d) = (-u * u, 1.0 - 4.0 * t + 3.0 * t * t, 2.0 * t - 3.0 * t * t, t * t);
    let k = |i: usize| 3.0 * (a * p0[i] + b * p1[i] + c * p2[i] + d * p3[i]);
    [k(0), k(1)]
}

/// A side of an offset outline: a segment's or control leg's ends, moved out along its normal.
#[derive(Clone, Copy, Debug, Default)]
struct Side {
    a: Point,
    b: Point,
}

/// The unit normal of the way from `a` to `b` (to its left, as drawn), or nothing when they're the same.
fn normal(a: Point, b: Point) -> Point {
    let d = sub(b, a);
    let l = len(d);
    if l <= 1e-6 { [0.0; 2] } else { [-d[1] / l, d[0] / l] }
}

fn shift(a: Point, b: Point, by: f32) -> Side {
    let n = normal(a, b);
    let n = [n[0] * by, n[1] * by];
    Side {
        a: [a[0] + n[0], a[1] + n[1]],
        b: [b[0] + n[0], b[1] + n[1]],
    }
}

/// Where the lines through two sides cross, and whether that's within both: none when they're parallel.
fn cross(s: &Side, t: &Side) -> Option<(Point, bool)> {
    if same(s.b, t.a) {
        return Some((s.b, true));
    }
    const EPS: f32 = 1e-3;
    let (d1, d2) = (sub(s.b, s.a), sub(t.b, t.a));
    let denom = d1[0] * d2[1] - d1[1] * d2[0];
    if denom.abs() < EPS {
        return None;
    }
    let w = sub(t.a, s.a);
    let u = (w[0] * d2[1] - w[1] * d2[0]) / denom;
    let v = (w[0] * d1[1] - w[1] * d1[0]) / denom;
    let inside = (-EPS..=1.0 + EPS).contains(&u) && (-EPS..=1.0 + EPS).contains(&v);
    Some((lerp(s.a, s.b, u), inside))
}

/// Where an offset is in its outline.
#[derive(Default)]
struct OffsetState {
    side: Side,
    first: Side,
    /// Whether the next point starts a contour.
    moving: bool,
    /// The last segment, when its end is to move to where the next piece's sides cross.
    pending: Option<usize>,
}

/// Offsets `a` into `b` by `by` (outward, as a shape's points run, when positive): each side moved out along
/// its normal, lines joined where they meet (`join`, up to `miter` for a miter) and curves cut into pieces flat
/// enough to move as their control legs. As ThorVG offsets paths.
pub(crate) fn offset(a: &Outline, b: &mut Outline, by: f32, join: LineJoin, miter: f32) {
    b.clear();
    if a.contours.is_empty() {
        return;
    }
    // Which way the points run, over all of them, as one polygon: so the offset goes out whichever way that is.
    let mut points = a.contours.iter().flat_map(|c| {
        let segs = a.segs[c.from..c.to].iter();
        std::iter::once(c.start).chain(segs.flat_map(|s| {
            let n = if s.line { 1 } else { 3 };
            [s.c1, s.c2, s.p].into_iter().skip(3 - n)
        }))
    });
    let Some(first) = points.next() else { return };
    let (mut area, mut at) = (0.0f32, first);
    for p in points.chain(std::iter::once(first)) {
        area += at[0] * p[1] - at[1] * p[0];
        at = p;
    }
    let by = if area < 0.0 { by } else { -by };
    let threshold = 1.0 / by.abs() + 1.0;
    let mut st = OffsetState::default();
    let corner = |b: &mut Outline, s: &Side, next: &Side, closing: bool| match cross(s, next) {
        Some((x, true)) => {
            if closing && let Some(c) = b.contours.last_mut() {
                let (start, from, to) = (c.start, c.from, c.to);
                c.start = x;
                if to > from && same(b.segs[from].c1, start) {
                    b.segs[from].c1 = x;
                }
            }
            b.line_to(x);
        }
        Some((x, false)) => {
            b.line_to(s.b);
            match join {
                LineJoin::Round => b.push(lerp(s.b, x, 0.5), lerp(next.a, x, 0.5), next.a),
                LineJoin::Miter => {
                    let (n1, n2) = (normal(s.a, s.b), normal(next.a, next.b));
                    let m = add(n1, n2);
                    let l = len(m);
                    if l > 0.0 && 1.0 <= miter * ((m[0] * n1[0] + m[1] * n1[1]) / l).abs() {
                        b.line_to(x);
                    }
                    b.line_to(next.a);
                }
                LineJoin::Bevel => b.line_to(next.a),
            }
        }
        None => b.line_to(s.b),
    };
    for c in &a.contours {
        let segs = &a.segs[c.from..c.to];
        st.moving = true;
        let mut prev = c.start;
        let mut started = false;
        for (j, s) in segs.iter().enumerate() {
            let straight = s.line || (same(s.c1, prev) && same(s.c2, s.p));
            if !straight {
                offset_curve(b, [prev, s.c1, s.c2, s.p], &mut st, by, threshold);
                started = true;
                prev = s.p;
                continue;
            }
            let q = s.p;
            if same(prev, q) {
                prev = q;
                continue;
            }
            if j == 0 || !segs[j - 1].line {
                st.side = shift(prev, q, by);
            }
            if st.moving {
                b.move_to(st.side.a);
                st.first = st.side;
                st.moving = false;
            }
            started = true;
            let next = segs.get(j + 1);
            let last = next.is_none() && !c.closed;
            let curve = next.is_some_and(|n| !n.line && !same(q, n.c1) && !same(n.c2, n.p));
            if last || curve {
                b.line_to(st.side.b);
                prev = q;
                continue;
            }
            let next_side = match next {
                Some(n) if n.line => shift(q, n.p, by),
                Some(n) => shift(n.c1, n.c2, by),
                None if !same(q, c.start) => shift(q, c.start, by),
                None => st.first,
            };
            corner(b, &st.side, &next_side, next.is_none());
            st.side = next_side;
            prev = q;
        }
        if c.closed && started {
            if !same(prev, c.start) {
                corner(b, &st.side, &st.first, true);
            }
            b.close();
        }
    }
}

/// Offsets one cubic segment onto `b`, in pieces flat enough (their control legs no longer than `threshold`
/// times their length) to move as their legs: each piece's controls where its moved legs cross.
fn offset_curve(b: &mut Outline, [p0, p1, p2, p3]: [Point; 4], st: &mut OffsetState, by: f32, threshold: f32) {
    let mut stack = vec![[p0, p1, p2, p3]];
    let mut x = [0.0; 2];
    while let Some(&[s, c1, c2, e]) = stack.last() {
        let legs = len(sub(c1, s)) + len(sub(c2, c1)) + len(sub(e, c2));
        if legs > threshold * cubic_length(s, c1, c2, e) && legs > 1.0 {
            // Split in half: the first half on top, done first.
            let (ab, bc, cd) = (lerp(s, c1, 0.5), lerp(c1, c2, 0.5), lerp(c2, e, 0.5));
            let (abc, bcd) = (lerp(ab, bc, 0.5), lerp(bc, cd, 0.5));
            let mid = lerp(abc, bcd, 0.5);
            let k = stack.len() - 1;
            stack[k] = [mid, bcd, cd, e];
            stack.push([s, ab, abc, mid]);
            continue;
        }
        stack.pop();
        let flat_in = same(s, c1);
        let side1 = if flat_in { st.side } else { shift(s, c1, by) };
        let side2 = shift(c1, c2, by);
        // The last piece ended on a point: it moves to where this one's first side crosses the last side.
        if let Some(k) = st.pending
            && k + 1 == b.segs.len()
            && !st.moving
        {
            let from = if flat_in { side2 } else { side1 };
            x = cross(&from, &st.side).map_or(st.side.b, |(p, _)| p);
            b.segs[k].c2 = x;
            b.segs[k].p = x;
        }
        let flat_out = same(c2, e);
        let side3 = if flat_out { side2 } else { shift(c2, e, by) };
        st.side = side3;
        if st.moving {
            b.move_to(side1.a);
            st.first = side1;
            st.moving = false;
        }
        let ctrl1 = if flat_in {
            b.last()
        } else {
            if let Some((p, _)) = cross(&side1, &side2) {
                x = p;
            }
            x
        };
        if flat_out {
            x = side3.b;
            st.pending = Some(b.segs.len());
        } else if let Some((p, _)) = cross(&side2, &side3) {
            x = p;
        }
        b.push(ctrl1, x, side3.b);
    }
}

/// A cubic's length, along 16 chords.
fn cubic_length(p0: Point, p1: Point, p2: Point, p3: Point) -> f32 {
    let mut at = p0;
    (1..=16)
        .map(|k| {
            let p = cubic_at(p0, p1, p2, p3, k as f32 / 16.0);
            let l = len(sub(p, at));
            at = p;
            l
        })
        .sum()
}

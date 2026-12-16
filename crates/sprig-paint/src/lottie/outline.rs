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

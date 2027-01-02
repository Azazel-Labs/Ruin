//! Strokes covered from their pieces: the union of each line's and curve's body (round where it meets the next,
//! cut flat across for a bevel or a miter past its limit), each miter join's wedge, and caps at the ends of open
//! subpaths, which cut the round ends of the pieces near them too. Where a stroke crosses itself it's covered once, so a translucent stroke doesn't darken there. A
//! stroke thinner than a pixel is covered as a band across it (paths.wgsl `stroke_coverage`).

use super::*;

const CAP_BUTT: u32 = 0;
const CAP_ROUND: u32 = 1;
const CAP_SQUARE: u32 = 2;
const JOIN_MITER: u32 = 0;
const JOIN_ROUND: u32 = 1;

/// A stroke's pieces. Each subpath's points are stored as a fill's are; a closed one's with the point before its
/// end first and the one after its start last, so every piece finds the tangents its joins are cut by next to it.
pub(super) fn layout(path: &Path, s: &vector::Stroke, unit: f32) -> Option<Layout> {
    let hw = s.width / 2.0;
    debug_assert!(s.dash.is_none(), "dashes are cut first");
    if !(hw > 0.0 && hw.is_finite()) {
        return Some(Layout {
            mode: MODE_STROKE,
            stroke: [0.0; 2],
            points: Vec::new(),
            pieces: Vec::new(),
            contours: Vec::new(),
        });
    }
    let mode = stroke_mode(s.cap, s.join);
    let cap = (mode >> CAP_SHIFT) & 3;
    let join = (mode >> JOIN_SHIFT) & 3;
    let limit = s.miter_limit.max(1.0);
    // How far past its points a piece's body reaches.
    let reach = hw
        * if cap == CAP_SQUARE {
            std::f32::consts::SQRT_2
        } else {
            1.0
        };
    let grow = |r: [f32; 4], by: f32| [r[0] - by, r[1] - by, r[2] + by, r[3] + by];
    let mut points: Vec<Point> = Vec::new();
    let mut pieces = Vec::new();
    for c in contours(path, CUBIC_TOLERANCE_PX * unit, false) {
        if c.quads.is_empty() {
            // A dot, capped round or square; a butt cap draws nothing.
            if cap != CAP_BUTT {
                let at = HEADER + points.len();
                let p = c.points[0];
                points.push(p);
                pieces.push(Piece {
                    entry: at as u32 * ENTRY + ENTRY_DOT,
                    reach: grow([p[0], p[1], p[0], p[1]], reach),
                    dir: 0,
                });
            }
            continue;
        }
        let n = c.points.len();
        if c.closed {
            points.push(c.points[n - 2]);
        }
        let first = HEADER + points.len();
        points.extend_from_slice(&c.points);
        if c.closed {
            points.push(c.points[1]);
        }
        let mut at = first;
        let last = c.quads.len() - 1;
        let near = match cap == CAP_BUTT && !c.closed {
            true => near_ends(&c, hw),
            false => [0, last],
        };
        for (k, &quad) in c.quads.iter().enumerate() {
            let a = points[at - HEADER];
            let (ctrl, b) = match quad {
                true => (points[at + 1 - HEADER], points[at + 2 - HEADER]),
                false => (a, points[at + 1 - HEADER]),
            };
            let mut entry = at as u32 * ENTRY + u32::from(quad) * ENTRY_QUAD;
            if !c.closed && k == 0 {
                entry += ENTRY_START_CAP;
            }
            if !c.closed && k == last {
                entry += ENTRY_END_CAP;
            }
            if !c.closed && ((k > 0 && k <= near[0]) || (k < last && k >= near[1])) {
                entry = near_end(
                    &mut points,
                    first,
                    c.points.len(),
                    at,
                    quad,
                    [k <= near[0], k >= near[1]],
                );
            }
            let box_ = [
                a[0].min(b[0]).min(ctrl[0]),
                a[1].min(b[1]).min(ctrl[1]),
                a[0].max(b[0]).max(ctrl[0]),
                a[1].max(b[1]).max(ctrl[1]),
            ];
            pieces.push(Piece {
                entry,
                reach: grow(box_, reach),
                dir: 0,
            });
            let end = at + if quad { 2 } else { 1 };
            // A miter join after it, at its end: every one of a closed subpath's, between an open one's pieces.
            if join == JOIN_MITER && (c.closed || k < last) {
                let prev = points[end - 1 - HEADER];
                let next = points[end + 1 - HEADER];
                if let Some(q) = miter(prev, b, next, hw, limit) {
                    let mut r = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
                    for p in q {
                        r = [r[0].min(p[0]), r[1].min(p[1]), r[2].max(p[0]), r[3].max(p[1])];
                    }
                    pieces.push(Piece {
                        entry: end as u32 * ENTRY + ENTRY_MITER,
                        reach: r,
                        dir: 0,
                    });
                }
            }
            at = end;
        }
    }
    Some(Layout {
        mode,
        stroke: [hw, limit],
        points,
        pieces,
        contours: Vec::new(),
    })
}

/// The last piece of an open subpath that starts less than `hw` from its start, with every piece before it, and the
/// first that ends so near its end, with every one after it.
fn near_ends(c: &Contour, hw: f32) -> [usize; 2] {
    let last = c.quads.len() - 1;
    let (start, end) = (c.points[0], c.last());
    let is_near = |p: Point, q: Point| dot2(sub2(p, q), sub2(p, q)) < hw * hw;
    let step = |k: usize| 1 + usize::from(c.quads[k]);
    let (mut before, mut at) = (0, 0);
    while before < last && is_near(c.points[at + step(before)], start) {
        at += step(before);
        before += 1;
    }
    let (mut after, mut at) = (last, c.points.len() - 1);
    while after > 0 && is_near(c.points[at - step(after)], end) {
        at -= step(after);
        after -= 1;
    }
    [before, after]
}

/// The entry of a piece near a flat end ([`ENTRY_NEAR_END`]), its points copied from those at `at`, of the subpath
/// whose `n` points start at `first`: near its start, its end or both.
fn near_end(points: &mut Vec<Point>, first: usize, n: usize, at: usize, quad: bool, near: [bool; 2]) -> u32 {
    let (first, at) = (first - HEADER, at - HEADER);
    let (last, end) = (first + n - 1, at + 1 + usize::from(quad));
    points.push(points[at.saturating_sub(1).max(first)]);
    let copy = HEADER + points.len();
    points.extend_from_within(at..=end);
    points.push(points[(end + 1).min(last)]);
    points.extend([points[first], points[first + usize::from(near[0])]]);
    points.extend([points[last], points[last - usize::from(near[1])]]);
    copy as u32 * ENTRY + ENTRY_NEAR_END + u32::from(quad) * ENTRY_QUAD
}

#[inline]
fn perp(u: Point) -> Point {
    [-u[1], u[0]]
}

#[inline]
fn cross(a: Point, b: Point) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// `v` of length 1, or `None` for one of no length.
#[inline]
fn unit(v: Point) -> Option<Point> {
    let l = dot2(v, v).sqrt();
    (l > 0.0).then(|| [v[0] / l, v[1] / l])
}

/// The outer normals of a join where a piece going `d0` meets one going `d1` (`None` where they go straight on),
/// and the outer bisector of them.
fn join_normals(d0: Point, d1: Point) -> Option<(Point, Point, Option<Point>)> {
    let turn = cross(d0, d1);
    if turn.abs() < 1e-6 && dot2(d0, d1) > 0.0 {
        return None;
    }
    let s = if turn > 0.0 { -1.0 } else { 1.0 };
    let (n0, n1) = (perp(d0), perp(d1));
    let (n0, n1) = ([n0[0] * s, n0[1] * s], [n1[0] * s, n1[1] * s]);
    Some((n0, n1, unit([n0[0] + n1[0], n0[1] + n1[1]])))
}

/// How far along the bisector `m` a miter reaches past the join, over the half width, if it's within `limit`.
fn miter_reach(m: Point, n1: Point, limit: f32) -> Option<f32> {
    let den = dot2(m, n1);
    (den > 1e-4 && 1.0 / den <= limit).then(|| 1.0 / den)
}

/// The wedge a miter join at `v` adds, between pieces from `prev` and to `next` (its corner at `v`, the stroke's
/// outer corners and the tip), if it's within `limit` (paths.wgsl `miter_piece`).
fn miter(prev: Point, v: Point, next: Point, hw: f32, limit: f32) -> Option<[Point; 4]> {
    let d0 = unit(sub2(v, prev))?;
    let d1 = unit(sub2(next, v))?;
    let (n0, n1, m) = join_normals(d0, d1)?;
    let m = m?;
    let k = miter_reach(m, n1, limit)? * hw;
    let at = |n: Point, k: f32| [v[0] + n[0] * k, v[1] + n[1] * k];
    Some([v, at(n0, hw), at(m, k), at(n1, hw)])
}

/// The flat cut across a join at `v` (pieces going `d0` then `d1`): how far `p` is past it, and its outward
/// normal. None for a round join, one going straight on, or a miter within its limit (paths.wgsl `join_cut`).
fn join_cut(p: Point, v: Point, d0: Point, d1: Point, hw: f32, join: u32, limit: f32) -> Option<(f32, Point)> {
    if join == JOIN_ROUND {
        return None;
    }
    let (n0, n1, m) = join_normals(d0, d1)?;
    let w = sub2(p, v);
    let Some(m) = m else {
        // Turned right back: cut square across the join.
        return Some((dot2(w, d0), d0));
    };
    if join == JOIN_MITER && miter_reach(m, n1, limit).is_some() {
        return None;
    }
    Some((dot2(w, m) - hw * dot2(n0, m), m))
}

/// A box's signed distance from sides `qx` and `qy` past it along the unit directions `ux` and `uy`, and its
/// direction there.
#[inline]
fn box_distance(qx: f32, qy: f32, ux: Point, uy: Point) -> (f32, Point) {
    let (ox, oy) = (qx.max(0.0), qy.max(0.0));
    let out = (ox * ox + oy * oy).sqrt();
    let d = out + qx.max(qy).min(0.0);
    let n = if qx > 0.0 && qy > 0.0 {
        [(ux[0] * ox + uy[0] * oy) / out, (ux[1] * ox + uy[1] * oy) / out]
    } else if qx > qy {
        ux
    } else {
        uy
    };
    (d, n)
}

/// The signed distance from `p` to the convex quadrilateral `q`, and its direction there.
fn convex_distance(p: Point, q: &[Point; 4]) -> (f32, Point) {
    let (mut best, mut near) = (f32::MAX, p);
    let (mut pos, mut neg) = (true, true);
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let t = line_closest(p, a, b);
        let c = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let v = sub2(p, c);
        let d = dot2(v, v);
        if d < best {
            (best, near) = (d, c);
        }
        let s = cross(sub2(b, a), sub2(p, a));
        pos &= s >= 0.0;
        neg &= s <= 0.0;
    }
    let d = best.sqrt();
    let v = sub2(p, near);
    let n = if d > 0.0 { [v[0] / d, v[1] / d] } else { [1.0, 0.0] };
    match pos || neg {
        true => (-d, [-n[0], -n[1]]),
        false => (d, n),
    }
}

/// The stroke's numbers, from its program's header.
struct Style {
    hw: f32,
    limit: f32,
    cap: u32,
    join: u32,
}

/// A piece's signed distance from `p` (local units, negative inside) and its direction there, with the distance
/// to its centerline (negative for none) and that direction: `None` when it's too far to matter.
struct Hit {
    d: f32,
    n: Point,
    c: f32,
    cn: Point,
}

/// A line's or a curve's body, from its entry `e` (paths.wgsl `stroke_segment`).
fn segment(prog: &[[f32; 2]], p: Point, e: u32, st: &Style, reach: f32) -> Option<Hit> {
    let at = (e / ENTRY) as usize;
    let quad = e & ENTRY_QUAD != 0;
    let a = prog[at];
    let (c, b, end) = match quad {
        true => (prog[at + 1], prog[at + 2], at + 2),
        false => (a, prog[at + 1], at + 1),
    };
    let lo = [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1])];
    let hi = [a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1])];
    let q = [
        (lo[0] - p[0]).max(p[0] - hi[0]).max(0.0),
        (lo[1] - p[1]).max(p[1] - hi[1]).max(0.0),
    ];
    let grown = reach
        + st.hw
            * if st.cap == CAP_SQUARE {
                std::f32::consts::SQRT_2
            } else {
                1.0
            };
    if dot2(q, q) >= grown * grown {
        return None;
    }
    let chord = unit(sub2(b, a)).unwrap_or([1.0, 0.0]);
    let (ta, tb) = match quad {
        true => (unit(sub2(c, a)).unwrap_or(chord), unit(sub2(b, c)).unwrap_or(chord)),
        false => (chord, chord),
    };
    let (t, on, tangent) = match quad {
        true => {
            let t = quad_closest(p, a, c, b);
            (t, quad_point(a, c, b, t), quad_deriv(a, c, b, t))
        }
        false => {
            let t = line_closest(p, a, b);
            let d = sub2(b, a);
            (t, [a[0] + d[0] * t, a[1] + d[1] * t], d)
        }
    };
    let v = sub2(p, on);
    let cd = dot2(v, v).sqrt();
    let cn = match cd > 0.0 {
        true => [v[0] / cd, v[1] / cd],
        false => perp(unit(tangent).unwrap_or(chord)),
    };
    let mut start_cap = e & ENTRY_START_CAP != 0;
    let mut end_cap = e & ENTRY_END_CAP != 0;
    let near_end = e % ENTRY >= ENTRY_NEAR_END;
    // The subpath's ends, each with the point next to it.
    let mut ends = [[0.0; 2]; 4];
    if near_end {
        ends = [prog[end + 2], prog[end + 3], prog[end + 4], prog[end + 5]];
        start_cap = ends[0] == a;
        end_cap = ends[2] == b;
    }
    let plane_a = start_cap && st.cap != CAP_ROUND;
    let plane_b = end_cap && st.cap != CAP_ROUND;
    let ext_a = if start_cap && st.cap == CAP_SQUARE { st.hw } else { 0.0 };
    let ext_b = if end_cap && st.cap == CAP_SQUARE { st.hw } else { 0.0 };
    let (wa, wb) = (sub2(p, a), sub2(p, b));
    let (xa, ya) = (dot2(wa, ta), cross(ta, wa));
    let (xb, yb) = (dot2(wb, tb), cross(tb, wb));
    let side = |u: Point, y: f32| {
        let n = perp(u);
        if y < 0.0 { [-n[0], -n[1]] } else { n }
    };
    let (mut d, mut n) = if t <= 0.0 && plane_a {
        box_distance(-xa - ext_a, ya.abs() - st.hw, [-ta[0], -ta[1]], side(ta, ya))
    } else if t >= 1.0 && plane_b {
        box_distance(xb - ext_b, yb.abs() - st.hw, tb, side(tb, yb))
    } else {
        (cd - st.hw, cn)
    };
    let mut cut = |k: f32, m: Point| {
        if k > d {
            (d, n) = (k, m);
        }
    };
    if plane_a && dot2(wa, wa) <= (st.hw + ext_a) * (st.hw + ext_a) {
        cut(-xa - ext_a, [-ta[0], -ta[1]]);
    }
    if plane_b && dot2(wb, wb) <= (st.hw + ext_b) * (st.hw + ext_b) {
        cut(xb - ext_b, tb);
    }
    // Its round ends, where it joins others, reach past its own end only as far as a flat end near them.
    if near_end
        && !start_cap
        && (t <= 0.0 || dot2(wa, wa) <= st.hw * st.hw)
        && let Some(m) = unit(sub2(ends[0], ends[1]))
    {
        let k = dot2(sub2(p, ends[0]), m);
        if k < -xa {
            cut(k, m);
        } else {
            cut(-xa, [-ta[0], -ta[1]]);
        }
    }
    if near_end
        && !end_cap
        && (t >= 1.0 || dot2(wb, wb) <= st.hw * st.hw)
        && let Some(m) = unit(sub2(ends[2], ends[3]))
    {
        let k = dot2(sub2(p, ends[2]), m);
        if k < xb {
            cut(k, m);
        } else {
            cut(xb, tb);
        }
    }
    if !start_cap
        && let Some(d0) = unit(sub2(a, prog[at - 1]))
        && let Some((k, m)) = join_cut(p, a, d0, ta, st.hw, st.join, st.limit)
    {
        cut(k, m);
    }
    if !end_cap
        && let Some(d1) = unit(sub2(prog[end + 1], b))
        && let Some((k, m)) = join_cut(p, b, tb, d1, st.hw, st.join, st.limit)
    {
        cut(k, m);
    }
    Some(Hit { d, n, c: cd, cn })
}

/// A miter join's wedge or a dot, from its entry `e` (paths.wgsl `stroke_point`).
fn point_piece(prog: &[[f32; 2]], p: Point, e: u32, st: &Style, reach: f32) -> Option<Hit> {
    let at = (e / ENTRY) as usize;
    let v = prog[at];
    let w = sub2(p, v);
    let cd = dot2(w, w).sqrt();
    let cn = if cd > 0.0 { [w[0] / cd, w[1] / cd] } else { [1.0, 0.0] };
    if e == at as u32 * ENTRY + ENTRY_DOT {
        if cd >= reach + st.hw * std::f32::consts::SQRT_2 {
            return None;
        }
        let (d, n) = match st.cap {
            CAP_ROUND => (cd - st.hw, cn),
            _ => box_distance(
                w[0].abs() - st.hw,
                w[1].abs() - st.hw,
                [if w[0] < 0.0 { -1.0 } else { 1.0 }, 0.0],
                [0.0, if w[1] < 0.0 { -1.0 } else { 1.0 }],
            ),
        };
        return Some(Hit { d, n, c: cd, cn });
    }
    let q = miter(prog[at - 1], v, prog[at + 1], st.hw, st.limit)?;
    let (d, n) = convex_distance(p, &q);
    (d < reach).then_some(Hit { d, n, c: -1.0, cn })
}

/// How much of the pixel framed by `f` a stroke's tile, with `count` entries read by `entry`, covers.
pub(super) fn coverage(prog: &[[f32; 2]], f: &Frame, count: usize, entry: impl Fn(usize) -> u32) -> f32 {
    let mode = prog[H_MODE][0] as u32;
    let st = Style {
        hw: prog[H_STROKE][0],
        limit: prog[H_STROKE][1],
        cap: (mode >> CAP_SHIFT) & 3,
        join: (mode >> JOIN_SHIFT) & 3,
    };
    let reach = CULL * f.smax;
    // The nearest piece's signed distance in device pixels, and the nearest centerline.
    let (mut best, mut best_n) = (CULL, [1.0, 0.0]);
    let mut line = Nearest::NONE;
    let mut line_hw = 0.0;
    for k in 0..count.min(MAX_TILE_ENTRIES) {
        let e = entry(k);
        let hit = match e % ENTRY == ENTRY_MITER || e % ENTRY == ENTRY_DOT {
            true => point_piece(prog, f.p, e, &st, reach),
            false => segment(prog, f.p, e, &st, reach),
        };
        let Some(h) = hit else { continue };
        let near = f.device(h.d.abs(), h.n);
        let d = if h.d < 0.0 { -near.d } else { near.d };
        if d < best {
            (best, best_n) = (d, near.n);
        }
        // Wholly inside one piece, the pixel is covered whatever the rest are, unless the stroke may be thin enough
        // for its centerline's band, which needs them all (never at half a pixel wide or more).
        if best <= -CULL && st.hw >= 0.5 * f.smax {
            break;
        }
        if h.c >= 0.0 {
            let c = f.device(h.c, h.cn);
            if c.d < line.d {
                line = c;
                line_hw = st.hw / c.w;
            }
        }
    }
    let cov = if best >= CULL {
        0.0
    } else if best <= -CULL {
        1.0
    } else {
        edge_coverage(best, best_n)
    };
    // Thinner than a pixel: the band across its nearest centerline.
    if line.d < CULL + line_hw && line_hw < 0.5 {
        let band = edge_coverage(line.d - line_hw, line.n) - edge_coverage(line.d + line_hw, line.n);
        return cov.min(band.max(0.0));
    }
    cov
}

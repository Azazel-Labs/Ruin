
// Paths covered exactly, per pixel, from their edges (`ruin::paint` edges.rs, which the CPU renderer covers them with,
// in this order of operations). A program in the stops buffer holds a path's lines and quadratic curves, binned into
// tiles: its header (H_*), its points, a stop for each tile (where its entries start; their count, the side its ray
// goes toward and its winding number ahead) and the entries, two to a stop. Integers are whole floats.

const H_MODE: u32 = 0u;
const H_GRID: u32 = 1u;
const H_ORIGIN: u32 = 2u;
const H_INV_TILE: u32 = 3u;
const H_MATRIX: u32 = 4u;
const H_STROKE: u32 = 7u;
const H_AT: u32 = 8u;
const MODE_EVEN_ODD: u32 = 1u;
const MODE_STROKE: u32 = 2u;
const PATH_CAP_SHIFT: u32 = 2u;
const PATH_JOIN_SHIFT: u32 = 4u;
const ENTRY: u32 = 16u;
const ENTRY_QUAD: u32 = 1u;
const ENTRY_WINDING: u32 = 2u;
const ENTRY_START_CAP: u32 = 2u;
const ENTRY_END_CAP: u32 = 4u;
const ENTRY_MITER: u32 = 8u;
const ENTRY_DOT: u32 = 9u;
const ENTRY_NEAR_END: u32 = 10u;
const TILE_LEFT: u32 = 1024u;
const TILE_BACKDROP: u32 = 2048u;
const BACKDROP_BIAS: i32 = 4096;
// The most entries a tile lists (edges.rs `MAX_TILE_ENTRIES`).
const MAX_TILE_ENTRIES: u32 = 64u;
// How near, in device pixels, an edge must be to change a pixel's coverage (edges.rs `CULL`).
const CULL: f32 = 0.75;
const PATH_CAP_ROUND: u32 = 1u;
const PATH_CAP_SQUARE: u32 = 2u;
const PATH_JOIN_MITER: u32 = 0u;
const PATH_JOIN_ROUND: u32 = 1u;
const SQRT_2: f32 = 1.4142135;
// The largest f32, written exactly: a decimal such as 3.40282347e38 is just over it, which browsers reject.
const F32_MAX: f32 = 0x1.fffffep+127f;

fn quad_point(a: vec2<f32>, c: vec2<f32>, b: vec2<f32>, t: f32) -> vec2<f32> {
    let u = 1.0 - t;
    let k0 = u * u;
    let k1 = 2.0 * u * t;
    let k2 = t * t;
    return vec2(a.x * k0 + c.x * k1 + b.x * k2, a.y * k0 + c.y * k1 + b.y * k2);
}

fn quad_deriv(a: vec2<f32>, c: vec2<f32>, b: vec2<f32>, t: f32) -> vec2<f32> {
    let u = 2.0 * (1.0 - t);
    let v = 2.0 * t;
    return vec2((c.x - a.x) * u + (b.x - c.x) * v, (c.y - a.y) * u + (b.y - c.y) * v);
}

fn path_dot(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.x + a.y * b.y;
}

fn cbrt_signed(x: f32) -> f32 {
    var s = 0.0;
    if x < 0.0 {
        s = -1.0;
    } else if x > 0.0 {
        s = 1.0;
    }
    return s * pow(abs(x), 1.0 / 3.0);
}

// Keeps candidate t if the curve's point there is nearer p than the best so far (best.x the squared distance, y t).
fn quad_candidate(p: vec2<f32>, a: vec2<f32>, c: vec2<f32>, b: vec2<f32>, t0: f32, best: vec2<f32>) -> vec2<f32> {
    let t = clamp(t0, 0.0, 1.0);
    let q = quad_point(a, c, b, t) - p;
    let dd = path_dot(q, q);
    return select(best, vec2(dd, t), dd < best.x);
}

// The parameter of the point on the quadratic curve a, c, b nearest p (curve.rs `quad_closest`).
fn quad_closest(p: vec2<f32>, a: vec2<f32>, c: vec2<f32>, b: vec2<f32>) -> f32 {
    let e = c - a;
    let f = vec2(a.x - 2.0 * c.x + b.x, a.y - 2.0 * c.y + b.y);
    let d = a - p;
    let ee = path_dot(e, e);
    let ff = path_dot(f, f);
    let ch = b - a;
    let size2 = max(ee, path_dot(ch, ch));
    var best = vec2(F32_MAX, 0.0);
    best = quad_candidate(p, a, c, b, 0.0, best);
    best = quad_candidate(p, a, c, b, 1.0, best);
    if ff <= 1e-4 * size2 {
        let ll = path_dot(ch, ch);
        var tl = 0.0;
        if ll > 0.0 {
            tl = clamp(path_dot(p - a, ch) / ll, 0.0, 1.0);
        }
        best = quad_candidate(p, a, c, b, tl, best);
    } else {
        let kk = 1.0 / ff;
        let kx = kk * path_dot(e, f);
        let ky = kk * (2.0 * ee + path_dot(d, f)) / 3.0;
        let kz = kk * path_dot(d, e);
        let pp = ky - kx * kx;
        let qq = kx * (2.0 * kx * kx - 3.0 * ky) + kz;
        let h = qq * qq + 4.0 * pp * pp * pp;
        if h >= 0.0 {
            let hs = sqrt(h);
            let sq = select(-hs, hs, qq >= 0.0);
            let u = cbrt_signed(-0.5 * (qq + sq));
            var v = 0.0;
            if u != 0.0 {
                v = -pp / u;
            }
            best = quad_candidate(p, a, c, b, u + v - kx, best);
        } else {
            let z = sqrt(-pp);
            let ang = acos(clamp(qq / (pp * z * 2.0), -1.0, 1.0)) / 3.0;
            let m = cos(ang);
            let k = sin(ang) * 1.7320508;
            best = quad_candidate(p, a, c, b, (m + m) * z - kx, best);
            best = quad_candidate(p, a, c, b, (-k - m) * z - kx, best);
            best = quad_candidate(p, a, c, b, (k - m) * z - kx, best);
        }
    }
    for (var i = 0; i < 2; i++) {
        let q = quad_point(a, c, b, best.y) - p;
        let dp = quad_deriv(a, c, b, best.y);
        let g = path_dot(q, dp);
        let gp = path_dot(dp, dp) + 2.0 * path_dot(q, f);
        if gp > 0.0 {
            let tn = clamp(best.y - g / gp, 0.0, 1.0);
            let qn = quad_point(a, c, b, tn) - p;
            let dn = path_dot(qn, qn);
            if dn <= best.x {
                best = vec2(dn, tn);
            }
        }
    }
    return best.y;
}

fn line_closest(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = b - a;
    let l = path_dot(d, d);
    if l > 0.0 {
        return clamp(path_dot(p - a, d) / l, 0.0, 1.0);
    }
    return 0.0;
}

// Where along a quadratic curve monotone in y (its ys a, c, b) it reaches height y (curve.rs `mono_root`).
fn mono_root(a: f32, c: f32, b: f32, y: f32) -> f32 {
    let qa = a - 2.0 * c + b;
    let qb = 2.0 * (c - a);
    let qc = a - y;
    var t = 0.0;
    if abs(qa) <= 1e-7 * (abs(qb) + abs(qc)) {
        if qb != 0.0 {
            t = -qc / qb;
        }
    } else {
        let s = sqrt(max(qb * qb - 4.0 * qa * qc, 0.0));
        let q = -0.5 * (qb + select(-s, s, qb >= 0.0));
        if q != 0.0 {
            let t1 = q / qa;
            let t2 = qc / q;
            let e1 = max(max(-t1, t1 - 1.0), 0.0);
            let e2 = max(max(-t2, t2 - 1.0), 0.0);
            t = select(t1, t2, e2 <= e1);
        }
    }
    return clamp(t, 0.0, 1.0);
}

// Where an edge monotone in y crosses the row through p (curve.rs `edge_crossing`): x its direction (1 down, -1 up,
// 0 for none), y 1 if it crosses strictly right of p.
fn edge_crossing(p: vec2<f32>, a: vec2<f32>, c: vec2<f32>, b: vec2<f32>, quad: bool) -> vec2<i32> {
    var dir = 0;
    if a.y <= p.y && b.y > p.y {
        dir = 1;
    } else if a.y > p.y && b.y <= p.y {
        dir = -1;
    } else {
        return vec2(0, 0);
    }
    var lo = min(a.x, b.x);
    var hi = max(a.x, b.x);
    if quad {
        lo = min(lo, c.x);
        hi = max(hi, c.x);
    }
    var right = false;
    if p.x >= hi {
        right = false;
    } else if p.x < lo {
        right = true;
    } else {
        var x = 0.0;
        if quad {
            let t = mono_root(a.y, c.y, b.y, p.y);
            let u = 1.0 - t;
            x = a.x * (u * u) + c.x * (2.0 * u * t) + b.x * (t * t);
        } else {
            x = a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
        }
        right = x > p.x;
    }
    return vec2(dir, select(0, 1, right));
}

// How an edge crossing as edge_crossing has it winds around its point, along a ray toward +x, or toward -x when left
// (curve.rs `winding`).
fn winding(crossing: vec2<i32>, left: bool) -> i32 {
    let right = crossing.y == 1;
    if !left && right {
        return crossing.x;
    }
    if left && !right {
        return -crossing.x;
    }
    return 0;
}

// The least and most local units a device pixel spans (curve.rs `jacobian_extents`).
fn jacobian_extents(j: vec4<f32>) -> vec2<f32> {
    let p = j.x * j.x + j.y * j.y;
    let q = j.z * j.z + j.w * j.w;
    let r = j.x * j.z + j.y * j.w;
    let mean = 0.5 * (p + q);
    let disc = sqrt(0.25 * (p - q) * (p - q) + r * r);
    return vec2(sqrt(max(mean - disc, 0.0)), sqrt(mean + disc));
}

// A pixel's frame in a program's path: its center, Jacobian and the Jacobian's extents.
struct PathFrame {
    p: vec2<f32>,
    j: vec4<f32>,
    smin: f32,
    smax: f32,
}

// An edge's distance in device pixels, its direction there and the local units a pixel spans along it
// (edges.rs `Nearest`).
struct Nearest {
    d: f32,
    n: vec2<f32>,
    w: f32,
}

fn no_nearest() -> Nearest {
    return Nearest(CULL, vec2(1.0, 0.0), 1.0);
}

// len local units along n, in device pixels (edges.rs `Frame::device`).
fn device_distance(f: PathFrame, len: f32, n: vec2<f32>) -> Nearest {
    let j = f.j;
    let g = vec2(j.x * n.x + j.y * n.y, j.z * n.x + j.w * n.y);
    let gl = sqrt(path_dot(g, g));
    if !(gl > 0.0) {
        return no_nearest();
    }
    let w = max(clamp(gl, f.smin, f.smax), 1e-20);
    return Nearest(len / w, g / gl, w);
}

fn path_entry(base: u32, entries: u32, i: u32) -> u32 {
    let s = stop_pair(base + entries + (i >> 1u));
    return u32(select(s.x, s.y, (i & 1u) == 1u));
}

// How much of the pixel centered at l (the command's coordinates, j its Jacobian there) the program at stop base
// covers (edges.rs `coverage`).
fn path_coverage(base: u32, l: vec2<f32>, j: vec4<f32>) -> f32 {
    let m0 = stop_pair(base + H_MATRIX);
    let m1 = stop_pair(base + H_MATRIX + 1u);
    let m2 = stop_pair(base + H_MATRIX + 2u);
    let p = vec2(m0.x * l.x + m1.x * l.y + m2.x, m0.y * l.x + m1.y * l.y + m2.y);
    let origin = stop_pair(base + H_ORIGIN);
    let inv = stop_pair(base + H_INV_TILE);
    let tx = floor((p.x - origin.x) * inv.x);
    let ty = floor((p.y - origin.y) * inv.y);
    let grid = stop_pair(base + H_GRID);
    if !(tx >= 0.0 && ty >= 0.0 && tx < grid.x && ty < grid.y) {
        return 0.0;
    }
    let at = stop_pair(base + H_AT);
    let tile = stop_pair(base + u32(at.x) + u32(ty * grid.x + tx));
    let entries = u32(at.y);
    let start = u32(tile.x);
    let word = u32(tile.y);
    let count = min(word % TILE_LEFT, MAX_TILE_ENTRIES);
    let mode = u32(stop_pair(base + H_MODE).x);
    if count == 0u {
        // A tile no edge reaches: a stroke covers none of it, a fill all of it or none, by its winding number
        // (what the rest makes of no entries, without the pixel's frame).
        if (mode & 3u) == MODE_STROKE {
            return 0.0;
        }
        let w0 = i32(word / TILE_BACKDROP) - BACKDROP_BIAS;
        if (mode & 3u) == MODE_EVEN_ODD {
            return select(0.0, 1.0, w0 % 2 != 0);
        }
        return select(0.0, 1.0, w0 != 0);
    }
    let jp = vec4(
        m0.x * j.x + m1.x * j.y,
        m0.y * j.x + m1.y * j.y,
        m0.x * j.z + m1.x * j.w,
        m0.y * j.z + m1.y * j.w,
    );
    let ext = jacobian_extents(jp);
    let f = PathFrame(p, jp, ext.x, ext.y);
    if (mode & 3u) == MODE_STROKE {
        return stroke_coverage(base, mode, f, start, count, entries);
    }
    let left = (word / TILE_LEFT) % 2u == 1u;
    var w = i32(word / TILE_BACKDROP) - BACKDROP_BIAS;
    var pos = no_nearest();
    var neg = no_nearest();
    let reach = CULL * f.smax;
    for (var k = 0u; k < MAX_TILE_ENTRIES; k++) {
        if k >= count {
            break;
        }
        let e = path_entry(base, entries, start + k);
        let pt = base + e / ENTRY;
        let quad = (e & ENTRY_QUAD) != 0u;
        let a = stop_pair(pt);
        var c = a;
        var b = stop_pair(pt + 1u);
        if quad {
            c = b;
            b = stop_pair(pt + 2u);
        }
        let crossing = edge_crossing(p, a, c, b, quad);
        w += winding(crossing, left);
        if (e & ENTRY_WINDING) != 0u {
            continue;
        }
        let lo = min(min(a, b), c);
        let hi = max(max(a, b), c);
        let q = max(max(lo - p, p - hi), vec2(0.0));
        if path_dot(q, q) >= reach * reach {
            continue;
        }
        var on = vec2(0.0);
        var tangent = vec2(0.0);
        if quad {
            let t = quad_closest(p, a, c, b);
            on = quad_point(a, c, b, t);
            tangent = quad_deriv(a, c, b, t);
        } else {
            let t = line_closest(p, a, b);
            let d = b - a;
            on = vec2(a.x + d.x * t, a.y + d.y * t);
            tangent = d;
        }
        let v = p - on;
        let len = sqrt(path_dot(v, v));
        var n = vec2(0.0);
        if len > 0.0 {
            n = v / len;
        } else {
            let tl = max(sqrt(path_dot(tangent, tangent)), 1e-30);
            n = vec2(-tangent.y / tl, tangent.x / tl);
        }
        let near = device_distance(f, len, n);
        // Whether the pixel's center is on its left: as the winding number has it, when it crosses the center's
        // row (edges.rs `coverage`).
        var on_left = tangent.x * v.y - tangent.y * v.x > 0.0;
        if crossing.x != 0 {
            on_left = (crossing.y == 1) == (crossing.x > 0);
        }
        if on_left {
            if near.d < pos.d {
                pos = near;
            }
        } else if near.d < neg.d {
            neg = near;
        }
    }
    var inside = w != 0;
    if (mode & 3u) == MODE_EVEN_ODD {
        inside = w % 2 != 0;
    }
    var near = no_nearest();
    if (mode & 3u) == MODE_EVEN_ODD || w == 0 {
        if neg.d < pos.d {
            near = neg;
        } else {
            near = pos;
        }
    } else if w == 1 {
        near = pos;
    } else if w == -1 {
        near = neg;
    }
    if near.d >= CULL {
        return select(0.0, 1.0, inside);
    }
    return edge_coverage(select(near.d, -near.d, inside), near.n);
}

fn path_perp(u: vec2<f32>) -> vec2<f32> {
    return vec2(-u.y, u.x);
}

fn path_cross(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.y - a.y * b.x;
}

// v of length 1, or fallback for one of no length.
fn path_unit(v: vec2<f32>, fallback: vec2<f32>) -> vec2<f32> {
    let l = sqrt(path_dot(v, v));
    return select(fallback, v / l, l > 0.0);
}

// A join's outer normals (n0, n1) and their bisector (m, with valid.y false where they cancel); valid.x false where
// the pieces go straight on (stroke.rs `join_normals`).
struct JoinNormals {
    n0: vec2<f32>,
    n1: vec2<f32>,
    m: vec2<f32>,
    valid: vec2<bool>,
}

fn join_normals(d0: vec2<f32>, d1: vec2<f32>) -> JoinNormals {
    var out: JoinNormals;
    let turn = path_cross(d0, d1);
    if abs(turn) < 1e-6 && path_dot(d0, d1) > 0.0 {
        out.valid = vec2(false, false);
        return out;
    }
    let s = select(1.0, -1.0, turn > 0.0);
    out.n0 = path_perp(d0) * s;
    out.n1 = path_perp(d1) * s;
    let ms = out.n0 + out.n1;
    let ml = sqrt(path_dot(ms, ms));
    out.m = select(vec2(0.0), ms / ml, ml > 0.0);
    out.valid = vec2(true, ml > 0.0);
    return out;
}

// One over the miter's reach along m, if it's within limit; 0 if not (stroke.rs `miter_reach`).
fn miter_reach(m: vec2<f32>, n1: vec2<f32>, limit: f32) -> f32 {
    let den = path_dot(m, n1);
    if den > 1e-4 && 1.0 / den <= limit {
        return 1.0 / den;
    }
    return 0.0;
}

// A signed distance and its direction.
struct Sd {
    d: f32,
    n: vec2<f32>,
}

// How far p is past the flat cut across a join at v, as Sd; d is -1e30 for no cut (stroke.rs `join_cut`).
fn join_cut(p: vec2<f32>, v: vec2<f32>, d0: vec2<f32>, d1: vec2<f32>, hw: f32, join: u32, limit: f32) -> Sd {
    let none = Sd(-1e30, vec2(1.0, 0.0));
    if join == PATH_JOIN_ROUND {
        return none;
    }
    let jn = join_normals(d0, d1);
    if !jn.valid.x {
        return none;
    }
    let w = p - v;
    if !jn.valid.y {
        return Sd(path_dot(w, d0), d0);
    }
    if join == PATH_JOIN_MITER && miter_reach(jn.m, jn.n1, limit) > 0.0 {
        return none;
    }
    return Sd(path_dot(w, jn.m) - hw * path_dot(jn.n0, jn.m), jn.m);
}

fn box_distance(qx: f32, qy: f32, ux: vec2<f32>, uy: vec2<f32>) -> Sd {
    let ox = max(qx, 0.0);
    let oy = max(qy, 0.0);
    let out = sqrt(ox * ox + oy * oy);
    let d = out + min(max(qx, qy), 0.0);
    var n = uy;
    if qx > 0.0 && qy > 0.0 {
        n = (ux * ox + uy * oy) / out;
    } else if qx > qy {
        n = ux;
    }
    return Sd(d, n);
}

// The signed distance from p to the convex quadrilateral q0..q3 (stroke.rs `convex_distance`).
fn convex_distance(p: vec2<f32>, q0: vec2<f32>, q1: vec2<f32>, q2: vec2<f32>, q3: vec2<f32>) -> Sd {
    var best = F32_MAX;
    var near = p;
    var pos = true;
    var neg = true;
    for (var i = 0u; i < 4u; i++) {
        var a = q0;
        var b = q1;
        if i == 1u {
            a = q1;
            b = q2;
        } else if i == 2u {
            a = q2;
            b = q3;
        } else if i == 3u {
            a = q3;
            b = q0;
        }
        let t = line_closest(p, a, b);
        let c = vec2(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        let v = p - c;
        let d = path_dot(v, v);
        if d < best {
            best = d;
            near = c;
        }
        let s = path_cross(b - a, p - a);
        pos = pos && s >= 0.0;
        neg = neg && s <= 0.0;
    }
    let d = sqrt(best);
    let v = p - near;
    let n = select(vec2(1.0, 0.0), v / d, d > 0.0);
    if pos || neg {
        return Sd(-d, -n);
    }
    return Sd(d, n);
}

// A stroke's piece's signed distance and direction, with its centerline's distance (negative for none) and direction.
struct Hit {
    sd: Sd,
    c: f32,
    cn: vec2<f32>,
    some: bool,
}

// A line's or a curve's body (stroke.rs `segment`).
fn stroke_segment(base: u32, p: vec2<f32>, e: u32, hw: f32, limit: f32, cap: u32, join: u32, reach: f32) -> Hit {
    var hit: Hit;
    hit.some = false;
    let at = base + e / ENTRY;
    let quad = (e & ENTRY_QUAD) != 0u;
    let a = stop_pair(at);
    var c = a;
    var b = stop_pair(at + 1u);
    var end = at + 1u;
    if quad {
        c = b;
        b = stop_pair(at + 2u);
        end = at + 2u;
    }
    let lo = min(min(a, b), c);
    let hi = max(max(a, b), c);
    let q = max(max(lo - p, p - hi), vec2(0.0));
    let grown = reach + hw * select(1.0, SQRT_2, cap == PATH_CAP_SQUARE);
    if path_dot(q, q) >= grown * grown {
        return hit;
    }
    let chord = path_unit(b - a, vec2(1.0, 0.0));
    var ta = chord;
    var tb = chord;
    var t = 0.0;
    var on = vec2(0.0);
    var tangent = vec2(0.0);
    if quad {
        ta = path_unit(c - a, chord);
        tb = path_unit(b - c, chord);
        t = quad_closest(p, a, c, b);
        on = quad_point(a, c, b, t);
        tangent = quad_deriv(a, c, b, t);
    } else {
        t = line_closest(p, a, b);
        let d = b - a;
        on = vec2(a.x + d.x * t, a.y + d.y * t);
        tangent = d;
    }
    let v = p - on;
    let cd = sqrt(path_dot(v, v));
    var cn = path_perp(path_unit(tangent, chord));
    if cd > 0.0 {
        cn = v / cd;
    }
    var start_cap = (e & ENTRY_START_CAP) != 0u;
    var end_cap = (e & ENTRY_END_CAP) != 0u;
    let near_end = (e % ENTRY) >= ENTRY_NEAR_END;
    // The subpath's ends, each with the point next to it.
    var ends = vec4(0.0);
    var next_to_ends = vec4(0.0);
    if near_end {
        ends = vec4(stop_pair(end + 2u), stop_pair(end + 4u));
        next_to_ends = vec4(stop_pair(end + 3u), stop_pair(end + 5u));
        start_cap = all(ends.xy == a);
        end_cap = all(ends.zw == b);
    }
    let plane_a = start_cap && cap != PATH_CAP_ROUND;
    let plane_b = end_cap && cap != PATH_CAP_ROUND;
    let ext_a = select(0.0, hw, start_cap && cap == PATH_CAP_SQUARE);
    let ext_b = select(0.0, hw, end_cap && cap == PATH_CAP_SQUARE);
    let wa = p - a;
    let wb = p - b;
    let xa = path_dot(wa, ta);
    let ya = path_cross(ta, wa);
    let xb = path_dot(wb, tb);
    let yb = path_cross(tb, wb);
    var sd = Sd(cd - hw, cn);
    if t <= 0.0 && plane_a {
        sd = box_distance(-xa - ext_a, abs(ya) - hw, -ta, select(path_perp(ta), -path_perp(ta), ya < 0.0));
    } else if t >= 1.0 && plane_b {
        sd = box_distance(xb - ext_b, abs(yb) - hw, tb, select(path_perp(tb), -path_perp(tb), yb < 0.0));
    }
    if plane_a && path_dot(wa, wa) <= (hw + ext_a) * (hw + ext_a) && -xa - ext_a > sd.d {
        sd = Sd(-xa - ext_a, -ta);
    }
    if plane_b && path_dot(wb, wb) <= (hw + ext_b) * (hw + ext_b) && xb - ext_b > sd.d {
        sd = Sd(xb - ext_b, tb);
    }
    // Its round ends, where it joins others, reach past its own end only as far as a flat end near them.
    if near_end && !start_cap && (t <= 0.0 || path_dot(wa, wa) <= hw * hw) {
        let m = ends.xy - next_to_ends.xy;
        if path_dot(m, m) > 0.0 {
            let u = path_unit(m, chord);
            var k = Sd(path_dot(p - ends.xy, u), u);
            if k.d >= -xa {
                k = Sd(-xa, -ta);
            }
            if k.d > sd.d {
                sd = k;
            }
        }
    }
    if near_end && !end_cap && (t >= 1.0 || path_dot(wb, wb) <= hw * hw) {
        let m = ends.zw - next_to_ends.zw;
        if path_dot(m, m) > 0.0 {
            let u = path_unit(m, chord);
            var k = Sd(path_dot(p - ends.zw, u), u);
            if k.d >= xb {
                k = Sd(xb, tb);
            }
            if k.d > sd.d {
                sd = k;
            }
        }
    }
    if !start_cap {
        let d0 = a - stop_pair(at - 1u);
        if path_dot(d0, d0) > 0.0 {
            let k = join_cut(p, a, path_unit(d0, chord), ta, hw, join, limit);
            if k.d > sd.d {
                sd = k;
            }
        }
    }
    if !end_cap {
        let d1 = stop_pair(end + 1u) - b;
        if path_dot(d1, d1) > 0.0 {
            let k = join_cut(p, b, tb, path_unit(d1, chord), hw, join, limit);
            if k.d > sd.d {
                sd = k;
            }
        }
    }
    hit.sd = sd;
    hit.c = cd;
    hit.cn = cn;
    hit.some = true;
    return hit;
}

// A miter join's wedge or a dot (stroke.rs `point_piece`).
fn stroke_point(base: u32, p: vec2<f32>, e: u32, hw: f32, limit: f32, cap: u32, reach: f32) -> Hit {
    var hit: Hit;
    hit.some = false;
    let at = base + e / ENTRY;
    let v = stop_pair(at);
    let w = p - v;
    let cd = sqrt(path_dot(w, w));
    let cn = select(vec2(1.0, 0.0), w / cd, cd > 0.0);
    if (e % ENTRY) == ENTRY_DOT {
        if cd >= reach + hw * SQRT_2 {
            return hit;
        }
        if cap == PATH_CAP_ROUND {
            hit.sd = Sd(cd - hw, cn);
        } else {
            hit.sd = box_distance(abs(w.x) - hw, abs(w.y) - hw, vec2(select(1.0, -1.0, w.x < 0.0), 0.0), vec2(0.0, select(1.0, -1.0, w.y < 0.0)));
        }
        hit.c = cd;
        hit.cn = cn;
        hit.some = true;
        return hit;
    }
    let prev = stop_pair(at - 1u);
    let next = stop_pair(at + 1u);
    let l0 = v - prev;
    let l1 = next - v;
    if !(path_dot(l0, l0) > 0.0) || !(path_dot(l1, l1) > 0.0) {
        return hit;
    }
    let jn = join_normals(path_unit(l0, vec2(1.0, 0.0)), path_unit(l1, vec2(1.0, 0.0)));
    if !jn.valid.x || !jn.valid.y {
        return hit;
    }
    let k = miter_reach(jn.m, jn.n1, limit);
    if k <= 0.0 {
        return hit;
    }
    let sd = convex_distance(p, v, v + jn.n0 * hw, v + jn.m * (k * hw), v + jn.n1 * hw);
    if !(sd.d < reach) {
        return hit;
    }
    hit.sd = sd;
    hit.c = -1.0;
    hit.cn = cn;
    hit.some = true;
    return hit;
}

// How much of the pixel centered at device point c a clip path's part covers, from its program at stop base in
// transform x's coordinates (exact.rs `exact_coverage`).
fn clip_path_coverage(base: u32, x: u32, c: vec2<f32>) -> f32 {
    var j = vec4(1.0, 0.0, 0.0, 1.0);
    if x != 0u {
        let f = xform(x);
        j = f.im;
        if f.t.w == PROJECTIVE {
            let fr = frame(f, c);
            j = select(vec4(0.0), fr.j, fr.w > 0.0);
        }
    }
    return path_coverage(base, local(x, c), j);
}

// How much of the pixel framed by f a stroke's tile covers (stroke.rs `coverage`).
fn stroke_coverage(base: u32, mode: u32, f: PathFrame, start: u32, count: u32, entries: u32) -> f32 {
    let s = stop_pair(base + H_STROKE);
    let hw = s.x;
    let limit = s.y;
    let cap = (mode >> PATH_CAP_SHIFT) & 3u;
    let join = (mode >> PATH_JOIN_SHIFT) & 3u;
    let reach = CULL * f.smax;
    var best = CULL;
    var best_n = vec2(1.0, 0.0);
    var line = no_nearest();
    var line_hw = 0.0;
    for (var k = 0u; k < MAX_TILE_ENTRIES; k++) {
        if k >= count {
            break;
        }
        let e = path_entry(base, entries, start + k);
        var hit: Hit;
        if (e % ENTRY) == ENTRY_MITER || (e % ENTRY) == ENTRY_DOT {
            hit = stroke_point(base, f.p, e, hw, limit, cap, reach);
        } else {
            hit = stroke_segment(base, f.p, e, hw, limit, cap, join, reach);
        }
        if !hit.some {
            continue;
        }
        let near = device_distance(f, abs(hit.sd.d), hit.sd.n);
        let d = select(near.d, -near.d, hit.sd.d < 0.0);
        if d < best {
            best = d;
            best_n = near.n;
        }
        // Wholly inside one piece, the pixel is covered whatever the rest are, unless the stroke may be thin
        // enough for its centerline's band, which needs them all (never at half a pixel wide or more).
        if best <= -CULL && hw >= 0.5 * f.smax {
            break;
        }
        if hit.c >= 0.0 {
            let c = device_distance(f, hit.c, hit.cn);
            if c.d < line.d {
                line = c;
                line_hw = hw / c.w;
            }
        }
    }
    var cov = 0.0;
    if best <= -CULL {
        cov = 1.0;
    } else if best < CULL {
        cov = edge_coverage(best, best_n);
    }
    if line.d < CULL + line_hw && line_hw < 0.5 {
        let band = edge_coverage(line.d - line_hw, line.n) - edge_coverage(line.d + line_hw, line.n);
        return min(cov, max(band, 0.0));
    }
    return cov;
}

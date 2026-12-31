//! Flat shapes on the CPU ([`crate::paint::view3d::flat`]): each vertex placed as `vs_flat` places it (the
//! render module's `view3d.wgsl`), then the triangles drawn over the solids, tested against their depth and
//! blended over, as `fs_flat` draws them. Translucent solids are lit at their vertices.

use super::super::Vec3;
use super::super::flat::{
    CAP_SHIFT, CLOSED, CULL_BACK, DASHED, EDGE, FACING, FILL, FlatVertex, HEAD, JOIN_FIRST, JOIN_SECOND, LINE, LIT,
    MATTE, MODE, OUTLINE, SECOND,
};
use super::super::piece::{add, cross, dot, scale, sub, unit, unpack};
use super::super::render3d::{Frame3d, SHINE, shone};

/// The dashes and gaps, in pixels, of a line that's behind a solid.
const BEHIND: [f32; 2] = [6.0, 5.0];

/// How much longer than a line's half width a miter may reach.
const MITER_LIMIT: f32 = 4.0;

/// A vertex placed: in the camera's coordinates, or for a line's or a head's corner already on the image.
#[derive(Clone, Copy)]
pub(super) struct Placed {
    /// The point in the camera's coordinates (a corner's depth in `q[2]`).
    q: Vec3,
    /// A corner on the image, in its pixels.
    img: Option<[f32; 2]>,
    /// The depth its tests take, where it isn't its own (a sphere's outline: the sphere's nearest point).
    depth: f32,
    /// Straight alpha; lit already for a lit point.
    color: [f32; 4],
    seg: [f32; 4],
    dash: [f32; 3],
    flags: u32,
    /// A lit point's normal and place in the scene, for leaving out back faces.
    normal: Vec3,
    world: Vec3,
}

/// A flat triangle on the image.
pub(super) struct FlatTri {
    /// Corners in sample coordinates, and the depth tested ([`Frame3d::nearness`], a hair nearer).
    pub(super) p: [[f32; 3]; 3],
    /// 1 / each corner's depth, for interpolating with perspective: 1 without.
    iw: [f32; 3],
    /// Colors premultiplied, each by its corner's `iw`.
    c: [[f32; 4]; 3],
    /// A line's: along its segment, its length and half width in image pixels, and its side; on the image.
    seg: [[f32; 4]; 3],
    /// A dashed line's: how far along (times `iw`), then the dash and the period.
    along: [f32; 3],
    dash: [f32; 2],
    /// Its color premultiplied, where its corners have one (most shapes'): none to work out at each pixel.
    one: Option<[f32; 4]>,
    flags: u32,
    /// Drawn where solids hide it rather than where they don't.
    hidden: bool,
    /// Whether some of it is deeper than an orthographic view sees.
    far: bool,
    pub(super) rows: [usize; 2],
}

fn f(v: &FlatVertex, i: usize) -> f32 {
    f32::from_bits(v[i])
}

fn v3(v: &FlatVertex, i: usize) -> Vec3 {
    [f(v, i), f(v, i + 1), f(v, i + 2)]
}

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    add(a, scale(sub(b, a), t))
}

fn left(d: [f32; 2]) -> [f32; 2] {
    [-d[1], d[0]]
}

fn place(a: Vec3, s: f32, u: Vec3, v: Vec3, c: Vec3) -> Vec3 {
    add(
        a,
        scale(add(add(scale(u, c[0]), scale(v, c[1])), scale(cross(u, v), c[2])), s),
    )
}

/// A length given as a value and a unit in image pixels at depth `z`.
fn pixels(fr: &Frame3d, value: f32, unit: f32, z: f32) -> f32 {
    if unit == 1.0 {
        value * fr.px
    } else if unit == 2.0 {
        value * fr.height
    } else {
        value * fr.px_per_unit(z)
    }
}

fn len2(d: [f32; 2]) -> f32 {
    d[0].hypot(d[1])
}

/// Vertex `v` placed through `fr`, as `vs_flat` (or with `hidden`, `vs_hidden`) places it; `None` for nothing.
pub(super) fn place_vertex(fr: &Frame3d, v: &FlatVertex, hidden: bool) -> Option<Placed> {
    let flags = v[36];
    let mode = flags & MODE;
    let mut color = unpack(v[37]);
    if hidden {
        let share = f(v, 27);
        if share <= 0.0 {
            return None;
        }
        color[3] *= share;
    }
    color[3] *= fr.place.opacity;
    // A shape whose lengths are its scene's own is stretched and turned with its model, point by point; one facing the
    // camera or measured in pixels keeps its size round where it's put.
    let own = v3(v, 0);
    let local = f(v, 7) == 0.0 && flags & FACING == 0 && mode != OUTLINE && mode != HEAD;
    let mut a = fr.place.put(own);
    let (mut u, mut vv) = (v3(v, 4), v3(v, 8));
    if flags & FACING != 0 {
        (u, vv) = (fr.right, fr.up);
    } else if !local && mode != HEAD {
        (u, vv) = (fr.place.spin(u), fr.place.spin(vv));
    }
    let mut s = fr.units(f(v, 3), f(v, 7), fr.view(a)[2]);
    if mode == OUTLINE && f(v, 7) == 0.0 {
        s *= fr.place.grown();
    }
    let at = |a: Vec3, s: f32, u: Vec3, vv: Vec3, c: Vec3| {
        if local {
            fr.place.put(place(own, s, u, vv, c))
        } else {
            place(a, s, u, vv, c)
        }
    };
    let mid = || fr.view(fr.place.put(v3(v, 28)))[2];
    let c = v3(v, 12);
    let near = fr.near;
    let mut out = Placed {
        q: [0.0; 3],
        img: None,
        depth: 0.0,
        color,
        seg: [0.0; 4],
        dash: [0.0; 3],
        flags,
        normal: [0.0; 3],
        world: [0.0; 3],
    };
    if mode == FILL || mode == LIT {
        let p = at(a, s, u, vv, c);
        out.q = fr.view(p);
        out.world = p;
        if mode == LIT {
            let n = unit(place([0.0; 3], 1.0, u, vv, v3(v, 16))).unwrap_or([0.0, 0.0, 1.0]);
            let n = if local { fr.place.spin(n) } else { n };
            let eye = unit(fr.toward_eye(p)).unwrap_or(fr.forward);
            out.normal = n;
            let shine = if flags & MATTE != 0 { 0.0 } else { SHINE };
            out.color = shone(color, n, v3(v, 20), eye, shine);
        }
        return Some(out);
    }
    if mode == HEAD {
        let qt = fr.view(a);
        if qt[2] < near {
            return None;
        }
        let mut qb = fr.view(add(a, scale(sub(fr.place.put(u), a), 1e-3)));
        if qb[2] < near {
            qb = qt;
        }
        let tip = fr.screen(qt);
        let back = fr.screen(qb);
        let d = [tip[0] - back[0], tip[1] - back[1]];
        let l = len2(d);
        let h = pixels(fr, f(v, 3), f(v, 7), mid());
        if !(l > 0.0 && h > 0.0) {
            return None;
        }
        let way = [d[0] / l, d[1] / l];
        let n = left(way);
        out.img = Some([
            tip[0] - way[0] * h * c[0] + n[0] * h * c[1],
            tip[1] - way[1] * h * c[0] + n[1] * h * c[1],
        ]);
        out.q = qt;
        out.depth = qt[2];
        return Some(out);
    }
    let mut depth_at = 0.0;
    if mode == OUTLINE {
        let to_eye = fr.toward_eye(a);
        let d2 = dot(to_eye, to_eye);
        let axis = scale(to_eye, 1.0 / d2.sqrt());
        depth_at = fr.view(a)[2] - s;
        // With no perspective it's the circle round the sphere's middle.
        if !fr.even() {
            if d2 <= s * s {
                return None;
            }
            a = add(a, scale(to_eye, s * s / d2));
            s = s * (d2 - s * s).sqrt() / d2.sqrt();
        }
        let x = sub(fr.right, scale(axis, dot(fr.right, axis)));
        let x = if dot(x, x) < 1e-12 {
            sub(fr.up, scale(axis, dot(fr.up, axis)))
        } else {
            x
        };
        u = unit(x)?;
        vv = cross(axis, u);
    }
    let p = at(a, s, u, vv, c);
    let o = at(a, s, u, vv, v3(v, 16));
    if flags & EDGE != 0 {
        let m = fr.toward_eye(scale(add(p, o), 0.5));
        let (n1, n2) = (fr.place.facing(v3(v, 20)), fr.place.facing(v3(v, 32)));
        let seen = (dot(n1, n1) > 0.0 && dot(n1, m) > 0.0) || (dot(n2, n2) > 0.0 && dot(n2, m) > 0.0);
        if !seen {
            return None;
        }
    }
    let (mut qp, mut qo) = (fr.view(p), fr.view(o));
    let lim = near * 1.0001;
    if qp[2] < lim && qo[2] < lim {
        return None;
    }
    let second = flags & SECOND != 0;
    let mut joined = flags & if second { JOIN_SECOND } else { JOIN_FIRST } != 0;
    let mut along = f(v, 19);
    let mut cut = false;
    if qp[2] < lim {
        let t = (lim - qp[2]) / (qo[2] - qp[2]);
        qp = mix(qp, qo, t);
        let d = sub(v3(v, 16), c);
        along += t * dot(d, d).sqrt() * if second { -1.0 } else { 1.0 };
        cut = true;
        joined = false;
    } else if qo[2] < lim {
        qo = mix(qo, qp, (lim - qo[2]) / (qp[2] - qo[2]));
    }
    let (sp, so) = (fr.screen(qp), fr.screen(qo));
    let zm = mid();
    let hw = pixels(fr, f(v, 11), f(v, 15), zm).max(f(v, 39) * fr.px) * 0.5;
    // Not a number fails this too.
    if hw.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let mut dir = [so[0] - sp[0], so[1] - sp[1]];
    let len = len2(dir);
    dir = if len > 1e-6 {
        [dir[0] / len, dir[1] / len]
    } else {
        [1.0, 0.0]
    };
    let way = if second { [-dir[0], -dir[1]] } else { dir };
    let side = f(v, 26);
    let n = left(way);
    let mut offset = [n[0] * side * hw, n[1] * side * hw];
    let mut ext = 0.0;
    let cap = (flags >> CAP_SHIFT) & 3;
    if joined {
        let qb = fr.view(at(a, s, u, vv, v3(v, 20)));
        ext = hw;
        if qb[2] >= lim {
            let sb = fr.screen(qb);
            let nb = if second {
                [sb[0] - sp[0], sb[1] - sp[1]]
            } else {
                [sp[0] - sb[0], sp[1] - sb[1]]
            };
            let lb = len2(nb);
            if lb > 1e-6 && flags & super::super::flat::BEVEL == 0 {
                let m = left([nb[0] / lb, nb[1] / lb]);
                let m = [n[0] + m[0], n[1] + m[1]];
                let ml = len2(m);
                if ml > 0.0 {
                    let m = [m[0] / ml, m[1] / ml];
                    let k = m[0] * n[0] + m[1] * n[1];
                    if k > 1.0 / MITER_LIMIT {
                        offset = [m[0] * side * hw / k, m[1] * side * hw / k];
                        ext = 0.0;
                    }
                }
            }
        }
    } else if cap != 0 && !cut {
        ext = hw;
    }
    let corner = [sp[0] + offset[0] - dir[0] * ext, sp[1] + offset[1] - dir[1] * ext];
    let first = if second { so } else { sp };
    out.seg = [
        (corner[0] - first[0]) * way[0] + (corner[1] - first[1]) * way[1],
        len,
        hw,
        side,
    ];
    out.img = Some(corner);
    out.q = qp;
    out.depth = if mode == OUTLINE && depth_at > near {
        depth_at
    } else {
        qp[2]
    };
    // One that shows whole behind solids is drawn there as it is in sight.
    if flags & DASHED != 0 || (hidden && f(v, 27) < 1.0) {
        let (mut on, off) = if flags & DASHED != 0 {
            (
                fr.units(f(v, 24), (v[38] & 3) as f32, zm),
                fr.units(f(v, 25), ((v[38] >> 2) & 3) as f32, zm),
            )
        } else {
            // What a line that isn't dashed is drawn with where it's behind a solid.
            BEHIND.map(|px| fr.units(px, 1.0, zm)).into()
        };
        let mut period = on + off;
        let mut at = along * s;
        if flags & CLOSED != 0 && period > 0.0 {
            let total = f(v, 23) * s;
            let fit = total / (total / period).round().max(1.0) / period;
            on *= fit;
            period *= fit;
        }
        let back = ext / fr.px_per_unit(qp[2]);
        at += if second { back } else { -back };
        out.dash = [at, on, period];
    }
    Some(out)
}

/// The corners of a fill's or lit triangle cut where it's behind the near plane: none, a triangle or two.
fn clip(t: [Placed; 3], near: f32) -> Vec<[Placed; 3]> {
    let inside = |p: &Placed| p.q[2] >= near;
    if t.iter().all(inside) {
        return vec![t];
    }
    let lerp = |a: &Placed, b: &Placed| {
        let k = (near - a.q[2]) / (b.q[2] - a.q[2]);
        let l = |x: f32, y: f32| x + (y - x) * k;
        Placed {
            q: mix(a.q, b.q, k),
            color: std::array::from_fn(|i| l(a.color[i], b.color[i])),
            normal: mix(a.normal, b.normal, k),
            world: mix(a.world, b.world, k),
            ..*a
        }
    };
    let mut poly = Vec::with_capacity(4);
    for i in 0..3 {
        let (a, b) = (&t[i], &t[(i + 1) % 3]);
        if inside(a) {
            poly.push(*a);
        }
        if inside(a) != inside(b) {
            poly.push(lerp(a, b));
        }
    }
    (1..poly.len().saturating_sub(1))
        .map(|k| [poly[0], poly[k], poly[k + 1]])
        .collect()
}

/// The triangles of `verts` and `index` (a chunk's) placed through `fr`, in sample coordinates `ss` samples a
/// pixel across and down, after those `out` holds.
pub(super) fn triangles(
    fr: &Frame3d,
    verts: &[FlatVertex],
    index: &[u32],
    hidden: bool,
    ss: (usize, usize),
    size: (usize, usize),
    out: &mut Vec<FlatTri>,
) {
    let placed: Vec<Option<Placed>> = verts.iter().map(|v| place_vertex(fr, v, hidden)).collect();
    for t in index.as_chunks::<3>().0 {
        let (Some(a), Some(b), Some(c)) = (placed[t[0] as usize], placed[t[1] as usize], placed[t[2] as usize]) else {
            continue;
        };
        let mode = a.flags & MODE;
        if mode == FILL || mode == LIT {
            if mode == LIT && a.flags & CULL_BACK != 0 {
                let n = add(add(a.normal, b.normal), c.normal);
                let m = scale(add(add(a.world, b.world), c.world), 1.0 / 3.0);
                if dot(n, fr.toward_eye(m)) < 0.0 {
                    continue;
                }
            }
            for t in clip([a, b, c], fr.near) {
                push(fr, t, hidden, ss, size, out);
            }
        } else {
            push(fr, [a, b, c], hidden, ss, size, out);
        }
    }
}

fn push(fr: &Frame3d, t: [Placed; 3], hidden: bool, ss: (usize, usize), size: (usize, usize), out: &mut Vec<FlatTri>) {
    let p = t.map(|v| {
        let img = v.img.unwrap_or_else(|| fr.screen(v.q));
        let depth = if v.img.is_some() { v.depth } else { v.q[2] };
        let near = fr.nudged(fr.nearness(depth), 1.0);
        [img[0] * ss.0 as f32, img[1] * ss.1 as f32, near]
    });
    if !p.iter().flatten().all(|v| v.is_finite()) || p.iter().all(|q| q[2] < 0.0) {
        return;
    }
    let y0 = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
    let y1 = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max);
    let bottom = size.1 as f32;
    if !(y1 >= 0.0 && y0 <= bottom) {
        return;
    }
    let rows = [
        (y0 - 0.5).max(0.0).ceil() as usize,
        ((y1 - 0.5).floor() + 1.0).clamp(0.0, bottom) as usize,
    ];
    if rows[0] >= rows[1] {
        return;
    }
    let iw = t.map(|v| 1.0 / fr.divisor(v.q[2]));
    let c = std::array::from_fn(|k| {
        let [r, g, b, a] = t[k].color;
        let w = iw[k];
        [r * a * w, g * a * w, b * a * w, a * w]
    });
    out.push(FlatTri {
        p,
        iw,
        c,
        seg: t.map(|v| v.seg),
        along: std::array::from_fn(|k| t[k].dash[0] * iw[k]),
        dash: [t[0].dash[1], t[0].dash[2]],
        one: (t[0].color == t[1].color && t[0].color == t[2].color).then(|| {
            let [r, g, b, a] = t[0].color;
            [r * a, g * a, b * a, a]
        }),
        flags: t[0].flags,
        hidden,
        far: p.iter().any(|q| q[2] < 0.0),
        rows,
    });
}

/// Draws flat triangle `t` over sample rows `rows` (whole pixels, `ss` samples each) of buffers `sw` samples wide:
/// blended over each sample it covers where it's nearer than the solids in `depth` (or, hidden, farther; with no
/// `depth`, there are no solids there: it's drawn wherever it covers, or, hidden, nowhere). Its
/// color is worked out once a pixel, at the first sample it covers, as a GPU's multisampling does; a line's round
/// ends and a dash's ends are tested at every sample.
pub(super) fn raster(
    t: &FlatTri,
    rows: [usize; 2],
    ss: (usize, usize),
    sw: usize,
    depth: Option<(&[f32], &[f32])>,
    color: &mut [[f32; 4]],
) {
    if t.hidden && depth.is_none() {
        return;
    }
    let [a, b, c] = t.p;
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    // Wound so each edge's inside is where its function is positive; `k` maps the wound corners to `t`'s.
    let (b, c, k) = if area > 0.0 {
        (b, c, [0, 1, 2])
    } else {
        (c, b, [0, 2, 1])
    };
    let area = area.abs();
    let edges = [super::edge(b, c), super::edge(c, a), super::edge(a, b)];
    let xs = [a[0], b[0], c[0]];
    let x0 = (xs.iter().copied().fold(f32::INFINITY, f32::min) - 0.5).max(0.0).ceil() as usize;
    let x1 =
        ((xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) - 0.5).floor() + 1.0).clamp(0.0, sw as f32) as usize;
    let (y0, y1) = (t.rows[0].max(rows[0]), t.rows[1].min(rows[1]));
    if y0 >= y1 {
        return;
    }
    let z = k.map(|i| t.p[i][2]);
    let iw = k.map(|i| t.iw[i]);
    let cs = k.map(|i| t.c[i]);
    let seg = k.map(|i| t.seg[i]);
    let along = k.map(|i| t.along[i]);
    let mode = t.flags & MODE;
    let line = mode == LINE || mode == OUTLINE;
    let round = line && (t.flags >> CAP_SHIFT) & 3 == 1;
    let dashed = line && t.dash[1] > 0.0;
    // One a solid hides is dashed only behind it, unless it is everywhere.
    let own = t.flags & DASHED != 0;
    let per_area = 1.0 / area;
    let interpolate = |w: [f32; 3]| -> [f32; 4] {
        let k = 1.0 / (w[0] * iw[0] + w[1] * iw[1] + w[2] * iw[2]);
        std::array::from_fn(|j| (w[0] * cs[0][j] + w[1] * cs[1][j] + w[2] * cs[2][j]) * k)
    };
    if depth.is_none() && !round && !dashed {
        // Nothing to test but what it covers (no solids here, no round end, no dash), most of a view with only flat
        // shapes: each edge's function worked out once a sample row, then a step a sample.
        for py in y0 / ss.1..y1.div_ceil(ss.1) {
            let [p0, p1] = super::pixel_span(&edges, py, ss, x0, x1);
            for px in p0..p1 {
                let mut shade = t.one;
                for j in 0..ss.1 {
                    let y = py * ss.1 + j;
                    let sy = y as f32 + 0.5;
                    let row = (y - rows[0]) * sw;
                    let down = edges.map(|(p, dx, _, _)| dx * (sy - p[1]));
                    for i in 0..ss.0 {
                        let x = px * ss.0 + i;
                        let sx = x as f32 + 0.5;
                        let e: [f32; 3] = std::array::from_fn(|k| {
                            let (p, _, dy, _) = edges[k];
                            down[k] - dy * (sx - p[0])
                        });
                        if e[0] < edges[0].3 || e[1] < edges[1].3 || e[2] < edges[2].3 {
                            continue;
                        }
                        let src = *shade.get_or_insert_with(|| interpolate(e.map(|e| e * per_area)));
                        let dst = &mut color[row + x];
                        let keep = 1.0 - src[3];
                        *dst = std::array::from_fn(|j| src[j] + dst[j] * keep);
                    }
                }
            }
        }
        return;
    }
    for py in y0 / ss.1..y1.div_ceil(ss.1) {
        let [p0, p1] = super::pixel_span(&edges, py, ss, x0, x1);
        for px in p0..p1 {
            let mut shade = t.one;
            for j in 0..ss.1 {
                let y = py * ss.1 + j;
                let sy = y as f32 + 0.5;
                let row = (y - rows[0]) * sw;
                for i in 0..ss.0 {
                    let x = px * ss.0 + i;
                    let sx = x as f32 + 0.5;
                    let mut w = [0f32; 3];
                    let mut inside = true;
                    for (j, (p, dx, dy, bias)) in edges.iter().enumerate() {
                        let e = dx * (sy - p[1]) - dy * (sx - p[0]);
                        if e < *bias {
                            inside = false;
                            break;
                        }
                        w[j] = e * per_area;
                    }
                    if !inside {
                        continue;
                    }
                    let at = row + x;
                    let d = w[0] * z[0] + w[1] * z[1] + w[2] * z[2];
                    if t.far && d < 0.0 {
                        continue;
                    }
                    let mut dashed = dashed;
                    if let Some((depth, back)) = depth {
                        let behind = depth[at];
                        if (t.hidden && d >= behind) || (!t.hidden && d <= behind) {
                            continue;
                        }
                        dashed &= own || back.get(at).is_none_or(|&end| d <= end || end == 0.0);
                    }
                    if round {
                        let s: [f32; 4] =
                            std::array::from_fn(|i| w[0] * seg[0][i] + w[1] * seg[1][i] + w[2] * seg[2][i]);
                        let across = s[3] * s[2];
                        let hw2 = s[2] * s[2];
                        if t.flags & JOIN_FIRST == 0 && s[0] < 0.0 && s[0] * s[0] + across * across > hw2 {
                            continue;
                        }
                        let past = s[0] - s[1];
                        if t.flags & JOIN_SECOND == 0 && past > 0.0 && past * past + across * across > hw2 {
                            continue;
                        }
                    }
                    if dashed {
                        let i = w[0] * iw[0] + w[1] * iw[1] + w[2] * iw[2];
                        let s = (w[0] * along[0] + w[1] * along[1] + w[2] * along[2]) / i;
                        let [on, period] = t.dash;
                        if s - (s / period).floor() * period > on {
                            continue;
                        }
                    }
                    let src = *shade.get_or_insert_with(|| interpolate(w));
                    let dst = &mut color[at];
                    let keep = 1.0 - src[3];
                    *dst = std::array::from_fn(|j| src[j] + dst[j] * keep);
                }
            }
        }
    }
}

/// How far point `at` is from triangle `p` (its corners' `x, y`): 0 inside.
fn reach(p: [[f32; 3]; 3], at: [f32; 2]) -> f32 {
    let side = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0]);
    let s = [side(p[0], p[1]), side(p[1], p[2]), side(p[2], p[0])];
    if s.iter().all(|&s| s >= 0.0) || s.iter().all(|&s| s <= 0.0) {
        return 0.0;
    }
    let to = |a: [f32; 3], b: [f32; 3]| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l2 = d[0] * d[0] + d[1] * d[1];
        let t = if l2 > 0.0 {
            (((at[0] - a[0]) * d[0] + (at[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (at[0] - a[0] - d[0] * t).hypot(at[1] - a[1] - d[1] * t)
    };
    to(p[0], p[1]).min(to(p[1], p[2])).min(to(p[2], p[0]))
}

/// Whether point `at` (in `fr`'s image pixels) is on what `verts` and `index` draw through `fr`, or within `slop`
/// pixels of a line of it. Depth isn't tested.
pub(super) fn hits(fr: &Frame3d, verts: &[FlatVertex], index: &[u32], at: [f32; 2], slop: f32) -> bool {
    let mut tris = Vec::new();
    triangles(
        fr,
        verts,
        index,
        false,
        (1, 1),
        (fr.size.0 as usize, fr.size.1 as usize),
        &mut tris,
    );
    tris.iter().any(|t| {
        let mode = t.flags & MODE;
        let room = if mode == FILL || mode == LIT { 0.0 } else { slop };
        reach(t.p, at) <= room
    })
}

/// Whether point `at` is in the box round `verts`' points on their plane, as drawn through `fr`: a flat shape's
/// (text's), so a click between two letters picks it.
pub(super) fn hits_box(fr: &Frame3d, verts: &[FlatVertex], at: [f32; 2]) -> bool {
    let Some(first) = verts.first() else {
        return false;
    };
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for v in verts {
        let (x, y) = (f(v, 12), f(v, 13));
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
    if !(b[0] <= b[2] && b[1] <= b[3]) {
        return false;
    }
    let corner = |x: f32, y: f32| {
        let mut v = *first;
        v[12] = x.to_bits();
        v[13] = y.to_bits();
        v[14] = 0f32.to_bits();
        v[36] = (v[36] & !MODE) | FILL;
        v
    };
    let quad = [
        corner(b[0], b[1]),
        corner(b[2], b[1]),
        corner(b[2], b[3]),
        corner(b[0], b[3]),
    ];
    hits(fr, &quad, &[0, 1, 2, 0, 2, 3], at, 0.0)
}

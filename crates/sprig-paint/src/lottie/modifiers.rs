//! Shape items that change the shapes before them in their group: repeaters, which copy them.

use super::*;

/// Most copies a repeater makes, so a file asking for millions draws a few instead of stalling.
const MAX_COPIES: usize = 1000;

/// A repeater (`rp`): copies of everything before it in its group, each stepped on by its transform.
#[derive(Clone, Debug)]
pub(crate) struct Repeater {
    /// How many copies, and how many steps the first is moved on by.
    pub(crate) c: Option<Prop>,
    pub(crate) o: Option<Prop>,
    /// Whether later copies are drawn over earlier ones (composite "below", 2) rather than under them.
    pub(crate) later_on_top: bool,
    /// The step: anchor point, position, scale and rotation; and the first and last copies' opacity.
    pub(crate) a: Option<Prop>,
    pub(crate) p: Option<Prop>,
    pub(crate) s: Option<Prop>,
    pub(crate) r: Option<Prop>,
    pub(crate) so: Option<Prop>,
    pub(crate) eo: Option<Prop>,
}

impl Repeater {
    pub(crate) fn parse(v: &Value, w: &mut Warnings) -> Repeater {
        let p = |v: &Value, k: &str, w: &mut Warnings| Prop::parse(v.at(k), w);
        let tr = v.at("tr");
        Repeater {
            c: p(v, "c", w),
            o: p(v, "o", w),
            later_on_top: v.at("m").as_f64() == Some(2.0),
            a: p(tr, "a", w),
            p: p(tr, "p", w),
            s: p(tr, "s", w),
            r: p(tr, "r", w),
            so: p(tr, "so", w),
            eo: p(tr, "eo", w),
        }
    }

    /// The transform copy `k` is moved by (`k` steps on from the offset), in its group's coordinates.
    fn step(&self, f: f32, k: f32) -> Transform {
        let [ax, ay] = opt2(&self.a, f, [0.0; 2]);
        let [px, py] = opt2(&self.p, f, [0.0; 2]);
        let [sx, sy] = opt2(&self.s, f, [100.0; 2]).map(|v| (v / 100.0).powf(k));
        let (sin, cos) = (opt(&self.r, f, 0.0) * k).to_radians().sin_cos();
        // To the anchor's origin, turned, scaled, then back to the anchor and on by the position.
        let m = [cos * sx, sin * sy, -sin * sx, cos * sy, 0.0, 0.0];
        let [tx, ty] = vector::apply(&m, [-ax, -ay]);
        [m[0], m[1], m[2], m[3], tx + px * k + ax, ty + py * k + ay]
    }
}

/// Replaces the shapes and paints a group has so far (`geoms[start..]`, `paints[first..]`, the group's
/// transform `xform`) with the repeater's copies of them: each copy's paints draw its own shapes, and
/// shapes and paints after the repeater take them all as one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn repeat<'a>(
    r: &Repeater,
    f: f32,
    xform: &Transform,
    start: usize,
    first: usize,
    geoms: &mut Vec<Geom>,
    paints: &mut Vec<Paint<'a>>,
    w: &mut Work,
) {
    let n = opt(&r.c, f, 0.0);
    let n = if n.is_finite() {
        n.clamp(0.0, MAX_COPIES as f32) as usize
    } else {
        0
    };
    let (gs, ps) = (geoms.len() - start, paints.len() - first);
    let inv = vector::invert(xform);
    if let Some(inv) = inv.filter(|_| n > 0) {
        let offset = opt(&r.o, f, 0.0);
        let (so, eo) = (opt(&r.so, f, 100.0), opt(&r.eo, f, 100.0));
        geoms.reserve(n * gs);
        paints.reserve(n * ps);
        // Paints draw last to first, so the copy on top goes first.
        for j in 0..n {
            let k = if r.later_on_top { n - 1 - j } else { j };
            let to = vector::concat(xform, &vector::concat(&r.step(f, offset + k as f32), &inv));
            let t = (k + 1) as f32 / n as f32;
            let alpha = ((so + (eo - so) * t) / 100.0).clamp(0.0, 1.0);
            // Where this copy's shapes go once the originals are gone.
            let base = start + j * gs;
            for g in start..start + gs {
                let g = &geoms[g];
                geoms.push(Geom {
                    path: Arc::clone(&g.path),
                    xform: vector::concat(&to, &g.xform),
                });
            }
            for q in first..first + ps {
                let p = &paints[q];
                paints.push(Paint {
                    item: p.item,
                    geoms: p.geoms.start - start + base..p.geoms.end - start + base,
                    xform: vector::concat(&to, &p.xform),
                    opacity: p.opacity * alpha,
                });
            }
        }
    }
    for g in geoms.drain(start..start + gs) {
        recycle(&mut w.paths, g.path);
    }
    paints.drain(first..first + ps);
}

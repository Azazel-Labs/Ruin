//! Shape items that change the shapes before them in their group (and in the groups before them): repeaters,
//! which copy them, and modifiers, which remake their outlines.

use super::*;

/// A shape modifier: it remakes the outline of each shape before it in its group, after the ones before it.
#[derive(Clone, Debug)]
pub(crate) enum Modifier {
    /// Round corners (`rd`), up to this radius.
    Round(Option<Prop>),
    /// Offset path (`op`): out by `a` (in when negative), its corners joined as `join` says.
    Offset {
        a: Option<Prop>,
        join: LineJoin,
        miter: Option<Prop>,
    },
    /// Pucker and bloat (`pb`), by percent: bloat (above 0) pulls the vertices in and pushes the handles out.
    Pucker(Option<Prop>),
    /// Zig-zag (`zz`): ridges this high (`s`), this many to a segment (`r`), sharp or smooth (`pt` 2).
    ZigZag {
        s: Option<Prop>,
        r: Option<Prop>,
        pt: Option<Prop>,
    },
}

impl Modifier {
    /// Whether it changes anything at `f`: ThorVG leaves out round corners under a unit.
    fn active(&self, f: f32) -> bool {
        match self {
            Modifier::Round(r) => opt(r, f, 0.0) >= 1.0,
            Modifier::ZigZag { s, .. } => opt(s, f, 0.0) != 0.0,
            _ => true,
        }
    }

    /// Remakes `a` into `b` at frame `f`.
    fn apply(&self, f: f32, a: &Outline, b: &mut Outline, ridges: &mut Vec<Ridge>) {
        match self {
            Modifier::Round(r) => round(a, b, Reach::Radius(opt(r, f, 0.0))),
            Modifier::Offset { a: by, join, miter } => offset(a, b, opt(by, f, 0.0), *join, opt(miter, f, 4.0)),
            Modifier::Pucker(amount) => pucker(a, b, opt(amount, f, 0.0)),
            Modifier::ZigZag { s, r, pt } => {
                let n = opt(r, f, 0.0);
                let n = if n.is_finite() { n.clamp(0.0, 127.0) as u32 } else { 0 };
                zigzag(a, b, opt(s, f, 0.0), n, opt(pt, f, 1.0) == 2.0, ridges);
            }
        }
    }
}

/// The modifiers that change a shape: those after it in its group, then those after its group in the groups
/// around.
#[derive(Clone, Copy)]
pub(crate) struct Chain<'a, 'c> {
    pub(crate) after: &'a [Item],
    pub(crate) outer: Option<&'c Chain<'a, 'c>>,
    /// Whether there are any.
    pub(crate) any: bool,
}

impl<'a> Chain<'a, '_> {
    /// Calls `f` with each modifier active at `f`, in the order they apply.
    pub(crate) fn walk(&self, frame: f32, f: &mut impl FnMut(&'a Modifier)) {
        if !self.any {
            return;
        }
        for i in self.after {
            if let Item::Modifier(m) = i
                && m.active(frame)
            {
                f(m);
            }
        }
        if let Some(o) = self.outer {
            o.walk(frame, f);
        }
    }
}

/// Shape `geo` at frame `f`, remade by the modifiers in `chain`. As in ThorVG, the first may change how the
/// shape is made instead: round corners make a sharp rectangle a rounded one and round a star's points a little
/// less than a path's corners, and an ellipse ignores round corners and grows by an offset.
pub(crate) fn modified(geo: &Geo, reversed: bool, f: f32, chain: &Chain<'_, '_>, w: &mut Work) -> Arc<Path> {
    let (mut taken, mut open) = (0, true);
    let (mut corner, mut grow) = (None, 0.0);
    let sharp_star = |is: &Option<Prop>, os: &Option<Prop>| opt(is, f, 0.0) == 0.0 && opt(os, f, 0.0) == 0.0;
    chain.walk(f, &mut |m| {
        if !open {
            return;
        }
        match (geo, m) {
            (Geo::Rect { .. }, Modifier::Round(r)) => {
                corner = Some(opt(r, f, 0.0));
                (taken, open) = (1, false);
            }
            (Geo::Star { is, os, .. }, Modifier::Round(r)) if sharp_star(is, os) => {
                corner = Some(opt(r, f, 0.0));
                (taken, open) = (1, false);
            }
            (Geo::Ellipse { .. }, Modifier::Round(_)) => taken += 1,
            (Geo::Ellipse { .. }, Modifier::Offset { a, .. }) => {
                grow += opt(a, f, 0.0);
                taken += 1;
            }
            _ => open = false,
        }
    });
    let Work {
        outline: a,
        spare_outline: b,
        ridges,
        paths,
        ..
    } = w;
    let base = new_path(paths, |pb| match (geo, corner) {
        (Geo::Rect { p, s, r }, Some(round)) => {
            let [w, h] = opt2(s, f, [0.0; 2]);
            let own = opt(r, f, 0.0);
            let r = if own > 0.0 {
                own.min(w / 2.0).min(h / 2.0)
            } else {
                round.min(w.max(h) / 2.0)
            };
            rect(
                opt2(p, f, [0.0; 2]),
                [w, h],
                [r.min(w / 2.0), r.min(h / 2.0)],
                reversed,
                pb,
            );
        }
        (Geo::Ellipse { p, s }, _) => {
            let [w, h] = opt2(s, f, [0.0; 2]);
            let grown = [(w + 2.0 * grow).max(0.0), (h + 2.0 * grow).max(0.0)];
            ellipse(opt2(p, f, [0.0; 2]), grown, reversed, pb);
        }
        _ => geo.build(f, reversed, pb),
    });
    a.read(&base, matches!(geo, Geo::Path(_)));
    recycle(paths, base);
    if let (Geo::Star { .. }, Some(r)) = (geo, corner) {
        // Each corner cut back the same part of its sides, from the length of the second.
        let side = match &a.segs[..] {
            [s0, s1, ..] => len(sub(s1.p, s0.p)),
            _ => 0.0,
        };
        let t = if side > 0.0 {
            0.47829 * (side / 2.0).min(r) / side
        } else {
            0.0
        };
        round(a, b, Reach::Fraction(t));
        std::mem::swap(a, b);
    }
    let mut k = 0;
    chain.walk(f, &mut |m| {
        k += 1;
        if k > taken {
            m.apply(f, a, b, ridges);
            std::mem::swap(a, b);
        }
    });
    new_path(paths, |pb| a.write(pb))
}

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
    /// The repeater `o` describes ([`REPEATER`]).
    pub(crate) fn parse(o: &Obj<'_>, w: &mut Warnings) -> Repeater {
        let tr = o.obj("tr", &REPEATER_TRANSFORM, w);
        if ["sk", "sa"]
            .iter()
            .filter_map(|k| tr.prop(k, w))
            .any(|p| p.animated() || p.get(0.0, 0.0) != 0.0)
        {
            w.add("a repeater's skew isn't drawn");
        }
        Repeater {
            c: o.prop("c", w),
            o: o.prop("o", w),
            later_on_top: o.num("m") == Some(2.0),
            a: Prop::parse_as(tr.at("a"), &POSITION, w),
            p: Prop::parse_as(tr.at("p"), &POSITION, w),
            s: tr.prop("s", w),
            r: tr.prop("r", w),
            so: tr.prop("so", w),
            eo: tr.prop("eo", w),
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
                    merge: g.merge.clone(),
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

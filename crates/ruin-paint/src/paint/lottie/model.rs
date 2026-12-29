//! The animation as read from its JSON: geometry, transforms, layers, masks, strokes, gradients, shape items.

use super::*;
use ruin_css::sort::Sort as _;

/// A geometry item: what it is, and whether it's drawn the other way round (`"d": 3`).
#[derive(Clone, Debug)]
pub(crate) enum Geo {
    Path(ShapeProp),
    Rect {
        p: Option<Prop>,
        s: Option<Prop>,
        r: Option<Prop>,
    },
    Ellipse {
        p: Option<Prop>,
        s: Option<Prop>,
    },
    Star {
        star: bool,
        points: Option<Prop>,
        p: Option<Prop>,
        r: Option<Prop>,
        ir: Option<Prop>,
        or: Option<Prop>,
        /// How round the inner and outer points are, in percent.
        is: Option<Prop>,
        os: Option<Prop>,
    },
}

impl Geo {
    /// Whether it's the same at every frame.
    pub(crate) fn is_static(&self) -> bool {
        let fixed = |p: &Option<Prop>| !p.as_ref().is_some_and(Prop::animated);
        match self {
            Geo::Path(s) => matches!(s, ShapeProp::Static(_)),
            Geo::Rect { p, s, r } => fixed(p) && fixed(s) && fixed(r),
            Geo::Ellipse { p, s } => fixed(p) && fixed(s),
            Geo::Star {
                points,
                p,
                r,
                ir,
                or,
                is,
                os,
                ..
            } => [points, p, r, ir, or, is, os].into_iter().all(fixed),
        }
    }

    /// Draws the shape at frame `f`.
    pub(crate) fn build(&self, f: f32, reversed: bool, b: &mut PathBuilder) {
        match self {
            Geo::Path(s) => s.build(f, reversed, b),
            Geo::Rect { p, s, r } => {
                let [w, h] = opt2(s, f, [0.0; 2]);
                let r = opt(r, f, 0.0).max(0.0).min(w / 2.0).min(h / 2.0);
                rect(opt2(p, f, [0.0; 2]), [w, h], [r, r], reversed, b);
            }
            Geo::Ellipse { p, s } => ellipse(opt2(p, f, [0.0; 2]), opt2(s, f, [0.0; 2]), reversed, b),
            Geo::Star {
                star,
                points,
                p,
                r,
                ir,
                or,
                is,
                os,
            } => {
                let [x, y] = opt2(p, f, [0.0; 2]);
                let turn = opt(r, f, 0.0).to_radians();
                let (n, outer, inner) = (opt(points, f, 5.0), opt(or, f, 0.0), opt(ir, f, 0.0));
                let round = (opt(os, f, 0.0) / 100.0, opt(is, f, 0.0) / 100.0);
                let star = Star::new(*star, n, (outer, inner), round);
                let (sin, cos) = turn.sin_cos();
                let at = |p: Point| [x + p[0] * cos - p[1] * sin, y + p[0] * sin + p[1] * cos];
                let by = |p: Point| [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos];
                emit(
                    true,
                    star.count,
                    reversed,
                    |k| {
                        let (v, i, o) = star.vertex(k);
                        (at(v), by(i), by(o))
                    },
                    b,
                );
            }
        }
    }
}

/// A rectangle about `[x, y]`, its corners rounded `rx` across and `ry` down: from the top right, clockwise.
pub(crate) fn rect([x, y]: Point, [w, h]: Point, [rx, ry]: Point, reversed: bool, b: &mut PathBuilder) {
    let z = [0.0; 2];
    let (l, t, rt, bt) = (x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0);
    if rx <= 0.0 && ry <= 0.0 {
        let v = [[rt, t], [rt, bt], [l, bt], [l, t]];
        return emit(true, 4, reversed, |k| (v[k], z, z), b);
    }
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let v = [
        [rt, t + ry],
        [rt, bt - ry],
        [rt - rx, bt],
        [l + rx, bt],
        [l, bt - ry],
        [l, t + ry],
        [l + rx, t],
        [rt - rx, t],
    ];
    let i = [[0.0, -ky], z, [kx, 0.0], z, [0.0, ky], z, [-kx, 0.0], z];
    let o = [z, [0.0, ky], z, [-kx, 0.0], z, [0.0, -ky], z, [kx, 0.0]];
    emit(true, 8, reversed, |n| (v[n], i[n], o[n]), b);
}

/// An ellipse about `[x, y]`, `[w, h]` across: from the top, clockwise.
pub(crate) fn ellipse([x, y]: Point, [w, h]: Point, reversed: bool, b: &mut PathBuilder) {
    let (rx, ry) = (w / 2.0, h / 2.0);
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let v = [[x, y - ry], [x + rx, y], [x, y + ry], [x - rx, y]];
    let i = [[-kx, 0.0], [0.0, -ky], [kx, 0.0], [0.0, ky]];
    let o = [[kx, 0.0], [0.0, ky], [-kx, 0.0], [0.0, -ky]];
    emit(true, 4, reversed, |n| (v[n], i[n], o[n]), b);
}

// ---------------------------------------------------------------------------------------------------------------
// The model.

/// Helpers § Transform: a layer's (`ks`), or a group's (Shapes § Transform).
#[derive(Clone, Debug)]
pub(crate) struct Xform {
    pub(crate) a: Option<Prop>,
    /// Position, or its x and y apart.
    pub(crate) p: Option<Prop>,
    pub(crate) px: Option<Prop>,
    pub(crate) py: Option<Prop>,
    pub(crate) s: Option<Prop>,
    pub(crate) r: Option<Prop>,
    pub(crate) o: Prop,
    pub(crate) sk: Option<Prop>,
    pub(crate) sa: Option<Prop>,
}

impl Xform {
    /// Reads `v` as `def`, [`LAYER_TRANSFORM`] or [`SHAPE_TRANSFORM`].
    pub(crate) fn parse(v: &Value, def: &'static Def, w: &mut Warnings) -> Xform {
        let o = w.obj(v, def);
        let p = o.at("p");
        let split = p.at("s").as_bool() == Some(true);
        let (px, py) = if split {
            let sp = w.obj(p, &SPLIT_POSITION);
            (sp.prop("x", w), sp.prop("y", w))
        } else {
            (None, None)
        };
        let layer = std::ptr::eq(def, &LAYER_TRANSFORM);
        if layer
            && ["rx", "ry", "or"]
                .iter()
                .filter_map(|k| o.prop(k, w))
                .any(|p| p.animated() || p.get2(0.0, [0.0; 2]) != [0.0; 2])
        {
            w.add("3D rotations (`rx`, `ry`, `or`, an extension) aren't drawn");
        }
        let r = o.prop("r", w);
        Xform {
            a: Prop::parse_as(o.at("a"), &POSITION, w),
            p: if split { None } else { Prop::parse_as(p, &POSITION, w) },
            px,
            py,
            s: o.prop("s", w),
            r: if r.is_none() && layer { o.prop("rz", w) } else { r },
            o: o.prop("o", w).unwrap_or(Prop::Static(vec![100.0])),
            sk: o.prop("sk", w),
            sa: o.prop("sa", w),
        }
    }

    /// The matrix at frame `f`: from the anchor point, scaled, skewed, turned, then to the position.
    pub(crate) fn matrix(&self, f: f32) -> Transform {
        self.turned(f, 0.0)
    }

    /// The matrix at frame `f` of a layer that auto-orients (Layers § Visual Layer, `ao`): turned further
    /// along the direction its position moves in.
    pub(crate) fn oriented(&self, f: f32) -> Transform {
        // How far apart, in frames, the two points that give the direction are.
        const STEP: f32 = 0.01;
        let at = |f: f32| match &self.p {
            Some(p) => p.get2(f, [0.0; 2]),
            None => [opt(&self.px, f, 0.0), opt(&self.py, f, 0.0)],
        };
        let animated = self.p.as_ref().is_some_and(Prop::animated)
            || self.px.as_ref().is_some_and(Prop::animated)
            || self.py.as_ref().is_some_and(Prop::animated);
        if !animated {
            return self.matrix(f);
        }
        // Ahead of the frame, or behind it where the position has stopped (after its last key).
        let here = at(f);
        let [dx, dy] = [at(f + STEP), here, at(f - STEP)]
            .windows(2)
            .map(|w| [w[0][0] - w[1][0], w[0][1] - w[1][1]])
            .find(|d| d[0] != 0.0 || d[1] != 0.0)
            .unwrap_or([0.0; 2]);
        let turn = if dx == 0.0 && dy == 0.0 {
            0.0
        } else {
            dy.atan2(dx).to_degrees()
        };
        self.turned(f, turn)
    }

    /// The matrix at frame `f`, turned `turn` degrees more.
    fn turned(&self, f: f32, turn: f32) -> Transform {
        let [ax, ay] = opt2(&self.a, f, [0.0; 2]);
        let [px, py] = match &self.p {
            Some(p) => p.get2(f, [0.0; 2]),
            None => [opt(&self.px, f, 0.0), opt(&self.py, f, 0.0)],
        };
        let [sx, sy] = opt2(&self.s, f, [100.0; 2]).map(|v| v / 100.0);
        let rot = |deg: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            [c, s, -s, c, 0.0, 0.0]
        };
        let mut m: Transform = [sx, 0.0, 0.0, sy, -ax * sx, -ay * sy];
        let sk = opt(&self.sk, f, 0.0);
        if sk != 0.0 {
            let sa = opt(&self.sa, f, 0.0);
            let shear = [1.0, 0.0, -sk.to_radians().tan(), 1.0, 0.0, 0.0];
            m = vector::concat(&rot(-sa), &vector::concat(&shear, &vector::concat(&rot(sa), &m)));
        }
        let r = opt(&self.r, f, 0.0) + turn;
        if r != 0.0 {
            m = vector::concat(&rot(r), &m);
        }
        m[4] += px;
        m[5] += py;
        m
    }
}

/// What a layer draws, by its type (Layers § Layer types).
#[derive(Clone, Debug)]
pub(crate) enum Content {
    /// A null layer, or one of a type Lottie 1.0.1 doesn't define.
    Null,
    Shapes(Vec<Item>),
    Precomp {
        id: String,
        remap: Option<Prop>,
        /// The rectangle from the origin it's clipped to (`w`, `h`), when the file gives one, made once.
        clip: Option<Arc<[ClipPart]>>,
    },
    /// An image, by its asset's id.
    Image(String),
    /// An extension: After Effects' text layer.
    Text(Box<Text>),
    /// A solid's color, and its rectangle, made once.
    Solid {
        color: Color,
        rect: Arc<Path>,
    },
}

/// Layers § Layer and Visual Layer: a layer of any type.
#[derive(Clone, Debug)]
pub(crate) struct Layer {
    pub(crate) ind: Option<i64>,
    pub(crate) parent: Option<i64>,
    pub(crate) ip: f32,
    pub(crate) op: f32,
    pub(crate) st: f32,
    pub(crate) sr: f32,
    pub(crate) ks: Xform,
    /// Whether it turns to follow its position's motion (`ao`).
    pub(crate) auto_orient: bool,
    pub(crate) hidden: bool,
    /// A track matte's source, which isn't drawn itself.
    pub(crate) matte: bool,
    /// The track matte over it: whether it's by luminance (or alpha), and inverted.
    pub(crate) track: Option<(bool, bool)>,
    /// The `ind` of its matte's source (`tp`), when it isn't the layer above.
    pub(crate) matte_parent: Option<i64>,
    /// Its masks, in order.
    pub(crate) masks: Vec<Mask>,
    /// Its effects, in order.
    pub(crate) effects: Vec<Effect>,
    pub(crate) content: Content,
}

/// Helpers § Mask: a path in the layer's coordinates, combined with the masks before it; expanded and feathered
/// as extensions.
#[derive(Clone, Debug)]
pub(crate) struct Mask {
    pub(crate) op: ClipOp,
    pub(crate) inverted: bool,
    pub(crate) shape: ShapeProp,
    pub(crate) opacity: Option<Prop>,
    /// How far its outline is moved out (in when negative), round-joined.
    pub(crate) expand: Option<Prop>,
    /// How far its edge fades, across and down, when it's feathered at some frame.
    pub(crate) feather: Option<Prop>,
}

/// A layer's masks, leaving out those whose mode is none. A mask without a mode intersects, as the spec's
/// default has it.
pub(crate) fn masks(v: &Value, w: &mut Warnings) -> Vec<Mask> {
    let mut out = Vec::new();
    for m in v.items() {
        let m = w.obj(m, &MASK);
        let op = match m.pick("mode", &MASK_MODE, w).unwrap_or("i") {
            "a" | "l" => ClipOp::Union,
            "s" => ClipOp::Subtract,
            "i" | "d" => ClipOp::Intersect,
            "f" => ClipOp::Difference,
            _ => continue,
        };
        let Some(shape) = ShapeProp::parse(m.at("pt"), w) else {
            w.add("masks without a path (`pt`), which Lottie 1.0.1 requires, are left out");
            continue;
        };
        let feather = m
            .prop("f", w)
            .filter(|p| p.animated() || p.get2(0.0, [0.0; 2]) != [0.0; 2]);
        if feather.as_ref().is_some_and(|p| {
            let [x, y] = p.get2(0.0, [0.0; 2]);
            x != y
        }) {
            w.add("masks feathered differently across and down are feathered by the larger");
        }
        out.push(Mask {
            op,
            inverted: m.flag("inv") == Some(true),
            shape,
            opacity: m.prop("o", w),
            expand: m.prop("x", w),
            feather,
        });
    }
    out
}

impl Layer {
    /// The layer's own frame at comp frame `f`.
    pub(crate) fn local(&self, f: f32) -> f32 {
        (f - self.st) / self.sr
    }
}

pub(crate) fn layers(v: &Value, w: &mut Warnings) -> Vec<Layer> {
    v.items().iter().filter_map(|l| layer(l, w)).collect()
}

/// Layers § Layer types: a layer, read by its type.
pub(crate) fn layer(v: &Value, w: &mut Warnings) -> Option<Layer> {
    let Some(ty) = v.at("ty").as_f64() else {
        w.add("layers without a type (`ty`), which Lottie 1.0.1 requires, are left out");
        return None;
    };
    let ty = ty as i64;
    let def = match ty {
        0 => &PRECOMPOSITION_LAYER,
        1 => &SOLID_LAYER,
        2 => &IMAGE_LAYER,
        3 => &NULL_LAYER,
        4 => &SHAPE_LAYER,
        5 => &TEXT_LAYER,
        _ => &UNKNOWN_LAYER,
    };
    let o = w.obj(v, def);
    let track = match o.pick("tt", &MATTE_MODE, w) {
        Some("1") => Some((false, false)),
        Some("2") => Some((false, true)),
        Some("3") => Some((true, false)),
        Some("4") => Some((true, true)),
        _ => None,
    };
    if o.flag("ddd") == Some(true) {
        w.add("3D layers (`ddd`, an extension) are drawn flat");
    }
    if o.num("bm").is_some_and(|b| b != 0.0) {
        w.add("blend modes (`bm`, an extension) aren't drawn: layers are drawn normally");
    }
    if !o.at("sy").items().is_empty() {
        w.add("layer styles (`sy`, an extension) aren't drawn");
    }
    if o.get("ip").is_none() || o.get("op").is_none() {
        w.add("layers without `ip` and `op`, which Lottie 1.0.1 requires, show throughout");
    }
    let content = match ty {
        0 => Content::Precomp {
            id: o.str("refId").unwrap_or_default().to_string(),
            remap: o.prop("tm", w),
            clip: o.num("w").zip(o.num("h")).map(|(w, h)| {
                let corners = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
                Arc::from([ClipPart::exact(
                    ExactShape::Polygon(Arc::from(corners)),
                    FillRule::NonZero,
                )])
            }),
        },
        1 => {
            let mut b = PathBuilder::new();
            let (w, h) = (o.num("sw").unwrap_or(0.0), o.num("sh").unwrap_or(0.0));
            b.rect(0.0, 0.0, w, h, 0.0, 0.0);
            Content::Solid {
                color: hex(o.str("sc").unwrap_or("#000000")),
                rect: Arc::new(b.finish()),
            }
        }
        4 => Content::Shapes(layer_items(o.at("shapes"), w)),
        2 => Content::Image(o.str("refId").unwrap_or_default().to_string()),
        5 => Content::Text(Box::new(text(o.at("t"), w))),
        3 => Content::Null,
        // An audio layer (an extension): nothing to draw.
        6 => {
            w.add("audio layers (type 6, an extension) aren't played");
            Content::Null
        }
        _ => {
            w.add(&format!(
                "layers of type {ty}, which Lottie 1.0.1 doesn't define, aren't drawn"
            ));
            Content::Null
        }
    };
    let sr = o.num("sr").filter(|s| *s != 0.0).unwrap_or(1.0);
    Some(Layer {
        ind: o.int("ind"),
        parent: o.int("parent"),
        ip: o.num("ip").unwrap_or(f32::NEG_INFINITY),
        op: o.num("op").unwrap_or(f32::INFINITY),
        st: o.num("st").unwrap_or(0.0),
        sr,
        ks: Xform::parse(o.at("ks"), &LAYER_TRANSFORM, w),
        auto_orient: o.flag("ao") == Some(true),
        hidden: o.flag("hd") == Some(true),
        matte: o.flag("td") == Some(true),
        track,
        matte_parent: o.int("tp"),
        masks: masks(o.at("masksProperties"), w),
        effects: effects(o.at("ef"), w),
        content,
    })
}

/// `#rrggbb`.
pub(crate) fn hex(s: &str) -> Color {
    u32::from_str_radix(s.trim_start_matches('#'), 16).map_or(Color::BLACK, Color::from_hex)
}

/// Shapes § Stroke (Base Stroke): how a stroke is drawn.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub(crate) w: Option<Prop>,
    pub(crate) cap: LineCap,
    pub(crate) join: LineJoin,
    /// The miter limit: `ml2`, animatable, or `ml`.
    pub(crate) miter: Prop,
    /// Dash, gap and offset lengths in turn, as the file lists them.
    pub(crate) dash: Vec<(DashPart, Prop)>,
    /// The pattern, made once, when none of its lengths is animated: every frame shares it.
    pub(crate) still_dash: Option<Option<Arc<Dash>>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DashPart {
    Dash,
    Gap,
    Offset,
}

/// A corner join (`lj`, Constants § Line Join): 1 miter, 2 round, 3 bevel; `default` when it's left out.
fn join(o: &Obj<'_>, default: LineJoin, w: &mut Warnings) -> LineJoin {
    match o.pick("lj", &LINE_JOIN, w) {
        Some("1") => LineJoin::Miter,
        Some("2") => LineJoin::Round,
        Some("3") => LineJoin::Bevel,
        _ => default,
    }
}

impl Line {
    /// The stroke `o` describes. Left out, its cap and join are round and its miter limit 0, as the spec's
    /// defaults are.
    pub(crate) fn parse(o: &Obj<'_>, w: &mut Warnings) -> Line {
        let mut dash = Vec::new();
        for d in o.at("d").items() {
            let d = w.obj(d, &STROKE_DASH);
            let part = match d.pick("n", &STROKE_DASH_TYPE, w).unwrap_or("d") {
                "g" => DashPart::Gap,
                "o" => DashPart::Offset,
                _ => DashPart::Dash,
            };
            if let Some(v) = d.prop("v", w) {
                dash.push((part, v));
            }
        }
        let mut line = Line {
            w: o.prop("w", w),
            cap: match o.pick("lc", &LINE_CAP, w) {
                Some("1") => LineCap::Butt,
                Some("3") => LineCap::Square,
                _ => LineCap::Round,
            },
            join: join(o, LineJoin::Round, w),
            miter: o
                .prop("ml2", w)
                .unwrap_or_else(|| Prop::Static(vec![o.num("ml").unwrap_or(0.0)])),
            dash,
            still_dash: None,
        };
        if line.dash.iter().all(|(_, p)| !p.animated()) {
            line.still_dash = Some(line.dash_at(0.0).map(Arc::new));
        }
        line
    }

    pub(crate) fn at(&self, f: f32) -> Stroke {
        Stroke {
            width: opt(&self.w, f, 1.0),
            cap: self.cap,
            join: self.join,
            miter_limit: self.miter.get(f, 0.0),
            dash: match &self.still_dash {
                Some(d) => d.clone(),
                None => self.dash_at(f).map(Arc::new),
            },
        }
    }

    /// The dash pattern at frame `f`.
    pub(crate) fn dash_at(&self, f: f32) -> Option<Dash> {
        let mut lengths = [0.0; vector::MAX_DASHES];
        let (mut n, mut offset) = (0, 0.0);
        for (part, p) in &self.dash {
            match part {
                DashPart::Offset => offset = p.get(f, 0.0),
                _ if n < lengths.len() => {
                    lengths[n] = p.get(f, 0.0);
                    n += 1;
                }
                _ => {}
            }
        }
        if n == 0 { None } else { Dash::new(&lengths[..n], offset) }
    }
}

/// Shapes § Base Gradient: a gradient fill's or stroke's gradient.
#[derive(Clone, Debug)]
pub(crate) struct Grad {
    pub(crate) radial: bool,
    pub(crate) s: Option<Prop>,
    pub(crate) e: Option<Prop>,
    /// A radial gradient's highlight: how far toward the edge (-100 to 100) and at what angle the focal point is.
    pub(crate) h: Option<Prop>,
    pub(crate) a: Option<Prop>,
    /// How many color stops come first in `g`; alpha stops follow them.
    pub(crate) count: usize,
    pub(crate) g: Option<Prop>,
    /// The stops at full opacity, when they aren't animated.
    pub(crate) fixed: Option<Arc<[Stop]>>,
}

impl Grad {
    pub(crate) fn parse(o: &Obj<'_>, w: &mut Warnings) -> Grad {
        let g = o.obj("g", &GRADIENT, w);
        let mut grad = Grad {
            radial: o.pick("t", &GRADIENT_TYPE, w) == Some("2"),
            s: Prop::parse_as(o.at("s"), &POSITION, w),
            e: Prop::parse_as(o.at("e"), &POSITION, w),
            h: o.prop("h", w),
            a: o.prop("a", w),
            count: g.num("p").unwrap_or(0.0).max(0.0) as usize,
            g: Prop::parse_as(g.at("k"), &GRADIENT_STOPS, w),
            fixed: None,
        };
        if matches!(grad.g, Some(Prop::Static(_))) {
            grad.fixed = grad.make_stops(0.0, 1.0, &mut Work::default());
        }
        grad
    }

    /// The stops at frame `f`, their colors times `alpha`.
    pub(crate) fn stops(&self, f: f32, alpha: f32, w: &mut Work) -> Option<Arc<[Stop]>> {
        match &self.fixed {
            Some(s) if alpha == 1.0 => Some(Arc::clone(s)),
            _ => self.make_stops(f, alpha, w),
        }
    }

    pub(crate) fn make_stops(&self, f: f32, alpha: f32, w: &mut Work) -> Option<Arc<[Stop]>> {
        let g = self.g.as_ref()?;
        let n = g.dims();
        let v = &mut w.values;
        v.clear();
        v.resize(n, 0.0);
        g.value(f, v);
        let colors = self.count.min(v.len() / 4);
        if colors == 0 {
            return None;
        }
        let (cs, alphas) = v.split_at(colors * 4);
        let color_at = |t: f32| -> [f32; 3] {
            let c = cs.as_chunks::<4>().0;
            let i = c.partition_point(|s| s[0] < t);
            if i == 0 {
                return [c[0][1], c[0][2], c[0][3]];
            }
            if i >= c.len() {
                let l = c[c.len() - 1];
                return [l[1], l[2], l[3]];
            }
            let (a, b) = (c[i - 1], c[i]);
            let k = if b[0] > a[0] { (t - a[0]) / (b[0] - a[0]) } else { 1.0 };
            [1, 2, 3].map(|j| a[j] + (b[j] - a[j]) * k)
        };
        let alpha_pairs = alphas.as_chunks::<2>().0;
        let alpha_at = |t: f32| -> f32 {
            let i = alpha_pairs.partition_point(|s| s[0] < t);
            match (i, alpha_pairs.len()) {
                (_, 0) => 1.0,
                (0, _) => alpha_pairs[0][1],
                (i, n) if i >= n => alpha_pairs[n - 1][1],
                (i, _) => {
                    let (a, b) = (alpha_pairs[i - 1], alpha_pairs[i]);
                    let k = if b[0] > a[0] { (t - a[0]) / (b[0] - a[0]) } else { 1.0 };
                    a[1] + (b[1] - a[1]) * k
                }
            }
        };
        // Every color and alpha stop's offset, in order.
        let offsets = &mut w.offsets;
        offsets.clear();
        offsets.extend(cs.as_chunks::<4>().0.iter().map(|s| s[0]));
        offsets.extend(alpha_pairs.iter().map(|s| s[0]));
        offsets.order_by(f32::total_cmp);
        offsets.dedup();
        let stops: Arc<[Stop]> = offsets
            .iter()
            .map(|&t| {
                let [r, g, b] = color_at(t);
                Stop {
                    offset: t.clamp(0.0, 1.0),
                    color: Color::rgba(r, g, b, alpha_at(t) * alpha),
                }
            })
            .collect();
        (!stops.iter().all(|s| s.color.is_transparent())).then_some(stops)
    }

    /// The brush at frame `f`, its colors times `alpha`, in coordinates `to_cmd` maps to the command's.
    pub(crate) fn brush(&self, f: f32, to_cmd: &Transform, alpha: f32, w: &mut Work) -> Option<Brush> {
        let stops = self.stops(f, alpha, w)?;
        let s = opt2(&self.s, f, [0.0; 2]);
        let e = opt2(&self.e, f, [0.0; 2]);
        let gradient = if self.radial {
            let r = (e[0] - s[0]).hypot(e[1] - s[1]);
            let h = (opt(&self.h, f, 0.0) / 100.0).clamp(-0.99, 0.99);
            let angle = (e[1] - s[1]).atan2(e[0] - s[0]) + opt(&self.a, f, 0.0).to_radians();
            let focal = [s[0] + angle.cos() * h * r, s[1] + angle.sin() * h * r];
            PathGradient::radial(s, r, focal, to_cmd, Spread::Pad, Arc::clone(&stops))
        } else {
            PathGradient::linear(s, e, to_cmd, Spread::Pad, Arc::clone(&stops))
        };
        Some(match gradient {
            Some(g) => Brush::gradient(g, to_cmd),
            None => Brush::Solid(stops[stops.len() - 1].color),
        })
    }
}

/// Shapes § Graphic Element: a shape layer's content, of the types the spec defines and extensions' (repeaters,
/// modifiers and merge paths).
#[derive(Clone, Debug)]
pub(crate) enum Item {
    Group {
        items: Vec<Item>,
        tr: Option<Xform>,
    },
    Geo {
        geo: Geo,
        reversed: bool,
        /// The path, made once, when nothing about it is animated.
        fixed: Option<Arc<Path>>,
    },
    Fill {
        c: Option<Prop>,
        o: Option<Prop>,
        rule: FillRule,
    },
    Stroke {
        c: Option<Prop>,
        o: Option<Prop>,
        line: Line,
    },
    GradFill {
        o: Option<Prop>,
        rule: FillRule,
        g: Grad,
    },
    GradStroke {
        o: Option<Prop>,
        line: Line,
        g: Grad,
    },
    Trim {
        s: Option<Prop>,
        e: Option<Prop>,
        o: Option<Prop>,
        /// Whether the shapes are trimmed as one path, one after another, instead of each on its own.
        together: bool,
    },
    Repeater(Repeater),
    Modifier(Modifier),
    /// Merge paths: the shapes before it in its group become one, the first's area combined with each next's by
    /// this, in order. Merging them as they are ("merge") is the paths left alone, so it has none.
    Merge(ClipOp),
}

pub(crate) fn items(v: &Value, w: &mut Warnings) -> Vec<Item> {
    v.items().iter().filter_map(|i| item(i, w)).collect()
}

/// A shape layer's items, saying what follows merged paths but doesn't see the shape they make.
pub(crate) fn layer_items(v: &Value, w: &mut Warnings) -> Vec<Item> {
    let list = items(v, w);
    after_merges(&list, w);
    list
}

/// Whether `items` merge paths that what comes after them sees, saying so of strokes, trims and modifiers that
/// follow: they follow each shape's own outline.
fn after_merges(items: &[Item], w: &mut Warnings) -> bool {
    let mut merged = false;
    for i in items {
        match i {
            Item::Merge(_) => merged = true,
            Item::Group { items, .. } => merged |= after_merges(items, w),
            Item::Stroke { .. } | Item::GradStroke { .. } if merged => {
                w.add("strokes of merged paths follow each shape's own outline")
            }
            Item::Trim { .. } | Item::Modifier(_) if merged => {
                w.add("trims and modifiers after merge paths follow each shape's own outline")
            }
            _ => {}
        }
    }
    merged
}

/// Shapes § Graphic Element: a shape layer's item, read by its type; `None` for one hidden, or one that draws
/// nothing (which is said, unless the spec has it draw nothing).
pub(crate) fn item(v: &Value, w: &mut Warnings) -> Option<Item> {
    let Some(ty) = v.at("ty").as_str() else {
        w.add("shapes without a type (`ty`), which Lottie 1.0.1 requires, are left out");
        return None;
    };
    let def = match ty {
        "gr" => &GROUP,
        "sh" => &PATH,
        "rc" => &RECTANGLE,
        "el" => &ELLIPSE,
        "sr" => &POLYSTAR,
        "fl" => &FILL,
        "st" => &STROKE,
        "gf" => &GRADIENT_FILL,
        "gs" => &GRADIENT_STROKE,
        "tm" => &TRIM_PATH,
        "tr" => &SHAPE_TRANSFORM,
        "rd" => &ROUNDED_CORNERS,
        "mm" => &MERGE,
        "rp" => &REPEATER,
        "op" => &OFFSET_PATH,
        "pb" => &PUCKER_BLOAT,
        "zz" => &ZIG_ZAG,
        "tw" => &TWIST,
        _ => &UNKNOWN_SHAPE,
    };
    let o = w.obj(v, def);
    if o.flag("hd") == Some(true) {
        return None;
    }
    if o.num("bm").is_some_and(|b| b != 0.0) {
        w.add("blend modes (`bm`, an extension) aren't drawn: shapes are drawn normally");
    }
    let p = |k: &str, w: &mut Warnings| o.prop(k, w);
    let position = |k: &str, w: &mut Warnings| Prop::parse_as(o.at(k), &POSITION, w);
    let rule = |w: &mut Warnings| match o.pick("r", &FILL_RULE, w) {
        Some("2") => FillRule::EvenOdd,
        _ => FillRule::NonZero,
    };
    // A free path's points are already in the order it's drawn: only the shapes Lottie makes from parameters
    // turn the other way (as players do).
    let reversed = matches!(ty, "el" | "rc" | "sr") && o.pick("d", &SHAPE_DIRECTION, w) == Some("3");
    let geo = |geo: Geo| {
        let fixed = geo.is_static().then(|| {
            let mut b = PathBuilder::new();
            geo.build(0.0, reversed, &mut b);
            Arc::new(b.finish())
        });
        Some(Item::Geo { geo, reversed, fixed })
    };
    match ty {
        "gr" => {
            let mut tr = None;
            let mut list = Vec::new();
            for i in o.at("it").items() {
                if i.at("ty").as_str() == Some("tr") {
                    tr = Some(Xform::parse(i, &SHAPE_TRANSFORM, w));
                } else if let Some(it) = item(i, w) {
                    list.push(it);
                }
            }
            Some(Item::Group { items: list, tr })
        }
        "sh" => geo(Geo::Path(ShapeProp::parse(o.at("ks"), w)?)),
        "rc" => geo(Geo::Rect {
            p: position("p", w),
            s: p("s", w),
            r: p("r", w),
        }),
        "el" => geo(Geo::Ellipse {
            p: position("p", w),
            s: p("s", w),
        }),
        "sr" => {
            let star = o.pick("sy", &STAR_TYPE, w) != Some("2");
            geo(Geo::Star {
                star,
                points: p("pt", w),
                p: position("p", w),
                r: p("r", w),
                ir: if star { p("ir", w) } else { None },
                or: p("or", w),
                is: if star { p("is", w) } else { None },
                os: p("os", w),
            })
        }
        "fl" => Some(Item::Fill {
            c: p("c", w),
            o: p("o", w),
            rule: rule(w),
        }),
        "st" => Some(Item::Stroke {
            c: p("c", w),
            o: p("o", w),
            line: Line::parse(&o, w),
        }),
        "gf" => Some(Item::GradFill {
            o: p("o", w),
            rule: rule(w),
            g: Grad::parse(&o, w),
        }),
        "gs" => Some(Item::GradStroke {
            o: p("o", w),
            line: Line::parse(&o, w),
            g: Grad::parse(&o, w),
        }),
        "tm" => Some(Item::Trim {
            s: p("s", w),
            e: p("e", w),
            o: p("o", w),
            together: o.pick("m", &TRIM_MULTIPLE_SHAPES, w) == Some("2"),
        }),
        // A group's transform outside a group's items, where it transforms nothing.
        "tr" => {
            w.add("transforms outside a group's items (`tr`) transform nothing");
            None
        }
        "rd" => Some(Item::Modifier(Modifier::Round(p("r", w)))),
        "mm" => match o.num("mm") {
            Some(2.0) => Some(Item::Merge(ClipOp::Union)),
            Some(3.0) => Some(Item::Merge(ClipOp::Subtract)),
            Some(4.0) => Some(Item::Merge(ClipOp::Intersect)),
            Some(5.0) => Some(Item::Merge(ClipOp::Difference)),
            _ => None,
        },
        "rp" => Some(Item::Repeater(Repeater::parse(&o, w))),
        "op" => Some(Item::Modifier(Modifier::Offset {
            a: p("a", w),
            join: join(&o, LineJoin::Miter, w),
            miter: p("ml", w),
        })),
        "pb" => Some(Item::Modifier(Modifier::Pucker(p("a", w)))),
        "zz" => Some(Item::Modifier(Modifier::ZigZag {
            s: p("s", w),
            r: p("r", w),
            pt: p("pt", w),
        })),
        "tw" => {
            w.add("twist (`tw`, an extension) isn't drawn");
            None
        }
        _ => {
            w.add(&format!(
                "shapes of type `{ty}`, which neither Lottie 1.0.1 nor an extension Ruin reads defines, aren't drawn"
            ));
            None
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Drawing a shape layer.

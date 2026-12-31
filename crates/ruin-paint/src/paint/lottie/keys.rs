//! Animated properties: keyframes, their easing, and bezier shapes along a path.

use super::*;
use ruin_css::sort::Sort as _;

/// What parsing found it can't draw, each warning once; the frame rate expressions that read the time use; and
/// the file's slots (Helpers § Slots), which properties naming them by `sid` take their values from.
pub(crate) struct Warnings {
    pub(crate) list: Vec<String>,
    pub(crate) fps: f32,
    pub(crate) slots: Vec<(String, Value)>,
}

impl Default for Warnings {
    fn default() -> Warnings {
        Warnings {
            list: Vec::new(),
            fps: 60.0,
            slots: Vec::new(),
        }
    }
}

impl Warnings {
    pub(crate) fn add(&mut self, w: &str) {
        if !self.list.iter().any(|x| x == w) {
            self.list.push(w.to_string());
        }
    }

    /// The value of slot `sid`, when the file has it. One naming a slot itself isn't followed (it could name
    /// its own), which is said.
    pub(crate) fn slot(&mut self, sid: &str) -> Option<Value> {
        let v = self.slots.iter().find(|(k, _)| k == sid).map(|(_, v)| v.clone())?;
        if v.get("sid").is_some() {
            self.add("slots whose values name a slot (`sid`) aren't followed: the property's own value is drawn");
            return None;
        }
        Some(v)
    }
}

/// What's said of an expression that isn't recognized.
const UNKNOWN_EXPRESSION: &str = "expressions other than loopOut, loopIn, wiggle and time times a number are ignored";

// ---------------------------------------------------------------------------------------------------------------
// Animated values.

/// A number, or each number of an array.
pub(crate) fn nums(v: &Value) -> Vec<f32> {
    match v {
        Value::Number(n) => vec![*n as f32],
        Value::Array(a) => a.iter().filter_map(Value::as_f32).collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn pair(v: &Value) -> Option<Point> {
    let n = nums(v);
    (n.len() >= 2).then(|| [n[0], n[1]])
}

/// A keyframe's easing handle, x and y per dimension (the last repeats).
#[derive(Clone, Debug, Default)]
pub(crate) struct Handle {
    pub(crate) x: Vec<f32>,
    pub(crate) y: Vec<f32>,
}

impl Handle {
    /// Properties § Keyframe Easing.
    pub(crate) fn parse(v: &Value, w: &mut Warnings) -> Handle {
        let o = w.obj(v, &EASING);
        Handle {
            x: nums(o.at("x")),
            y: nums(o.at("y")),
        }
    }

    pub(crate) fn at(&self, d: usize, default: f32) -> (f32, f32) {
        let pick = |v: &[f32]| v.get(d).or(v.last()).copied().unwrap_or(default);
        (pick(&self.x), pick(&self.y))
    }
}

/// How far along a keyframe segment at progress `p`, through the easing curve from (0, 0) to (1, 1) with control
/// points `o` and `i`.
pub(crate) fn ease(o: (f32, f32), i: (f32, f32), p: f32) -> f32 {
    if p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    let (x1, y1, x2, y2) = (o.0.clamp(0.0, 1.0), o.1, i.0.clamp(0.0, 1.0), i.1);
    if (x1 - y1).abs() < 1e-6 && (x2 - y2).abs() < 1e-6 {
        return p;
    }
    let bez = |a: f32, b: f32, u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
    };
    let slope = |a: f32, b: f32, u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * a + 6.0 * v * u * (b - a) + 3.0 * u * u * (1.0 - b)
    };
    // Newton's method, then bisection where it stalls.
    let mut u = p;
    for _ in 0..8 {
        let x = bez(x1, x2, u) - p;
        if x.abs() < 1e-6 {
            return bez(y1, y2, u);
        }
        let d = slope(x1, x2, u);
        if d.abs() < 1e-6 {
            break;
        }
        u = (u - x / d).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    u = p;
    for _ in 0..40 {
        let x = bez(x1, x2, u);
        if (x - p).abs() < 1e-6 {
            break;
        }
        if x < p {
            lo = u;
        } else {
            hi = u;
        }
        u = (lo + hi) / 2.0;
    }
    bez(y1, y2, u)
}

/// A keyframe (Properties § Keyframes): its time, its value, and how it goes on to the next.
#[derive(Clone, Debug)]
pub(crate) struct Key {
    pub(crate) t: f32,
    pub(crate) s: Vec<f32>,
    /// The value it goes to, in files that give it here instead of as the next key's start.
    pub(crate) e: Option<Vec<f32>>,
    pub(crate) hold: bool,
    pub(crate) o: Handle,
    pub(crate) i: Handle,
    /// A motion path's tangents, out of this key and into the next, relative to their ends.
    pub(crate) to: Option<Point>,
    pub(crate) ti: Option<Point>,
}

/// An animatable property (Properties § Scalar, Vector, Position, Color): one value, or keyframes, or (an
/// extension) either under an expression.
#[derive(Clone, Debug)]
pub(crate) enum Prop {
    Static(Vec<f32>),
    Keys(Vec<Key>),
    Expr(Box<(Prop, Expr)>),
}

pub(crate) fn keyframes(k: &Value) -> bool {
    k.items().first().is_some_and(|f| f.get("t").is_some())
}

impl Prop {
    /// `{"a": 0, "k": value}` or `{"a": 1, "k": [keyframes]}` (or a bare value).
    pub(crate) fn parse(v: &Value, w: &mut Warnings) -> Option<Prop> {
        Prop::parse_as(v, &PROPERTY, w)
    }

    /// [`Prop::parse`], of a property read as `def` ([`POSITION`] or [`GRADIENT_STOPS`]). One naming a slot the
    /// file has (`sid`) takes the slot's value, and its own when the file hasn't.
    pub(crate) fn parse_as(v: &Value, def: &'static Def, w: &mut Warnings) -> Option<Prop> {
        if v.is_null() {
            return None;
        }
        let o = w.obj(v, def);
        if def.find("sid").is_some()
            && let Some(slot) = o.str("sid").and_then(|sid| w.slot(sid))
            && let Some(p) = Prop::parse_as(&slot, def, w)
        {
            return Some(p);
        }
        let base = Prop::parse_keys(v, w);
        match o.at("x").as_str().map(|x| Expr::parse(x, w.fps)) {
            Some(Some(e)) => base.map(|b| Prop::Expr(Box::new((b, e)))),
            Some(None) => {
                w.add(UNKNOWN_EXPRESSION);
                base
            }
            None => base,
        }
    }

    fn parse_keys(v: &Value, w: &mut Warnings) -> Option<Prop> {
        let k = v.get("k").unwrap_or(v);
        if !keyframes(k) {
            let n = nums(k);
            return (!n.is_empty()).then_some(Prop::Static(n));
        }
        let mut keys: Vec<Key> = k
            .items()
            .iter()
            .filter_map(|f| {
                let f = w.obj(f, &KEYFRAME);
                Some(Key {
                    t: f.at("t").as_f32()?,
                    s: nums(f.at("s")),
                    e: f.get("e").map(nums),
                    hold: f.flag("h") == Some(true),
                    o: Handle::parse(f.at("o"), w),
                    i: Handle::parse(f.at("i"), w),
                    to: pair(f.at("to")),
                    ti: pair(f.at("ti")),
                })
            })
            .collect();
        keys.order_by(|a, b| a.t.total_cmp(&b.t));
        match keys.len() {
            0 => None,
            1 => Some(Prop::Static(std::mem::take(&mut keys[0].s))),
            _ => Some(Prop::Keys(keys)),
        }
    }

    /// The value at frame `f` into `out`, a dimension at a time; dimensions it doesn't have keep what's there.
    pub(crate) fn value(&self, f: f32, out: &mut [f32]) {
        let copy = |v: &[f32], out: &mut [f32]| {
            for (o, x) in out.iter_mut().zip(v) {
                *o = *x;
            }
        };
        let keys = match self {
            Prop::Static(v) => return copy(v, out),
            Prop::Keys(k) => k,
            Prop::Expr(e) => return e.1.value(&e.0, f, out),
        };
        if f <= keys[0].t {
            return copy(&keys[0].s, out);
        }
        let n = keys.len();
        let i = keys.partition_point(|k| k.t <= f);
        if i >= n {
            let last = &keys[n - 1];
            return match (&keys[n - 2].e, last.s.is_empty()) {
                (Some(e), true) => copy(e, out),
                _ => copy(&last.s, out),
            };
        }
        let (a, b) = (&keys[i - 1], &keys[i]);
        let end: &[f32] = match &a.e {
            Some(e) if !e.is_empty() => e,
            _ => &b.s,
        };
        if a.hold || end.is_empty() {
            return copy(&a.s, out);
        }
        let span = b.t - a.t;
        let p = if span > 0.0 { (f - a.t) / span } else { 1.0 };
        let dims = out.len().min(a.s.len()).min(end.len());
        let mut d0 = 0;
        if let (Some(to), Some(ti)) = (a.to, a.ti)
            && dims >= 2
            && (to != [0.0; 2] || ti != [0.0; 2])
        {
            // Along the curved motion path, by distance.
            let e = ease(a.o.at(0, 0.0), a.i.at(0, 1.0), p);
            let s = [a.s[0], a.s[1]];
            let z = [end[0], end[1]];
            [out[0], out[1]] = along_cubic(s, [s[0] + to[0], s[1] + to[1]], [z[0] + ti[0], z[1] + ti[1]], z, e);
            d0 = 2;
        }
        for d in d0..dims {
            let e = ease(a.o.at(d, 0.0), a.i.at(d, 1.0), p);
            out[d] = a.s[d] + (end[d] - a.s[d]) * e;
        }
    }

    /// Whether it changes from frame to frame.
    pub(crate) fn animated(&self) -> bool {
        !matches!(self, Prop::Static(_))
    }

    /// How many numbers it has.
    pub(crate) fn dims(&self) -> usize {
        match self {
            Prop::Static(v) => v.len(),
            Prop::Keys(k) => k.first().map_or(0, |k| k.s.len()),
            Prop::Expr(e) => e.0.dims(),
        }
    }

    /// The first dimension at `f`.
    pub(crate) fn get(&self, f: f32, default: f32) -> f32 {
        let mut v = [default];
        self.value(f, &mut v);
        v[0]
    }

    pub(crate) fn get2(&self, f: f32, default: [f32; 2]) -> [f32; 2] {
        let mut v = default;
        self.value(f, &mut v);
        v
    }
}

/// An optional property's value, or the default.
pub(crate) fn opt(p: &Option<Prop>, f: f32, default: f32) -> f32 {
    p.as_ref().map_or(default, |p| p.get(f, default))
}

pub(crate) fn opt2(p: &Option<Prop>, f: f32, default: [f32; 2]) -> [f32; 2] {
    p.as_ref().map_or(default, |p| p.get2(f, default))
}

/// The point a fraction `e` of the way along a cubic Bézier, by length.
pub(crate) fn along_cubic(p0: Point, p1: Point, p2: Point, p3: Point, e: f32) -> Point {
    const N: usize = 24;
    let at = |u: f32| {
        let v = 1.0 - u;
        let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
        [
            a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
            a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
        ]
    };
    let mut pts = [[0.0; 2]; N + 1];
    let mut len = [0.0f32; N + 1];
    pts[0] = p0;
    for k in 1..=N {
        pts[k] = at(k as f32 / N as f32);
        len[k] = len[k - 1] + (pts[k][0] - pts[k - 1][0]).hypot(pts[k][1] - pts[k - 1][1]);
    }
    let target = e.clamp(0.0, 1.0) * len[N];
    if len[N] <= 0.0 {
        return at(e);
    }
    let k = len.partition_point(|&l| l < target).clamp(1, N);
    let seg = len[k] - len[k - 1];
    let t = if seg > 0.0 { (target - len[k - 1]) / seg } else { 0.0 };
    [
        pts[k - 1][0] + (pts[k][0] - pts[k - 1][0]) * t,
        pts[k - 1][1] + (pts[k][1] - pts[k - 1][1]) * t,
    ]
}

// ---------------------------------------------------------------------------------------------------------------
// Shapes.

/// A Bézier path as Lottie writes one (Values § Bezier Shape): vertices, with in and out tangents relative to them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Bez {
    pub(crate) closed: bool,
    pub(crate) v: Vec<Point>,
    pub(crate) i: Vec<Point>,
    pub(crate) o: Vec<Point>,
}

impl Bez {
    pub(crate) fn parse(v: &Value, w: &mut Warnings) -> Option<Bez> {
        // A keyframe holds its shape in a one-item array.
        let v = match v {
            Value::Array(a) => a.first()?,
            v => v,
        };
        let b = w.obj(v, &BEZIER);
        let pts = |k: &str| -> Vec<Point> { b.at(k).items().iter().filter_map(pair).collect() };
        let vs = pts("v");
        let (mut i, mut o) = (pts("i"), pts("o"));
        i.resize(vs.len(), [0.0; 2]);
        o.resize(vs.len(), [0.0; 2]);
        Some(Bez {
            closed: b.flag("c").unwrap_or(false),
            v: vs,
            i,
            o,
        })
    }

    pub(crate) fn path(&self, reversed: bool, b: &mut PathBuilder) {
        emit(
            self.closed,
            self.v.len(),
            reversed,
            |k| (self.v[k], self.i[k], self.o[k]),
            b,
        );
    }
}

/// Draws a Bézier path of `n` vertices, `get(k)` giving vertex `k` and its in and out tangents (relative to it).
/// `reversed` draws it the other way round from the same start, as `"d": 3` asks.
pub(crate) fn emit(
    closed: bool,
    n: usize,
    reversed: bool,
    get: impl Fn(usize) -> (Point, Point, Point),
    b: &mut PathBuilder,
) {
    if n == 0 {
        return;
    }
    let vertex = |j: usize| {
        if reversed {
            let (v, i, o) = get(if closed { (n - j) % n } else { n - 1 - j });
            (v, o, i)
        } else {
            get(j)
        }
    };
    b.move_to(vertex(0).0);
    let seg = |b: &mut PathBuilder, j: usize, k: usize| {
        let ((p, _, c1), (q, c2, _)) = (vertex(j), vertex(k));
        if c1 == [0.0; 2] && c2 == [0.0; 2] {
            b.line_to(q);
        } else {
            b.cubic_to([p[0] + c1[0], p[1] + c1[1]], [q[0] + c2[0], q[1] + c2[1]], q);
        }
    };
    for j in 1..n {
        seg(b, j - 1, j);
    }
    if closed {
        seg(b, n - 1, 0);
        b.close();
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ShapeKey {
    pub(crate) t: f32,
    pub(crate) s: Option<Bez>,
    pub(crate) e: Option<Bez>,
    pub(crate) hold: bool,
    pub(crate) o: Handle,
    pub(crate) i: Handle,
}

/// An animatable path (Properties § Bezier Shape), its keyframes perhaps looped (an extension's expression).
#[derive(Clone, Debug)]
pub(crate) enum ShapeProp {
    Static(Bez),
    Keys(Vec<ShapeKey>, Option<Box<Expr>>),
}

impl ShapeProp {
    pub(crate) fn parse(v: &Value, w: &mut Warnings) -> Option<ShapeProp> {
        if v.is_null() {
            return None;
        }
        let o = w.obj(v, &PROPERTY);
        if let Some(slot) = o.str("sid").and_then(|sid| w.slot(sid))
            && let Some(p) = ShapeProp::parse(&slot, w)
        {
            return Some(p);
        }
        let looped = match o.at("x").as_str().map(|x| Expr::parse(x, w.fps)) {
            Some(Some(
                e @ Expr::Loop {
                    mode: LoopMode::Cycle | LoopMode::PingPong,
                    ..
                },
            )) => Some(Box::new(e)),
            Some(_) => {
                w.add("expressions on paths other than loopOut and loopIn cycling or ping-ponging are ignored");
                None
            }
            None => None,
        };
        let k = o.get("k")?;
        if !keyframes(k) {
            return Bez::parse(k, w).map(ShapeProp::Static);
        }
        let keys: Vec<ShapeKey> = k
            .items()
            .iter()
            .filter_map(|f| {
                let f = w.obj(f, &KEYFRAME);
                Some(ShapeKey {
                    t: f.at("t").as_f32()?,
                    s: f.get("s").and_then(|s| Bez::parse(s, w)),
                    e: f.get("e").and_then(|e| Bez::parse(e, w)),
                    hold: f.flag("h") == Some(true),
                    o: Handle::parse(f.at("o"), w),
                    i: Handle::parse(f.at("i"), w),
                })
            })
            .collect();
        (!keys.is_empty()).then_some(ShapeProp::Keys(keys, looped))
    }

    /// Draws the path at frame `f`.
    pub(crate) fn build(&self, f: f32, reversed: bool, b: &mut PathBuilder) {
        let (keys, f) = match self {
            ShapeProp::Static(bez) => return bez.path(reversed, b),
            ShapeProp::Keys(k, None) => (k, f),
            ShapeProp::Keys(k, Some(e)) => (k, e.frame(|i| k[i].t, k.len(), f)),
        };
        let i = keys.partition_point(|k| k.t <= f);
        let held = if i == 0 {
            keys[0].s.as_ref()
        } else if i >= keys.len() {
            keys[keys.len() - 1]
                .s
                .as_ref()
                .or_else(|| keys.len().checked_sub(2).and_then(|p| keys[p].e.as_ref()))
        } else {
            None
        };
        if i == 0 || i >= keys.len() {
            if let Some(bez) = held {
                bez.path(reversed, b);
            }
            return;
        }
        let (a, z) = (&keys[i - 1], &keys[i]);
        let Some(s) = &a.s else { return };
        let end = a.e.as_ref().or(z.s.as_ref()).filter(|e| e.v.len() == s.v.len());
        let Some(end) = end.filter(|_| !a.hold) else {
            return s.path(reversed, b);
        };
        let span = z.t - a.t;
        let p = if span > 0.0 { (f - a.t) / span } else { 1.0 };
        let e = ease(a.o.at(0, 0.0), a.i.at(0, 1.0), p);
        let mix = |p: Point, q: Point| [p[0] + (q[0] - p[0]) * e, p[1] + (q[1] - p[1]) * e];
        let get = |k: usize| (mix(s.v[k], end.v[k]), mix(s.i[k], end.i[k]), mix(s.o[k], end.o[k]));
        emit(s.closed, s.v.len(), reversed, get, b);
    }
}

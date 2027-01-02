//! Transform transitions: the functions a transform's ends are made of, mixed one by one where they pair up, as
//! matrices taken apart where they don't.

use crate::style::transform3d::{self, M4};
use crate::style::values::{LengthCtx, TransformFn};

/// `a` after `b`: x' = a(b(x)). Matrices are `[a, b, c, d, e, f]`: x' = a x + c y + e, y' = b x + d y + f.
pub fn concat(a: &[f32; 6], b: &[f32; 6]) -> [f32; 6] {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

const IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// How little and how much `m` scales lengths in the plane: its singular values. Exactly 1 and 1, within rounding,
/// for one that only moves and turns.
pub fn plane_scales(m: &[f32; 6]) -> [f32; 2] {
    let [a, b, c, d, ..] = *m;
    let (p, q) = ((a + d).hypot(b - c), (a - d).hypot(b + c));
    [(p - q).abs() / 2.0, (p + q) / 2.0]
}

/// One function of a transform as a transition mixes it, its lengths in pixels: its arguments mix one by one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prim {
    Translate(f32, f32),
    Scale(f32, f32),
    /// Degrees, clockwise.
    Rotate(f32),
    /// Degrees.
    Skew(f32, f32),
    TranslateZ(f32),
    ScaleZ(f32),
    /// A turn about an axis of length 1, x, y and z, by the last value's degrees.
    Rotate3d(f32, f32, f32, f32),
    /// `perspective()` as one over its distance: 0 for `none`, which mixes as an eye ever further away.
    Perspective(f32),
}

impl Prim {
    /// Its kind: 0 a translate, 1 a scale, 2 a rotate, 3 a skew, 4 a translate along z, 5 a scale along z, 6 a
    /// turn about an axis, 7 a perspective.
    pub fn kind(self) -> u32 {
        match self {
            Prim::Translate(..) => 0,
            Prim::Scale(..) => 1,
            Prim::Rotate(_) => 2,
            Prim::Skew(..) => 3,
            Prim::TranslateZ(_) => 4,
            Prim::ScaleZ(_) => 5,
            Prim::Rotate3d(..) => 6,
            Prim::Perspective(_) => 7,
        }
    }

    /// Whether it takes anything off the plane, or looks at it from a point.
    pub fn is_3d(self) -> bool {
        matches!(
            self,
            Prim::TranslateZ(_) | Prim::ScaleZ(_) | Prim::Rotate3d(..) | Prim::Perspective(_)
        )
    }

    /// The function of its kind that does nothing.
    fn identity(self) -> Prim {
        match self {
            Prim::Translate(..) => Prim::Translate(0.0, 0.0),
            Prim::Scale(..) => Prim::Scale(1.0, 1.0),
            Prim::Rotate(_) => Prim::Rotate(0.0),
            Prim::Skew(..) => Prim::Skew(0.0, 0.0),
            Prim::TranslateZ(_) => Prim::TranslateZ(0.0),
            Prim::ScaleZ(_) => Prim::ScaleZ(1.0),
            Prim::Rotate3d(x, y, z, _) => Prim::Rotate3d(x, y, z, 0.0),
            Prim::Perspective(_) => Prim::Perspective(0.0),
        }
    }

    /// Its matrix in the plane (paint `box_transform`'s): one of the 2D kinds' exactly. A 3D one's is what it
    /// does to the plane seen from far away, which [`Prim::matrix4`] has whole.
    pub fn matrix(self) -> [f32; 6] {
        match self {
            Prim::Translate(x, y) => [1.0, 0.0, 0.0, 1.0, x, y],
            Prim::Scale(x, y) => [x, 0.0, 0.0, y, 0.0, 0.0],
            Prim::Rotate(deg) => {
                let (s, c) = deg.to_radians().sin_cos();
                [c, s, -s, c, 0.0, 0.0]
            }
            Prim::Skew(x, y) => [1.0, y.to_radians().tan(), x.to_radians().tan(), 1.0, 0.0, 0.0],
            Prim::TranslateZ(_) | Prim::ScaleZ(_) | Prim::Perspective(_) => IDENTITY,
            Prim::Rotate3d(..) => {
                let m = self.matrix4();
                [m[0], m[1], m[4], m[5], 0.0, 0.0]
            }
        }
    }

    /// Its 4×4 matrix.
    pub fn matrix4(self) -> M4 {
        match self {
            Prim::TranslateZ(z) => transform3d::translate(0.0, 0.0, z),
            Prim::ScaleZ(z) => transform3d::scale(1.0, 1.0, z),
            Prim::Rotate3d(x, y, z, a) => transform3d::rotate(x, y, z, a),
            Prim::Perspective(k) => {
                let mut m = transform3d::IDENTITY;
                m[11] = -k;
                m
            }
            p => transform3d::from_2d(&p.matrix()),
        }
    }

    /// `e` of the way to `to`, of the same kind (`to` otherwise). Turns about different axes mix along the
    /// shorter arc between them, as CSS mixes them (by their quaternions).
    fn mix(self, to: Prim, e: f32) -> Prim {
        let m = |a: f32, b: f32| a + (b - a) * e;
        match (self, to) {
            (Prim::Translate(a, b), Prim::Translate(c, d)) => Prim::Translate(m(a, c), m(b, d)),
            (Prim::Scale(a, b), Prim::Scale(c, d)) => Prim::Scale(m(a, c), m(b, d)),
            (Prim::Rotate(a), Prim::Rotate(b)) => Prim::Rotate(m(a, b)),
            (Prim::Skew(a, b), Prim::Skew(c, d)) => Prim::Skew(m(a, c), m(b, d)),
            (Prim::TranslateZ(a), Prim::TranslateZ(b)) => Prim::TranslateZ(m(a, b)),
            (Prim::ScaleZ(a), Prim::ScaleZ(b)) => Prim::ScaleZ(m(a, b)),
            (Prim::Perspective(a), Prim::Perspective(b)) => Prim::Perspective(m(a, b)),
            (Prim::Rotate3d(x, y, z, a), Prim::Rotate3d(u, v, w, b)) => {
                if (x - u).abs() < 1e-6 && (y - v).abs() < 1e-6 && (z - w).abs() < 1e-6 {
                    Prim::Rotate3d(x, y, z, m(a, b))
                } else {
                    slerp([x, y, z, a], [u, v, w, b], e)
                }
            }
            _ => to,
        }
    }

    /// A turn in the plane as a turn about z, to mix with one about another axis.
    fn as_3d(self) -> Prim {
        match self {
            Prim::Rotate(a) => Prim::Rotate3d(0.0, 0.0, 1.0, a),
            p => p,
        }
    }
}

/// Turns `a` and `b` (axis, then degrees) mixed `e` of the way by their quaternions, as CSS does.
fn slerp(a: [f32; 4], b: [f32; 4], e: f32) -> Prim {
    let quat = |[x, y, z, deg]: [f32; 4]| {
        let (s, c) = (deg.to_radians() / 2.0).sin_cos();
        [x * s, y * s, z * s, c]
    };
    let (qa, qb) = (quat(a), quat(b));
    let dot = qa.iter().zip(&qb).map(|(p, q)| p * q).sum::<f32>().clamp(-1.0, 1.0);
    let q = if dot.abs() >= 1.0 {
        qa
    } else {
        let theta = dot.acos();
        let w = (e * theta).sin() / (1.0 - dot * dot).sqrt();
        let k = (e * theta).cos() - dot * w;
        [0, 1, 2, 3].map(|i| qa[i] * k + qb[i] * w)
    };
    let half = q[3].clamp(-1.0, 1.0).acos();
    let s = half.sin();
    if s.abs() < 1e-6 {
        return Prim::Rotate3d(0.0, 0.0, 1.0, 0.0);
    }
    Prim::Rotate3d(q[0] / s, q[1] / s, q[2] / s, (2.0 * half).to_degrees())
}

/// How many functions a transform transition mixes one by one: lists that pair up into more mix as matrices.
pub const MAX_PRIMS: usize = 4;

/// A transform as a transition animates it: at most [`MAX_PRIMS`] functions, applied left to right (the first
/// outermost), the two ends of a track of the same kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformValue {
    len: u8,
    prims: [Prim; MAX_PRIMS],
}

impl TransformValue {
    /// `none`.
    pub const NONE: TransformValue = TransformValue {
        len: 0,
        prims: [Prim::Translate(0.0, 0.0); MAX_PRIMS],
    };

    pub(crate) fn of(prims: &[Prim]) -> TransformValue {
        let mut v = TransformValue::NONE;
        for (k, &p) in prims.iter().take(MAX_PRIMS).enumerate() {
            v.prims[k] = p;
            v.len = k as u8 + 1;
        }
        v
    }

    pub fn prims(&self) -> &[Prim] {
        &self.prims[..usize::from(self.len)]
    }

    /// The functions composed, in the plane (see [`Prim::matrix`]).
    pub fn matrix(&self) -> [f32; 6] {
        self.prims().iter().fold(IDENTITY, |m, p| concat(&m, &p.matrix()))
    }

    /// The functions composed, whole.
    pub fn matrix4(&self) -> M4 {
        self.prims()
            .iter()
            .fold(transform3d::IDENTITY, |m, p| transform3d::mul(&m, &p.matrix4()))
    }

    /// Whether it only moves and turns things in the plane, whatever its arguments.
    pub fn keeps_size(&self) -> bool {
        self.prims()
            .iter()
            .all(|p| matches!(p, Prim::Translate(..) | Prim::Rotate(_)))
    }

    /// Whether it only moves things, whatever its arguments.
    pub fn only_moves(&self) -> bool {
        self.prims().iter().all(|p| matches!(p, Prim::Translate(..)))
    }

    /// Whether a function of it takes anything off the plane.
    pub fn is_3d(&self) -> bool {
        self.prims().iter().any(|p| p.is_3d())
    }

    /// `e` of the way to `to`, function by function: `to` unless their kinds match, as a track's ends do.
    pub fn mix(self, to: TransformValue, e: f32) -> TransformValue {
        let same = self.len == to.len && self.prims().iter().zip(to.prims()).all(|(a, b)| a.kind() == b.kind());
        if !same {
            return to;
        }
        let mut v = to;
        for k in 0..usize::from(self.len) {
            v.prims[k] = self.prims[k].mix(to.prims[k], e);
        }
        v
    }

    /// The same at `s` device pixels per CSS pixel: its moves scaled (the rest scale the same either way).
    pub fn scaled(self, s: f32) -> TransformValue {
        let mut v = self;
        for p in &mut v.prims {
            match p {
                Prim::Translate(x, y) => *p = Prim::Translate(*x * s, *y * s),
                Prim::TranslateZ(z) => *p = Prim::TranslateZ(*z * s),
                Prim::Perspective(k) => *p = Prim::Perspective(*k / s),
                _ => {}
            }
        }
        v
    }
}

/// One function of a transform with its lengths in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Prim(Prim),
    Matrix(M4),
}

impl Op {
    fn prim(self) -> Option<Prim> {
        match self {
            Op::Prim(p) => Some(p),
            Op::Matrix(_) => None,
        }
    }

    fn matrix(self) -> M4 {
        match self {
            Op::Prim(p) => p.matrix4(),
            Op::Matrix(m) => m,
        }
    }
}

/// `m` as a 2D matrix, when it is one: it moves nothing off the plane, and nothing on it by where it is along z.
fn as_2d(m: &M4) -> Option<[f32; 6]> {
    let flat = [m[2], m[3], m[6], m[7], m[8], m[9], m[11], m[14]]
        .iter()
        .all(|v| *v == 0.0);
    (flat && m[10] == 1.0 && m[15] == 1.0).then(|| [m[0], m[1], m[4], m[5], m[12], m[13]])
}

/// How many functions [`Ops`] keeps: a longer list is kept as its matrix.
const MAX_OPS: usize = 8;

/// A transform list with its lengths in pixels, as a transition starts from it or goes to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ops {
    len: usize,
    ops: [Op; MAX_OPS],
}

impl Ops {
    /// `list`, its percentages of a border box `size` big, its other lengths in `ctx`.
    pub fn of(list: &[TransformFn], size: (f32, f32), ctx: &LengthCtx) -> Ops {
        let op = |f: &TransformFn| match *f {
            TransformFn::Translate(x, y) => Op::Prim(Prim::Translate(x.resolve(size.0, ctx), y.resolve(size.1, ctx))),
            TransformFn::Scale(x, y) => Op::Prim(Prim::Scale(x, y)),
            TransformFn::Rotate(a) => Op::Prim(Prim::Rotate(a)),
            TransformFn::Skew(x, y) => Op::Prim(Prim::Skew(x, y)),
            TransformFn::Matrix(m) => Op::Matrix(transform3d::from_2d(&m)),
            TransformFn::TranslateZ(z) => Op::Prim(Prim::TranslateZ(z.resolve(0.0, ctx))),
            TransformFn::ScaleZ(z) => Op::Prim(Prim::ScaleZ(z)),
            TransformFn::Rotate3d(x, y, z, a) => {
                let len = (x * x + y * y + z * z).sqrt();
                if len > 0.0 && len.is_finite() {
                    Op::Prim(Prim::Rotate3d(x / len, y / len, z / len, a))
                } else {
                    Op::Prim(Prim::Rotate(0.0))
                }
            }
            TransformFn::Perspective(d) => {
                Op::Prim(Prim::Perspective(d.map_or(0.0, |d| 1.0 / d.resolve(0.0, ctx).max(1.0))))
            }
            TransformFn::Matrix3d(m) => Op::Matrix(m),
        };
        let mut ops = Ops {
            len: 0,
            ops: [Op::Matrix(transform3d::IDENTITY); MAX_OPS],
        };
        if list.len() > MAX_OPS {
            ops.ops[0] = Op::Matrix(
                list.iter()
                    .fold(transform3d::IDENTITY, |m, f| transform3d::mul(&m, &op(f).matrix())),
            );
            ops.len = 1;
            return ops;
        }
        for (k, f) in list.iter().enumerate() {
            ops.ops[k] = op(f);
        }
        ops.len = list.len();
        ops
    }

    /// A transition's value, to start another from.
    pub fn from_value(v: &TransformValue) -> Ops {
        let mut ops = Ops {
            len: v.prims().len(),
            ops: [Op::Matrix(transform3d::IDENTITY); MAX_OPS],
        };
        for (k, &p) in v.prims().iter().enumerate() {
            ops.ops[k] = Op::Prim(p);
        }
        ops
    }

    fn as_slice(&self) -> &[Op] {
        &self.ops[..self.len]
    }

    /// As a value on its own, drawn without mixing: its functions, or for a list a value can't hold (longer
    /// than [`MAX_PRIMS`], or with a `matrix()`), its matrix taken apart. Only one that [`Ops::animates`]
    /// is held whole.
    pub fn value(&self) -> TransformValue {
        let prims: Option<Vec<Prim>> = self.as_slice().iter().map(|o| o.prim()).collect();
        match prims {
            Some(p) if p.len() <= MAX_PRIMS => TransformValue::of(&p),
            _ => TransformValue::of(&decompose(&self.matrix_2d())),
        }
    }

    /// Whether a transition or animation can move it: it's in the plane, or its 3D functions are few enough to
    /// mix one by one. A `matrix3d()` that leaves the plane, or more than [`MAX_PRIMS`] functions with a 3D one
    /// among them, isn't taken apart (see design.md's Status), so it changes at once.
    pub fn animates(&self) -> bool {
        as_2d(&self.matrix()).is_some() || (self.len <= MAX_PRIMS && self.as_slice().iter().all(|o| o.prim().is_some()))
    }

    /// The functions composed.
    pub fn matrix(&self) -> M4 {
        self.as_slice()
            .iter()
            .fold(transform3d::IDENTITY, |m, o| transform3d::mul(&m, &o.matrix()))
    }

    /// [`Ops::matrix`] in the plane: what it does to the plane seen from far away.
    pub(crate) fn matrix_2d(&self) -> [f32; 6] {
        let m = self.matrix();
        as_2d(&m).unwrap_or([m[0], m[1], m[4], m[5], m[12], m[13]])
    }
}

impl Ops {
    /// `over` applied after `self`: what `animation-composition: add` makes of a keyframe's transform `over` on
    /// the element's own. Longer than [`Ops`] holds, the two are kept as one matrix.
    pub fn added(&self, over: &Ops) -> Ops {
        let n = self.len + over.len;
        if n > MAX_OPS {
            let mut ops = Ops {
                len: 1,
                ops: [Op::Matrix(transform3d::IDENTITY); MAX_OPS],
            };
            ops.ops[0] = Op::Matrix(transform3d::mul(&self.matrix(), &over.matrix()));
            return ops;
        }
        let mut ops = *self;
        ops.ops[self.len..n].copy_from_slice(over.as_slice());
        ops.len = n;
        ops
    }

    /// `over` accumulated onto `self` (`animation-composition: accumulate`): lists that pair up as a transition
    /// pairs them combine function by function (moves, turns and skews add, scales multiply as `a + b - 1`);
    /// 2D lists that don't, by their matrices taken apart; 3D ones that don't are [`Ops::added`].
    pub fn accumulated(&self, over: &Ops) -> Ops {
        let (a, b) = (self.as_slice(), over.as_slice());
        let n = a.len().max(b.len());
        let paired = n <= MAX_PRIMS
            && a.iter().chain(b).all(|o| o.prim().is_some())
            && a.iter()
                .zip(b)
                .all(|(x, y)| x.prim().map(family) == y.prim().map(family));
        let prims: Vec<Prim> = if paired {
            (0..n)
                .map(|k| {
                    let (x, y) = (a.get(k).and_then(|o| o.prim()), b.get(k).and_then(|o| o.prim()));
                    let x = x.or(y.map(Prim::identity)).unwrap_or(Prim::Translate(0.0, 0.0));
                    let y = y.unwrap_or(x.identity());
                    accumulate(x, y)
                })
                .collect()
        } else if let (Some(ma), Some(mb)) = (as_2d(&self.matrix()), as_2d(&over.matrix())) {
            decompose(&ma)
                .into_iter()
                .zip(decompose(&mb))
                .map(|(x, y)| accumulate(x, y))
                .collect()
        } else {
            return self.added(over);
        };
        let mut ops = Ops {
            len: prims.len(),
            ops: [Op::Matrix(transform3d::IDENTITY); MAX_OPS],
        };
        for (k, p) in prims.into_iter().enumerate() {
            ops.ops[k] = Op::Prim(p);
        }
        ops
    }
}

/// Function `b` accumulated onto `a` of the same family.
fn accumulate(a: Prim, b: Prim) -> Prim {
    match (a, b) {
        (Prim::Translate(x, y), Prim::Translate(u, v)) => Prim::Translate(x + u, y + v),
        (Prim::Scale(x, y), Prim::Scale(u, v)) => Prim::Scale(x + u - 1.0, y + v - 1.0),
        (Prim::Rotate(x), Prim::Rotate(u)) => Prim::Rotate(x + u),
        (Prim::Skew(x, y), Prim::Skew(u, v)) => Prim::Skew(x + u, y + v),
        (Prim::TranslateZ(z), Prim::TranslateZ(w)) => Prim::TranslateZ(z + w),
        (Prim::ScaleZ(z), Prim::ScaleZ(w)) => Prim::ScaleZ(z + w - 1.0),
        (Prim::Rotate3d(x, y, z, d), Prim::Rotate3d(u, v, w, e))
            if (x - u).abs() < 1e-6 && (y - v).abs() < 1e-6 && (z - w).abs() < 1e-6 =>
        {
            Prim::Rotate3d(x, y, z, d + e)
        }
        (Prim::Rotate(_), Prim::Rotate3d(..)) | (Prim::Rotate3d(..), Prim::Rotate(_)) => {
            accumulate(a.as_3d(), b.as_3d())
        }
        _ => b,
    }
}

/// The ends of a transition from `from` to `to`, as CSS pairs them: `none` is the other's functions doing
/// nothing; lists whose functions are of the same kinds, the shorter one padded with ones doing nothing, mix
/// function by function; any others (or a pair longer than [`MAX_PRIMS`], or one with a `matrix()`) mix as
/// matrices, each taken apart into a translate, a rotate (turning the short way), a skew and a scale.
pub fn transform_pair(from: &Ops, to: &Ops) -> (TransformValue, TransformValue) {
    let (a, b) = (from.as_slice(), to.as_slice());
    let n = a.len().max(b.len());
    let prim = |o: &Op| match o {
        Op::Prim(p) => Some(*p),
        Op::Matrix(_) => None,
    };
    let paired = n <= MAX_PRIMS
        && a.iter().chain(b).all(|o| prim(o).is_some())
        && a.iter().zip(b).all(|(x, y)| prim(x).map(family) == prim(y).map(family));
    if paired {
        let mut pa = [Prim::Translate(0.0, 0.0); MAX_PRIMS];
        let mut pb = pa;
        for k in 0..n {
            let (x, y) = (a.get(k).and_then(prim), b.get(k).and_then(prim));
            pa[k] = x.or(y.map(Prim::identity)).unwrap_or(Prim::Translate(0.0, 0.0));
            pb[k] = y.or(x.map(Prim::identity)).unwrap_or(Prim::Translate(0.0, 0.0));
            // A turn in the plane mixes with one about another axis as a turn about z.
            if pa[k].kind() != pb[k].kind() {
                (pa[k], pb[k]) = (pa[k].as_3d(), pb[k].as_3d());
            }
        }
        return (TransformValue::of(&pa[..n]), TransformValue::of(&pb[..n]));
    }
    // 3D lists that don't pair up aren't taken apart (see design.md's Status): they change at once.
    let (Some(ma), Some(mb)) = (as_2d(&from.matrix()), as_2d(&to.matrix())) else {
        return (to.value(), to.value());
    };
    let pa = decompose(&ma);
    let mut pb = decompose(&mb);
    // The short way round.
    if let (Prim::Rotate(ra), Prim::Rotate(rb)) = (pa[1], &mut pb[1]) {
        while *rb - ra > 180.0 {
            *rb -= 360.0;
        }
        while *rb - ra < -180.0 {
            *rb += 360.0;
        }
    }
    (TransformValue::of(&pa), TransformValue::of(&pb))
}

/// Its kind, but a turn in the plane and one about an axis are of one: they pair up.
fn family(p: Prim) -> u32 {
    match p.kind() {
        6 => 2,
        k => k,
    }
}

/// A transform's keyframes, `lists`, as values an animation mixes from one to the next: all of the same kinds, so
/// each mixes with the next function by function. Lists whose functions line up (each one's kinds the first of
/// the longest's, as CSS pairs two, padded with ones doing nothing; `none` lines up with any) keep their
/// functions; any others (or ones longer than [`MAX_PRIMS`], or with a `matrix()`) are taken apart as matrices,
/// each turning the short way from the one before.
pub fn transform_stops(lists: &[Ops]) -> Vec<TransformValue> {
    let longest = lists.iter().max_by_key(|o| o.len).map_or(&[][..], Ops::as_slice);
    let lined = longest.len() <= MAX_PRIMS
        && lists.iter().all(|o| {
            o.as_slice()
                .iter()
                .zip(longest)
                .all(|(x, y)| x.prim().is_some() && x.prim().map(family) == y.prim().map(family))
        });
    if lined {
        let none: Vec<Prim> = longest.iter().filter_map(|o| o.prim()).map(Prim::identity).collect();
        let mut stops: Vec<Vec<Prim>> = lists
            .iter()
            .map(|o| {
                let mut p = none.clone();
                for (k, op) in o.as_slice().iter().enumerate() {
                    p[k] = op.prim().unwrap_or(p[k]);
                }
                p
            })
            .collect();
        // Where one stop turns in the plane and another about an axis, every stop's turn there is about an axis.
        for k in 0..none.len() {
            if stops.iter().any(|p| p[k].kind() == 6) {
                for p in &mut stops {
                    p[k] = p[k].as_3d();
                }
            }
        }
        return stops.iter().map(|p| TransformValue::of(p)).collect();
    }
    let mut turned: Option<f32> = None;
    lists
        .iter()
        .map(|o| {
            let mut p = decompose(&o.matrix_2d());
            if let Prim::Rotate(r) = &mut p[1] {
                if let Some(before) = turned {
                    while *r - before > 180.0 {
                        *r -= 360.0;
                    }
                    while *r - before < -180.0 {
                        *r += 360.0;
                    }
                }
                turned = Some(*r);
            }
            TransformValue::of(&p)
        })
        .collect()
}

/// `m` taken apart: a translate, a rotate, a skew along x and a scale, which composed make it again (a matrix
/// that flattens everything, as `scale(0)` does, keeps its translate and as much of the rest as it has).
pub fn decompose(m: &[f32; 6]) -> [Prim; 4] {
    let [a, b, c, d, e, f] = *m;
    let sx = a.hypot(b);
    if sx <= f32::EPSILON {
        return [
            Prim::Translate(e, f),
            Prim::Rotate(0.0),
            Prim::Skew(0.0, 0.0),
            Prim::Scale(0.0, c.hypot(d)),
        ];
    }
    let angle = b.atan2(a);
    // What's left once the rotate is undone: [sx, c'; 0, sy], a skew along x after a scale.
    let shear = (a * c + b * d) / sx;
    let sy = (a * d - b * c) / sx;
    let skew = if sy.abs() <= f32::EPSILON {
        0.0
    } else {
        (shear / sy).atan().to_degrees()
    };
    [
        Prim::Translate(e, f),
        Prim::Rotate(angle.to_degrees()),
        Prim::Skew(skew, 0.0),
        Prim::Scale(sx, sy),
    ]
}

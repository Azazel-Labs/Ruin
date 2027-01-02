//! CSS math functions: `calc()`, `min()`, `max()`, `clamp()`, and the rest of CSS Values' ([`functions`]):
//! lengths, numbers, angles and times worked out from others.
//!
//! An expression that comes to one unit when parsed (`calc(2 * 1.5em)`, `calc(100% / 3)`, `calc(1in - 16px)`)
//! is just that length. Any other is interned for the life of the process as a [`Calc`]: a small stack program
//! in a table that only grows, so that a [`Length`] stays `Copy` and eight bytes. A linear one (without `min()`,
//! `max()`, `clamp()` or another function of a length) is kept as a sum with one term for each unit, so
//! `calc(50% + 1em)` and `calc(1em + 50%)` are the same expression. What doesn't depend on a length
//! (`sin(30deg)`, `pow(2, 3)`) is worked out as it's parsed. Numbers, angles (in degrees) and times (in seconds)
//! come to a number when parsed, so their expressions can only hold absolute lengths.

mod functions;
pub(crate) mod random;
pub(crate) mod tree;

use std::sync::{LazyLock, Mutex, OnceLock};

use crate::hash::SlimMap;

use crate::style::anchor::{self, AnchorFn, AnchorRef};
use crate::style::token::{Tok, lowercase};
use crate::style::values::{Input, Length, LengthCtx, dimension};
use functions::{Binary, Unary};

/// An interned expression. Two equal expressions are the same `Calc`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Calc(u32);

impl std::fmt::Debug for Calc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "calc{:?}", self.program().ops)
    }
}

/// One step of a program, which works on a stack of numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    /// Pushes a length (never a calc), resolved.
    Len(Length),
    Num(f32),
    Add,
    Sub,
    Mul,
    Div,
    /// Pops that many and pushes the least, or the greatest.
    Min(u8),
    Max(u8),
    /// Pops the least, the value and the greatest, and pushes the value between them.
    Clamp,
    /// Pushes an `anchor()` or `anchor-size()`, which only layout resolves.
    Anchor(AnchorRef),
    /// Pops one and pushes a function of it.
    Unary(Unary),
    /// Pops two and pushes a function of them, the one pushed first first.
    Binary(Binary),
    /// Pops that many and pushes the square root of the sum of their squares.
    Hypot(u8),
    /// Pops a value, a start and an end, and pushes where the value is from start to end: clamped to 0 to 1, or
    /// not (`no-clamp`).
    Progress(bool),
    /// Pops a least, a most, a step if it has one, and how far from the first to the second to go, and pushes the
    /// number a `random()` picks there.
    Random(bool),
}

impl Op {
    /// Whether it's a function that keeps an expression of lengths from being a sum of one term for each unit.
    fn nonlinear(&self) -> bool {
        matches!(
            self,
            Op::Min(_)
                | Op::Max(_)
                | Op::Clamp
                | Op::Unary(_)
                | Op::Binary(_)
                | Op::Hypot(_)
                | Op::Progress(_)
                | Op::Random(_)
        )
    }
}

struct Program {
    ops: Box<[Op]>,
    percent: bool,
    viewport: bool,
    linear: bool,
    anchor: bool,
}

/// The most a program's stack holds. Deeper expressions don't parse.
const DEPTH: usize = 16;
/// How deep parentheses and functions may nest.
const NESTING: u32 = 32;

impl Program {
    fn eval(&self, leaf: impl Fn(Length) -> f32) -> f32 {
        self.eval_anchored(&leaf, &|_| None)
    }

    /// [`Program::eval`] with anchor functions `anchor` resolves: NaN when one it can't resolve has no fallback.
    fn eval_anchored(&self, leaf: &dyn Fn(Length) -> f32, anchor: &dyn Fn(AnchorRef) -> Option<f32>) -> f32 {
        match eval_ops(&self.ops, leaf, anchor) {
            Some(v) => finite(v),
            None => f32::NAN,
        }
    }
}

/// What `ops` come to, unclamped (NaN and infinities stay); `None` when an anchor function `anchor` can't resolve
/// has no fallback. Worked in `f64`, so that `100px * sin(30deg)` is 50px.
fn eval_ops(ops: &[Op], leaf: &dyn Fn(Length) -> f32, anchor: &dyn Fn(AnchorRef) -> Option<f32>) -> Option<f64> {
    let mut stack = [0.0f64; DEPTH];
    let mut n = 0;
    let mut invalid = false;
    for op in ops {
        match *op {
            Op::Len(l) => {
                stack[n] = f64::from(leaf(l));
                n += 1;
            }
            Op::Anchor(a) => {
                let v = anchor(a).or_else(|| {
                    Some(match a.get().fallback? {
                        Length::Calc(c) => c.program().eval_anchored(leaf, anchor),
                        l => leaf(l),
                    })
                });
                stack[n] = v.filter(|v| !v.is_nan()).map_or_else(
                    || {
                        invalid = true;
                        0.0
                    },
                    f64::from,
                );
                n += 1;
            }
            Op::Num(v) => {
                stack[n] = f64::from(v);
                n += 1;
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div => {
                n -= 1;
                let b = stack[n];
                let a = &mut stack[n - 1];
                match op {
                    Op::Add => *a += b,
                    Op::Sub => *a -= b,
                    Op::Mul => *a *= b,
                    _ => *a /= b,
                }
            }
            // A NaN argument makes any of these NaN.
            Op::Min(k) | Op::Max(k) => {
                let from = n - k as usize;
                let values = stack[from..n].iter().copied();
                stack[from] = match op {
                    Op::Min(_) => values.fold(f64::INFINITY, |a, b| if b.is_nan() || b < a { b } else { a }),
                    _ => values.fold(f64::NEG_INFINITY, |a, b| if b.is_nan() || b > a { b } else { a }),
                };
                n = from + 1;
            }
            Op::Clamp => {
                n -= 2;
                let (lo, v, hi) = (stack[n - 1], stack[n], stack[n + 1]);
                stack[n - 1] = if lo.is_nan() || v.is_nan() || hi.is_nan() {
                    f64::NAN
                } else {
                    v.min(hi).max(lo)
                };
            }
            Op::Unary(f) => stack[n - 1] = f.apply(stack[n - 1]),
            Op::Binary(f) => {
                n -= 1;
                stack[n - 1] = f.apply(stack[n - 1], stack[n]);
            }
            Op::Hypot(k) => {
                let from = n - k as usize;
                stack[from] = functions::hypot(&stack[from..n]);
                n = from + 1;
            }
            Op::Progress(clamp) => {
                n -= 2;
                stack[n - 1] = functions::progress(stack[n - 1], stack[n], stack[n + 1], clamp);
            }
            Op::Random(stepped) => {
                let from = n - 3 - usize::from(stepped);
                let step = stepped.then(|| stack[from + 2]);
                stack[from] = random::pick(stack[from], stack[from + 1], step, stack[n - 1]);
                n = from + 1;
            }
        }
    }
    (!invalid).then_some(stack[0])
}

/// `v`, or 0 for NaN, and no further than layout can go for infinities.
fn finite(v: f64) -> f32 {
    if v.is_nan() { 0.0 } else { v.clamp(-1e9, 1e9) as f32 }
}

impl Calc {
    fn program(self) -> &'static Program {
        let i = self.0 as usize;
        TABLE[i / CHUNK]
            .get()
            .and_then(|chunk| chunk[i % CHUNK].get())
            .expect("a Calc is made only once its program is in the table")
    }

    /// Whether it has a percentage, which only who lays it out can resolve.
    pub fn has_percent(self) -> bool {
        self.program().percent
    }

    /// Whether it depends on the viewport's size.
    pub fn uses_viewport(self) -> bool {
        self.program().viewport
    }

    /// Whether it has no `min()`, `max()` or `clamp()`, so that it is `a * basis + b` for a percentage basis.
    pub fn is_linear(self) -> bool {
        self.program().linear
    }

    /// Whether it has an `anchor()` or `anchor-size()`, which only layout can resolve.
    pub fn has_anchor(self) -> bool {
        self.program().anchor
    }

    /// Pixels, or `None` when it has a percentage or an anchor function.
    pub fn to_px(self, ctx: &LengthCtx) -> Option<f32> {
        let p = self.program();
        (!p.percent && !p.anchor).then(|| p.eval(|l| l.to_px(ctx).unwrap_or(0.0)))
    }

    /// Pixels, with percentages of `basis`; anchor functions are their fallbacks, and NaN when one has none.
    pub fn resolve(self, basis: f32, ctx: &LengthCtx) -> f32 {
        self.program().eval(|l| l.resolve(basis, ctx))
    }

    /// [`Calc::resolve`] with the anchor functions `anchor` resolves (`None` for one it can't, which is then its
    /// fallback): NaN when one comes to nothing, which makes the property it's in its initial value.
    pub fn resolve_anchored(self, basis: f32, ctx: &LengthCtx, anchor: impl Fn(AnchorRef) -> Option<f32>) -> f32 {
        self.program().eval_anchored(&|l| l.resolve(basis, ctx), &anchor)
    }

    /// What it is with each anchor function `f` maps, or, where `f` gives `None`, its fallback (each fallback mapped
    /// too); `None` when that one has none.
    pub(crate) fn map_anchors(self, f: &dyn Fn(AnchorFn) -> Option<AnchorFn>) -> Option<Length> {
        let p = self.program();
        if !p.anchor {
            return Some(Length::Calc(self));
        }
        let mut ops = Vec::with_capacity(p.ops.len());
        for op in &p.ops {
            let Op::Anchor(a) = *op else {
                ops.push(*op);
                continue;
            };
            let g = a.get();
            let fallback = g.fallback.and_then(|l| match l {
                Length::Calc(c) => c.map_anchors(f),
                l => Some(l),
            });
            match f(g) {
                Some(h) => ops.push(Op::Anchor(AnchorRef::new(AnchorFn { fallback, ..h }))),
                None => match fallback? {
                    Length::Calc(c) => ops.extend_from_slice(&c.program().ops),
                    l => ops.push(Op::Len(l)),
                },
            }
        }
        simplify(ops)
    }

    /// Freeze relative units for explicit inheritance, retaining percentage expressions.
    pub(crate) fn computed(self, ctx: &LengthCtx) -> Length {
        let ops = self
            .program()
            .ops
            .iter()
            .map(|op| match *op {
                Op::Len(l) => Op::Len(l.to_px(ctx).map_or(l, Length::Px)),
                // Its fallback is frozen when layout falls back to it.
                other => other,
            })
            .collect();
        simplify(ops).expect("resolving units preserves a valid length expression")
    }

    /// `max(0, self)`, for properties that can't be negative: CSS clamps a calc there rather than reject it.
    pub(crate) fn at_least_zero(self) -> Option<Length> {
        let p = self.program();
        let mut ops = Vec::with_capacity(p.ops.len() + 2);
        ops.push(Op::Num(0.0));
        ops.extend_from_slice(&p.ops);
        ops.push(Op::Max(2));
        intern(ops)
    }
}

/// A lone `anchor()` or `anchor-size()`, as a length.
pub(crate) fn anchor_length(a: AnchorRef) -> Option<Length> {
    intern(vec![Op::Anchor(a)])
}

/// Normalize a far-edge position to `100% - offset`, retaining relative units and nonlinear math.
/// Evaluate the offset first so this adds no stack depth to an already deep calculation.
pub(crate) fn from_end(offset: Length) -> Option<Length> {
    let mut ops = match offset {
        Length::Calc(c) => c.program().ops.to_vec(),
        value => vec![Op::Len(value)],
    };
    ops.extend([Op::Num(-1.0), Op::Mul, Op::Len(Length::Percent(100.0)), Op::Add]);
    simplify(ops)
}

/// What's left past a stretch `size` long from `start`: `100% - start - size`.
pub(crate) fn left_after(start: Length, size: Length) -> Option<Length> {
    let mut ops = Vec::new();
    for length in [start, size] {
        match length {
            Length::Calc(c) => ops.extend_from_slice(&c.program().ops),
            value => ops.push(Op::Len(value)),
        }
    }
    ops.extend([
        Op::Add,
        Op::Num(-1.0),
        Op::Mul,
        Op::Len(Length::Percent(100.0)),
        Op::Add,
    ]);
    simplify(ops)
}

const CHUNK: usize = 256;
const CHUNKS: usize = 256;

/// Every interned program, by [`Calc`]: chunks that are only ever added, so that reading one takes no lock.
static TABLE: [OnceLock<Box<[OnceLock<Program>]>>; CHUNKS] = [const { OnceLock::new() }; CHUNKS];

/// What's in [`TABLE`], by the programs' ops written as bits.
static INTERNED: LazyLock<Mutex<SlimMap<Box<[u32]>, u32>>> = LazyLock::new(Mutex::default);

/// What a value in an expression is. Percentages are lengths: where a math function is a number, an angle or a
/// time, it can't have one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ty {
    Number,
    Length,
    /// In degrees.
    Angle,
    /// In seconds.
    Time,
}

/// What a math function comes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Value {
    Number(f32),
    Length(Length),
    /// Degrees.
    Angle(f32),
    /// Seconds.
    Time(f32),
}

/// Whether `name` is a math function this parses.
pub(crate) fn is_math(name: &str) -> bool {
    [
        "calc", "min", "max", "clamp", "round", "mod", "rem", "abs", "sign", "sin", "cos", "tan", "asin", "acos",
        "atan", "atan2", "pow", "sqrt", "hypot", "log", "exp", "progress", "random",
    ]
    .iter()
    .any(|f| crate::style::token::name_eq(name, f))
}

/// Parses a math function, next in `i`. `None` (with `i` anywhere) when it isn't one or doesn't parse.
pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<Value> {
    let Some(Tok::Function(name)) = i.next() else {
        return None;
    };
    let args = i.args()?;
    let mut p = Parser::default();
    let ty = p.function(name, args)?;
    (p.most <= DEPTH).then_some(())?;
    if ty == Ty::Length {
        return simplify(p.ops).map(Value::Length);
    }
    // A number, angle or time is worked out now: only absolute lengths (pixels by now) can be in one.
    if p.ops
        .iter()
        .any(|op| matches!(op, Op::Anchor(_)) || matches!(op, Op::Len(l) if !matches!(l, Length::Px(_))))
    {
        return None;
    }
    let v = run(&p.ops, |l| unit(l).1);
    Some(match ty {
        Ty::Angle => Value::Angle(v),
        Ty::Time => Value::Time(v),
        _ => Value::Number(v),
    })
}

/// A context-free number or percentage expression, preserving the percentage type even at zero.
/// Reject length units before simplification: cancelling pixels do not make a percentage valid.
pub(crate) fn number_or_percentage(i: &mut Input<'_, '_>) -> Option<(bool, f32)> {
    let Some(Tok::Function(name)) = i.next() else {
        return None;
    };
    let mut parser = Parser::default();
    let kind = parser.function(name, i.args()?)?;
    if parser.most > DEPTH
        || matches!(kind, Ty::Angle | Ty::Time)
        || parser
            .ops
            .iter()
            .any(|op| matches!(op, Op::Anchor(_)) || matches!(op, Op::Len(l) if !matches!(l, Length::Percent(_))))
    {
        return None;
    }
    Some((kind == Ty::Length, run(&parser.ops, |l| unit(l).1)))
}

/// What `ops`, with no anchor functions, come to, as [`finite`] makes it.
fn run(ops: &[Op], leaf: impl Fn(Length) -> f32) -> f32 {
    finite(run_raw(ops, leaf))
}

/// [`run`], unclamped.
fn run_raw(ops: &[Op], leaf: impl Fn(Length) -> f32) -> f64 {
    eval_ops(ops, &leaf, &|_| None).unwrap_or(f64::NAN)
}

/// The units a linear expression is a sum of, each a term.
const UNITS: usize = 22;

fn unit(l: Length) -> (usize, f32) {
    match l {
        Length::Px(v) => (0, v),
        Length::Percent(v) => (1, v),
        Length::Em(v) => (2, v),
        Length::Rem(v) => (3, v),
        Length::Vw(v) => (4, v),
        Length::Vh(v) => (5, v),
        Length::Vmin(v) => (6, v),
        Length::Vmax(v) => (7, v),
        Length::Lh(v) => (8, v),
        Length::Rlh(v) => (9, v),
        Length::Cqw(v) => (10, v),
        Length::Cqh(v) => (11, v),
        Length::Cqmin(v) => (12, v),
        Length::Cqmax(v) => (13, v),
        Length::Ex(v) => (14, v),
        Length::Ch(v) => (15, v),
        Length::Cap(v) => (16, v),
        Length::Ic(v) => (17, v),
        Length::Rex(v) => (18, v),
        Length::Rch(v) => (19, v),
        Length::Rcap(v) => (20, v),
        Length::Ric(v) => (21, v),
        Length::Calc(_) => unreachable!("a program's lengths aren't calcs"),
    }
}

fn of_unit(u: usize, v: f32) -> Length {
    [
        Length::Px,
        Length::Percent,
        Length::Em,
        Length::Rem,
        Length::Vw,
        Length::Vh,
        Length::Vmin,
        Length::Vmax,
        Length::Lh,
        Length::Rlh,
        Length::Cqw,
        Length::Cqh,
        Length::Cqmin,
        Length::Cqmax,
        Length::Ex,
        Length::Ch,
        Length::Cap,
        Length::Ic,
        Length::Rex,
        Length::Rch,
        Length::Rcap,
        Length::Ric,
    ][u](v)
}

/// A length expression as a length: one unit if it comes to that, else interned.
fn simplify(ops: Vec<Op>) -> Option<Length> {
    if ops.iter().any(|op| matches!(op, Op::Anchor(_))) {
        return intern(ops);
    }
    if ops.iter().any(Op::nonlinear) {
        // Absolute lengths alone come to pixels.
        if ops
            .iter()
            .all(|op| !matches!(op, Op::Len(l) if !matches!(l, Length::Px(_))))
        {
            return Some(Length::Px(run(&ops, |l| unit(l).1)));
        }
        return intern(ops);
    }
    // A linear expression is a sum of one term for each unit: each term is what it comes to with that unit 1 and
    // the others 0.
    let mut terms = Vec::new();
    for u in 0..UNITS {
        if !ops.iter().any(|op| matches!(*op, Op::Len(l) if unit(l).0 == u)) {
            continue;
        }
        let c = run(&ops, |l| {
            let (k, v) = unit(l);
            if k == u { v } else { 0.0 }
        });
        if c != 0.0 {
            terms.push(of_unit(u, c));
        }
    }
    match terms[..] {
        [] => Some(Length::ZERO),
        [l] => Some(l),
        _ => {
            let mut ops = Vec::with_capacity(terms.len() * 2);
            for (k, l) in terms.into_iter().enumerate() {
                ops.push(Op::Len(l));
                if k > 0 {
                    ops.push(Op::Add);
                }
            }
            intern(ops)
        }
    }
}

/// The [`Calc`] of `ops`, interned; `None` once the table is full.
fn intern(ops: Vec<Op>) -> Option<Length> {
    let mut key = Vec::with_capacity(ops.len() * 2);
    for op in &ops {
        let (tag, v) = match *op {
            Op::Len(l) => {
                let (u, v) = unit(l);
                (u as u32, v)
            }
            Op::Num(v) => (16, v),
            Op::Add => (17, 0.0),
            Op::Sub => (18, 0.0),
            Op::Mul => (19, 0.0),
            Op::Div => (20, 0.0),
            Op::Min(k) => (21 + 256 * k as u32, 0.0),
            Op::Max(k) => (22 + 256 * k as u32, 0.0),
            Op::Clamp => (23, 0.0),
            Op::Anchor(a) => (24, f32::from_bits(a.bits())),
            Op::Unary(f) => (25 + 256 * f as u32, 0.0),
            Op::Binary(f) => (26 + 256 * f.bits(), 0.0),
            Op::Hypot(k) => (27 + 256 * k as u32, 0.0),
            Op::Progress(clamp) => (28 + 256 * clamp as u32, 0.0),
            Op::Random(stepped) => (29 + 256 * stepped as u32, 0.0),
        };
        key.extend([tag, v.to_bits()]);
    }
    let mut interned = INTERNED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&id) = interned.get(&key[..]) {
        return Some(Length::Calc(Calc(id)));
    }
    let id = interned.len();
    if id >= CHUNK * CHUNKS {
        return None;
    }
    let program = Program {
        percent: ops.iter().any(|op| matches!(op, Op::Len(Length::Percent(_)))),
        viewport: ops.iter().any(|op| {
            matches!(
                op,
                Op::Len(
                    Length::Vw(_)
                        | Length::Vh(_)
                        | Length::Vmin(_)
                        | Length::Vmax(_)
                        | Length::Cqw(_)
                        | Length::Cqh(_)
                        | Length::Cqmin(_)
                        | Length::Cqmax(_)
                )
            )
        }),
        linear: !ops.iter().any(|op| op.nonlinear() || matches!(op, Op::Anchor(_))),
        anchor: ops.iter().any(|op| matches!(op, Op::Anchor(_))),
        ops: ops.into(),
    };
    let chunk = TABLE[id / CHUNK].get_or_init(|| (0..CHUNK).map(|_| OnceLock::new()).collect());
    if chunk[id % CHUNK].set(program).is_err() {
        return None;
    }
    interned.insert(key.into(), id as u32);
    Some(Length::Calc(Calc(id as u32)))
}

/// The length in `fit-content()`. Its unit and four bytes of value fit alongside the
/// tag of [`Length`] in a `Size`, so a style's seven sizes still take eight bytes each.
/// A calculation keeps its existing handle. A plain length needs no interned program.
#[derive(Clone, Copy, PartialEq)]
pub struct SizeLimit {
    unit: u8,
    value: [u8; 4],
}

impl From<Length> for SizeLimit {
    fn from(length: Length) -> Self {
        let (unit, bits) = if let Length::Calc(c) = length {
            (UNITS, c.0)
        } else {
            let (u, v) = unit(length);
            (u, v.to_bits())
        };
        Self {
            unit: unit as u8,
            value: bits.to_ne_bytes(),
        }
    }
}

impl SizeLimit {
    /// The argument as a length, including percentages and calculations.
    pub fn length(self) -> Length {
        let unit = self.unit as usize;
        if unit == UNITS {
            Length::Calc(Calc(u32::from_ne_bytes(self.value)))
        } else {
            of_unit(unit, f32::from_ne_bytes(self.value))
        }
    }
}

impl std::fmt::Debug for SizeLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.length().fmt(f)
    }
}

// A cooked page must carry the program of a calculation, never an index into this process's table.
impl crate::cook::wire::Wire for SizeLimit {
    fn write(&self, w: &mut crate::cook::wire::Writer<'_>) {
        self.length().write(w);
    }
    fn read(r: &mut crate::cook::wire::Reader<'_>) -> Option<Self> {
        Length::read(r).map(Self::from)
    }
}

/// Its unit, then how many.
impl crate::cook::wire::Wire for Length {
    fn write(&self, w: &mut crate::cook::wire::Writer<'_>) {
        if let Length::Calc(c) = self {
            w.count(UNITS as u32);
            return c.write(w);
        }
        let (u, v) = unit(*self);
        w.count(u as u32);
        v.write(w);
    }
    fn read(r: &mut crate::cook::wire::Reader<'_>) -> Option<Self> {
        match r.count()? as usize {
            UNITS => Some(Length::Calc(<_>::read(r)?)),
            u if u < UNITS => Some(of_unit(u, <_>::read(r)?)),
            _ => None,
        }
    }
}

/// As its program, interned again by whoever reads it.
impl crate::cook::wire::Wire for Calc {
    fn write(&self, w: &mut crate::cook::wire::Writer<'_>) {
        let ops = &self.program().ops;
        w.count(ops.len() as u32);
        ops.iter().for_each(|op| op.write(w));
    }
    fn read(r: &mut crate::cook::wire::Reader<'_>) -> Option<Self> {
        match intern(Vec::read(r)?) {
            Some(Length::Calc(c)) => Some(c),
            // The table is full, where the parser refuses the declaration.
            _ => None,
        }
    }
}

crate::cook::wire::wire! {
    enum Op {
        Len(a), Num(a), Add, Sub, Mul, Div, Min(a), Max(a), Clamp, Anchor(a), Unary(a), Binary(a), Hypot(a), Progress(a),
        Random(a)
    }
}

#[derive(Default)]
struct Parser {
    ops: Vec<Op>,
    depth: usize,
    most: usize,
    nesting: u32,
}

impl Parser {
    fn push(&mut self, op: Op) {
        match op {
            Op::Len(_) | Op::Num(_) | Op::Anchor(_) => {
                self.depth += 1;
                self.most = self.most.max(self.depth);
            }
            Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Binary(_) => self.depth -= 1,
            Op::Min(k) | Op::Max(k) | Op::Hypot(k) => self.depth -= k as usize - 1,
            Op::Clamp | Op::Progress(_) => self.depth -= 2,
            Op::Random(stepped) => self.depth -= 2 + usize::from(stepped),
            Op::Unary(_) => {}
        }
        self.ops.push(op);
    }

    /// A math function's arguments.
    fn function(&mut self, name: &str, mut args: Input<'_, '_>) -> Option<Ty> {
        self.nesting += 1;
        if self.nesting > NESTING {
            return None;
        }
        let start = self.ops.len();
        let name = lowercase(name);
        let ty = match name.as_str() {
            "calc" => {
                let ty = self.sum(&mut args)?;
                args.at_end().then_some(ty)?
            }
            "min" | "max" | "clamp" => {
                let (n, ty) = self.same(&mut args)?;
                self.push(match name.as_str() {
                    "min" => Op::Min(n),
                    "max" => Op::Max(n),
                    _ if n == 3 => Op::Clamp,
                    _ => return None,
                });
                ty
            }
            "random" => self.random(&mut args)?,
            name => self.other(name, args)?,
        };
        self.nesting -= 1;
        self.fold(start)?;
        Some(ty)
    }

    /// Comma-separated arguments of one type: how many (at least one), and the type.
    fn same(&mut self, args: &mut Input<'_, '_>) -> Option<(u8, Ty)> {
        if functions::trailing_comma(args) {
            return None;
        }
        let (mut n, mut ty) = (0u8, None);
        while !args.at_end() {
            let mut part = args.until_comma();
            let t = self.sum(&mut part)?;
            if !part.at_end() || ty.is_some_and(|ty| ty != t) || n == u8::MAX {
                return None;
            }
            (n, ty) = (n + 1, Some(t));
        }
        Some((n, ty?))
    }

    /// Works out the ops from `start` on now if they don't depend on a length: `sin(30deg)` is a number, and
    /// `calc(50% * pow(2, 3))` stays a sum of terms. `None` if they'd need too deep a stack.
    fn fold(&mut self, start: usize) -> Option<()> {
        let ops = &self.ops[start..];
        if ops.len() > 1 && !ops.iter().any(|op| matches!(op, Op::Len(_) | Op::Anchor(_))) {
            (self.most <= DEPTH).then_some(())?;
            let v = run_raw(ops, |_| 0.0) as f32;
            self.ops.truncate(start);
            self.ops.push(Op::Num(v));
        }
        Some(())
    }

    fn sum(&mut self, i: &mut Input<'_, '_>) -> Option<Ty> {
        let ty = self.product(i)?;
        loop {
            let op = match i.peek() {
                Some(Tok::Delim('+')) => Op::Add,
                Some(Tok::Delim('-')) => Op::Sub,
                _ => return Some(ty),
            };
            // A hex escape's terminator is part of its token, not separating whitespace.
            // CSS calc sums require actual whitespace tokens on both sides of + and -.
            if i.pos == 0
                || i.toks[i.pos - 1].tok != Tok::Whitespace
                || i.toks.get(i.pos + 1).is_none_or(|t| t.tok != Tok::Whitespace)
            {
                return None;
            }
            i.next();
            if self.product(i)? != ty {
                return None;
            }
            self.push(op);
        }
    }

    fn product(&mut self, i: &mut Input<'_, '_>) -> Option<Ty> {
        let mut ty = self.value(i)?;
        loop {
            match i.peek() {
                Some(Tok::Delim('*')) => {
                    i.next();
                    // Only one side can have a unit: CSS's typed arithmetic beyond that isn't supported.
                    let t = self.value(i)?;
                    if ty != Ty::Number && t != Ty::Number {
                        return None;
                    }
                    self.push(Op::Mul);
                    if t != Ty::Number {
                        ty = t;
                    }
                }
                Some(Tok::Delim('/')) => {
                    i.next();
                    if self.value(i)? != Ty::Number {
                        return None;
                    }
                    self.push(Op::Div);
                }
                _ => return Some(ty),
            }
        }
    }

    fn value(&mut self, i: &mut Input<'_, '_>) -> Option<Ty> {
        match i.next()? {
            Tok::Number(v) => {
                self.push(Op::Num(v));
                Some(Ty::Number)
            }
            Tok::Percentage(v) => {
                self.push(Op::Len(Length::Percent(v)));
                Some(Ty::Length)
            }
            Tok::Dimension(v, u) => match functions::angle_or_time(v, u) {
                Some((v, ty)) => {
                    self.push(Op::Num(v));
                    Some(ty)
                }
                None => {
                    self.push(Op::Len(dimension(v, u)?));
                    Some(Ty::Length)
                }
            },
            Tok::Ident(s) => {
                let v = match lowercase(s).as_str() {
                    "pi" => std::f32::consts::PI,
                    "e" => std::f32::consts::E,
                    "infinity" => f32::INFINITY,
                    "-infinity" => f32::NEG_INFINITY,
                    "nan" => f32::NAN,
                    _ => return None,
                };
                self.push(Op::Num(v));
                Some(Ty::Number)
            }
            Tok::LParen => {
                let mut inner = i.args()?;
                self.nesting += 1;
                if self.nesting > NESTING {
                    return None;
                }
                let ty = self.sum(&mut inner)?;
                self.nesting -= 1;
                inner.at_end().then_some(ty)
            }
            Tok::Function(name) if is_math(name) => {
                let args = i.args()?;
                self.function(name, args)
            }
            Tok::Function(name) if anchor::is_anchor(name) => {
                let args = i.args()?;
                self.push(Op::Anchor(anchor::parse(name, args)?));
                Some(Ty::Length)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;

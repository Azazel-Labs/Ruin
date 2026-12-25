//! The math functions of CSS Values beyond `calc()`, `min()`, `max()` and `clamp()`: stepped values (`round()`,
//! `mod()`, `rem()`), signs (`abs()`, `sign()`), trigonometry (`sin()` to `atan2()`), exponents (`pow()`,
//! `sqrt()`, `hypot()`, `log()`, `exp()`) and `progress()`. Each checks its arguments' types as CSS does, and
//! works in `f64` with CSS's answers for zeros, infinities and NaN.

use super::{Op, Parser, Ty};
use crate::style::token::{Tok, lowercase};
use crate::style::values::Input;

/// A function of one value, which [`Op::Unary`] applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unary {
    Abs,
    Sign,
    /// Of degrees.
    Sin,
    Cos,
    Tan,
    /// To degrees.
    Asin,
    Acos,
    Atan,
    Sqrt,
    Exp,
    Ln,
}

impl Unary {
    pub(super) fn apply(self, v: f64) -> f64 {
        match self {
            Unary::Abs => v.abs(),
            // Zeros keep their sign, and NaN stays.
            Unary::Sign => {
                if v == 0.0 || v.is_nan() {
                    v
                } else {
                    v.signum()
                }
            }
            Unary::Sin => v.to_radians().sin(),
            Unary::Cos => v.to_radians().cos(),
            // At its asymptotes, tan() is infinite rather than merely huge.
            Unary::Tan => match v.rem_euclid(360.0) {
                90.0 => f64::INFINITY,
                270.0 => f64::NEG_INFINITY,
                _ => v.to_radians().tan(),
            },
            Unary::Asin => v.asin().to_degrees(),
            Unary::Acos => v.acos().to_degrees(),
            Unary::Atan => v.atan().to_degrees(),
            Unary::Sqrt => v.sqrt(),
            Unary::Exp => v.exp(),
            Unary::Ln => v.ln(),
        }
    }
}

/// How `round()` picks a multiple.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Strategy {
    /// The nearer, the greater when they're as near.
    Nearest,
    Up,
    Down,
    ToZero,
}

/// A function of two values, which [`Op::Binary`] applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Binary {
    Pow,
    /// `log(value, base)`.
    Log,
    /// Of `y` and `x`, to degrees.
    Atan2,
    Mod,
    Rem,
    Round(Strategy),
}

impl Binary {
    /// Different for each function, for interning.
    pub(super) fn bits(self) -> u32 {
        match self {
            Binary::Pow => 0,
            Binary::Log => 1,
            Binary::Atan2 => 2,
            Binary::Mod => 3,
            Binary::Rem => 4,
            Binary::Round(s) => 5 + s as u32,
        }
    }

    pub(super) fn apply(self, a: f64, b: f64) -> f64 {
        match self {
            Binary::Pow => a.powf(b),
            Binary::Log => a.ln() / b.ln(),
            Binary::Atan2 => a.atan2(b).to_degrees(),
            // The sign of the divisor; an infinite divisor leaves a value of its sign as it is.
            Binary::Mod => {
                if b == 0.0 || a.is_infinite() {
                    f64::NAN
                } else if b.is_infinite() {
                    if a.is_sign_negative() == b.is_sign_negative() {
                        a
                    } else {
                        f64::NAN
                    }
                } else {
                    let m = a - b * (a / b).floor();
                    // Rounding can land on the divisor itself.
                    if m.abs() >= b.abs() { m - b } else { m }
                }
            }
            // The sign of the value: as `%` has it, NaN for a zero divisor or an infinite value.
            Binary::Rem => a % b,
            Binary::Round(s) => round(s, a, b),
        }
    }
}

/// `round(s, a, b)`, as CSS Values has it for zeros and infinities.
fn round(s: Strategy, a: f64, b: f64) -> f64 {
    if b == 0.0 || a.is_nan() || b.is_nan() || (a.is_infinite() && b.is_infinite()) {
        return f64::NAN;
    }
    if a.is_infinite() {
        return a;
    }
    let zero = if a.is_sign_negative() { -0.0 } else { 0.0 };
    if b.is_infinite() {
        return match s {
            Strategy::Nearest | Strategy::ToZero => zero,
            Strategy::Up if a > 0.0 => f64::INFINITY,
            Strategy::Down if a < 0.0 => f64::NEG_INFINITY,
            Strategy::Up | Strategy::Down if a == 0.0 => a,
            _ => zero,
        };
    }
    let step = b.abs();
    let lower = (a / step).floor() * step;
    if lower == a {
        return a;
    }
    let upper = lower + step;
    match s {
        Strategy::Nearest if a - lower < upper - a => lower,
        Strategy::Nearest | Strategy::Up => upper,
        Strategy::Down => lower,
        Strategy::ToZero if a > 0.0 => lower,
        Strategy::ToZero => upper,
    }
}

/// `hypot()` of `values`: NaN if one is, else infinite if one is.
pub(super) fn hypot(values: &[f64]) -> f64 {
    if values.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    values.iter().map(|v| v * v).sum::<f64>().sqrt()
}

/// `progress(value, start, end)`: 0 at the start and 1 at the end, clamped to them unless not `clamp`.
pub(super) fn progress(value: f64, start: f64, end: f64, clamp: bool) -> f64 {
    let p = if start == end {
        match value.partial_cmp(&start) {
            _ if clamp => 0.0,
            Some(std::cmp::Ordering::Less) => f64::NEG_INFINITY,
            Some(std::cmp::Ordering::Greater) => f64::INFINITY,
            Some(std::cmp::Ordering::Equal) => 0.0,
            None => f64::NAN,
        }
    } else {
        (value - start) / (end - start)
    };
    if clamp && !p.is_nan() { p.clamp(0.0, 1.0) } else { p }
}

/// A dimension that's an angle (in degrees) or a time (in seconds), with its type.
pub(super) fn angle_or_time(v: f32, unit: &str) -> Option<(f32, Ty)> {
    Some(match lowercase(unit).as_str() {
        "deg" => (v, Ty::Angle),
        "rad" => (v.to_degrees(), Ty::Angle),
        "grad" => (v * 0.9, Ty::Angle),
        "turn" => (v * 360.0, Ty::Angle),
        "s" => (v, Ty::Time),
        "ms" => (v / 1000.0, Ty::Time),
        _ => return None,
    })
}

impl Parser {
    /// A math function other than `calc()`, `min()`, `max()` and `clamp()`, `name` in lowercase, with its
    /// arguments: its ops pushed, and its type.
    pub(super) fn other(&mut self, name: &str, mut args: Input<'_, '_>) -> Option<Ty> {
        // `round()` may start with how it rounds, and `progress()` with `no-clamp`.
        let mut strategy = Strategy::Nearest;
        let mut clamp = true;
        if name == "round"
            && let Some(Tok::Ident(s)) = args.peek()
        {
            strategy = match lowercase(s).as_str() {
                "nearest" => Strategy::Nearest,
                "up" => Strategy::Up,
                "down" => Strategy::Down,
                "to-zero" => Strategy::ToZero,
                _ => return None,
            };
            args.next();
            args.eat(Tok::Comma).then_some(())?;
        }
        if name == "progress" && args.eat_ident("no-clamp") {
            clamp = false;
        }
        let types = self.types(&mut args)?;
        let same = types.windows(2).all(|w| w[0] == w[1]);
        use Ty::{Angle, Number};
        let (op, ty) = match (name, &types[..]) {
            ("abs", &[t]) => (Op::Unary(Unary::Abs), t),
            ("sign", [_]) => (Op::Unary(Unary::Sign), Number),
            ("sin" | "cos" | "tan", &[t @ (Number | Angle)]) => {
                // A number is radians.
                if t == Number {
                    self.push(Op::Num(180.0 / std::f32::consts::PI));
                    self.push(Op::Mul);
                }
                let f = match name {
                    "sin" => Unary::Sin,
                    "cos" => Unary::Cos,
                    _ => Unary::Tan,
                };
                (Op::Unary(f), Number)
            }
            ("asin", [Number]) => (Op::Unary(Unary::Asin), Angle),
            ("acos", [Number]) => (Op::Unary(Unary::Acos), Angle),
            ("atan", [Number]) => (Op::Unary(Unary::Atan), Angle),
            ("atan2", [_, _]) if same => (Op::Binary(Binary::Atan2), Angle),
            ("pow", [Number, Number]) => (Op::Binary(Binary::Pow), Number),
            ("sqrt", [Number]) => (Op::Unary(Unary::Sqrt), Number),
            ("exp", [Number]) => (Op::Unary(Unary::Exp), Number),
            ("log", [Number]) => (Op::Unary(Unary::Ln), Number),
            ("log", [Number, Number]) => (Op::Binary(Binary::Log), Number),
            ("hypot", &[t, ..]) if same && types.len() <= u8::MAX as usize => (Op::Hypot(types.len() as u8), t),
            ("mod", &[t, _]) if same => (Op::Binary(Binary::Mod), t),
            ("rem", &[t, _]) if same => (Op::Binary(Binary::Rem), t),
            // Only a number can leave out its step, which is then 1.
            ("round", [Number]) => {
                self.push(Op::Num(1.0));
                (Op::Binary(Binary::Round(strategy)), Number)
            }
            ("round", &[t, _]) if same => (Op::Binary(Binary::Round(strategy)), t),
            ("progress", [_, _, _]) if same => (Op::Progress(clamp), Number),
            _ => return None,
        };
        self.push(op);
        Some(ty)
    }

    /// Comma-separated arguments, each a sum: their types.
    fn types(&mut self, args: &mut Input<'_, '_>) -> Option<Vec<Ty>> {
        if trailing_comma(args) {
            return None;
        }
        let mut types = Vec::new();
        while !args.at_end() {
            let mut part = args.until_comma();
            types.push(self.sum(&mut part)?);
            part.at_end().then_some(())?;
        }
        Some(types)
    }
}

/// Whether the last of `args` is a comma, which leaves an argument out.
pub(super) fn trailing_comma(args: &Input<'_, '_>) -> bool {
    args.toks[args.pos..]
        .iter()
        .rev()
        .find(|t| t.tok != Tok::Whitespace)
        .is_some_and(|t| t.tok == Tok::Comma)
}

crate::style::compiled::wire::wire! {
    enum Unary { Abs, Sign, Sin, Cos, Tan, Asin, Acos, Atan, Sqrt, Exp, Ln }
    enum Strategy { Nearest, Up, Down, ToZero }
    enum Binary { Pow, Log, Atan2, Mod, Rem, Round(a) }
}

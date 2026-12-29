//! A registered property's computed value: parsed against its syntax, written back as text (what `var()`
//! substitutes), and mixed for transitions and animations.

use std::fmt::Write;
use std::sync::Arc;

use super::syntax::{Component, Multiplier, Syntax, Term, wide};
use crate::style::token::{Tok, lowercase, name_value, tokenize, unescape};
use crate::style::transition::mix_color;
use crate::style::values::{Color, ColorValue, FontUnits, Input, Length, LengthCtx};

/// A computed value of a registered property.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A `'*'` property's: its tokens as written, `var()`s substituted.
    Raw(Arc<str>),
    One(Item),
    /// A `+` (space) or `#` (comma) list.
    List(Arc<[Item]>, Multiplier),
}

/// One computed value of a data type: lengths in pixels, angles in degrees, times in seconds, resolutions in
/// dots per pixel.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Length(f32),
    Percentage(f32),
    /// A `<length-percentage>` of both: pixels plus a percentage.
    Mixed(f32, f32),
    Number(f32),
    Integer(i32),
    Angle(f32),
    Time(f32),
    Resolution(f32),
    Color(ColorValue),
    Ident(Arc<str>),
    /// What's in its quotes.
    String(Arc<str>),
}

/// Why a value isn't one of a syntax's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalid {
    /// It doesn't match the syntax.
    NoMatch,
    /// It has a length that depends on the element (`em`, `vw` and the like), or a system color, which follows its color
    /// scheme, where none is known.
    Dependent,
}

impl Syntax {
    /// `text` as a computed value of this syntax, its relative lengths of `ctx`; with no `ctx`, a value with a
    /// relative length or a system color is [`Invalid::Dependent`] (what `initial-value` must not be).
    pub fn compute(&self, text: &str, ctx: Option<&LengthCtx>) -> Result<Value, Invalid> {
        if ctx.is_some() {
            return self.read(text, ctx);
        }
        let (value, system) = crate::style::media::system_colors::asked(|| self.read(text, ctx));
        match system && value.is_ok() {
            true => Err(Invalid::Dependent),
            false => value,
        }
    }

    fn read(&self, text: &str, ctx: Option<&LengthCtx>) -> Result<Value, Invalid> {
        let terms = match self {
            Syntax::Universal => return Ok(Value::Raw(Arc::from(text.trim()))),
            Syntax::Terms(terms) => terms,
        };
        let toks = tokenize(text);
        let mut dependent = false;
        for term in terms.iter() {
            let mut input = Input::new(&toks);
            match term_value(term, &mut input, ctx) {
                Ok(v) if input.at_end() => return Ok(v),
                Err(Invalid::Dependent) => dependent = true,
                _ => {}
            }
        }
        Err(if dependent {
            Invalid::Dependent
        } else {
            Invalid::NoMatch
        })
    }
}

fn term_value(term: &Term, input: &mut Input<'_, '_>, ctx: Option<&LengthCtx>) -> Result<Value, Invalid> {
    let first = item(&term.component, input, ctx)?;
    if term.multiplier == Multiplier::One {
        return Ok(Value::One(first));
    }
    let mut items = vec![first];
    loop {
        if term.multiplier == Multiplier::Comma && !input.eat(Tok::Comma) {
            break;
        }
        if term.multiplier == Multiplier::Space && input.at_end() {
            break;
        }
        items.push(item(&term.component, input, ctx)?);
    }
    Ok(Value::List(items.into(), term.multiplier))
}

/// Two contexts that differ in everything: a length that comes to the same in both doesn't depend on either.
const PROBES: [LengthCtx; 2] = [
    LengthCtx {
        font_size: 16.0,
        line_height: 20.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: FontUnits::DEFAULT,
        root_units: FontUnits::DEFAULT,
    },
    LengthCtx {
        font_size: 13.0,
        line_height: 17.0,
        root_font_size: 11.0,
        root_line_height: 19.0,
        viewport: (1031.0, 707.0),
        container: (311.0, 277.0),
        units: FontUnits {
            ex: 0.41,
            ch: 0.63,
            cap: 0.59,
            ic: 0.87,
        },
        root_units: FontUnits {
            ex: 0.43,
            ch: 0.67,
            cap: 0.61,
            ic: 0.89,
        },
    },
];

/// `l` in pixels and percent (of a basis), of `ctx` or, with none, only if it's the same in any.
fn length(l: Length, ctx: Option<&LengthCtx>) -> Result<(f32, f32), Invalid> {
    let split = |ctx: &LengthCtx| -> Option<(f32, f32)> {
        match l {
            Length::Percent(p) => Some((0.0, p)),
            Length::Calc(c) if c.has_percent() => {
                // A sum of pixels and a percentage, or nothing Ruin keeps as one.
                if !c.is_linear() {
                    return None;
                }
                let px = c.resolve(0.0, ctx);
                Some((px, c.resolve(100.0, ctx) - px))
            }
            l => Some((l.to_px(ctx)?, 0.0)),
        }
    };
    match ctx {
        Some(ctx) => split(ctx).ok_or(Invalid::NoMatch),
        None => {
            let a = split(&PROBES[0]).ok_or(Invalid::NoMatch)?;
            let b = split(&PROBES[1]).ok_or(Invalid::NoMatch)?;
            if a == b { Ok(a) } else { Err(Invalid::Dependent) }
        }
    }
}

fn item(component: &Component, i: &mut Input<'_, '_>, ctx: Option<&LengthCtx>) -> Result<Item, Invalid> {
    let save = i.pos;
    let found = match component {
        Component::Length => match i.length() {
            Some(l) if !l.has_percent() => Some(Item::Length(length(l, ctx)?.0)),
            _ => None,
        },
        Component::LengthPercentage => match i.length() {
            Some(l) => Some(match length(l, ctx)? {
                (px, 0.0) if !l.has_percent() => Item::Length(px),
                (0.0, pct) => Item::Percentage(pct),
                (px, pct) => Item::Mixed(px, pct),
            }),
            None => None,
        },
        Component::Percentage => match i.peek() {
            Some(Tok::Percentage(v)) => {
                i.pos += 1;
                Some(Item::Percentage(v))
            }
            _ => None,
        },
        Component::Number => i.number().map(Item::Number),
        Component::Integer => i.integer().map(Item::Integer),
        Component::Angle => i.angle().map(Item::Angle),
        Component::Time => i.time().map(Item::Time),
        Component::Resolution => match i.peek() {
            Some(Tok::Dimension(v, unit)) => {
                let dppx = match lowercase(unit).as_ref() {
                    "dppx" | "x" => Some(v),
                    "dpi" => Some(v / 96.0),
                    "dpcm" => Some(v * 2.54 / 96.0),
                    _ => None,
                };
                if dppx.is_some() {
                    i.pos += 1;
                }
                dppx.map(Item::Resolution)
            }
            _ => None,
        },
        Component::Color => i.color().map(Item::Color),
        Component::CustomIdent => match i.peek() {
            Some(Tok::Ident(s)) if !wide(&name_value(s)) => {
                i.pos += 1;
                Some(Item::Ident(Arc::from(name_value(s).as_ref())))
            }
            _ => None,
        },
        Component::String => match i.peek() {
            Some(Tok::Str(s)) => {
                i.pos += 1;
                Some(Item::String(unescape(s).into()))
            }
            _ => None,
        },
        Component::Ident(k) => match i.peek() {
            Some(Tok::Ident(s)) if name_value(s) == **k => {
                i.pos += 1;
                Some(Item::Ident(k.clone()))
            }
            _ => None,
        },
    };
    found.ok_or_else(|| {
        i.pos = save;
        Invalid::NoMatch
    })
}

/// A number as CSS text, to a thousandth: what's written back for `var()` to substitute.
fn number(out: &mut String, v: f32) {
    let v = if v.is_finite() {
        (v * 1000.0).round() / 1000.0
    } else {
        0.0
    };
    // Not `-0`.
    let v = if v == 0.0 { 0.0 } else { v };
    let _ = write!(out, "{v}");
}

impl Item {
    fn write(&self, out: &mut String) {
        match self {
            Item::Length(v) => {
                number(out, *v);
                out.push_str("px");
            }
            Item::Percentage(v) => {
                number(out, *v);
                out.push('%');
            }
            Item::Mixed(px, pct) => {
                out.push_str("calc(");
                number(out, *px);
                out.push_str("px + ");
                number(out, *pct);
                out.push_str("%)");
            }
            Item::Number(v) => number(out, *v),
            Item::Integer(v) => {
                let _ = write!(out, "{v}");
            }
            Item::Angle(v) => {
                number(out, *v);
                out.push_str("deg");
            }
            Item::Time(v) => {
                number(out, *v);
                out.push('s');
            }
            Item::Resolution(v) => {
                number(out, *v);
                out.push_str("dppx");
            }
            Item::Color(ColorValue::CurrentColor) => out.push_str("currentcolor"),
            Item::Color(ColorValue::Color(c)) => color(out, *c),
            Item::Ident(s) => out.push_str(s),
            Item::String(s) => out.push_str(&string(s)),
        }
    }

    /// `self` `t` of the way to `other`, or `None` where the two don't interpolate (they flip halfway).
    fn mix(&self, other: &Item, t: f32) -> Option<Item> {
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Some(match (self, other) {
            (Item::Length(a), Item::Length(b)) => Item::Length(lerp(*a, *b)),
            (Item::Percentage(a), Item::Percentage(b)) => Item::Percentage(lerp(*a, *b)),
            (Item::Number(a), Item::Number(b)) => Item::Number(lerp(*a, *b)),
            // As reals, then to the nearest integer, halves up.
            (Item::Integer(a), Item::Integer(b)) => {
                Item::Integer((f64::from(*a) + (f64::from(*b) - f64::from(*a)) * f64::from(t) + 0.5).floor() as i32)
            }
            (Item::Angle(a), Item::Angle(b)) => Item::Angle(lerp(*a, *b)),
            (Item::Time(a), Item::Time(b)) => Item::Time(lerp(*a, *b)),
            (Item::Resolution(a), Item::Resolution(b)) => Item::Resolution(lerp(*a, *b)),
            (Item::Color(ColorValue::Color(a)), Item::Color(ColorValue::Color(b))) => {
                Item::Color(ColorValue::Color(mix_color(*a, *b, t)))
            }
            // A length against a percentage would be a new `calc()` each frame: they flip instead.
            _ => return None,
        })
    }
}

/// A computed color: `rgb()` in sRGB's gamut, `color(srgb)` past it.
fn color(out: &mut String, c: Color) {
    let inside = [c.r, c.g, c.b].iter().all(|v| (0.0..=1.0).contains(v));
    if inside {
        out.push_str("rgb(");
        for (k, v) in [c.r, c.g, c.b].into_iter().enumerate() {
            if k > 0 {
                out.push(' ');
            }
            number(out, v * 255.0);
        }
    } else {
        out.push_str("color(srgb ");
        for (k, v) in [c.r, c.g, c.b].into_iter().enumerate() {
            if k > 0 {
                out.push(' ');
            }
            number(out, v);
        }
    }
    if c.a < 1.0 {
        out.push_str(" / ");
        number(out, c.a);
    }
    out.push(')');
}

impl Value {
    /// As CSS text: what `var()` substitutes.
    pub fn to_css(&self) -> String {
        let mut out = String::new();
        match self {
            Value::Raw(s) => out.push_str(s),
            Value::One(item) => item.write(&mut out),
            Value::List(items, multiplier) => {
                for (k, item) in items.iter().enumerate() {
                    if k > 0 {
                        out.push_str(if *multiplier == Multiplier::Comma { ", " } else { " " });
                    }
                    item.write(&mut out);
                }
            }
        }
        out
    }

    /// `self` `t` of the way to `other` (eased already), or `None` where they don't interpolate: then a caller
    /// flips from one to the other halfway.
    pub fn mix(&self, other: &Value, t: f32) -> Option<Value> {
        match (self, other) {
            (Value::One(a), Value::One(b)) => a.mix(b, t).map(Value::One),
            (Value::List(a, m), Value::List(b, n)) if m == n && a.len() == b.len() => {
                let items: Option<Vec<Item>> = a.iter().zip(b.iter()).map(|(a, b)| a.mix(b, t)).collect();
                items.map(|items| Value::List(items.into(), *m))
            }
            _ => None,
        }
    }

    /// [`Value::mix`], or the flip halfway where the two don't interpolate.
    pub fn mix_or_flip(&self, other: &Value, t: f32) -> Value {
        self.mix(other, t)
            .unwrap_or_else(|| if t < 0.5 { self.clone() } else { other.clone() })
    }

    /// Whether it interpolates with `other` rather than flipping.
    pub fn interpolates(&self, other: &Value) -> bool {
        self.mix(other, 0.5).is_some()
    }
}

/// `text` as a CSS string.
pub(crate) fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' | '\r' | '\x0c' => out.push_str(&format!("\\{:x} ", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

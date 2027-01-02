//! The token input value parsers read from.

use super::*;

/// The token stream of one value, whitespace skipped.
#[derive(Clone)]
pub struct Input<'t, 'a> {
    pub(crate) toks: &'t [Token<'a>],
    pub(crate) pos: usize,
}

impl<'t, 'a> Input<'t, 'a> {
    pub const fn new(toks: &'t [Token<'a>]) -> Self {
        Input { toks, pos: 0 }
    }

    pub(crate) fn skip_ws(&mut self) {
        while self.pos < self.toks.len() && self.toks[self.pos].tok == Tok::Whitespace {
            self.pos += 1;
        }
    }

    pub fn peek(&mut self) -> Option<Tok<'a>> {
        self.skip_ws();
        self.toks.get(self.pos).map(|t| t.tok)
    }

    pub fn at_end(&mut self) -> bool {
        self.peek().is_none()
    }

    /// Consumes `tok` if it's next.
    pub fn eat(&mut self, tok: Tok<'_>) -> bool {
        if self.peek() == Some(tok) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// Consumes the identifier `name` (ASCII case-insensitive) if it's next.
    pub fn eat_ident(&mut self, name: &str) -> bool {
        match self.peek() {
            Some(Tok::Ident(s)) if crate::style::token::name_eq(s, name) => {
                self.pos += 1;
                true
            }
            _ => false,
        }
    }

    pub fn ident(&mut self) -> Option<&'a str> {
        match self.peek()? {
            Tok::Ident(s) => {
                self.pos += 1;
                Some(s)
            }
            _ => None,
        }
    }

    /// After a [`Tok::Function`]: its arguments, up to the matching `)`, which is consumed.
    pub fn args(&mut self) -> Option<Input<'t, 'a>> {
        let start = self.pos;
        let mut depth = 0;
        while self.pos < self.toks.len() {
            match self.toks[self.pos].tok {
                Tok::Function(_) | Tok::LParen => depth += 1,
                Tok::RParen if depth == 0 => {
                    let inner = Input::new(&self.toks[start..self.pos]);
                    self.pos += 1;
                    return Some(inner);
                }
                Tok::RParen => depth -= 1,
                _ => {}
            }
            self.pos += 1;
        }
        None
    }

    /// Splits off the tokens up to the next top-level comma (consumed) or the end.
    /// Whether the input's last token, wherever it's read up to, is a comma: a list can't end in one.
    pub fn ends_in_comma(&self) -> bool {
        matches!(self.toks.last(), Some(t) if t.tok == Tok::Comma)
    }

    pub fn until_comma(&mut self) -> Input<'t, 'a> {
        let start = self.pos;
        let mut depth = 0;
        while self.pos < self.toks.len() {
            match self.toks[self.pos].tok {
                Tok::Function(_) | Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Comma if depth == 0 => {
                    let part = Input::new(&self.toks[start..self.pos]);
                    self.pos += 1;
                    return part;
                }
                _ => {}
            }
            self.pos += 1;
        }
        Input::new(&self.toks[start..self.pos])
    }

    /// Splits off the tokens up to the next top-level `/` (consumed) or the end.
    pub fn until_slash(&mut self) -> Input<'t, 'a> {
        let start = self.pos;
        let mut depth = 0;
        while self.pos < self.toks.len() {
            match self.toks[self.pos].tok {
                Tok::Function(_) | Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Delim('/') if depth == 0 => {
                    let part = Input::new(&self.toks[start..self.pos]);
                    self.pos += 1;
                    return part;
                }
                _ => {}
            }
            self.pos += 1;
        }
        Input::new(&self.toks[start..self.pos])
    }

    /// A CSS integer, retaining literal precision; math results round toward positive infinity at ties.
    pub fn integer(&mut self) -> Option<i32> {
        self.skip_ws();
        if let Some(value) = self.toks.get(self.pos)?.integer {
            self.pos += 1;
            return Some(value);
        }
        if self.at_math() {
            let value = self.number()?;
            return value.is_finite().then(|| (f64::from(value) + 0.5).floor() as i32);
        }
        None
    }

    /// A number, or a math function of numbers (`calc(1 / 3)`).
    pub fn number(&mut self) -> Option<f32> {
        match self.peek()? {
            Tok::Number(v) => {
                self.pos += 1;
                Some(v)
            }
            Tok::Function(f) if calc::is_math(f) => {
                let save = self.pos;
                match self.math()? {
                    Value::Number(v) => Some(v),
                    // A length, for the caller to read next (`line-height: calc(20px - 2px)`).
                    _ => {
                        self.pos = save;
                        None
                    }
                }
            }
            _ => None,
        }
    }

    /// A math function, next; `None`, with nothing consumed, if it doesn't parse.
    pub(crate) fn math(&mut self) -> Option<Value> {
        let save = self.pos;
        let v = calc::parse(self);
        if v.is_none() {
            self.pos = save;
        }
        v
    }

    /// Whether a math function is next.
    pub(crate) fn at_math(&mut self) -> bool {
        matches!(self.peek(), Some(Tok::Function(f)) if calc::is_math(f))
    }

    /// A length or percentage, in any unit, or a math function of them (`calc()`, `min()`, `max()`, `clamp()`);
    /// unitless zero counts.
    pub fn length(&mut self) -> Option<Length> {
        let l = match self.peek()? {
            Tok::Number(0.0) => Length::Px(0.0),
            Tok::Percentage(v) => Length::Percent(v),
            Tok::Dimension(v, unit) => dimension(v, unit)?,
            Tok::Function(f) if calc::is_math(f) => {
                let save = self.pos;
                return match self.math()? {
                    Value::Length(l) => Some(l),
                    _ => {
                        self.pos = save;
                        None
                    }
                };
            }
            Tok::Function(f) if crate::style::anchor::is_anchor(f) => {
                let save = self.pos;
                self.next();
                let l = self
                    .args()
                    .and_then(|args| crate::style::anchor::parse(f, args))
                    .and_then(calc::anchor_length);
                if l.is_none() {
                    self.pos = save;
                }
                return l;
            }
            _ => return None,
        };
        self.pos += 1;
        Some(l)
    }

    /// A length or percentage that can't be negative. A negative one doesn't parse, but a math function's is
    /// clamped to 0, as CSS has it (when it's known only at layout, by `max(0, ...)`).
    pub(crate) fn length_at_least_zero(&mut self) -> Option<Length> {
        let (save, math) = (self.pos, self.at_math());
        let l = self.length()?.at_least_zero(math);
        if l.is_none() {
            self.pos = save;
        }
        l
    }

    /// A length without percentages.
    pub fn length_no_percent(&mut self) -> Option<Length> {
        let save = self.pos;
        match self.length() {
            Some(Length::Percent(_)) => {
                self.pos = save;
                None
            }
            l => l,
        }
    }

    pub fn length_auto(&mut self) -> Option<LengthAuto> {
        if self.eat_ident("auto") {
            return Some(LengthAuto::Auto);
        }
        self.length().map(LengthAuto::Length)
    }

    /// Preferred sizes and flex bases also accept a limit on `fit-content`.
    pub(crate) fn preferred_size(&mut self) -> Option<Size> {
        if matches!(self.peek(), Some(Tok::Function(f)) if crate::style::token::name_eq(f, "fit-content")) {
            let mut input = self.clone();
            input.next();
            let mut arg = input.args()?;
            let limit = arg.length_at_least_zero()?;
            if !arg.at_end() {
                return None;
            }
            *self = input;
            return Some(Size::FitContentLimit(limit.into()));
        }
        self.size(false)
    }

    pub fn size(&mut self, allow_none: bool) -> Option<Size> {
        if let Some(l) = self.length_at_least_zero() {
            return Some(Size::Length(l));
        }
        let save = self.pos;
        let s = match lowercase(self.ident()?).as_str() {
            "auto" if !allow_none => Size::Auto,
            "none" if allow_none => Size::None,
            "min-content" => Size::MinContent,
            "max-content" => Size::MaxContent,
            "fit-content" => Size::FitContent,
            "stretch" => Size::Stretch,
            "-ruin-two-rows" if !allow_none => Size::TwoRows,
            _ => {
                self.pos = save;
                return None;
            }
        };
        Some(s)
    }

    /// An angle in degrees, or a math function of angles (`calc(sibling-index() * 30deg)`, `atan2(3, 4)`).
    pub fn angle(&mut self) -> Option<f32> {
        let a = match self.peek()? {
            Tok::Number(0.0) => 0.0,
            Tok::Function(f) if calc::is_math(f) => {
                let save = self.pos;
                return match self.math()? {
                    Value::Angle(a) => Some(a),
                    _ => {
                        self.pos = save;
                        None
                    }
                };
            }
            Tok::Dimension(v, unit) => match lowercase(unit).as_str() {
                "deg" => v,
                "rad" => v.to_degrees(),
                "turn" => v * 360.0,
                "grad" => v * 0.9,
                _ => return None,
            },
            _ => return None,
        };
        self.pos += 1;
        Some(a)
    }

    /// A time in seconds (`s` or `ms`; a bare number isn't one, not even 0), or a math function of times.
    pub fn time(&mut self) -> Option<f32> {
        let t = match self.peek()? {
            Tok::Dimension(v, unit) => match lowercase(unit).as_ref() {
                "s" => v,
                "ms" => v / 1000.0,
                _ => return None,
            },
            Tok::Function(f) if calc::is_math(f) => {
                let save = self.pos;
                return match self.math()? {
                    Value::Time(t) => Some(t),
                    _ => {
                        self.pos = save;
                        None
                    }
                };
            }
            _ => return None,
        };
        self.pos += 1;
        Some(t)
    }

    pub fn color(&mut self) -> Option<ColorValue> {
        let save = self.pos;
        let c = match self.next()? {
            Tok::Hash(h) => hex_color(&crate::style::token::name_value(h)).map(ColorValue::Color),
            Tok::Ident(name) if crate::style::token::name_eq(name, "currentcolor") => Some(ColorValue::CurrentColor),
            Tok::Ident(name) if crate::style::token::name_eq(name, "transparent") => {
                Some(ColorValue::Color(Color::TRANSPARENT))
            }
            Tok::Ident(name) => named_color(&lowercase(name)).map(|c| ColorValue::Color(Color::from_hex(c))),
            Tok::Function(f) => {
                let f = lowercase(f);
                self.args()
                    .and_then(|mut a| color_fns::color_function(&f, &mut a))
                    .map(ColorValue::Color)
            }
            _ => None,
        };
        if c.is_none() {
            self.pos = save;
        }
        c
    }
}

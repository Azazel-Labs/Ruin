use super::{ColorScheme, Environment, trim};
use crate::token::{Tok, Token, lowercase};
use crate::values::{Input, Length, LengthCtx, Root};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Name {
    Width,
    Height,
    AspectRatio,
    Orientation,
    ColorScheme,
    ReducedMotion,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compare {
    Less,
    LessEqual,
    Equal,
    GreaterEqual,
    Greater,
}
impl Compare {
    fn reverse(self) -> Self {
        match self {
            Self::Less => Self::Greater,
            Self::LessEqual => Self::GreaterEqual,
            Self::Equal => Self::Equal,
            Self::GreaterEqual => Self::LessEqual,
            Self::Greater => Self::Less,
        }
    }
    fn test(self, a: f64, b: f64) -> bool {
        match self {
            Self::Less => a < b,
            Self::LessEqual => a <= b,
            Self::Equal => a == b,
            Self::GreaterEqual => a >= b,
            Self::Greater => a > b,
        }
    }
    fn direction(self) -> i8 {
        match self {
            Self::Less | Self::LessEqual => -1,
            Self::Equal => 0,
            Self::Greater | Self::GreaterEqual => 1,
        }
    }
}
#[derive(Clone, Copy, Debug)]
enum Value {
    Length(Length),
    Ratio(f32, f32),
    Landscape(bool),
    ColorScheme(ColorScheme),
    ReducedMotion(bool),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Feature {
    name: Name,
    comparisons: [Option<(Compare, Value)>; 2],
}

impl Feature {
    pub fn parse(toks: &[Token<'_>]) -> Option<Self> {
        let toks = trim(toks);
        if let [t] = toks
            && let Tok::Ident(name) = t.tok
        {
            let (name, prefix) = feature_name(name)?;
            return prefix.is_none().then_some(Self {
                name,
                comparisons: [None, None],
            });
        }
        if let Some(colon) = toks.iter().position(|t| t.tok == Tok::Colon) {
            let [t] = trim(&toks[..colon]) else { return None };
            let Tok::Ident(raw) = t.tok else { return None };
            let (name, prefix) = feature_name(raw)?;
            return Some(Self {
                name,
                comparisons: [
                    Some((prefix.unwrap_or(Compare::Equal), value(name, &toks[colon + 1..])?)),
                    None,
                ],
            });
        }
        // Comparisons only at the feature's top level; calc() operators belong to its value.
        let ends = crate::sheet::components::ends(toks)?;
        let mut operators = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            if let Tok::Delim(op @ ('<' | '>' | '=')) = toks[i].tok {
                let eq = op != '=' && toks.get(i + 1).is_some_and(|t| t.tok == Tok::Delim('='));
                let comparison = match (op, eq) {
                    ('<', false) => Compare::Less,
                    ('<', true) => Compare::LessEqual,
                    ('>', false) => Compare::Greater,
                    ('>', true) => Compare::GreaterEqual,
                    _ => Compare::Equal,
                };
                operators.push((i, i + 1 + usize::from(eq), comparison));
                i += 1 + usize::from(eq);
            } else {
                i = ends[i] + 1;
            }
        }
        let name = |part: &[Token<'_>]| {
            let [t] = trim(part) else { return None };
            let Tok::Ident(raw) = t.tok else { return None };
            let (name, prefix) = feature_name(raw)?;
            (prefix.is_none() && matches!(name, Name::Width | Name::Height | Name::AspectRatio)).then_some(name)
        };
        match *operators.as_slice() {
            [(a, b, op)] => {
                if let Some(name) = name(&toks[..a]) {
                    Some(Self {
                        name,
                        comparisons: [Some((op, value(name, &toks[b..])?)), None],
                    })
                } else {
                    let name = name(&toks[b..])?;
                    Some(Self {
                        name,
                        comparisons: [Some((op.reverse(), value(name, &toks[..a])?)), None],
                    })
                }
            }
            [(a, b, op), (c, d, op2)] if op.direction() != 0 && op.direction() == op2.direction() => {
                let name = name(&toks[b..c])?;
                Some(Self {
                    name,
                    comparisons: [
                        Some((op.reverse(), value(name, &toks[..a])?)),
                        Some((op2, value(name, &toks[d..])?)),
                    ],
                })
            }
            _ => None,
        }
    }

    pub fn matches(self, environment: Environment) -> bool {
        let viewport = environment.viewport;
        let (w, h) = viewport;
        if self.comparisons.iter().all(Option::is_none) {
            return match self.name {
                Name::Width | Name::AspectRatio => w > 0.0,
                Name::Height => h > 0.0,
                Name::Orientation | Name::ColorScheme => true,
                Name::ReducedMotion => environment.preferences.reduced_motion,
            };
        }
        let root = Root::default();
        let ctx = LengthCtx {
            font_size: root.font_size,
            root_font_size: root.font_size,
            line_height: root.line_height,
            root_line_height: root.line_height,
            viewport,
        };
        self.comparisons.into_iter().flatten().all(|(op, value)| match value {
            Value::Length(length) => length
                .to_px(&ctx)
                .is_some_and(|v| op.test(f64::from(if self.name == Name::Width { w } else { h }), f64::from(v))),
            Value::Ratio(a, b) => op.test(f64::from(w) / f64::from(h), f64::from(a) / f64::from(b)),
            Value::Landscape(landscape) => (w > h) == landscape,
            Value::ColorScheme(scheme) => environment.preferences.color_scheme == scheme,
            Value::ReducedMotion(reduce) => environment.preferences.reduced_motion == reduce,
        })
    }
}

fn feature_name(raw: &str) -> Option<(Name, Option<Compare>)> {
    let lower = lowercase(raw);
    let (name, prefix) = if let Some(n) = lower.strip_prefix("min-") {
        (n, Some(Compare::GreaterEqual))
    } else if let Some(n) = lower.strip_prefix("max-") {
        (n, Some(Compare::LessEqual))
    } else {
        (lower.as_str(), None)
    };
    let name = match name {
        "width" => Name::Width,
        "height" => Name::Height,
        "aspect-ratio" => Name::AspectRatio,
        "orientation" if prefix.is_none() => Name::Orientation,
        "prefers-color-scheme" if prefix.is_none() => Name::ColorScheme,
        "prefers-reduced-motion" if prefix.is_none() => Name::ReducedMotion,
        _ => return None,
    };
    Some((name, prefix))
}

fn value(name: Name, toks: &[Token<'_>]) -> Option<Value> {
    let mut input = Input::new(toks);
    let value = match name {
        Name::Width | Name::Height => Value::Length(input.length_no_percent()?),
        Name::AspectRatio => {
            let a = input.number()?;
            let b = if input.eat(Tok::Delim('/')) {
                input.number()?
            } else {
                1.0
            };
            if a < 0.0 || b < 0.0 {
                return None;
            }
            Value::Ratio(a, b)
        }
        Name::ColorScheme => Value::ColorScheme(match lowercase(input.ident()?).as_str() {
            "light" => ColorScheme::Light,
            "dark" => ColorScheme::Dark,
            _ => return None,
        }),
        Name::ReducedMotion => Value::ReducedMotion(match lowercase(input.ident()?).as_str() {
            "no-preference" => false,
            "reduce" => true,
            _ => return None,
        }),
        Name::Orientation => Value::Landscape(match lowercase(input.ident()?).as_str() {
            "portrait" => false,
            "landscape" => true,
            _ => return None,
        }),
    };
    input.at_end().then_some(value)
}

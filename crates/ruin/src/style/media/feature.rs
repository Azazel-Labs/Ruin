use super::{ColorScheme, Environment, PointerAccuracy, trim};
use crate::style::token::{Tok, Token, lowercase};
use crate::style::values::{Input, Length, LengthCtx, Root};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Name {
    Width,
    Height,
    AspectRatio,
    Orientation,
    ColorScheme,
    ReducedMotion,
    Pointer,
    Hover,
    AnyPointer,
    AnyHover,
    Resolution,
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
    Pointer(PointerAccuracy),
    Hover(bool),
    Resolution(f32),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Feature {
    name: Name,
    comparisons: [Option<(Compare, Value)>; 2],
}

impl Feature {
    /// A feature in parentheses: a media feature, or for a `container` query a size feature, where `inline-size`
    /// and `block-size` are `width` and `height` (every box is horizontal).
    pub fn parse(toks: &[Token<'_>], container: bool) -> Option<Self> {
        let feature_name = |raw: &str| feature_name(raw, container);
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
        let ends = crate::style::sheet::components::ends(toks)?;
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
            (prefix.is_none() && matches!(name, Name::Width | Name::Height | Name::AspectRatio | Name::Resolution))
                .then_some(name)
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

    /// Whether it reads the block axis.
    pub fn reads_block(self) -> bool {
        matches!(self.name, Name::Height | Name::AspectRatio | Name::Orientation)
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
                Name::Pointer => environment.input.pointer != PointerAccuracy::None,
                Name::Hover => environment.input.hover,
                Name::AnyPointer => environment.input.any_coarse || environment.input.any_fine,
                Name::AnyHover => environment.input.any_hover,
                Name::Resolution => environment.resolution.value() > 0.0,
            };
        }
        let root = Root::default();
        let ctx = LengthCtx {
            font_size: root.font_size,
            root_font_size: root.font_size,
            line_height: root.line_height,
            root_line_height: root.line_height,
            viewport,
            container: viewport,
        };
        self.comparisons.into_iter().flatten().all(|(op, value)| match value {
            Value::Length(length) => length
                .to_px(&ctx)
                .is_some_and(|v| op.test(f64::from(if self.name == Name::Width { w } else { h }), f64::from(v))),
            Value::Ratio(a, b) => op.test(f64::from(w) / f64::from(h), f64::from(a) / f64::from(b)),
            Value::Landscape(landscape) => (w > h) == landscape,
            Value::ColorScheme(scheme) => environment.preferences.color_scheme == scheme,
            Value::ReducedMotion(reduce) => environment.preferences.reduced_motion == reduce,
            Value::Pointer(pointer) => {
                if self.name == Name::Pointer {
                    environment.input.pointer == pointer
                } else {
                    match pointer {
                        PointerAccuracy::None => !environment.input.any_coarse && !environment.input.any_fine,
                        PointerAccuracy::Coarse => environment.input.any_coarse,
                        PointerAccuracy::Fine => environment.input.any_fine,
                    }
                }
            }
            Value::Hover(hover) => {
                (if self.name == Name::Hover {
                    environment.input.hover
                } else {
                    environment.input.any_hover
                }) == hover
            }
            Value::Resolution(dppx) => op.test(f64::from(environment.resolution.value()), f64::from(dppx)),
        })
    }
}

fn feature_name(raw: &str, container: bool) -> Option<(Name, Option<Compare>)> {
    let lower = lowercase(raw);
    let (name, prefix) = if let Some(n) = lower.strip_prefix("min-") {
        (n, Some(Compare::GreaterEqual))
    } else if let Some(n) = lower.strip_prefix("max-") {
        (n, Some(Compare::LessEqual))
    } else {
        (lower.as_str(), None)
    };
    let name = match name {
        "inline-size" if container => Name::Width,
        "block-size" if container => Name::Height,
        "width" => Name::Width,
        "height" => Name::Height,
        "aspect-ratio" => Name::AspectRatio,
        "orientation" if prefix.is_none() => Name::Orientation,
        _ if container => return None,
        "resolution" => Name::Resolution,
        "pointer" if prefix.is_none() => Name::Pointer,
        "hover" if prefix.is_none() => Name::Hover,
        "any-pointer" if prefix.is_none() => Name::AnyPointer,
        "any-hover" if prefix.is_none() => Name::AnyHover,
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
        Name::Resolution => Value::Resolution(super::resolution::parse(&mut input)?),
        Name::Pointer | Name::AnyPointer => Value::Pointer(match lowercase(input.ident()?).as_str() {
            "none" => PointerAccuracy::None,
            "coarse" => PointerAccuracy::Coarse,
            "fine" => PointerAccuracy::Fine,
            _ => return None,
        }),
        Name::Hover | Name::AnyHover => Value::Hover(match lowercase(input.ident()?).as_str() {
            "none" => false,
            "hover" => true,
            _ => return None,
        }),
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

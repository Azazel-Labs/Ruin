//! A registered property's `syntax` descriptor: `'*'`, or alternatives of data types and idents, each a single
//! value or a list.

use std::fmt;
use std::sync::Arc;

/// What a registered property's values may be.
#[derive(Clone, Debug, PartialEq)]
pub enum Syntax {
    /// `'*'`: any value, kept as written. It doesn't interpolate.
    Universal,
    /// Alternatives, tried in order.
    Terms(Arc<[Term]>),
}

/// One alternative of a syntax: a component, alone or as a list.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub component: Component,
    pub multiplier: Multiplier,
}

/// A data type or a keyword.
#[derive(Clone, Debug, PartialEq)]
pub enum Component {
    Length,
    Number,
    Percentage,
    LengthPercentage,
    Color,
    Angle,
    Time,
    Integer,
    Resolution,
    /// `<custom-ident>`: any identifier but the CSS-wide keywords and `default`.
    CustomIdent,
    /// `<string>`, in quotes.
    String,
    /// A keyword the syntax names, matched as written (case-sensitive, as CSS has it).
    Ident(Arc<str>),
}

/// Whether a component is one value or a list of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Multiplier {
    One,
    /// `+`: one or more, separated by spaces.
    Space,
    /// `#`: one or more, separated by commas.
    Comma,
}

/// Why a syntax string isn't one Ruin registers.
#[derive(Clone, Debug, PartialEq)]
pub enum SyntaxError {
    /// It isn't a syntax string at all.
    Invalid(String),
    /// A data type CSS has that Ruin doesn't register properties of.
    Unsupported(String),
}

/// The data types registered properties can have.
pub const SUPPORTED: &str = "<length>, <number>, <percentage>, <length-percentage>, <color>, <angle>, <time>, \
    <integer>, <resolution>, <string> and <custom-ident>, keywords, `|` alternatives and `+` or `#` lists, or '*'";

impl Syntax {
    /// Parses a `syntax` descriptor's string (unescaped, without its quotes).
    pub fn parse(text: &str) -> Result<Syntax, SyntaxError> {
        let text = text.trim_matches(|c: char| c.is_ascii_whitespace());
        if text == "*" {
            return Ok(Syntax::Universal);
        }
        if text.is_empty() {
            return Err(SyntaxError::Invalid("the syntax is empty".into()));
        }
        let mut terms = Vec::new();
        for part in text.split('|') {
            let part = part.trim_matches(|c: char| c.is_ascii_whitespace());
            terms.push(Term::parse(part)?);
        }
        Ok(Syntax::Terms(terms.into()))
    }

    /// Whether values of it interpolate: every alternative is a type with numbers in it.
    pub fn interpolates(&self) -> bool {
        match self {
            Syntax::Universal => false,
            Syntax::Terms(terms) => terms.iter().any(|t| {
                !matches!(
                    t.component,
                    Component::Ident(_) | Component::CustomIdent | Component::String
                )
            }),
        }
    }
}

impl Term {
    fn parse(part: &str) -> Result<Term, SyntaxError> {
        let (body, multiplier) = match part.as_bytes().last() {
            Some(b'+') => (&part[..part.len() - 1], Multiplier::Space),
            Some(b'#') => (&part[..part.len() - 1], Multiplier::Comma),
            _ => (part, Multiplier::One),
        };
        if body.is_empty() {
            return Err(SyntaxError::Invalid(format!("`{part}` has no type or keyword")));
        }
        let component = if let Some(inner) = body.strip_prefix('<') {
            let Some(name) = inner.strip_suffix('>') else {
                return Err(SyntaxError::Invalid(format!("`{body}` has no closing `>`")));
            };
            match name {
                "length" => Component::Length,
                "number" => Component::Number,
                "percentage" => Component::Percentage,
                "length-percentage" => Component::LengthPercentage,
                "color" => Component::Color,
                "angle" => Component::Angle,
                "time" => Component::Time,
                "integer" => Component::Integer,
                "resolution" => Component::Resolution,
                "custom-ident" => Component::CustomIdent,
                "string" => Component::String,
                "transform-list" if multiplier != Multiplier::One => {
                    return Err(SyntaxError::Invalid("`<transform-list>` takes no multiplier".into()));
                }
                "image" | "url" | "transform-function" | "transform-list" => {
                    return Err(SyntaxError::Unsupported(format!(
                        "properties of type `<{name}>` can't be registered in Ruin yet"
                    )));
                }
                _ => return Err(SyntaxError::Invalid(format!("`<{name}>` isn't a CSS data type"))),
            }
        } else {
            if !ident(body) {
                return Err(SyntaxError::Invalid(format!(
                    "`{body}` isn't a type in `<>` or a keyword"
                )));
            }
            if wide(body) {
                return Err(SyntaxError::Invalid(format!(
                    "`{body}` is reserved and can't be a keyword here"
                )));
            }
            Component::Ident(Arc::from(body))
        };
        Ok(Term { component, multiplier })
    }
}

/// Whether `s` is a plain identifier (no escapes): what a syntax's keywords are written as.
fn ident(s: &str) -> bool {
    let b = s.as_bytes();
    let start = match b {
        [b'-', b'-', ..] => 2,
        [b'-', ..] => 1,
        _ => 0,
    };
    b.len() > start
        && !b[start].is_ascii_digit()
        && b[start..]
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c >= 0x80)
}

/// The CSS-wide keywords and `default`, which can't be keywords of a syntax or custom identifiers.
pub(crate) fn wide(s: &str) -> bool {
    [
        "initial",
        "inherit",
        "unset",
        "revert",
        "revert-layer",
        "revert-rule",
        "default",
    ]
    .iter()
    .any(|w| s.eq_ignore_ascii_case(w))
}

impl fmt::Display for Syntax {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Syntax::Terms(terms) = self else {
            return f.write_str("*");
        };
        for (i, t) in terms.iter().enumerate() {
            if i > 0 {
                f.write_str(" | ")?;
            }
            match &t.component {
                Component::Ident(name) => f.write_str(name)?,
                c => {
                    let name = match c {
                        Component::Length => "length",
                        Component::Number => "number",
                        Component::Percentage => "percentage",
                        Component::LengthPercentage => "length-percentage",
                        Component::Color => "color",
                        Component::Angle => "angle",
                        Component::Time => "time",
                        Component::Integer => "integer",
                        Component::Resolution => "resolution",
                        Component::String => "string",
                        _ => "custom-ident",
                    };
                    write!(f, "<{name}>")?;
                }
            }
            match t.multiplier {
                Multiplier::One => {}
                Multiplier::Space => f.write_str("+")?,
                Multiplier::Comma => f.write_str("#")?,
            }
        }
        Ok(())
    }
}

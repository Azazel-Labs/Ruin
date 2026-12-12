//! Counter syntax preserves case-sensitive names and exact integer tokens.
use super::*;
use crate::counters::{Change, Reference, Reset, Start, Style};
fn name(i: &mut Input<'_, '_>) -> Option<Arc<str>> {
    let name = crate::token::name_value(i.ident()?);
    if matches!(
        name.to_ascii_lowercase().as_str(),
        "none" | "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "default"
    ) {
        return None;
    }
    Some(name.as_ref().into())
}
fn optional_integer(i: &mut Input<'_, '_>) -> Result<Option<i32>, Option<DeclError>> {
    if matches!(i.peek(), Some(Tok::Number(_))) || i.at_math() {
        Ok(Some(i.integer().ok_or(None)?))
    } else {
        Ok(None)
    }
}
pub(super) fn resets(i: &mut Input<'_, '_>) -> Result<Arc<[Reset]>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(Arc::from([]));
    }
    let mut out = Vec::new();
    while !i.at_end() {
        let reversed = matches!(i.peek(),Some(Tok::Function(f)) if crate::token::name_eq(f,"reversed"));
        let name = if reversed {
            i.pos += 1;
            let mut inner = i.args().ok_or(None)?;
            let name = name(&mut inner).ok_or(None)?;
            if !inner.at_end() {
                return Err(None);
            }
            name
        } else {
            name(i).ok_or(None)?
        };
        let value = optional_integer(i)?;
        out.push(Reset {
            name,
            start: if reversed {
                Start::Reversed(value)
            } else {
                Start::Value(value.unwrap_or(0))
            },
        });
    }
    if out.is_empty() {
        return Err(None);
    }
    Ok(out.into())
}
pub(super) fn changes(i: &mut Input<'_, '_>, default: i32) -> Result<Arc<[Change]>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(Arc::from([]));
    }
    let mut out = Vec::new();
    while !i.at_end() {
        let name = name(i).ok_or(None)?;
        out.push(Change {
            name,
            value: optional_integer(i)?.unwrap_or(default),
        });
    }
    if out.is_empty() {
        return Err(None);
    }
    Ok(out.into())
}
pub(super) fn reference(i: &mut Input<'_, '_>, all: bool) -> Result<Reference, Option<DeclError>> {
    let name = name(i).ok_or(None)?;
    let separator = if all {
        if !i.eat(Tok::Comma) {
            return Err(None);
        }
        let Some(Tok::Str(s)) = i.peek() else { return Err(None) };
        i.pos += 1;
        Some(unescape(s).into())
    } else {
        None
    };
    let style = if i.eat(Tok::Comma) {
        let raw = i.ident().ok_or(Some(DeclError::UnsupportedValue {
            reason: "counter styles support built-in names; symbols() and custom styles are not implemented",
        }))?;
        Style::parse(&lowercase(raw)).ok_or(Some(DeclError::UnsupportedValue {reason:"this counter style is not implemented; use decimal, decimal-leading-zero, lower/upper-alpha (or latin), lower-greek, lower/upper-roman, disc, circle, square or none"}))?
    } else {
        Style::Decimal
    };
    if !i.at_end() {
        return Err(None);
    }
    Ok(Reference { name, separator, style })
}

//! Changing one declaration of a `style` attribute, with the others left as they're written.

use super::{blocks, declaration_end, parse_inline};
use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::props;
use crate::style::token::{Tok, Token, lowercase, name_value, tokenize};

/// Ends the declaration that's checked: a value that isn't closed swallows it.
const END: &str = "--ruin-end";

/// One declaration of a `style` attribute, as it's written.
struct Written<'a> {
    text: &'a str,
    /// What it sets, in lowercase unless it's a custom property. Empty when it isn't a declaration.
    name: String,
    /// Its value, with `!important`.
    value: &'a str,
}

/// `style`, a `style` attribute, with `property` declared as `value`, or not declared when that's `None` or blank.
/// `None` when that changes nothing.
///
/// The declaration goes where the property's last one was, or at the end when one after it would win over it. What it
/// sets all of goes: `margin-left` when `margin` is set or taken away. A shorthand it sets a part of stays, before it.
///
/// Fails when `property: value` isn't one declaration that Ruin takes, with what's wrong with it.
pub fn with_declaration(style: &str, property: &str, value: Option<&str>) -> Result<Option<String>, Diagnostic> {
    let property = property.trim();
    let value = value.map(str::trim).filter(|v| !v.is_empty());
    let name = property_name(property);
    let closed = closed(style);
    let mut written = written(closed.as_deref().unwrap_or(style));
    let mut sets = None;
    // Where it goes: at its last declaration, unless one after that sets some of the same.
    let mut at = None;
    let mut gone = vec![false; written.len()];
    for (i, w) in written.iter().enumerate() {
        if w.name == name {
            (gone[i], at) = (true, Some(i));
            continue;
        }
        if w.name.is_empty() || w.name.starts_with("--") || name.starts_with("--") {
            continue;
        }
        let (mine, its) = (
            sets.get_or_insert_with(|| props::longhands(&name)),
            props::longhands(&w.name),
        );
        if !its.is_empty() && its.iter().all(|n| mine.contains(n)) {
            (gone[i], at) = (true, Some(i));
        } else if its.iter().any(|a| mine.iter().any(|b| props::may_overlap(a, b))) {
            at = None;
        }
    }
    let Some(value) = value else {
        if !gone.contains(&true) {
            return Ok(None);
        }
        return Ok(Some(joined(
            written
                .iter()
                .zip(&gone)
                .filter(|(_, gone)| !**gone)
                .map(|(w, _)| w.text),
        )));
    };
    if let Some(i) = at
        && gone.iter().filter(|g| **g).count() == 1
        && written[i].name == name
        && written[i].value == value
    {
        return Ok(None);
    }
    let new = checked(&name, value)?;
    match at {
        Some(i) => {
            gone[i] = false;
            written[i].text = &new;
        }
        None => {
            gone.push(false);
            written.push(Written {
                text: &new,
                name,
                value,
            });
        }
    }
    let new = joined(
        written
            .iter()
            .zip(&gone)
            .filter(|(_, gone)| !**gone)
            .map(|(w, _)| w.text),
    );
    Ok((new != style).then_some(new))
}

/// `style` with what it leaves open at its end closed, as the end closes it for its own declarations: a parenthesis or
/// a string would take in what's added after it. `None` when nothing is open.
fn closed(style: &str) -> Option<String> {
    let toks = tokenize(style);
    let open = blocks::closed(&toks).map(|(whole, _)| whole[toks.len()..].to_vec());
    let brackets = open.iter().flatten().map(|t| match t.tok {
        Tok::RBracket => ']',
        Tok::RBrace => '}',
        _ => ')',
    });
    let last = toks.last().filter(|t| t.span.end as usize == style.len());
    let quote = last.and_then(|t| {
        let written = &style[t.span.start as usize..];
        let end = match t.tok {
            Tok::Str(_) | Tok::BadString => written.as_bytes()[0],
            // An address without its closing parenthesis.
            Tok::Url(_) => b')',
            _ => return None,
        };
        (!ends_with_its(written, end)).then_some(end as char)
    });
    (quote.is_some() || open.is_some()).then(|| style.chars().chain(quote).chain(brackets).collect())
}

/// Whether a string or an address, as it's written, ends with its own `end`: not with an escaped one, nor with the quote
/// that opens it.
fn ends_with_its(written: &str, end: u8) -> bool {
    let Some(inside) = written.as_bytes()[1..].strip_suffix(&[end]) else {
        return false;
    };
    inside.iter().rev().take_while(|b| **b == b'\\').count() % 2 == 0
}

/// `name: value`, when that's one declaration and nothing else.
fn checked(name: &str, value: &str) -> Result<String, Diagnostic> {
    let text = format!("{name}: {value}; {END}: 1");
    let mut problems = Vec::new();
    let read = parse_inline(&text, SourceId(0), 0, &mut problems);
    let whole = |why: &str| {
        let span = Span {
            start: 0,
            end: text.len() as u32,
        };
        Diagnostic::error("invalid-value", SourceId(0), span, format!("`{name}: {value}` {why}"))
    };
    let Some((end, of)) = read.split_last() else {
        return Err(problems
            .into_iter()
            .next()
            .unwrap_or_else(|| whole("isn't a declaration")));
    };
    match of.first() {
        _ if end.decl.longhand_name() != END => Err(whole("has a string or a parenthesis that isn't closed")),
        Some(first) if first.span.start == 0 && of.iter().all(|d| d.span == first.span) => {
            // Something else after it, that didn't parse.
            let end = first.span.end as usize;
            if text[end..].trim_start_matches([' ', ';']).starts_with(END) || only_comments(&text[end..]) {
                Ok(text[..end].to_owned())
            } else {
                Err(whole("is more than one declaration"))
            }
        }
        Some(_) => Err(whole("is more than one declaration")),
        None => Err(problems
            .into_iter()
            .next()
            .unwrap_or_else(|| whole("isn't a declaration"))),
    }
}

/// Whether nothing but comments comes before the declaration that ends what's checked.
fn only_comments(rest: &str) -> bool {
    tokenize(rest)
        .iter()
        .map(|t| t.tok)
        .find(|t| !matches!(t, Tok::Whitespace | Tok::Semicolon))
        .is_some_and(|t| t == Tok::Ident(END))
}

/// A property's name as declarations are compared by: in lowercase, but a custom property's has case.
pub(super) fn property_name(raw: &str) -> String {
    let name = name_value(raw);
    if name.starts_with("--") {
        name.into_owned()
    } else {
        lowercase(raw).as_str().to_owned()
    }
}

/// Whether two properties may set some of the same.
pub(super) fn overlap(a: &str, b: &str) -> bool {
    let (a, b) = (props::longhands(a), props::longhands(b));
    a.iter().any(|a| b.iter().any(|b| props::may_overlap(a, b)))
}

/// The declarations of a `style` attribute, and what's in it that isn't one, in order.
fn written(style: &str) -> Vec<Written<'_>> {
    let toks = tokenize(style);
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let end = declaration_end(&toks, i);
        let toks = trimmed(&toks[i..end]);
        i = end + 1;
        let (Some(first), Some(last)) = (toks.first(), toks.last()) else {
            continue;
        };
        let text = &style[first.span.start as usize..last.span.end as usize];
        let colon = toks.iter().position(|t| t.tok == Tok::Colon);
        let (name, value) = match (first.tok, colon) {
            (Tok::Ident(raw), Some(colon)) => {
                let value = trimmed(&toks[colon + 1..]);
                let from = value.first().map_or(last.span.end, |t| t.span.start);
                (property_name(raw), &style[from as usize..last.span.end as usize])
            }
            _ => (String::new(), ""),
        };
        out.push(Written { text, name, value });
    }
    out
}

fn trimmed<'a, 't>(mut toks: &'a [Token<'t>]) -> &'a [Token<'t>] {
    while let [first, rest @ ..] = toks
        && first.tok == Tok::Whitespace
    {
        toks = rest;
    }
    while let [rest @ .., last] = toks
        && last.tok == Tok::Whitespace
    {
        toks = rest;
    }
    toks
}

fn joined<'a>(declarations: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    for d in declarations {
        if !out.is_empty() {
            out.push_str("; ");
        }
        out.push_str(d);
    }
    out
}

#[cfg(test)]
mod tests;

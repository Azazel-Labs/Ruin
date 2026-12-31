//! Counter-style descriptors parse independently; invalid repetitions preserve the last valid value.
use super::*;
use crate::dom::{Diagnostic, SourceId, Span};
use crate::sort::Sort as _;
use crate::style::{
    token::{Tok, Token, lowercase, name_value, unescape},
    values::Input,
};

pub(crate) fn rule(
    toks: &[Token<'_>],
    source: SourceId,
    base: u32,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<Rule> {
    let mut input = Input::new(toks);
    let name = input.ident().and_then(name);
    let valid = name.as_ref().is_some_and(|n| {
        !matches!(
            n.as_ref(),
            "decimal" | "disc" | "circle" | "square" | "disclosure-open" | "disclosure-closed"
        )
    });
    if !valid || !input.eat(Tok::LBrace) {
        diags.push(Diagnostic::error(
            "invalid-counter-style",
            source,
            span.offset(base),
            "@counter-style needs a custom name and a block; predefined decimal and bullet names cannot be redefined",
        ));
        return None;
    }
    let body_end = toks.len() - usize::from(toks.last().is_some_and(|t| t.tok == Tok::RBrace));
    if body_end == toks.len() {
        diags.push(Diagnostic::error(
            "unclosed-block",
            source,
            span.offset(base),
            "counter-style block is never closed",
        ));
    }
    let body = &toks[input.pos..body_end];
    let mut descriptors = Descriptors::default();
    let mut start = 0;
    while start < body.len() {
        let mut end = start;
        let mut depth = 0i32;
        while end < body.len() {
            match body[end].tok {
                Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                Tok::Semicolon if depth <= 0 => break,
                _ => {}
            }
            end += 1;
        }
        let mut part = Input::new(&body[start..end]);
        if !part.at_end() {
            let at = body[start + part.pos].span.offset(base);
            let result = part
                .ident()
                .and_then(|name| part.eat(Tok::Colon).then_some(name))
                .ok_or("expected a counter-style descriptor followed by ':'")
                .and_then(|name| descriptor(&lowercase(name), &mut part, &mut descriptors));
            if let Err(reason) = result {
                diags.push(Diagnostic::warning("invalid-counter-descriptor", source, at, reason));
            }
        }
        start = end + 1;
    }
    let valid = match descriptors.system {
        System::Symbols(system, _) => descriptors
            .symbols
            .as_ref()
            .is_some_and(|s| Symbols::new(system, s.clone()).is_some()),
        System::Additive => descriptors.additive.as_ref().is_some_and(|s| !s.is_empty()),
        System::Extends(_) => descriptors.symbols.is_none() && descriptors.additive.is_none(),
        _ => unreachable!("internal predefined algorithm"),
    };
    if !valid {
        diags.push(Diagnostic::warning("invalid-counter-style",source,span.offset(base),
            "counter-style has too few symbols for its system, or an extends rule contains symbol descriptors; the rule has no effect"));
        return None;
    }
    Some(Rule {
        name: name.unwrap(),
        descriptors,
        layer: None,
        media: None,
    })
}
fn symbol(i: &mut Input<'_, '_>) -> Option<Arc<str>> {
    let s = match i.peek()? {
        Tok::Str(s) => Arc::from(unescape(s)),
        Tok::Ident(s) => {
            let s = name_value(s);
            if matches!(
                s.to_ascii_lowercase().as_str(),
                "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule" | "default"
            ) {
                return None;
            }
            Arc::from(s.as_ref())
        }
        _ => return None,
    };
    i.pos += 1;
    Some(s)
}
fn descriptor(name: &str, i: &mut Input<'_, '_>, out: &mut Descriptors) -> Result<(), &'static str> {
    // Work on a candidate: trailing junk, !important or a bad tuple never replaces a valid descriptor.
    let mut d = out.clone();
    let bad =
        "invalid counter-style descriptor value; this declaration is ignored (images and var() are not supported here)";
    match name {
        "system" => {
            let raw = i.ident().ok_or(bad)?;
            d.system = match lowercase(raw).as_ref() {
                "extends" => System::Extends(i.ident().and_then(super::name).ok_or(bad)?),
                "additive" => System::Additive,
                system => {
                    let system = SymbolsSystem::parse(system).ok_or(bad)?;
                    let first = if system == SymbolsSystem::Fixed && !i.at_end() {
                        i.integer().ok_or(bad)?
                    } else {
                        1
                    };
                    System::Symbols(system, first)
                }
            };
        }
        "symbols" => {
            let mut symbols = Vec::new();
            while !i.at_end() {
                symbols.push(symbol(i).ok_or(bad)?);
            }
            if symbols.is_empty() {
                return Err(bad);
            }
            d.symbols = Some(symbols.into());
        }
        "additive-symbols" => {
            let mut tuples = Vec::new();
            loop {
                let (weight, s) = if matches!(i.peek(), Some(Tok::Number(_))) || i.at_math() {
                    (i.integer().ok_or(bad)?, symbol(i).ok_or(bad)?)
                } else {
                    let s = symbol(i).ok_or(bad)?;
                    (i.integer().ok_or(bad)?, s)
                };
                if weight < 0 || tuples.last().is_some_and(|(old, _)| *old <= weight as u32) {
                    return Err(bad);
                }
                tuples.push((weight as u32, s));
                if !i.eat(Tok::Comma) {
                    break;
                }
            }
            d.additive = Some(tuples.into());
        }
        "negative" => {
            let first = symbol(i).ok_or(bad)?;
            let second = if i.at_end() {
                Arc::from("")
            } else {
                symbol(i).ok_or(bad)?
            };
            d.negative = Some((first, second));
        }
        "prefix" => d.prefix = Some(symbol(i).ok_or(bad)?),
        "suffix" => d.suffix = Some(symbol(i).ok_or(bad)?),
        "fallback" => d.fallback = Some(i.ident().and_then(super::name).ok_or(bad)?),
        "range" => {
            d.range = Some(if i.eat_ident("auto") {
                None
            } else {
                let mut ranges = Vec::new();
                loop {
                    let lo = if i.eat_ident("infinite") {
                        i32::MIN
                    } else {
                        i.integer().ok_or(bad)?
                    };
                    let hi = if i.eat_ident("infinite") {
                        i32::MAX
                    } else {
                        i.integer().ok_or(bad)?
                    };
                    if lo > hi {
                        return Err(bad);
                    }
                    ranges.push((lo, hi));
                    if !i.eat(Tok::Comma) {
                        break;
                    }
                }
                ranges.order();
                let mut merged: Vec<(i32, i32)> = Vec::new();
                for (lo, hi) in ranges {
                    if let Some(last) = merged.last_mut()
                        && lo <= last.1.saturating_add(1)
                    {
                        last.1 = last.1.max(hi);
                    } else {
                        merged.push((lo, hi));
                    }
                }
                Some(merged.into())
            });
        }
        "pad" => {
            // The two in either order.
            let first = i.integer();
            let filler = symbol(i).ok_or(bad)?;
            let least = first.or_else(|| i.integer()).ok_or(bad)?;
            d.pad = Some((u32::try_from(least).map_err(|_| bad)?, filler));
        }
        "speak-as" => return Err("counter-style speech synthesis is not implemented"),
        _ => return Err("unknown counter-style descriptor; this declaration is ignored"),
    }
    if !i.at_end() {
        return Err(bad);
    }
    *out = d;
    Ok(())
}

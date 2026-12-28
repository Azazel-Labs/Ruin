//! Structural validation shared by declarations and feature queries.

use crate::style::cascade::functions::is_accent;
use crate::style::token::{Tok, Token, name_eq, name_value};

/// Matching component ends, with each ordinary token pointing at itself. No recursion.
pub(crate) fn ends(toks: &[Token<'_>]) -> Option<Vec<usize>> {
    let mut ends: Vec<_> = (0..toks.len()).collect();
    let mut stack = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match t.tok {
            Tok::Function(_) | Tok::LParen => stack.push((i, Tok::RParen)),
            Tok::LBracket => stack.push((i, Tok::RBracket)),
            Tok::LBrace => stack.push((i, Tok::RBrace)),
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                let (open, expected) = stack.pop()?;
                if t.tok != expected {
                    return None;
                }
                ends[open] = i;
            }
            Tok::BadString => return None,
            _ => {}
        }
    }
    stack.is_empty().then_some(ends)
}

/// Validate a declaration value after removing !important, including every var() argument and that
/// `sibling-index()` and `sibling-count()` have none. The result says whether substitution is needed: of `var()`,
/// `env()`, `light-dark()`, `AccentColor`, `sibling-index()`, `sibling-count()`, `random()`,
/// `if()`, `inherit()`, `attr()` or a function of the author's (`--name()`). Custom properties may have empty values.
pub(crate) fn value(toks: &[Token<'_>]) -> Option<bool> {
    // Ordinary values need neither a stack nor an index allocation.
    if !toks
        .iter()
        .any(|t| matches!(t.tok, Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace))
    {
        return (!toks.iter().any(|t| {
            matches!(
                t.tok,
                Tok::RParen | Tok::RBracket | Tok::RBrace | Tok::BadString | Tok::Semicolon | Tok::Delim('!')
            )
        }))
        .then(|| toks.iter().any(|t| is_accent(t.tok)));
    }
    let ends = ends(toks)?;
    let mut i = 0;
    while i < toks.len() {
        if matches!(toks[i].tok, Tok::Semicolon | Tok::Delim('!')) {
            return None;
        }
        i = ends[i] + 1;
    }
    let mut uses_var = false;
    for (i, t) in toks.iter().enumerate() {
        if let Tok::Function(f) = t.tok
            && name_eq(f, "light-dark")
        {
            uses_var = true;
        }
        uses_var |= is_accent(t.tok);
        if let Tok::Function(f) = t.tok
            && name_eq(f, "env")
        {
            // `env(<custom-ident> <integer>*, <fallback>?)`.
            uses_var = true;
            let mut args = toks[i + 1..ends[i]].iter().filter(|t| t.tok != Tok::Whitespace);
            let Tok::Ident(_) = args.next()?.tok else { return None };
            for next in args {
                match next.tok {
                    Tok::Comma => break,
                    Tok::Number(..) if next.integer.is_some() => {}
                    _ => return None,
                }
            }
        }
        if let Tok::Function(f) = t.tok
            && name_eq(f, "var")
        {
            uses_var = true;
            let mut args = toks[i + 1..ends[i]].iter().filter(|t| t.tok != Tok::Whitespace);
            let Tok::Ident(raw) = args.next()?.tok else { return None };
            let name = name_value(raw);
            if !name.starts_with("--") || name.len() == 2 {
                return None;
            }
            if let Some(next) = args.next()
                && next.tok != Tok::Comma
            {
                return None;
            }
            // A fallback is itself a declaration-value: no top-level ! or semicolon.
            let mut k = i + 1;
            while k < ends[i] {
                if matches!(toks[k].tok, Tok::Semicolon | Tok::Delim('!')) {
                    return None;
                }
                k = ends[k] + 1;
            }
        }
    }
    uses_var |= crate::style::function::in_value(toks, &ends)?;
    uses_var |= crate::style::calc::random::in_value(toks, &ends)?;
    Some(uses_var | crate::style::calc::tree::in_value(toks)?)
}

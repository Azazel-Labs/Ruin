//! Structural validation shared by declarations and feature queries.

use crate::style::cascade::functions::is_accent;
use crate::style::token::{Tok, Token, name_eq, name_value};

/// Matching component ends, with each ordinary token pointing at itself. No recursion.
pub(crate) fn ends(toks: &[Token<'_>]) -> Option<Vec<usize>> {
    let mut ends = vec![0; toks.len()];
    match_ends(toks, &mut ends)?;
    Some(ends)
}

/// Writes [`ends`] to `ends`, as long as `toks`. A bracket still open has the one open around it there until its end is
/// come to, so there's no stack to keep beside it.
fn match_ends(toks: &[Token<'_>], ends: &mut [usize]) -> Option<()> {
    let mut open = None;
    for (i, t) in toks.iter().enumerate() {
        ends[i] = i;
        match t.tok {
            Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace => {
                // The outermost has itself.
                ends[i] = open.unwrap_or(i);
                open = Some(i);
            }
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                let at: usize = open?;
                let closed_by = match toks[at].tok {
                    Tok::LBracket => Tok::RBracket,
                    Tok::LBrace => Tok::RBrace,
                    _ => Tok::RParen,
                };
                if t.tok != closed_by {
                    return None;
                }
                open = Some(ends[at]).filter(|&around| around != at);
                ends[at] = i;
            }
            Tok::BadString => return None,
            _ => {}
        }
    }
    open.is_none().then_some(())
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
    // Every declaration with a function in it comes here as its sheet is read: few are longer than this.
    let (mut short, mut long) = ([0; 32], Vec::new());
    let ends = match short.get_mut(..toks.len()) {
        Some(short) => short,
        None => {
            long.resize(toks.len(), 0);
            &mut long[..]
        }
    };
    match_ends(toks, ends)?;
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
    uses_var |= crate::style::function::in_value(toks, ends)?;
    uses_var |= crate::style::calc::random::in_value(toks, ends)?;
    Some(uses_var | crate::style::calc::tree::in_value(toks)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::token::tokenize;

    #[test]
    fn a_bracket_ends_where_its_own_closes() {
        let at = |text: &str| ends(&tokenize(text));
        assert_eq!(at("a b"), Some(vec![0, 1, 2]));
        assert_eq!(at(""), Some(vec![]));
        // `f(`, `(`, `[`, `]`, `)`, `{`, `}`, `)`, then `g(`, `)`.
        assert_eq!(at("f(([]){})g()"), Some(vec![7, 4, 3, 3, 4, 6, 6, 7, 9, 9]));
        for wrong in ["(", ")", "(]", "[(])", "f(()", "())", "{)", "a)b("] {
            assert_eq!(at(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_long_value_is_checked_as_a_short_one_is() {
        for n in [1, 5, 6, 7, 8, 40] {
            // Six tokens each, past what's checked without allocating.
            let good = "calc(var(--a) + 1px)".repeat(n);
            assert_eq!(value(&tokenize(&good)), Some(true), "{n}");
            assert_eq!(value(&tokenize(&format!("{good})"))), None, "{n}");
            assert_eq!(value(&tokenize(&format!("{good}var(a)"))), None, "{n}");
            assert_eq!(value(&tokenize(&"min(1px)".repeat(n))), Some(false), "{n}");
        }
    }
}

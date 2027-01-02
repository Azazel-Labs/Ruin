//! Static CSS Conditional 3/4 feature queries. Conditions are evaluated when a sheet is parsed.

use crate::dom::{Atoms, SourceId};

use crate::style::WEB;
use crate::style::selector;
use crate::style::token::{Tok, Token, name_eq};

use super::{components, declaration};

/// None is an invalid condition; unknown, balanced future syntax is a false general-enclosed. `web` says that the sheet
/// is on a page of the web's ([`Place::on_web`](super::Place::on_web)).
pub(super) fn evaluate(text: &str, toks: &[Token<'_>], atoms: &mut Atoms, web: bool) -> Option<bool> {
    let ends = components::ends(toks)?;
    let mut values = vec![false; toks.len()];
    // Children precede parents. Deep parentheses do not consume the call stack.
    for i in (0..toks.len()).rev() {
        let inner = &toks[i + 1..=ends[i]];
        match toks[i].tok {
            Tok::LParen => {
                values[i] = condition(toks, i + 1, ends[i], &ends, &values)
                    .unwrap_or_else(|| supported_declaration(text, &inner[..inner.len() - 1]));
            }
            Tok::Function(f) if name_eq(f, "selector") && WEB && web && selector::has_web_parts(inner) => {
                values[i] = selector::web_supported(&inner[..inner.len() - 1], atoms);
            }
            Tok::Function(f) if name_eq(f, "selector") => {
                let mut warnings = Vec::new();
                values[i] = selector::parse_list_reported(&inner[..inner.len() - 1], atoms, &mut warnings).is_ok_and(
                    |selectors| {
                        let mut supported = selectors.len() == 1 && warnings.is_empty();
                        for selector in selectors {
                            for (compound, _) in selector.parts {
                                compound.visit(&mut |c| {
                                    // Empty forgiving lists can match nothing in a style rule, but do
                                    // not contain a supported selector for a feature query.
                                    supported &= c.logical.iter().all(|l| !l.arguments().is_empty());
                                });
                            }
                        }
                        supported
                    },
                );
            }
            _ => {}
        }
    }
    condition(toks, 0, toks.len(), &ends, &values)
}

fn condition(toks: &[Token<'_>], mut i: usize, limit: usize, ends: &[usize], values: &[bool]) -> Option<bool> {
    let space = |i: &mut usize| {
        while *i < limit && toks[*i].tok == Tok::Whitespace {
            *i += 1;
        }
    };
    let operand = |i: &mut usize| {
        space(i);
        if *i >= limit || !matches!(toks[*i].tok, Tok::LParen | Tok::Function(_)) {
            return None;
        }
        let value = values[*i];
        *i = ends[*i] + 1;
        Some(value)
    };
    space(&mut i);
    let negate = i < limit && matches!(toks[i].tok, Tok::Ident(n) if name_eq(n, "not"));
    if negate {
        i += 1;
    }
    let mut result = operand(&mut i)?;
    space(&mut i);
    if negate {
        return (i == limit).then_some(!result);
    }
    let mut conjunction = None;
    while i < limit {
        let Tok::Ident(n) = toks[i].tok else { return None };
        let and = if name_eq(n, "and") {
            true
        } else if name_eq(n, "or") {
            false
        } else {
            return None;
        };
        if conjunction.is_some_and(|previous| previous != and) {
            return None;
        }
        conjunction = Some(and);
        i += 1;
        // Always parse the RHS; boolean short-circuiting must not hide malformed syntax.
        let next = operand(&mut i)?;
        result = if and { result && next } else { result || next };
        space(&mut i);
    }
    Some(result)
}

pub(super) fn supported_declaration(text: &str, toks: &[Token<'_>]) -> bool {
    // Keep future syntax cheap, especially deeply nested general-enclosed parentheses.
    if !matches!(
        toks.iter().find(|t| t.tok != Tok::Whitespace).map(|t| t.tok),
        Some(Tok::Ident(_))
    ) {
        return false;
    }
    let mut out = Vec::new();
    declaration(text, toks, SourceId(0), 0, &mut Vec::new(), &mut Vec::new(), &mut out);
    !out.is_empty()
}

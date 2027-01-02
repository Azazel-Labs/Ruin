//! Rules for WebKit's own scrollbar parts, `::-webkit-scrollbar` and the rest. Sheets carry them for browsers from before
//! `scrollbar-width` and `scrollbar-color`, so a sheet that sets one of those has nothing to be told.

use super::Rule;
use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::selector::SelectorError;
use crate::style::token::{Tok, Token, lowercase};

/// The first of a sheet's rules for them, and how many diagnostics came before it.
#[derive(Default)]
pub(super) struct Scrollbars(Option<(usize, Span)>);

impl Scrollbars {
    /// Whether the rule that `error` is about styles only these, all its selectors: it's noted then, not reported.
    pub(super) fn take(&mut self, selectors: &[Token<'_>], error: &SelectorError, diags: &[Diagnostic]) -> bool {
        // Whether the selector being read names one, outside of what's in its parentheses.
        let (mut depth, mut named) = (0i32, false);
        for (i, t) in selectors.iter().enumerate() {
            match t.tok {
                Tok::Function(_) | Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                Tok::Comma if depth == 0 => {
                    if !named {
                        return false;
                    }
                    named = false;
                }
                Tok::Ident(n) if depth == 0 && i >= 2 => {
                    let double = selectors[i - 2..i].iter().all(|t| t.tok == Tok::Colon);
                    named |= double && lowercase(n).starts_with("-webkit-scrollbar");
                }
                _ => {}
            }
        }
        if named && self.0.is_none() {
            self.0 = Some((diags.len(), error.span));
        }
        named
    }

    /// Says once, where the first of them is, what to write instead, unless `rules` have it.
    pub(super) fn report(self, rules: &[Rule], source: SourceId, base: u32, diags: &mut Vec<Diagnostic>) {
        let Some((at, span)) = self.0 else { return };
        let standard = |r: &Rule| {
            r.declarations
                .iter()
                .any(|d| matches!(d.decl.longhand_name(), "scrollbar-width" | "scrollbar-color"))
        };
        if rules.iter().any(standard) {
            return;
        }
        let d = Diagnostic::warning(
            "unsupported-selector",
            source,
            span.offset(base),
            "`::-webkit-scrollbar` isn't in the standard, and Ruin ignores this sheet's rules for it and its parts",
        );
        diags.insert(
            at,
            d.with_help(
                "style scrollbars with `scrollbar-width` (`auto`, `thin` or `none`) and `scrollbar-color` (the thumb's color, then the track's)",
            ),
        );
    }
}

#[cfg(test)]
mod tests;

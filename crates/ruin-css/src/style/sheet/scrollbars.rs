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
mod tests {
    use crate::dom::{Atoms, Diagnostic, Severity, SourceId};
    use crate::style::sheet::{Origin, parse_sheet};

    fn said(css: &str) -> Vec<Diagnostic> {
        let mut diags = Vec::new();
        parse_sheet(css, SourceId(0), 5, Origin::Author, &mut Atoms::default(), &mut diags);
        diags
    }

    #[test]
    fn a_sheet_hears_once_what_to_write_instead() {
        let css = "a { colr: red } .list::-webkit-scrollbar { width: 8px }
            ::-webkit-scrollbar-thumb:hover, ::-WebKit-Scrollbar-Track { background: red }
            @media (width > 1px) { ::-webkit-scrollbar { display: none } } b { colr: red }";
        let found = said(css);
        let codes: Vec<_> = found.iter().map(|d| d.code).collect();
        assert_eq!(codes, ["unknown-property", "unsupported-selector", "unknown-property"]);
        let d = &found[1];
        assert_eq!(d.severity, Severity::Warning);
        assert_eq!(d.span.start as usize, css.find("::-webkit").unwrap() + 5);
        let help = d.help.as_deref().unwrap();
        assert!(
            help.contains("`scrollbar-width`") && help.contains("`scrollbar-color`"),
            "{help}"
        );
    }

    #[test]
    fn a_sheet_with_the_standard_property_hears_nothing() {
        for own in [
            "scrollbar-width: none",
            "scrollbar-color: red blue",
            "scrollbar-color: var(--a)",
            "scrollbar-width: inherit",
        ] {
            let css = format!("a::-webkit-scrollbar {{ display: none }} @media (width > 1px) {{ a {{ {own} }} }}");
            assert!(said(&css).is_empty(), "{own}: {:?}", said(&css));
        }
    }

    #[test]
    fn a_rule_for_something_else_too_is_an_error_as_ever() {
        for selectors in [
            "p, a::-webkit-scrollbar",
            "a::-webkit-scrollbar, p",
            "a::-webkit-resizer",
            "a:is(b, ::-webkit-scrollbar)::nope",
        ] {
            let found = said(&format!("{selectors} {{ width: 8px }} a {{ scrollbar-width: none }}"));
            assert!(
                found
                    .iter()
                    .any(|d| d.code == "unsupported-selector" && d.severity == Severity::Error),
                "{selectors}: {found:?}"
            );
        }
    }
}

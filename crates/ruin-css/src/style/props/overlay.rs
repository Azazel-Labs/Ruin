//! The user agent sheet's own `overlay`, which puts an element over the page.

use super::*;

/// Parses the user agent sheet's `overlay: auto`, which no page's sheet has: `None` for anything else.
pub(super) fn parse(name: &str, toks: &[Token<'_>]) -> Option<Decl> {
    if name != "overlay" || !color_adjust::in_user_agent() {
        return None;
    }
    let mut i = Input::new(toks);
    (i.eat_ident("auto") && i.at_end()).then_some(Decl::Overlay(true))
}

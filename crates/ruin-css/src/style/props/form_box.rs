//! `field-sizing`, `resize` and `scrollbar-gutter`, and the user agent sheet's own `overlay`.

use super::*;

/// One of these properties' values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormBoxDecl {
    /// The user agent sheet's alone: a page can't put an element over the page itself.
    Overlay(bool),
    FieldSizing(FieldSizing),
    Resize(Resize),
    ScrollbarGutter(ScrollbarGutter),
}

impl FormBoxDecl {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Overlay(_) => "overlay",
            Self::FieldSizing(_) => "field-sizing",
            Self::Resize(_) => "resize",
            Self::ScrollbarGutter(_) => "scrollbar-gutter",
        }
    }

    pub(super) fn apply(self, s: &mut ComputedStyle) {
        match self {
            // The cascade then gives one the document opened its place.
            Self::Overlay(on) => s.overlay = if on { Overlay::TOP } else { Overlay::NONE },
            Self::FieldSizing(v) => s.field_sizing = v,
            Self::Resize(v) => s.resize = v,
            Self::ScrollbarGutter(v) => s.scrollbar_gutter = v,
        }
    }
}

/// Parses the user agent sheet's `overlay: auto`, which no page's sheet has: `None` for anything else.
pub(super) fn parse_overlay(name: &str, toks: &[Token<'_>]) -> Option<Decl> {
    if name != "overlay" || !color_adjust::in_user_agent() {
        return None;
    }
    let mut i = Input::new(toks);
    (i.eat_ident("auto") && i.at_end()).then_some(Decl::FormBox(FormBoxDecl::Overlay(true)))
}

/// Parses one of the rest into `out`. `Ok(false)` when `name` is none of them.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    let mut word = || i.ident().map(lowercase);
    let decl = match name {
        "field-sizing" => FormBoxDecl::FieldSizing(match word().as_deref() {
            Some("fixed") => FieldSizing::Fixed,
            Some("content") => FieldSizing::Content,
            _ => return Err(None),
        }),
        "resize" => FormBoxDecl::Resize(match word().as_deref() {
            Some("none") => Resize::None,
            Some("both") => Resize::Both,
            Some("horizontal") => Resize::Horizontal,
            Some("vertical") => Resize::Vertical,
            Some("block") => Resize::Block,
            Some("inline") => Resize::Inline,
            _ => return Err(None),
        }),
        "scrollbar-gutter" => {
            let first = word();
            let second = word();
            FormBoxDecl::ScrollbarGutter(match (first.as_deref(), second.as_deref()) {
                (Some("auto"), None) => ScrollbarGutter::Auto,
                (Some("stable"), None) => ScrollbarGutter::Stable,
                (Some("stable"), Some("both-edges")) | (Some("both-edges"), Some("stable")) => {
                    ScrollbarGutter::BothEdges
                }
                _ => return Err(None),
            })
        }
        _ => return Ok(false),
    };
    out.push(Decl::FormBox(decl));
    Ok(true)
}

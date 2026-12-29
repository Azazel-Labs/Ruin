//! Parsing `line-clamp` and its longhands, and the legacy box that `-webkit-line-clamp` came with.

use super::*;
use std::num::NonZeroU16;

/// A declaration of what a [`LineClamp`] is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClampDecl {
    /// `max-lines`: the lines, if it says how many, and whether `auto` is beside them.
    MaxLines(Option<u16>, bool),
    Continue(Continue),
    /// `display: -webkit-box`, or `-webkit-inline-box` if it's true.
    LegacyBox(bool),
    /// `-webkit-box-orient`: whether it's vertical.
    LegacyOrient(bool),
}

/// The longhands of `line-clamp`.
pub(super) const LONGHANDS: &[&str] = &["max-lines", "block-ellipsis", "continue"];

impl ClampDecl {
    pub(super) fn name(self) -> &'static str {
        match self {
            ClampDecl::MaxLines(..) => "max-lines",
            ClampDecl::Continue(_) => "continue",
            ClampDecl::LegacyBox(_) => "display",
            ClampDecl::LegacyOrient(_) => "-webkit-box-orient",
        }
    }

    pub(super) fn apply(self, s: &mut ComputedStyle) {
        match self {
            ClampDecl::MaxLines(n, auto) => {
                s.line_clamp.lines = n.and_then(NonZeroU16::new);
                s.line_clamp.height_too = auto && n.is_some();
            }
            ClampDecl::Continue(v) => s.line_clamp.after = v,
            ClampDecl::LegacyBox(inline) => {
                s.display = if inline { Display::InlineFlex } else { Display::Flex };
                s.line_clamp.set_boxed(true);
            }
            ClampDecl::LegacyOrient(v) => s.line_clamp.set_vertical(v),
        }
    }
}

/// Copies property `name` from `p` into `s`, for a CSS-wide keyword; false if it isn't one of these.
pub(super) fn copy(name: &str, s: &mut ComputedStyle, p: &ComputedStyle) -> bool {
    let from = p.line_clamp;
    match name {
        "max-lines" => (s.line_clamp.lines, s.line_clamp.height_too) = (from.lines, from.height_too),
        "continue" => s.line_clamp.after = from.after,
        "-webkit-box-orient" => s.line_clamp.set_vertical(from.vertical()),
        _ => return false,
    }
    true
}

/// `-webkit-box` or `-webkit-inline-box`, for `display`; `None` when the value is another.
pub(super) fn legacy_box(i: &mut Input<'_, '_>) -> Option<Decl> {
    let inline = if i.eat_ident("-webkit-box") {
        false
    } else if i.eat_ident("-webkit-inline-box") {
        true
    } else {
        return None;
    };
    Some(Decl::Clamp(ClampDecl::LegacyBox(inline)))
}

fn lines(i: &mut Input<'_, '_>) -> Option<u16> {
    let n = i.integer().filter(|v| *v >= 1)?;
    Some(n.min(i32::from(u16::MAX)) as u16)
}

/// `no-ellipsis | ellipsis | <string>`, or `None` when it's something else.
fn ellipsis(i: &mut Input<'_, '_>) -> Option<BlockEllipsis> {
    if i.eat_ident("no-ellipsis") {
        return Some(BlockEllipsis::No);
    }
    if i.eat_ident("ellipsis") {
        return Some(BlockEllipsis::Ellipsis);
    }
    let Some(Tok::Str(s)) = i.peek() else { return None };
    i.pos += 1;
    // Its line breaks are collapsed as in ordinary text.
    let text: String = unescape(s).chars().map(|c| if c == '\n' { ' ' } else { c }).collect();
    Some(BlockEllipsis::Text(text.into()))
}

/// Parses `line-clamp`, `-webkit-line-clamp`, one of their longhands or `-webkit-box-orient` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let mut whole = |(n, auto): (Option<u16>, bool), end: BlockEllipsis, after: Continue| {
        out.push(Decl::Clamp(ClampDecl::MaxLines(n, auto)));
        out.push(Decl::Spacing(Spacing::BlockEllipsis(end)));
        out.push(Decl::Clamp(ClampDecl::Continue(after)));
    };
    match name {
        "line-clamp" | "-webkit-line-clamp" if i.eat_ident("none") => {
            whole((None, false), BlockEllipsis::No, Continue::Normal);
        }
        "-webkit-line-clamp" => {
            let n = lines(i).ok_or(None)?;
            whole((Some(n), false), BlockEllipsis::Ellipsis, Continue::Legacy);
        }
        "line-clamp" => {
            let (mut n, mut auto, mut end, mut after) = (None, false, None, Continue::Collapse);
            while !i.at_end() {
                if !auto && i.eat_ident("auto") {
                    auto = true;
                } else if i.eat_ident("-webkit-legacy") {
                    if n.is_none() && !auto && end.is_none() || !i.at_end() {
                        return Err(None);
                    }
                    after = Continue::Legacy;
                } else if n.is_none() && matches!(i.peek(), Some(Tok::Number(_))) {
                    n = Some(lines(i).ok_or(None)?);
                } else if end.is_none() {
                    end = Some(ellipsis(i).ok_or(None)?);
                } else {
                    return Err(None);
                }
            }
            if n.is_none() && !auto && end.is_none() {
                return Err(None);
            }
            whole((n, auto), end.unwrap_or(BlockEllipsis::Ellipsis), after);
        }
        "max-lines" => {
            let (mut n, mut auto) = (None, false);
            while !i.at_end() {
                if !auto && i.eat_ident("auto") {
                    auto = true;
                } else if n.is_none() {
                    n = Some(lines(i).ok_or(None)?);
                } else {
                    return Err(None);
                }
            }
            if n.is_none() && !auto {
                return Err(None);
            }
            out.push(Decl::Clamp(ClampDecl::MaxLines(n, auto)));
        }
        "block-ellipsis" => {
            out.push(Decl::Spacing(Spacing::BlockEllipsis(ellipsis(i).ok_or(None)?)));
        }
        "continue" => {
            let v = match i.ident().map(lowercase).as_deref() {
                Some("normal") => Continue::Normal,
                Some("collapse") => Continue::Collapse,
                Some("-webkit-legacy") => Continue::Legacy,
                Some("discard") => {
                    return Err(Some(DeclError::UnsupportedValue {
                        reason: "`discard` isn't supported, as nothing prints or goes on in another box; `collapse` \
                                 shows the same",
                    }));
                }
                _ => return Err(None),
            };
            out.push(Decl::Clamp(ClampDecl::Continue(v)));
        }
        _ => {
            let vertical = match i.ident().map(lowercase).as_deref() {
                Some("vertical" | "block-axis") => true,
                Some("horizontal" | "inline-axis") => false,
                _ => return Err(None),
            };
            out.push(Decl::Clamp(ClampDecl::LegacyOrient(vertical)));
        }
    }
    Ok(())
}

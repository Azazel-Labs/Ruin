//! Parsing CSS Scroll Snap's properties, and `scroll-behavior`.

use super::*;

/// Parses scroll snap property `name` (or a side of `scroll-padding` or `scroll-margin`) into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    match name {
        "scroll-snap-type" => {
            let snap = if i.eat_ident("none") {
                (SnapAxis::None, false)
            } else {
                let axis = match lowercase(i.ident().ok_or(None)?).as_ref() {
                    "x" | "inline" => SnapAxis::X,
                    "y" | "block" => SnapAxis::Y,
                    "both" => SnapAxis::Both,
                    _ => return Err(None),
                };
                let mandatory = if i.eat_ident("mandatory") {
                    true
                } else {
                    i.eat_ident("proximity");
                    false
                };
                (axis, mandatory)
            };
            out.push(Decl::ScrollSnapType(snap.0, snap.1));
        }
        "scroll-snap-align" => {
            let one = |i: &mut Input<'_, '_>| match lowercase(i.ident()?).as_ref() {
                "none" => Some(SnapAlign::None),
                "start" => Some(SnapAlign::Start),
                "end" => Some(SnapAlign::End),
                "center" => Some(SnapAlign::Center),
                _ => None,
            };
            let block = one(i).ok_or(None)?;
            let inline = if i.at_end() { block } else { one(i).ok_or(None)? };
            out.push(Decl::ScrollSnapAlign([inline, block]));
        }
        "scroll-snap-stop" => {
            let always = if i.eat_ident("always") {
                true
            } else if i.eat_ident("normal") {
                false
            } else {
                return Err(None);
            };
            out.push(Decl::ScrollSnapStop(always));
        }
        "scroll-behavior" => {
            let smooth = if i.eat_ident("smooth") {
                true
            } else if i.eat_ident("auto") {
                false
            } else {
                return Err(None);
            };
            out.push(Decl::ScrollBehavior(smooth));
        }
        "scroll-padding" => four(i, scroll_padding)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::ScrollPadding(s, v))),
        "scroll-padding-top" | "scroll-padding-right" | "scroll-padding-bottom" | "scroll-padding-left" => {
            out.push(Decl::ScrollPadding(side(&name[15..]), scroll_padding(i).ok_or(None)?))
        }
        "scroll-margin" => four(i, scroll_margin)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::ScrollMargin(s, v))),
        "scroll-margin-top" | "scroll-margin-right" | "scroll-margin-bottom" | "scroll-margin-left" => {
            out.push(Decl::ScrollMargin(side(&name[14..]), scroll_margin(i).ok_or(None)?))
        }
        _ => return Err(None),
    }
    Ok(())
}

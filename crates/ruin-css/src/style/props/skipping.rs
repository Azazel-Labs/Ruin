//! Parsing `content-visibility`, the `contain-intrinsic-size` properties and `overflow-anchor`.

use super::*;

/// Parses property `name`, one of those, into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    match name {
        "content-visibility" => {
            let v = match i.ident().map(lowercase).as_deref() {
                Some("visible") => ContentVisibility::Visible,
                Some("auto") => ContentVisibility::Auto,
                Some("hidden") => ContentVisibility::Hidden,
                _ => return Err(None),
            };
            out.push(Decl::ContentVisibility(v));
        }
        "contain-intrinsic-width" => out.push(Decl::ContainIntrinsic(0, size(i).ok_or(None)?)),
        "contain-intrinsic-height" => out.push(Decl::ContainIntrinsic(1, size(i).ok_or(None)?)),
        "contain-intrinsic-size" => {
            let x = size(i).ok_or(None)?;
            let y = if i.at_end() { x } else { size(i).ok_or(None)? };
            out.push(Decl::ContainIntrinsic(0, x));
            out.push(Decl::ContainIntrinsic(1, y));
        }
        "overflow-anchor" => {
            let none = match i.ident().map(lowercase).as_deref() {
                Some("auto") => false,
                Some("none") => true,
                _ => return Err(None),
            };
            out.push(Decl::OverflowAnchor(none));
        }
        _ => return Err(None),
    }
    Ok(())
}

/// One axis: `auto? [none | <length>]`.
fn size(i: &mut Input<'_, '_>) -> Option<IntrinsicSize> {
    let remembered = i.eat_ident("auto");
    let length = if i.eat_ident("none") {
        None
    } else {
        Some(non_negative(i).filter(|l| !l.has_percent())?)
    };
    Some(IntrinsicSize { remembered, length })
}

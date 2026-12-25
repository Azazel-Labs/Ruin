//! `border-collapse`, `border-spacing`, `caption-side`, `empty-cells` and `table-layout`.

use super::*;
use crate::style::computed::CaptionSide;

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    if name == "border-spacing" {
        let across = spacing(i)?;
        let down = if i.at_end() { across } else { spacing(i)? };
        out.push(Decl::BorderSpacing(across, down));
        return Ok(());
    }
    let word = i.ident().map(lowercase).ok_or(None)?;
    out.push(match (name, word.as_ref()) {
        ("border-collapse", "separate") => Decl::BorderCollapse(false),
        ("border-collapse", "collapse") => Decl::BorderCollapse(true),
        ("caption-side", "top") => Decl::CaptionSide(CaptionSide::Top),
        ("caption-side", "bottom") => Decl::CaptionSide(CaptionSide::Bottom),
        ("empty-cells", "show") => Decl::EmptyCells(false),
        ("empty-cells", "hide") => Decl::EmptyCells(true),
        ("table-layout", "auto") => Decl::TableLayout(false),
        ("table-layout", "fixed") => Decl::TableLayout(true),
        _ => return Err(None),
    });
    Ok(())
}

/// A length that isn't negative, nor a percentage.
fn spacing(i: &mut Input<'_, '_>) -> Result<Length, Option<DeclError>> {
    non_negative(i).filter(|l| !l.has_percent()).ok_or(None)
}

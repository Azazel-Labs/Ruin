//! `ruby-position`, `ruby-align` and `ruby-merge`.

use super::*;
use crate::style::computed::{RubyAlign, RubyMerge, RubyPosition};

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    out.push(match name {
        "ruby-position" => Decl::RubyPosition(position(i)?),
        "ruby-align" => Decl::RubyAlign(match i.ident().map(lowercase).as_deref() {
            Some("start") => RubyAlign::Start,
            Some("center") => RubyAlign::Center,
            Some("space-between") => RubyAlign::SpaceBetween,
            Some("space-around") => RubyAlign::SpaceAround,
            _ => return Err(None),
        }),
        "ruby-merge" => Decl::RubyMerge(match i.ident().map(lowercase).as_deref() {
            Some("separate") => RubyMerge::Separate,
            Some("merge") => RubyMerge::Merge,
            Some("auto") => RubyMerge::Auto,
            _ => return Err(None),
        }),
        _ => return Err(None),
    });
    Ok(())
}

/// `[alternate || [over | under]] | inter-character`.
fn position(i: &mut Input<'_, '_>) -> Result<RubyPosition, Option<DeclError>> {
    let (mut alternate, mut side) = (false, None);
    while !i.at_end() {
        match i.ident().map(lowercase).as_deref() {
            Some("alternate") if !alternate => alternate = true,
            Some(s @ ("over" | "under")) if side.is_none() => side = Some(s == "under"),
            Some("inter-character") if !alternate && side.is_none() && i.at_end() => {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "inter-character annotations are set vertically beside each character, and Ruin sets \
                             annotations only along the line; `over` puts them over the base",
                }));
            }
            _ => return Err(None),
        }
    }
    Ok(match (alternate, side) {
        (false, None) => return Err(None),
        (true, None | Some(false)) => RubyPosition::AlternateOver,
        (true, Some(true)) => RubyPosition::AlternateUnder,
        (false, Some(false)) => RubyPosition::Over,
        (false, Some(true)) => RubyPosition::Under,
    })
}

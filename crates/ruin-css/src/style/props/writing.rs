//! Parsing the properties of which way text runs: `direction`, `unicode-bidi`, `writing-mode`, `text-orientation` and
//! `text-combine-upright`.

use super::*;

/// The value of property `name`, one of those.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>) -> Option<Decl> {
    let word = lowercase(i.ident()?);
    let word = word.as_ref();
    Some(match name {
        "direction" => Decl::Direction(match word {
            "ltr" => TextDirection::Ltr,
            "rtl" => TextDirection::Rtl,
            _ => return None,
        }),
        "unicode-bidi" => Decl::UnicodeBidi(match word {
            "normal" => UnicodeBidi::Normal,
            "embed" => UnicodeBidi::Embed,
            "isolate" => UnicodeBidi::Isolate,
            "bidi-override" => UnicodeBidi::BidiOverride,
            "isolate-override" => UnicodeBidi::IsolateOverride,
            "plaintext" => UnicodeBidi::Plaintext,
            _ => return None,
        }),
        "writing-mode" => Decl::WritingMode(match word {
            "horizontal-tb" => WritingMode::HorizontalTb,
            "vertical-rl" => WritingMode::VerticalRl,
            "vertical-lr" => WritingMode::VerticalLr,
            "sideways-rl" => WritingMode::SidewaysRl,
            "sideways-lr" => WritingMode::SidewaysLr,
            _ => return None,
        }),
        "text-orientation" => Decl::TextOrientation(match word {
            "mixed" => TextOrientation::Mixed,
            "upright" => TextOrientation::Upright,
            "sideways" | "sideways-right" => TextOrientation::Sideways,
            _ => return None,
        }),
        "text-combine-upright" => Decl::TextCombine(match word {
            "none" => TextCombine::None,
            "all" => TextCombine::All,
            _ => return None,
        }),
        _ => return None,
    })
}

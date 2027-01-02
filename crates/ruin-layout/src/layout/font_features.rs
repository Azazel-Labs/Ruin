//! Resolve CSS feature precedence once when collecting HTML or SVG text runs.

use crate::style::computed::*;
use crate::text::{FontFeatures, FontId, TextEngine};

/// The features of text of `style` drawn in `font`, one of `engine`'s: what the font's `@font-face` rule says first, then
/// the variant properties and kerning, then letters set apart, which don't join, and explicit feature settings last
/// (CSS Fonts 4 §7.2). The ordinary style has no settings and allocates nothing.
pub fn font_features(style: &ComputedStyle, engine: &TextEngine, font: FontId) -> FontFeatures {
    let face = engine.features_of(font);
    let mut settings = face.settings.to_vec();
    match style.font_kerning {
        FontKerning::Auto => {}
        FontKerning::Normal => settings.push((*b"kern", 1)),
        FontKerning::None => settings.push((*b"kern", 0)),
    }
    for (k, tag) in [
        *b"lnum", *b"onum", *b"pnum", *b"tnum", *b"frac", *b"afrc", *b"ordn", *b"zero",
    ]
    .into_iter()
    .enumerate()
    {
        if style.font_variant_numeric.0 & (1 << k) != 0 {
            settings.push((tag, 1));
        }
    }
    for (k, tags) in [&[*b"liga", *b"clig"][..], &[*b"dlig"], &[*b"hlig"], &[*b"calt"]]
        .into_iter()
        .enumerate()
    {
        let bits = (style.font_variant_ligatures.0 >> (k * 2)) & 3;
        if bits != 0 {
            settings.extend(tags.iter().map(|&tag| (tag, u32::from(bits == 1))));
        }
    }
    use FontVariantCaps as C;
    let caps: &[[u8; 4]] = match style.font_variant_caps {
        C::SMALL => &[*b"smcp"],
        C::ALL_SMALL => &[*b"smcp", *b"c2sc"],
        C::PETITE => &[*b"pcap"],
        C::ALL_PETITE => &[*b"pcap", *b"c2pc"],
        C::UNICASE => &[*b"unic"],
        C::TITLING => &[*b"titl"],
        _ => &[],
    };
    settings.extend(caps.iter().map(|&tag| (tag, 1)));
    match style.font_variant_position {
        FontVariantPosition::SUB => settings.push((*b"subs", 1)),
        FontVariantPosition::SUPER => settings.push((*b"sups", 1)),
        _ => {}
    }
    for (k, tag) in [
        *b"jp78", *b"jp83", *b"jp90", *b"jp04", *b"smpl", *b"trad", *b"fwid", *b"pwid", *b"ruby",
    ]
    .into_iter()
    .enumerate()
    {
        if style.font_variant_east_asian.0 & (1 << k) != 0 {
            settings.push((tag, 1));
        }
    }
    if style
        .font_variant_alternates
        .contains(FontVariantAlternates::HISTORICAL)
    {
        settings.push((*b"hist", 1));
    }
    settings.extend(style.font_details().alternate_features(face.family));
    let spacing = style.text_spacing();
    let inter_character = spacing.justify == TextJustify::InterCharacter
        && (style.text_align == TextAlign::Justify || spacing.align_last == TextAlignLast::Justify);
    if style.letter_spacing != 0.0 || inter_character {
        for (tag, by_itself) in [(*b"liga", true), (*b"clig", true), (*b"dlig", false), (*b"hlig", false)] {
            if by_itself && face.ligates || settings.iter().any(|(t, v)| *t == tag && *v != 0) {
                settings.push((tag, 0));
            }
        }
    }
    if let Some(explicit) = &style.font_details().features {
        settings.extend(explicit.iter().copied());
    }
    FontFeatures::new(settings)
}

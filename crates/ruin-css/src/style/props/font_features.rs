//! The font feature longhands and font-variant shorthand.

use super::*;
use crate::style::token::name_value;

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    if name == "font-feature-settings" {
        out.push(Decl::FontFeatureSettings(settings(i)?));
        return Ok(());
    }
    if name == "font-kerning" {
        let value = match i.ident().map(lowercase).as_deref() {
            Some("auto") => FontKerning::Auto,
            Some("normal") => FontKerning::Normal,
            Some("none") => FontKerning::None,
            _ => return Err(None),
        };
        out.push(Decl::FontKerning(value));
        return Ok(());
    }
    let mut v = Variants::default();
    if i.eat_ident("normal") {
        // No feature overrides.
    } else if matches!(name, "font-variant" | "font-variant-ligatures") && i.eat_ident("none") {
        v.ligatures = FontVariantLigatures::NONE;
    } else {
        let mut any = false;
        let mut named: Vec<(AlternateKind, Arc<str>)> = Vec::new();
        while !i.at_end() {
            if let Some(Tok::Function(function)) = i.peek()
                && matches!(name, "font-variant" | "font-variant-alternates")
            {
                let function = lowercase(function);
                let kind = AlternateKind::ALL
                    .into_iter()
                    .find(|k| function == k.at_rule())
                    .ok_or(None)?;
                if named.iter().any(|(k, _)| *k == kind) {
                    return Err(None);
                }
                i.next();
                let mut args = i.args().ok_or(None)?;
                let many = matches!(kind, AlternateKind::Styleset | AlternateKind::CharacterVariant);
                loop {
                    let arg = args.ident().ok_or(None)?;
                    if matches!(
                        lowercase(arg).as_str(),
                        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "default"
                    ) {
                        return Err(None);
                    }
                    named.push((kind, name_value(arg).as_ref().into()));
                    if !many || !args.eat(Tok::Comma) {
                        break;
                    }
                }
                if !args.at_end() {
                    return Err(None);
                }
                any = true;
                continue;
            }
            let word = i.ident().map(lowercase).ok_or(None)?;
            v.keyword(name, &word)?;
            any = true;
        }
        if !any {
            return Err(None);
        }
        // Their order says nothing, so it's always the same; names of one kind stay as they are.
        named.sort_by_key(|(k, _)| *k);
        v.alternates.named = named.into();
    }
    v.push(name, out);
    Ok(())
}

/// `normal`, or feature tags with their values: what `font-feature-settings` takes, here and in `@font-face`.
pub(crate) fn feature_settings(i: &mut Input<'_, '_>) -> Option<FontFeatureSettings> {
    settings(i).ok()
}

fn settings(i: &mut Input<'_, '_>) -> Result<FontFeatureSettings, Option<DeclError>> {
    if i.eat_ident("normal") {
        return Ok(None);
    }
    let mut settings = Vec::new();
    loop {
        let Some(Tok::Str(tag)) = i.next() else {
            return Err(None);
        };
        let tag = unescape(tag);
        if tag.len() != 4 || !tag.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
            return Err(None);
        }
        let tag: [u8; 4] = tag.as_bytes().try_into().unwrap();
        let value = if i.eat_ident("on") {
            1
        } else if i.eat_ident("off") {
            0
        } else if i.at_end() || i.peek() == Some(Tok::Comma) {
            1
        } else {
            u32::try_from(i.integer().ok_or(None)?).map_err(|_| None)?
        };
        if let Some((_, old)) = settings.iter_mut().find(|(t, _)| *t == tag) {
            *old = value;
        } else {
            settings.push((tag, value));
        }
        if !i.eat(Tok::Comma) {
            break;
        }
    }
    settings.sort_unstable_by_key(|setting| setting.0);
    Ok(Some(settings.into()))
}

#[derive(Default)]
struct Variants {
    ligatures: FontVariantLigatures,
    caps: FontVariantCaps,
    position: FontVariantPosition,
    numeric: FontVariantNumeric,
    east_asian: FontVariantEastAsian,
    alternates: FontAlternates,
    emoji: FontVariantEmoji,
}

impl Variants {
    fn keyword(&mut self, name: &str, word: &str) -> Result<(), Option<DeclError>> {
        macro_rules! take {
            ($css:literal, $field:ident, $ty:ident) => {
                if matches!(name, "font-variant" | $css)
                    && let Some(&(_, value, group)) = $ty::KEYWORDS.iter().find(|&&(key, _, _)| key == word)
                {
                    if self.$field.0 & group != 0 {
                        return Err(None);
                    }
                    self.$field.0 |= value.0;
                    return Ok(());
                }
            };
        }
        take!("font-variant-ligatures", ligatures, FontVariantLigatures);
        take!("font-variant-caps", caps, FontVariantCaps);
        take!("font-variant-position", position, FontVariantPosition);
        take!("font-variant-east-asian", east_asian, FontVariantEastAsian);
        if matches!(name, "font-variant" | "font-variant-alternates") && word == "historical-forms" {
            return if std::mem::replace(&mut self.alternates.historical, true) {
                Err(None)
            } else {
                Ok(())
            };
        }
        if matches!(name, "font-variant" | "font-variant-emoji") {
            let emoji = match word {
                "text" => FontVariantEmoji::Text,
                "emoji" => FontVariantEmoji::Emoji,
                "unicode" => FontVariantEmoji::Unicode,
                _ => FontVariantEmoji::Normal,
            };
            if emoji != FontVariantEmoji::Normal {
                return if std::mem::replace(&mut self.emoji, emoji) == FontVariantEmoji::Normal {
                    Ok(())
                } else {
                    Err(None)
                };
            }
        }
        if matches!(name, "font-variant" | "font-variant-numeric")
            && let Some((k, &(_, value))) = FontVariantNumeric::KEYWORDS
                .iter()
                .enumerate()
                .find(|(_, (key, _))| *key == word)
        {
            let group = if k < 6 { 0b11 << (k & !1) } else { value.0 };
            if self.numeric.0 & group != 0 {
                return Err(None);
            }
            self.numeric.0 |= value.0;
            return Ok(());
        }
        Err(None)
    }

    fn push(self, name: &str, out: &mut Vec<Decl>) {
        for decl in [
            Decl::FontVariantLigatures(self.ligatures),
            Decl::FontVariantCaps(self.caps),
            Decl::FontVariantPosition(self.position),
            Decl::FontVariantNumeric(self.numeric),
            Decl::FontVariantEastAsian(self.east_asian),
            Decl::FontControl(FontControl::Alternates(self.alternates)),
            Decl::FontControl(FontControl::Emoji(self.emoji)),
        ] {
            if name == "font-variant" || decl.longhand_name() == name {
                out.push(decl);
            }
        }
    }
}

/// The `font` shorthand resets all implemented feature longhands, then sets its CSS2 caps value.
pub(super) fn reset(caps: FontVariantCaps, out: &mut Vec<Decl>) {
    Variants {
        caps,
        ..Default::default()
    }
    .push("font-variant", out);
    out.push(Decl::FontFeatureSettings(None));
    out.push(Decl::FontKerning(FontKerning::Auto));
}

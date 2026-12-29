//! Capitals of the kind text asks for: the font's own where it has them, or made of its capitals, smaller, where it hasn't
//! (CSS Fonts 4 §6.6 and §7.7).

use crate::style::ComputedStyle;
use crate::style::computed::{FontVariantCaps, FontVariantEmoji, TextTransform};
use crate::text::{CAPITALS, FontId, TextEngine};

/// Which letters are made small capitals, for want of the font's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MadeCaps {
    /// Lowercase ones.
    Small,
    /// All of the text, digits and punctuation too.
    All,
    /// All but lowercase letters, which stay as they are among them.
    Unicase,
}

/// The features that draw the capitals `style` asks for in a font with the kinds `has` of [`CAPITALS`], and those to make
/// where it hasn't got them. Petite capitals are small ones where a font has only those.
pub(super) fn of(style: &ComputedStyle, has: u8) -> (&'static [[u8; 4]], Option<MadeCaps>) {
    use FontVariantCaps as C;
    let [small, petite, unicase, titling] = [&CAPITALS[..2], &CAPITALS[2..4], &CAPITALS[4..5], &CAPITALS[5..]];
    // Its own, those in their place, and what's made otherwise.
    let (own, next, made): (&[_], &[_], _) = match style.font_variant_caps {
        C::SMALL => (&small[..1], &[], MadeCaps::Small),
        C::ALL_SMALL => (small, &[], MadeCaps::All),
        C::PETITE => (&petite[..1], &small[..1], MadeCaps::Small),
        C::ALL_PETITE => (petite, small, MadeCaps::All),
        C::UNICASE => (unicase, &small[1..], MadeCaps::Unicase),
        C::TITLING => return (titling, None),
        _ => return (&[], None),
    };
    let has = |tags: &[[u8; 4]]| {
        let bit = |tag| CAPITALS.iter().position(|t| t == tag).map_or(0, |k| 1 << k);
        !tags.is_empty() && tags.iter().all(|tag| has & bit(tag) != 0)
    };
    if has(own) {
        (own, None)
    } else if has(next) {
        (next, None)
    } else if style.font_details().synthesis.small_caps {
        (&[], Some(made))
    } else {
        (own, None)
    }
}

/// The small capitals to make of text of `style` drawn in `font`, and the font they're drawn in.
pub(crate) fn made(style: &ComputedStyle, engine: &mut TextEngine, font: FontId) -> Option<(MadeCaps, FontId)> {
    if style.font_variant_caps == FontVariantCaps::default() {
        return None;
    }
    let (_, made) = of(style, engine.features_of(font).capitals);
    Some((made?, engine.small_caps(style, font)?))
}

/// Whether `style`'s text may be laid out with other characters than its element has, or in more than one font: another
/// case's, small capitals, or what says that one is an emoji or text.
pub(crate) fn rewrites(style: &ComputedStyle) -> bool {
    style.text_transform != TextTransform::None
        || style.font_variant_caps != FontVariantCaps::default()
        || style.text_spacing().emoji != FontVariantEmoji::default()
}

impl MadeCaps {
    /// Whether `c`, a letter or a space, is made small; `None` for a mark, which goes with the letter it's on.
    pub(crate) fn small(self, c: char) -> Option<bool> {
        if is_mark(c) {
            return None;
        }
        Some(match self {
            MadeCaps::Small => !c.to_uppercase().eq([c]),
            MadeCaps::All => true,
            MadeCaps::Unicase => c.to_uppercase().eq([c]),
        })
    }

    /// Pushes `c`, made `small` or not, to `out`.
    pub(crate) fn push(self, c: char, small: bool, out: &mut String) {
        if small && self != MadeCaps::Unicase {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
    }
}

/// `text`, of `style` and drawn in `font`, with the small capitals to make of it, and its pieces in one font each: where
/// each ends, and its font. `None` when there are none to make.
#[doc(hidden)]
pub fn small_caps_in(
    text: &str,
    style: &ComputedStyle,
    engine: &mut TextEngine,
    font: FontId,
) -> Option<(String, Vec<(usize, FontId)>)> {
    let (caps, small_font) = made(style, engine, font)?;
    let mut out = String::with_capacity(text.len());
    let mut pieces: Vec<(usize, FontId)> = Vec::new();
    for c in text.chars() {
        let now = pieces.last().map(|p| p.1 == small_font);
        let small = caps.small(c).or(now).unwrap_or(false);
        caps.push(c, small, &mut out);
        let font = if small { small_font } else { font };
        match pieces.last_mut() {
            Some(p) if p.1 == font => p.0 = out.len(),
            _ => pieces.push((out.len(), font)),
        }
    }
    Some((out, pieces))
}

/// Whether `c` is drawn on the letter before it: the marks that scripts with small letters use.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{483}'..='\u{489}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}'
        | '\u{200c}'..='\u{200d}' | '\u{20d0}'..='\u{20ff}' | '\u{fe00}'..='\u{fe0f}' | '\u{fe20}'..='\u{fe2f}')
}

//! Small capitals, in the font's own where it has them and made of its capitals, smaller, where it hasn't (CSS Fonts 4
//! §6.6 and §7.7).

use crate::style::ComputedStyle;
use crate::style::computed::{FontVariantCaps, TextTransform};
use crate::text::{FontId, TextEngine};

/// How big capitals made small are, of the text's size, as browsers make them.
pub const SMALL_CAPS: f32 = 0.7;

/// Which letters are made small capitals, for want of the font's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MadeCaps {
    /// Lowercase ones.
    Small,
    /// All of the text, digits and punctuation too.
    All,
    /// All but lowercase letters, which are as they are among them.
    Unicase,
}

/// The features that draw the capitals `style` asks for in `font`, the one it chooses, and those to make where it hasn't
/// got them. Petite capitals are small ones where a font has only those.
pub fn small_caps(style: &ComputedStyle, font: FontId, engine: &TextEngine) -> (&'static [[u8; 4]], Option<MadeCaps>) {
    use FontVariantCaps as C;
    type Tags = &'static [[u8; 4]];
    const NONE: Tags = &[];
    const SMALL: Tags = &[*b"smcp"];
    const ALL_SMALL: Tags = &[*b"smcp", *b"c2sc"];
    const PETITE: Tags = &[*b"pcap"];
    const ALL_PETITE: Tags = &[*b"pcap", *b"c2pc"];
    const UNICASE: Tags = &[*b"unic"];
    const CAPITALS: Tags = &[*b"c2sc"];
    const TITLING: Tags = &[*b"titl"];
    let (own, small, made) = match style.font_variant_caps {
        C::SMALL => (SMALL, NONE, MadeCaps::Small),
        C::ALL_SMALL => (ALL_SMALL, NONE, MadeCaps::All),
        C::PETITE => (PETITE, SMALL, MadeCaps::Small),
        C::ALL_PETITE => (ALL_PETITE, ALL_SMALL, MadeCaps::All),
        C::UNICASE => (UNICASE, CAPITALS, MadeCaps::Unicase),
        C::TITLING => return (TITLING, None),
        _ => return (NONE, None),
    };
    let has = |tags: &[[u8; 4]]| !tags.is_empty() && tags.iter().all(|t| engine.has_feature(font, t));
    if has(own) {
        (own, None)
    } else if has(small) {
        (small, None)
    } else {
        (own, style.font_controls().synthesis_small_caps.then_some(made))
    }
}

/// Whether `style`'s text may be laid out with other letters than its element has, or in more than one size: another
/// case's, or as small capitals.
pub(crate) fn rewrites(style: &ComputedStyle) -> bool {
    style.text_transform != TextTransform::None || style.font_variant_caps != FontVariantCaps::default()
}

impl MadeCaps {
    /// Whether `c`, a letter or a space, is made small; `None` for a mark, which goes with the letter it's on.
    pub fn small(self, c: char) -> Option<bool> {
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
    pub fn push(self, c: char, small: bool, out: &mut String) {
        if small && self != MadeCaps::Unicase {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
    }

    /// `text` made so, and the pieces of it in one size each: where each ends, and whether it's small.
    pub fn pieces(self, text: &str) -> (String, Vec<(usize, bool)>) {
        let mut out = String::with_capacity(text.len());
        let mut pieces: Vec<(usize, bool)> = Vec::new();
        for c in text.chars() {
            let now = pieces.last().map(|p| p.1);
            let small = self.small(c).or(now).unwrap_or(false);
            self.push(c, small, &mut out);
            match pieces.last_mut() {
                Some(p) if p.1 == small => p.0 = out.len(),
                _ => pieces.push((out.len(), small)),
            }
        }
        (out, pieces)
    }
}

/// Whether `c` is drawn on the letter before it: the marks that scripts with small letters use.
pub(crate) fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{483}'..='\u{489}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}'
        | '\u{200c}'..='\u{200d}' | '\u{20d0}'..='\u{20ff}' | '\u{fe00}'..='\u{fe0f}' | '\u{fe20}'..='\u{fe2f}')
}

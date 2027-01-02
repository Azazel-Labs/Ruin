//! The language text is in, by the nearest `lang`: what fonts draw it as, and where its lines may break, can depend on
//! it.

use std::fmt;

/// A language tag as `lang` has it, in lowercase and cut to as many of its subtags as eight letters hold (`zh-hant`,
/// `sr-latn`): enough to choose a font's shapes by, and small enough to copy. Empty where the language isn't known.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Language([u8; 8]);

crate::cook::wire::wire! { struct Language(a) }

impl super::ComputedStyle {
    /// Language for OpenType shaping only. An explicit language system uses a prefix that
    /// cannot occur in a language tag. Line breaks and casing still use the element's language.
    #[doc(hidden)]
    pub fn shaping_language(&self) -> Language {
        if let Some(tag) = self.font_details().language_override {
            let mut out = [0; 8];
            out[0] = b'@';
            out[1..5].copy_from_slice(&tag);
            return Language(out);
        }
        self.text_spacing().language
    }
}

impl super::TextTransform {
    /// Like `push`, with the text's own language (independent of `font-language-override`).
    /// The caller still handles whitespace and keeps word boundaries across inline boxes.
    #[doc(hidden)]
    pub fn for_text(self, style: &super::ComputedStyle) -> impl FnMut(char, &mut bool, &mut String) + use<> {
        use super::TextTransform::{Capitalize, Lowercase, MathAuto, None, Uppercase};

        let language = match self {
            None | MathAuto => "",
            _ => style.text_spacing().language.latin_case(),
        };
        let turkic = matches!(language, "tr" | "az");
        let dutch = language == "nl" && self == Capitalize;
        let mut after_i = false;
        move |c: char, in_word: &mut bool, out: &mut String| {
            if !turkic && !dutch {
                return self.push(c, in_word, out);
            }
            let follows = after_i && *in_word;
            after_i = match self {
                Lowercase => turkic && c == 'I',
                Capitalize => dutch && !*in_word && matches!(c, 'I' | 'i'),
                _ => false,
            };
            // Unicode SpecialCasing: I followed by a combining dot is the decomposed form of İ.
            // The dot belongs to I alone. A literal dotless ı keeps any mark that follows it.
            let c = match self {
                Lowercase if turkic => match c {
                    'İ' => 'i',
                    'I' => 'ı',
                    '\u{307}' if follows && out.ends_with('ı') => {
                        out.pop();
                        out.push('i');
                        return;
                    }
                    _ => c,
                },
                Uppercase | Capitalize if turkic && c == 'i' && (self == Uppercase || !*in_word) => 'İ',
                Capitalize if dutch && follows && c == 'j' => 'J',
                _ => c,
            };
            self.push(c, in_word, out);
        }
    }
}

impl Language {
    /// No language known: no `lang`, or an empty one.
    pub const UNKNOWN: Language = Language([0; 8]);

    /// `tag`'s, or [`Language::UNKNOWN`] when it isn't a language tag.
    pub fn new(tag: &str) -> Language {
        let tag = tag.trim();
        let letters = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric());
        let mut parts = tag.split('-');
        let primary = parts.next().unwrap_or_default();
        if !letters(primary) || primary.len() > 8 {
            return Language::UNKNOWN;
        }
        // Hong Kong and Macau have shapes of their own, whether or not the script is said too.
        let chinese = ["zh", "yue"].iter().any(|z| primary.eq_ignore_ascii_case(z));
        let place = |s: &&str| s.eq_ignore_ascii_case("hk") || s.eq_ignore_ascii_case("mo");
        let mut out = [0; 8];
        out[..primary.len()].copy_from_slice(primary.as_bytes());
        let mut n = primary.len();
        let mut add = |part: &str| {
            let fits = letters(part) && n + 1 + part.len() <= out.len();
            if fits {
                out[n] = b'-';
                out[n + 1..n + 1 + part.len()].copy_from_slice(part.as_bytes());
                n += 1 + part.len();
            }
            fits
        };
        match parts.clone().find(place).filter(|_| chinese) {
            Some(place) => {
                add(place);
            }
            None => {
                for part in parts {
                    if !add(part) {
                        break;
                    }
                }
            }
        }
        out.make_ascii_lowercase();
        Language(out)
    }

    /// The tag, empty where the language isn't known.
    pub fn as_str(&self) -> &str {
        let n = self.0.iter().position(|&b| b == 0).unwrap_or(self.0.len());
        std::str::from_utf8(&self.0[..n]).unwrap_or_default()
    }

    /// Its first subtag: `ur` of `ur-pk`.
    pub fn primary(&self) -> &str {
        self.as_str().split('-').next().unwrap_or_default()
    }

    /// The primary language unless an explicit script rules out Latin casing (CSS Text, script tagging).
    fn latin_case(&self) -> &str {
        let mut parts = self.as_str().split('-');
        let primary = parts.next().unwrap_or_default();
        match parts.next() {
            Some(tag) if tag != "latn" && tag.len() == 4 && tag.bytes().all(|c| c.is_ascii_alphabetic()) => "",
            _ => primary,
        }
    }

    /// Whether it's Chinese or Japanese, whose lines break more freely in `line-break: normal` and `loose`.
    pub fn chinese_or_japanese(&self) -> bool {
        matches!(self.primary(), "ja" | "zh" | "yue")
    }
}

impl fmt::Debug for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Language({:?})", self.as_str())
    }
}

#[cfg(test)]
mod tests;

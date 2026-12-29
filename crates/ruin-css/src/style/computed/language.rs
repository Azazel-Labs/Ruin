//! The language text is in, by the nearest `lang`: what fonts draw it as, and where its lines may break, can depend on
//! it.

use std::fmt;

/// A language tag as `lang` has it, in lowercase and cut to as many of its subtags as eight letters hold (`zh-hant`,
/// `sr-latn`): enough to choose a font's shapes by, and small enough to copy. Empty where the language isn't known.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Language([u8; 8]);

crate::cook::wire::wire! { struct Language(a) }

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

    /// An OpenType language system in a language's place, by its tag (`font-language-override`): fonts draw text as they do
    /// for it, and it's no language otherwise.
    pub fn system(tag: [u8; 4]) -> Language {
        let mut out = [0; 8];
        out[1..5].copy_from_slice(&tag);
        Language(out)
    }

    /// The tag of the language system it is, if it's one.
    pub fn as_system(&self) -> Option<[u8; 4]> {
        let tag = [self.0[1], self.0[2], self.0[3], self.0[4]];
        (self.0[0] == 0 && tag[0] != 0).then_some(tag)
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
mod tests {
    use super::*;

    #[test]
    fn tags_are_kept_as_far_as_they_fit() {
        for (tag, kept) in [
            ("ur", "ur"),
            (" UR-PK ", "ur-pk"),
            ("zh-Hant", "zh-hant"),
            ("zh-Hant-TW", "zh-hant"),
            ("zh-Hant-HK", "zh-hk"),
            ("sr-Latn-RS", "sr-latn"),
            ("ca-valencia", "ca"),
            ("", ""),
            ("not a tag", ""),
            ("abcdefghi", ""),
            ("en--US", "en"),
        ] {
            assert_eq!(Language::new(tag).as_str(), kept, "{tag:?}");
        }
        assert_eq!(Language::new("ur-PK").primary(), "ur");
        let serbian = Language::system(*b"SRB ");
        assert_eq!((serbian.as_system(), serbian.as_str()), (Some(*b"SRB "), ""));
        assert_eq!(
            [Language::UNKNOWN, Language::new("sr")].map(|l| l.as_system()),
            [None; 2]
        );
        assert!(Language::new("ja-JP").chinese_or_japanese() && !Language::new("jam").chinese_or_japanese());
    }
}

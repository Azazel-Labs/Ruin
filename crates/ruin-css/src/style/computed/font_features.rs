//! Compact inherited OpenType feature choices. Zero means no override of the font's defaults.

use std::sync::Arc;

/// Sorted, unique, case-sensitive tags; the last specified value wins. `None` is `normal`.
pub type FontFeatureSettings = Option<Arc<[([u8; 4], u32)]>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FontKerning {
    #[default]
    Auto,
    Normal,
    None,
}

macro_rules! keywords {
    ($name:ident, $bits:ty; $($constant:ident, $word:literal, $bit:expr, $group:expr);+ $(;)?) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name(pub $bits);
        impl $name {
            $(pub const $constant: Self = Self($bit);)+
            /// Keyword, value and mutually exclusive group mask.
            pub const KEYWORDS: &[(&str, Self, $bits)] = &[
                $(($word, Self::$constant, $group),)+
            ];
            pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
        }
    };
}

keywords!(FontVariantLigatures, u8;
    COMMON, "common-ligatures", 1, 3;
    NO_COMMON, "no-common-ligatures", 2, 3;
    DISCRETIONARY, "discretionary-ligatures", 4, 12;
    NO_DISCRETIONARY, "no-discretionary-ligatures", 8, 12;
    HISTORICAL, "historical-ligatures", 16, 48;
    NO_HISTORICAL, "no-historical-ligatures", 32, 48;
    CONTEXTUAL, "contextual", 64, 192;
    NO_CONTEXTUAL, "no-contextual", 128, 192;
);
impl FontVariantLigatures {
    pub const NONE: Self = Self(2 | 8 | 32 | 128);
}
keywords!(FontVariantCaps, u8;
    SMALL, "small-caps", 1, 63;
    ALL_SMALL, "all-small-caps", 2, 63;
    PETITE, "petite-caps", 4, 63;
    ALL_PETITE, "all-petite-caps", 8, 63;
    UNICASE, "unicase", 16, 63;
    TITLING, "titling-caps", 32, 63;
);
keywords!(FontVariantPosition, u8;
    SUB, "sub", 1, 3;
    SUPER, "super", 2, 3;
);
keywords!(FontVariantEastAsian, u16;
    JIS78, "jis78", 1, 63;
    JIS83, "jis83", 2, 63;
    JIS90, "jis90", 4, 63;
    JIS04, "jis04", 8, 63;
    SIMPLIFIED, "simplified", 16, 63;
    TRADITIONAL, "traditional", 32, 63;
    FULL_WIDTH, "full-width", 64, 192;
    PROPORTIONAL_WIDTH, "proportional-width", 128, 192;
    RUBY, "ruby", 256, 256;
);
keywords!(FontVariantEmoji, u8;
    TEXT, "text", 1, 3;
    EMOJI, "emoji", 2, 3;
    UNICODE, "unicode", 3, 3;
);
keywords!(FontVariantAlternates, u8;
    HISTORICAL, "historical-forms", 1, 1;
);

/// `font-variant-numeric`: the figures, fractions and zeros text uses, as OpenType features; empty for
/// `normal`. One bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontVariantNumeric(pub u8);

impl FontVariantNumeric {
    pub const LINING_NUMS: FontVariantNumeric = FontVariantNumeric(1);
    pub const OLDSTYLE_NUMS: FontVariantNumeric = FontVariantNumeric(1 << 1);
    pub const PROPORTIONAL_NUMS: FontVariantNumeric = FontVariantNumeric(1 << 2);
    pub const TABULAR_NUMS: FontVariantNumeric = FontVariantNumeric(1 << 3);
    pub const DIAGONAL_FRACTIONS: FontVariantNumeric = FontVariantNumeric(1 << 4);
    pub const STACKED_FRACTIONS: FontVariantNumeric = FontVariantNumeric(1 << 5);
    pub const ORDINAL: FontVariantNumeric = FontVariantNumeric(1 << 6);
    pub const SLASHED_ZERO: FontVariantNumeric = FontVariantNumeric(1 << 7);

    /// Its keywords, each with its value: one of each pair may be given, each at most once.
    pub const KEYWORDS: [(&'static str, FontVariantNumeric); 8] = [
        ("lining-nums", Self::LINING_NUMS),
        ("oldstyle-nums", Self::OLDSTYLE_NUMS),
        ("proportional-nums", Self::PROPORTIONAL_NUMS),
        ("tabular-nums", Self::TABULAR_NUMS),
        ("diagonal-fractions", Self::DIAGONAL_FRACTIONS),
        ("stacked-fractions", Self::STACKED_FRACTIONS),
        ("ordinal", Self::ORDINAL),
        ("slashed-zero", Self::SLASHED_ZERO),
    ];

    pub const fn contains(self, other: FontVariantNumeric) -> bool {
        self.0 & other.0 == other.0
    }
}

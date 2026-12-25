//! What a style asks of its font beyond its family, size, weight and slant: a variable font's axes, how wide it is,
//! what may be made up where the font lacks it, and which colors its glyphs are in.

use super::*;

/// `font-variation-settings`: sorted, unique, case-sensitive axis tags with their values; the last specified wins.
/// `None` is `normal`.
pub type FontVariations = Option<Arc<[([u8; 4], f32)]>>;

/// `font-synthesis-style`: whether glyphs are slanted for an italic the family has no face of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SynthesisStyle {
    #[default]
    Auto,
    None,
    /// Slanted for `oblique` but not for `italic`. Ruin has one slanted style, so it slants none.
    ObliqueOnly,
}

/// Which metric of a font `font-size-adjust` keeps the same from font to font, as a share of its em.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FontMetric {
    /// The height of its `x`.
    #[default]
    ExHeight,
    /// The height of its capitals.
    CapHeight,
    /// The advance of its `0`.
    ChWidth,
    /// The advance of its `水`.
    IcWidth,
    /// The advance down of its `水`, which Ruin takes to be an em.
    IcHeight,
}

/// `font-size-adjust`: the size text is drawn at, so that a metric of its font is a share of `font-size`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FontSizeAdjust {
    #[default]
    None,
    /// The metric, and what it should be of the font size.
    To(FontMetric, f32),
    /// The metric, as the first font of the family list has it: that font's own size stays.
    FromFont(FontMetric),
}

/// `font-palette`: which of a color font's palettes its glyphs are painted from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum FontPalette {
    /// The font's first.
    #[default]
    Normal,
    /// The first the font says is for a light background.
    Light,
    /// The first the font says is for a dark background.
    Dark,
    /// An `@font-palette-values` rule's, by name (with its dashes), and what the page's rules of that name say, in
    /// cascade order: of those for the font drawn, the last holds.
    Named(Arc<str>, Arc<[PaletteValues]>),
}

/// What an `@font-palette-values` rule says.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaletteValues {
    /// The families whose fonts it's for.
    pub families: Arc<[Arc<str>]>,
    pub base: PaletteBase,
    /// The entries of the palette it changes, and their colors in sRGB.
    pub colors: Arc<[(u16, [u8; 4])]>,
}

/// `base-palette`: the font's palette the rule's starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteBase {
    /// By number, the first 0. One the font hasn't got is its first.
    Index(u16),
    Light,
    Dark,
}

/// `font-variant-emoji`: whether characters that are both, and don't say which, are drawn as emoji or as text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FontVariantEmoji {
    /// As the font has them, emoji where Unicode says so.
    #[default]
    Normal,
    Text,
    Emoji,
    /// As Unicode says.
    Unicode,
}

/// `font-variant-alternates`: other forms of a font's letters, by the names the page's `@font-feature-values` rules give
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontAlternates {
    /// `historical-forms`.
    pub historical: bool,
    /// What its functions name, in the order of [`AlternateKind`].
    pub named: Arc<[(AlternateKind, Arc<str>)]>,
    /// What the page's rules say of names, any names, in cascade order: the last for a font's family and a name holds.
    pub values: Arc<[FeatureValues]>,
}

/// A name an `@font-feature-values` rule gives.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FeatureValues {
    /// The families whose fonts it's for.
    pub families: Arc<[Arc<str>]>,
    pub kind: AlternateKind,
    pub name: Arc<str>,
    /// Which of the font's forms it is, as [`AlternateKind::features`] reads them.
    pub numbers: Arc<[u32]>,
}

/// `font-variant-alternates`' functions, and `@font-feature-values`' blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlternateKind {
    Stylistic,
    Styleset,
    CharacterVariant,
    Swash,
    Ornaments,
    Annotation,
}

impl AlternateKind {
    pub const ALL: [AlternateKind; 6] = [
        AlternateKind::Stylistic,
        AlternateKind::Styleset,
        AlternateKind::CharacterVariant,
        AlternateKind::Swash,
        AlternateKind::Ornaments,
        AlternateKind::Annotation,
    ];

    /// The function's and the block's name.
    pub fn at_rule(self) -> &'static str {
        match self {
            AlternateKind::Stylistic => "stylistic",
            AlternateKind::Styleset => "styleset",
            AlternateKind::CharacterVariant => "character-variant",
            AlternateKind::Swash => "swash",
            AlternateKind::Ornaments => "ornaments",
            AlternateKind::Annotation => "annotation",
        }
    }

    /// The numbers one of its names has, in words.
    pub(crate) fn takes(self) -> &'static str {
        match self {
            AlternateKind::Styleset => "the numbers of one or more of the font's sets",
            AlternateKind::CharacterVariant => "a variant's number, and which of its forms",
            _ => "one number",
        }
    }

    /// Calls `with` with each OpenType feature that draws the forms `numbers` names, and its value.
    pub fn features(self, numbers: &[u32], mut with: impl FnMut([u8; 4], u32)) {
        // `ss01`, `cv12`: features there are up to 99 of.
        let numbered = |a: u8, b: u8, n: u32| {
            (1..=99)
                .contains(&n)
                .then(|| [a, b, b'0' + (n / 10) as u8, b'0' + (n % 10) as u8])
        };
        let first = numbers.first().copied().unwrap_or(1);
        match self {
            AlternateKind::Stylistic => with(*b"salt", first),
            AlternateKind::Styleset => numbers
                .iter()
                .filter_map(|&n| numbered(b's', b's', n))
                .for_each(|tag| with(tag, 1)),
            AlternateKind::CharacterVariant => {
                if let Some(tag) = numbered(b'c', b'v', first) {
                    with(tag, numbers.get(1).copied().unwrap_or(1));
                }
            }
            AlternateKind::Swash => {
                with(*b"swsh", first);
                with(*b"cswh", first);
            }
            AlternateKind::Ornaments => with(*b"ornm", first),
            AlternateKind::Annotation => with(*b"nalt", first),
        }
    }
}

impl FontAlternates {
    /// Calls `with` with each OpenType feature that draws what it asks of a font of `family`, and its value.
    pub fn features(&self, family: &str, mut with: impl FnMut([u8; 4], u32)) {
        if self.historical {
            with(*b"hist", 1);
        }
        for (kind, name) in self.named.iter() {
            let ours = |v: &&FeatureValues| {
                v.kind == *kind && v.name == *name && v.families.iter().any(|f| f.trim().eq_ignore_ascii_case(family))
            };
            if let Some(v) = self.values.iter().rev().find(ours) {
                kind.features(&v.numbers, &mut with);
            }
        }
    }
}

/// The font control properties; [`ComputedStyle::font_controls`] has them, initial where unset. All are inherited.
#[derive(Clone, Debug, PartialEq)]
pub struct FontControls {
    pub variations: FontVariations,
    /// `font-width` (`font-stretch`), in percent of the family's normal width.
    pub width: f32,
    /// `font-optical-sizing: auto`: a font with an `opsz` axis is drawn for the size it's shown at.
    pub optical_sizing: bool,
    /// `font-synthesis-weight: auto`: glyphs are thickened for a bold the family has no face of.
    pub synthesis_weight: bool,
    pub synthesis_style: SynthesisStyle,
    /// `font-synthesis-small-caps: auto`: capitals are scaled down for small capitals the font lacks.
    pub synthesis_small_caps: bool,
    pub size_adjust: FontSizeAdjust,
    pub palette: FontPalette,
    /// `font-variant-alternates`.
    pub alternates: FontAlternates,
    pub emoji: FontVariantEmoji,
    /// The language of the text (HTML's `lang`), whose forms of the letters a font may have; `None` where it isn't said.
    pub language: Option<Arc<str>>,
    /// `font-language-override`: an OpenType language system in its place.
    pub language_override: Option<[u8; 4]>,
}

impl Default for FontControls {
    fn default() -> FontControls {
        FontControls {
            variations: None,
            width: 100.0,
            optical_sizing: true,
            synthesis_weight: true,
            synthesis_style: SynthesisStyle::Auto,
            synthesis_small_caps: true,
            size_adjust: FontSizeAdjust::None,
            palette: FontPalette::Normal,
            alternates: FontAlternates::default(),
            emoji: FontVariantEmoji::Normal,
            language: None,
            language_override: None,
        }
    }
}

impl FontControls {
    /// The initial values.
    pub fn initial() -> &'static FontControls {
        static INITIAL: LazyLock<FontControls> = LazyLock::new(FontControls::default);
        &INITIAL
    }
}

impl ComputedStyle {
    /// The font control properties' values.
    #[inline]
    pub fn font_controls(&self) -> &FontControls {
        match &self.font_control {
            Some(c) => c,
            None => FontControls::initial(),
        }
    }

    pub(crate) fn set_font_controls(&mut self, change: impl FnOnce(&mut FontControls)) {
        let mut c = self.font_control.as_deref().cloned().unwrap_or_default();
        change(&mut c);
        // As it was: shared with its parent, which most elements' is.
        if c != *self.font_controls() {
            self.font_control = (c != FontControls::default()).then(|| Arc::new(c));
        }
    }
}

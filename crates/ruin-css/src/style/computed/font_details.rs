//! CSS Fonts' properties for how a face of a family is picked and drawn, past its weight and style.

use super::{ComputedStyle, FontFeatureSettings};
use crate::style::font_rules::{Alternate, FontRules};
use crate::style::values::{FontUnits, Mixing};
use std::sync::{Arc, LazyLock};

/// `font-variation-settings`: where a variable font's axes are, by tag, in the order of their tags.
pub type FontVariations = Arc<[([u8; 4], f32)]>;

/// The names `font-variant-alternates` has for letters of other shapes, each with the function it's in; `None` for none.
pub type AlternateNames = Option<Arc<[(Alternate, Arc<str>)]>>;

/// `font-palette`: the colors a color font's letters are drawn in.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum FontPalette {
    /// The font's first palette.
    #[default]
    Normal,
    /// The font's first for light backgrounds, if it says one is.
    Light,
    /// The font's first for dark backgrounds, likewise.
    Dark,
    /// The one `@font-palette-values` gives the font by this name, with its dashes; as `Normal` where none does.
    Named(Arc<str>),
    /// `palette-mix()`.
    Mix(Arc<PaletteMix>),
}

/// Palettes mixed color by color, as `color-mix()` mixes.
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteMix {
    pub mixing: Mixing,
    /// Each with how much of it there is, 1 for all. They needn't add up to 1: they're scaled down when they come to
    /// more, and the colors are see-through when they come to less.
    pub parts: Vec<(FontPalette, f32)>,
}

/// `font-feature-settings`, `font-width`, `font-size-adjust`, `font-optical-sizing`, `font-variation-settings`,
/// `font-palette`, `font-synthesis`' longhands and the names in `font-variant-alternates`. Most text has them all initial, so
/// a style keeps them apart: see [`ComputedStyle::font_details`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FontDetails {
    /// `font-feature-settings`: OpenType features turned on, off or to one of their choices.
    pub features: FontFeatureSettings,
    /// `font-language-override`: OpenType language system, padded with spaces.
    pub language_override: Option<[u8; 4]>,
    /// `font-width` (`font-stretch`): how wide the letters are, in percent of a normal font's.
    pub width: f32,
    /// `font-optical-sizing`: whether a font with an `opsz` axis is drawn for the size of its text (`auto`).
    pub optical_sizing: bool,
    /// `font-variation-settings`. They win over what the other properties set.
    pub variations: FontVariations,
    pub synthesis: FontSynthesis,
    /// `font-size-adjust`; `None` for `none`.
    pub size_adjust: Option<FontSizeAdjust>,
    pub palette: FontPalette,
    pub alternates: AlternateNames,
    /// What `palette` and `alternates` name, when either names anything.
    pub rules: Option<Arc<FontRules>>,
}

/// `font-size-adjust`: a font is drawn at the size that makes one of its measures `value` of the font size, so that
/// text in one font looks as big as in another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontSizeAdjust {
    pub metric: AdjustMetric,
    /// `None` for `from-font`: what the text's own font has, so that the fonts that stand in for it match it. The
    /// cascade puts the font's number in its place once it measures the font.
    pub value: Option<f32>,
}

/// What `font-size-adjust` goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AdjustMetric {
    /// How tall an `x` is: a font's `ex`.
    ExHeight,
    /// How tall a capital is: its `cap`.
    CapHeight,
    /// How wide a `0` is: its `ch`.
    ChWidth,
    /// How wide a `水` is: its `ic`.
    IcWidth,
    /// How tall a `水` is in vertical text: an em.
    IcHeight,
}

impl AdjustMetric {
    /// This measure of the font whose units are `units`, in em.
    pub fn of(self, units: &FontUnits) -> f32 {
        match self {
            Self::ExHeight => units.ex,
            Self::CapHeight => units.cap,
            Self::ChWidth => units.ch,
            Self::IcWidth => units.ic,
            Self::IcHeight => 1.0,
        }
    }
}

impl Default for FontDetails {
    fn default() -> Self {
        Self {
            features: None,
            language_override: None,
            width: 100.0,
            optical_sizing: true,
            variations: Arc::from([]),
            synthesis: FontSynthesis::default(),
            size_adjust: None,
            palette: FontPalette::Normal,
            alternates: None,
            rules: None,
        }
    }
}

/// `font-synthesis`' longhands: what may be made of a font whose family has no face for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontSynthesis {
    /// Bold letters, by drawing the font's own thicker.
    pub weight: bool,
    pub style: StyleSynthesis,
    /// Small capitals. Ruin doesn't make them: a font has its own, or its text stays as it is.
    pub small_caps: bool,
    /// Subscripts and superscripts. Ruin doesn't make them either.
    pub position: bool,
}

/// `font-synthesis-style`: whether italic letters are made by leaning the font's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StyleSynthesis {
    #[default]
    Auto,
    None,
    /// For `oblique` text alone. Italic text isn't drawn in a face that only leans, either.
    ObliqueOnly,
}

impl Default for FontSynthesis {
    fn default() -> Self {
        Self {
            weight: true,
            style: StyleSynthesis::Auto,
            small_caps: true,
            position: true,
        }
    }
}

impl ComputedStyle {
    /// How a face of its font's family is picked and drawn, past its weight and style.
    pub fn font_details(&self) -> &FontDetails {
        static INITIAL: LazyLock<FontDetails> = LazyLock::new(FontDetails::default);
        self.font_details.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_font_details(&mut self, change: impl FnOnce(&mut FontDetails)) {
        let mut d = self.font_details.as_deref().cloned().unwrap_or_default();
        change(&mut d);
        self.font_details = (d != FontDetails::default()).then(|| Arc::new(d));
    }
}

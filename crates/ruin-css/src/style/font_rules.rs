//! The rules that give names to what a font has by number: `@font-palette-values`, sets of colors for a color font's
//! letters, and `@font-feature-values`, letters of other shapes. `font-palette` and `font-variant-alternates` use them.

mod parse;
#[cfg(test)]
mod tests;

pub(crate) use parse::{features, palette};

use crate::sort::Sort as _;
use crate::style::StyleSheet;
use crate::style::computed::{FontDetails, FontPalette};
use crate::style::layers::LayerOrder;
use crate::style::media::Matches;
use crate::style::values::Color;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

/// A sheet's `@font-palette-values` and `@font-feature-values` rules, each kind in source order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontValueRules {
    pub palettes: Vec<PaletteRule>,
    pub features: Vec<FeatureValuesRule>,
}

/// An `@font-palette-values` rule: a palette of a font by a name of the page's.
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteRule {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    /// With its dashes (`--winter`).
    pub name: Arc<str>,
    /// `font-family`: the families it's a palette of.
    pub families: Vec<Arc<str>>,
    /// `base-palette`: the font's palette it starts from.
    pub base: BasePalette,
    /// `override-colors`: colors in place of the font's, by number, the later winning.
    pub colors: Vec<(u32, Color)>,
}

/// One of a font's own palettes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BasePalette {
    /// Its first for light backgrounds, or its first of all where it says none is.
    Light,
    /// Its first for dark backgrounds, likewise.
    Dark,
    /// By number; the first where the font hasn't as many.
    Index(u32),
}

/// An `@font-feature-values` rule: names for the letters of other shapes some families have.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureValuesRule {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    pub families: Vec<Arc<str>>,
    /// In source order: the later of a kind and name wins.
    pub values: Vec<FeatureValue>,
}

/// One name in an `@font-feature-values` rule, and the numbers it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureValue {
    pub kind: Alternate,
    pub name: Arc<str>,
    pub numbers: Vec<u32>,
}

/// The kinds of letters of other shapes that go by name: `font-variant-alternates`' functions, and the blocks of
/// `@font-feature-values`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alternate {
    Stylistic,
    Styleset,
    CharacterVariant,
    Swash,
    Ornaments,
    Annotation,
}

impl Alternate {
    pub const ALL: [(&'static str, Alternate); 6] = [
        ("stylistic", Alternate::Stylistic),
        ("styleset", Alternate::Styleset),
        ("character-variant", Alternate::CharacterVariant),
        ("swash", Alternate::Swash),
        ("ornaments", Alternate::Ornaments),
        ("annotation", Alternate::Annotation),
    ];

    pub(crate) fn named(name: &str) -> Option<Alternate> {
        Self::ALL.iter().find(|(n, _)| *n == name).map(|a| a.1)
    }

    /// Whether its function takes more names than one.
    pub(crate) fn takes_many(self) -> bool {
        matches!(self, Self::Styleset | Self::CharacterVariant)
    }

    /// The most numbers a name of it stands for.
    fn most(self) -> usize {
        match self {
            Self::Styleset => usize::MAX,
            Self::CharacterVariant => 2,
            _ => 1,
        }
    }

    /// The OpenType features `numbers` stand for, and what each is set to. Numbers past what OpenType has are for
    /// nothing.
    fn features(self, numbers: &[u32], out: &mut Vec<([u8; 4], u32)>) {
        let digits = |n: u32| [b'0' + (n / 10) as u8, b'0' + (n % 10) as u8];
        let Some(&first) = numbers.first() else { return };
        match self {
            Self::Stylistic => out.push((*b"salt", first)),
            Self::Swash => out.extend([(*b"swsh", first), (*b"cswh", first)]),
            Self::Ornaments => out.push((*b"ornm", first)),
            Self::Annotation => out.push((*b"nalt", first)),
            Self::Styleset => {
                // There are twenty, however many numbers a name has.
                let mut had = 0u32;
                for &n in numbers.iter().filter(|n| (1..=20).contains(*n)) {
                    if had & 1 << n == 0 {
                        had |= 1 << n;
                        let [a, b] = digits(n);
                        out.push(([b's', b's', a, b], 1));
                    }
                }
            }
            Self::CharacterVariant if (1..=99).contains(&first) => {
                let [a, b] = digits(first);
                out.push(([b'c', b'v', a, b], numbers.get(1).copied().unwrap_or(1)));
            }
            Self::CharacterVariant => {}
        }
    }
}

/// The font value rules in force in a document, which styles that use names carry: what a name stands for follows the
/// family the text turns out to be drawn in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontRules {
    /// The weakest first.
    palettes: Vec<PaletteRule>,
    features: Vec<FeatureValuesRule>,
}

impl FontRules {
    pub(crate) fn for_sheets(sheets: &[StyleSheet], media: &Matches, layers: &LayerOrder) -> Arc<FontRules> {
        static NONE: LazyLock<Arc<FontRules>> = LazyLock::new(Arc::default);
        let given = |s: &StyleSheet| !s.font_values.palettes.is_empty() || !s.font_values.features.is_empty();
        if !sheets.iter().any(given) {
            return NONE.clone();
        }
        let mut palettes = Vec::new();
        let mut features = Vec::new();
        for (si, sheet) in sheets.iter().enumerate() {
            let strength = |layer| (sheet.origin, layers.placement(si, layer));
            for r in sheet.font_values.palettes.iter().filter(|r| media.active(si, r.media)) {
                palettes.push((strength(r.layer), r.clone()));
            }
            for r in sheet.font_values.features.iter().filter(|r| media.active(si, r.media)) {
                features.push((strength(r.layer), r.clone()));
            }
        }
        // Stable: those as strong stay in source order.
        palettes.order_by_key(|r| r.0);
        features.order_by_key(|r| r.0);
        Arc::new(FontRules {
            palettes: palettes.into_iter().map(|r| r.1).collect(),
            features: features.into_iter().map(|r| r.1).collect(),
        })
    }

    /// The palette `name` (with its dashes) of `family`.
    pub fn palette(&self, name: &str, family: &str) -> Option<&PaletteRule> {
        let of = |r: &&PaletteRule| *r.name == *name && among(&r.families, family);
        self.palettes.iter().rev().find(of)
    }

    /// What `names` stand for in `family`: each name's numbers once, where it's last, and none for one no rule gives it.
    /// Goes over the names and the rules once, as a page may have any number of either.
    fn numbers<'a>(&'a self, names: &'a [(Alternate, Arc<str>)], family: &str) -> Vec<(Alternate, &'a [u32])> {
        let mut found: HashMap<(Alternate, &str), Option<&[u32]>> =
            names.iter().map(|(kind, name)| ((*kind, &**name), None)).collect();
        let mut left = found.len();
        let rules = self.features.iter().rev().filter(|r| among(&r.families, family));
        for v in rules.flat_map(|r| r.values.iter().rev()) {
            if left == 0 {
                break;
            }
            if let Some(numbers @ None) = found.get_mut(&(v.kind, &*v.name)) {
                *numbers = Some(&v.numbers);
                left -= 1;
            }
        }
        let last_first = names.iter().rev();
        let mut out: Vec<_> = last_first
            .filter_map(|(kind, name)| Some((*kind, found.get_mut(&(*kind, &**name))?.take()?)))
            .collect();
        out.reverse();
        out
    }

    /// Gives `details` the rules if it has names for them to say.
    pub(crate) fn compute(self: &Arc<Self>, style: &mut crate::style::ComputedStyle) {
        let Some(details) = &style.font_details else { return };
        let named = details.alternates.is_some() || details.palette.is_named();
        let has = details.rules.as_ref();
        if has.is_some_and(|r| named && Arc::ptr_eq(r, self)) || !named && has.is_none() {
            return;
        }
        style.set_font_details(|d| d.rules = named.then(|| self.clone()));
    }
}

fn among(families: &[Arc<str>], family: &str) -> bool {
    families.iter().any(|f| f.eq_ignore_ascii_case(family))
}

impl FontDetails {
    /// The OpenType features `font-variant-alternates`' names stand for in `family`, and what each is set to. A name no
    /// rule gives the family is for nothing.
    pub fn alternate_features(&self, family: &str) -> Vec<([u8; 4], u32)> {
        let mut out = Vec::new();
        if let (Some(names), Some(rules)) = (&self.alternates, &self.rules) {
            for (kind, numbers) in rules.numbers(names, family) {
                kind.features(numbers, &mut out);
            }
        }
        out
    }
}

impl FontPalette {
    /// Whether what it is takes rules to say.
    pub(crate) fn is_named(&self) -> bool {
        match self {
            Self::Named(_) => true,
            Self::Mix(mix) => mix.parts.iter().any(|(p, _)| p.is_named()),
            _ => false,
        }
    }
}

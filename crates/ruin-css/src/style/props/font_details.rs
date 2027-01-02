//! Parsing `font-width`, `font-size-adjust`, `font-optical-sizing`, `font-variation-settings`, `font-synthesis` and
//! `font-palette`.

use super::*;
use crate::sort::Sort as _;
use crate::style::computed::{AdjustMetric, FontPalette, FontSizeAdjust, FontVariations, PaletteMix, StyleSynthesis};
use crate::style::values::Mixing;

/// The value of a longhand that says how a face is picked and drawn (see [`FontDetails`]).
#[derive(Clone, Debug, PartialEq)]
pub enum FontDetailDecl {
    /// `font-width`, in percent.
    Width(f32),
    /// `font-optical-sizing`: whether it's `auto`.
    OpticalSizing(bool),
    /// `font-variation-settings`: axes in the order of their tags; none for `normal`.
    Variations(FontVariations),
    SynthesisWeight(bool),
    SynthesisStyle(StyleSynthesis),
    SynthesisSmallCaps(bool),
    SynthesisPosition(bool),
    /// `font-size-adjust`; `None` for `none`.
    SizeAdjust(Option<FontSizeAdjust>),
    /// `font-palette`.
    Palette(FontPalette),
}

/// `font-size-adjust`'s measures.
const METRICS: [(&str, AdjustMetric); 5] = [
    ("ex-height", AdjustMetric::ExHeight),
    ("cap-height", AdjustMetric::CapHeight),
    ("ch-width", AdjustMetric::ChWidth),
    ("ic-width", AdjustMetric::IcWidth),
    ("ic-height", AdjustMetric::IcHeight),
];

/// `font-width`'s keywords, in percent.
const WIDTHS: [(&str, f32); 9] = [
    ("normal", 100.0),
    ("ultra-condensed", 50.0),
    ("extra-condensed", 62.5),
    ("condensed", 75.0),
    ("semi-condensed", 87.5),
    ("semi-expanded", 112.5),
    ("expanded", 125.0),
    ("extra-expanded", 150.0),
    ("ultra-expanded", 200.0),
];

/// `font-synthesis`' longhands and the keywords that turn them on in it.
const SYNTHESIS: [(&str, &str); 4] = [
    ("font-synthesis-weight", "weight"),
    ("font-synthesis-style", "style"),
    ("font-synthesis-small-caps", "small-caps"),
    ("font-synthesis-position", "position"),
];

impl FontDetailDecl {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Width(_) => "font-width",
            Self::OpticalSizing(_) => "font-optical-sizing",
            Self::Variations(_) => "font-variation-settings",
            Self::SynthesisWeight(_) => SYNTHESIS[0].0,
            Self::SynthesisStyle(_) => SYNTHESIS[1].0,
            Self::SynthesisSmallCaps(_) => SYNTHESIS[2].0,
            Self::SynthesisPosition(_) => SYNTHESIS[3].0,
            Self::SizeAdjust(_) => "font-size-adjust",
            Self::Palette(_) => "font-palette",
        }
    }

    pub(super) fn apply(&self, s: &mut ComputedStyle) {
        s.set_font_details(|d| match self {
            Self::Width(v) => d.width = *v,
            Self::OpticalSizing(v) => d.optical_sizing = *v,
            Self::Variations(v) => d.variations = v.clone(),
            Self::SynthesisWeight(v) => d.synthesis.weight = *v,
            Self::SynthesisStyle(v) => d.synthesis.style = *v,
            Self::SynthesisSmallCaps(v) => d.synthesis.small_caps = *v,
            Self::SynthesisPosition(v) => d.synthesis.position = *v,
            Self::SizeAdjust(v) => d.size_adjust = *v,
            Self::Palette(v) => d.palette = v.clone(),
        });
    }

    /// `font-synthesis`' longhand `i`, by its place among them.
    fn synthesis(i: usize, on: bool) -> Self {
        [
            Self::SynthesisWeight,
            |on| Self::SynthesisStyle(if on { StyleSynthesis::Auto } else { StyleSynthesis::None }),
            Self::SynthesisSmallCaps,
            Self::SynthesisPosition,
        ][i](on)
    }
}

/// `font-synthesis`' longhands, for CSS-wide keywords.
pub(super) fn longhands(name: &str) -> Option<[&'static str; 4]> {
    (name == "font-synthesis").then(|| SYNTHESIS.map(|(name, _)| name))
}

/// Whether `name` is one of these longhands, for a CSS-wide keyword that has to be resolved with the font.
pub(super) fn is_longhand(name: &str) -> bool {
    matches!(
        name,
        "font-width"
            | "font-size-adjust"
            | "font-optical-sizing"
            | "font-variation-settings"
            | "font-feature-settings"
            | "font-language-override"
    ) || SYNTHESIS.iter().any(|(n, _)| *n == name)
}

/// Copies longhand `name` from `p` into `s` (for `inherit` and `initial`); `false` if it isn't one of these.
pub(super) fn copy(s: &mut ComputedStyle, name: &str, p: &ComputedStyle) -> bool {
    let d = p.font_details();
    if name == "font-language-override" {
        s.set_font_details(|s| s.language_override = d.language_override);
        return true;
    }
    if name == "font-feature-settings" {
        s.set_font_details(|s| s.features = d.features.clone());
        return true;
    }
    match name {
        "font-width" => FontDetailDecl::Width(d.width),
        "font-optical-sizing" => FontDetailDecl::OpticalSizing(d.optical_sizing),
        "font-variation-settings" => FontDetailDecl::Variations(d.variations.clone()),
        "font-synthesis-weight" => FontDetailDecl::SynthesisWeight(d.synthesis.weight),
        "font-synthesis-style" => FontDetailDecl::SynthesisStyle(d.synthesis.style),
        "font-synthesis-small-caps" => FontDetailDecl::SynthesisSmallCaps(d.synthesis.small_caps),
        "font-synthesis-position" => FontDetailDecl::SynthesisPosition(d.synthesis.position),
        "font-size-adjust" => FontDetailDecl::SizeAdjust(d.size_adjust),
        "font-palette" => FontDetailDecl::Palette(d.palette.clone()),
        _ => return false,
    }
    .apply(s);
    true
}

/// What the `font` shorthand sets of these: the width it was given, and the rest to their initial values. It
/// leaves `font-synthesis` as it is.
pub(super) fn reset(width: f32, out: &mut Vec<Decl>) {
    out.extend(
        [
            FontDetailDecl::Width(width),
            FontDetailDecl::OpticalSizing(true),
            FontDetailDecl::Variations(Arc::from([])),
            FontDetailDecl::SizeAdjust(None),
        ]
        .map(Decl::FontDetail),
    );
}

/// One of `font-width`'s keywords, in percent.
pub(super) fn width_keyword(word: &str) -> Option<f32> {
    WIDTHS.iter().find(|(k, _)| *k == word).map(|w| w.1)
}

/// `font-width`: a keyword, or a percentage that isn't negative.
pub(crate) fn width(i: &mut Input<'_, '_>) -> Option<f32> {
    if let Some(Tok::Ident(word)) = i.peek() {
        i.next();
        return width_keyword(&lowercase(word));
    }
    match i.length_at_least_zero()? {
        Length::Percent(v) => Some(v),
        _ => None,
    }
}

/// `font-size-adjust`: `none` (the outer `Option` is for what isn't one), or a measure and a number that isn't negative
/// or `from-font`. The measure is `ex-height` when there's none.
fn size_adjust(i: &mut Input<'_, '_>) -> Option<Option<FontSizeAdjust>> {
    if i.eat_ident("none") {
        return Some(None);
    }
    let named = METRICS.iter().find(|(name, _)| i.eat_ident(name));
    let metric = named.map_or(AdjustMetric::ExHeight, |m| m.1);
    let value = if i.eat_ident("from-font") {
        None
    } else {
        // Out of range is kept to it in a calculation, and no number at all otherwise.
        let calculated = matches!(i.peek(), Some(Tok::Function(_)));
        let v = i.number().filter(|v| calculated || *v >= 0.0)?;
        Some(if v.is_finite() { v.max(0.0) } else { f32::MAX })
    };
    Some(Some(FontSizeAdjust { metric, value }))
}

/// How deep `palette-mix()` may nest.
const MIXED_DEEP: u32 = 16;

/// `font-palette`: `normal`, `light`, `dark`, a name with its dashes, or `palette-mix()` of any of these, `depth` of them
/// around it.
fn palette(i: &mut Input<'_, '_>, depth: u32) -> Option<FontPalette> {
    if let Some(word) = i.ident() {
        return match lowercase(word).as_str() {
            "normal" => Some(FontPalette::Normal),
            "light" => Some(FontPalette::Light),
            "dark" => Some(FontPalette::Dark),
            name if name.starts_with("--") => Some(FontPalette::Named(crate::style::token::name_value(word).into())),
            _ => None,
        };
    }
    let Some(Tok::Function(f)) = i.peek() else { return None };
    if lowercase(f).as_str() != "palette-mix" || depth == MIXED_DEEP {
        return None;
    }
    i.next();
    let mut args = i.args()?;
    let mut mixing = Mixing::OKLAB;
    if matches!(args.peek(), Some(Tok::Ident(s)) if lowercase(s).as_str() == "in") {
        mixing = Mixing::parse(&mut args)?;
        if !args.eat(Tok::Comma) {
            return None;
        }
    }
    let mut parts: Vec<(FontPalette, Option<f32>)> = Vec::new();
    loop {
        let before = part_of(&mut args)?;
        let of = palette(&mut args, depth + 1)?;
        let much = if before.is_some() { before } else { part_of(&mut args)? };
        parts.push((of, much));
        if args.at_end() {
            break;
        }
        if !args.eat(Tok::Comma) {
            return None;
        }
    }
    // Those without a percentage share what the others leave.
    let given: f32 = parts.iter().filter_map(|p| p.1).sum();
    let open = parts.iter().filter(|p| p.1.is_none()).count();
    let share = (1.0 - given).max(0.0) / open.max(1) as f32;
    let parts = parts.into_iter().map(|(p, much)| (p, much.unwrap_or(share))).collect();
    Some(FontPalette::Mix(Arc::new(PaletteMix { mixing, parts })))
}

/// The percentage of a part of `palette-mix()`, 1 for `100%`, if one is next; the outer `None` for one out of range.
fn part_of(i: &mut Input<'_, '_>) -> Option<Option<f32>> {
    let calculated = match i.peek() {
        Some(Tok::Percentage(_)) => false,
        Some(Tok::Function(_)) if i.at_math() => true,
        _ => return Some(None),
    };
    match i.length()? {
        Length::Percent(v) if calculated => Some(Some(v.clamp(0.0, 100.0) / 100.0)),
        Length::Percent(v) if (0.0..=100.0).contains(&v) => Some(Some(v / 100.0)),
        _ => None,
    }
}

/// The angle after `oblique`, in degrees, or the one it has without; `None` for one past upright either way.
pub(crate) fn oblique(i: &mut Input<'_, '_>) -> Option<f32> {
    let angle = match i.peek() {
        Some(Tok::Dimension(..) | Tok::Function(_)) => i.angle(),
        _ => None,
    };
    let angle = angle.unwrap_or(FontStyle::OBLIQUE);
    (-90.0..=90.0).contains(&angle).then_some(angle)
}

/// `font-variation-settings`: `normal`, or axes and where each is, the last of an axis given twice.
pub(crate) fn variations(i: &mut Input<'_, '_>) -> Option<FontVariations> {
    if i.eat_ident("normal") {
        return Some(Arc::from([]));
    }
    let mut axes: Vec<([u8; 4], f32)> = Vec::new();
    loop {
        let Some(Tok::Str(tag)) = i.next() else { return None };
        let tag = unescape(tag);
        let tag: [u8; 4] = tag.as_bytes().try_into().ok()?;
        if !tag.iter().all(|b| (0x20..=0x7e).contains(b)) {
            return None;
        }
        let value = i.number()?;
        axes.retain(|(t, _)| *t != tag);
        axes.push((tag, value));
        if !i.eat(Tok::Comma) {
            break;
        }
    }
    axes.order_by_key(|a| a.0);
    Some(axes.into())
}

/// Parses property `name` into `out`; `false`, with nothing read, if it isn't one of these.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    let auto_none = |i: &mut Input<'_, '_>| match lowercase(i.ident().ok_or(None)?).as_ref() {
        "auto" => Ok(true),
        "none" => Ok(false),
        _ => Err(None),
    };
    let decl = match name {
        "font-width" => FontDetailDecl::Width(width(i).ok_or(None)?),
        "font-optical-sizing" => FontDetailDecl::OpticalSizing(auto_none(i)?),
        "font-size-adjust" => FontDetailDecl::SizeAdjust(size_adjust(i).ok_or(None)?),
        "font-variation-settings" => FontDetailDecl::Variations(variations(i).ok_or(None)?),
        "font-palette" => FontDetailDecl::Palette(palette(i, 0).ok_or(None)?),
        "font-synthesis" => {
            let (mut on, mut leaning) = ([false; 4], false);
            if !i.eat_ident("none") {
                while !i.at_end() {
                    let mut word = lowercase(i.ident().ok_or(None)?);
                    if word.as_str() == "oblique-only" {
                        leaning = true;
                        word = lowercase("style");
                    }
                    let k = SYNTHESIS.iter().position(|(_, k)| *k == word.as_str()).ok_or(None)?;
                    if std::mem::replace(&mut on[k], true) {
                        return Err(None);
                    }
                }
                if on == [false; 4] {
                    return Err(None);
                }
            }
            out.extend((0..4).map(|k| Decl::FontDetail(FontDetailDecl::synthesis(k, on[k]))));
            if leaning {
                let at = out.len() - 3;
                out[at] = Decl::FontDetail(FontDetailDecl::SynthesisStyle(StyleSynthesis::ObliqueOnly));
            }
            return Ok(true);
        }
        "font-synthesis-style" if i.eat_ident("oblique-only") => {
            FontDetailDecl::SynthesisStyle(StyleSynthesis::ObliqueOnly)
        }
        _ => match SYNTHESIS.iter().position(|(n, _)| *n == name) {
            Some(k) => FontDetailDecl::synthesis(k, auto_none(i)?),
            None => return Ok(false),
        },
    };
    out.push(Decl::FontDetail(decl));
    Ok(true)
}

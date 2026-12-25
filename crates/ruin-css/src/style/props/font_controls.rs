//! Parsing the font control properties: variable fonts' axes, width, optical size, synthesis, size adjustment and
//! palettes.

use super::*;

/// A font control property's declared value (see [`FontControls`]).
#[derive(Clone, Debug, PartialEq)]
pub enum FontControl {
    Variations(FontVariations),
    /// Percent.
    Width(f32),
    OpticalSizing(bool),
    SynthesisWeight(bool),
    SynthesisStyle(SynthesisStyle),
    SynthesisSmallCaps(bool),
    SizeAdjust(FontSizeAdjust),
    Palette(FontPalette),
    Alternates(FontAlternates),
    Emoji(FontVariantEmoji),
    LanguageOverride(Option<[u8; 4]>),
    /// No property's: what the `lang` attribute says, a presentation hint.
    Language(Option<Arc<str>>),
}

/// The width keywords, in percent.
pub(crate) const WIDTHS: [(&str, f32); 9] = [
    ("ultra-condensed", 50.0),
    ("extra-condensed", 62.5),
    ("condensed", 75.0),
    ("semi-condensed", 87.5),
    ("normal", 100.0),
    ("semi-expanded", 112.5),
    ("expanded", 125.0),
    ("extra-expanded", 150.0),
    ("ultra-expanded", 200.0),
];

/// A width keyword's percentage.
pub(crate) fn width_keyword(k: &str) -> Option<f32> {
    WIDTHS.iter().find(|(name, _)| *name == k).map(|&(_, w)| w)
}

impl FontControl {
    pub(super) fn name(&self) -> &'static str {
        match self {
            FontControl::Variations(_) => "font-variation-settings",
            FontControl::Width(_) => "font-width",
            FontControl::OpticalSizing(_) => "font-optical-sizing",
            FontControl::SynthesisWeight(_) => "font-synthesis-weight",
            FontControl::SynthesisStyle(_) => "font-synthesis-style",
            FontControl::SynthesisSmallCaps(_) => "font-synthesis-small-caps",
            FontControl::SizeAdjust(_) => "font-size-adjust",
            FontControl::Palette(_) => "font-palette",
            FontControl::Alternates(_) => "font-variant-alternates",
            FontControl::Emoji(_) => "font-variant-emoji",
            FontControl::LanguageOverride(_) => "font-language-override",
            FontControl::Language(_) => "lang",
        }
    }

    pub(super) fn apply(&self, s: &mut ComputedStyle) {
        // Most are the initial values the `font` shorthand resets them to, on a style that has them.
        if s.font_control.is_none() && self.is_initial() {
            return;
        }
        let v = self.clone();
        s.set_font_controls(|c| match v {
            FontControl::Variations(v) => c.variations = v,
            FontControl::Width(v) => c.width = v,
            FontControl::OpticalSizing(v) => c.optical_sizing = v,
            FontControl::SynthesisWeight(v) => c.synthesis_weight = v,
            FontControl::SynthesisStyle(v) => c.synthesis_style = v,
            FontControl::SynthesisSmallCaps(v) => c.synthesis_small_caps = v,
            FontControl::SizeAdjust(v) => c.size_adjust = v,
            FontControl::Palette(v) => c.palette = v,
            FontControl::Alternates(v) => c.alternates = v,
            FontControl::Emoji(v) => c.emoji = v,
            FontControl::LanguageOverride(v) => c.language_override = v,
            FontControl::Language(v) => c.language = v,
        });
    }

    fn is_initial(&self) -> bool {
        match self {
            FontControl::Variations(v) => v.is_none(),
            FontControl::Width(v) => *v == 100.0,
            FontControl::OpticalSizing(v) | FontControl::SynthesisWeight(v) | FontControl::SynthesisSmallCaps(v) => *v,
            FontControl::SynthesisStyle(v) => *v == SynthesisStyle::Auto,
            FontControl::SizeAdjust(v) => *v == FontSizeAdjust::None,
            FontControl::Palette(v) => *v == FontPalette::Normal,
            FontControl::Alternates(v) => *v == FontAlternates::default(),
            FontControl::Emoji(v) => *v == FontVariantEmoji::Normal,
            FontControl::LanguageOverride(v) => v.is_none(),
            FontControl::Language(v) => v.is_none(),
        }
    }
}

/// What copies font control property `name`; `None` if it isn't one.
fn copier(name: &str) -> Option<fn(&mut FontControls, &FontControls)> {
    Some(match name {
        "font-variation-settings" => |c, p| c.variations.clone_from(&p.variations),
        "font-width" | "font-stretch" => |c, p| c.width = p.width,
        "font-optical-sizing" => |c, p| c.optical_sizing = p.optical_sizing,
        "font-synthesis-weight" => |c, p| c.synthesis_weight = p.synthesis_weight,
        "font-synthesis-style" => |c, p| c.synthesis_style = p.synthesis_style,
        "font-synthesis-small-caps" => |c, p| c.synthesis_small_caps = p.synthesis_small_caps,
        "font-size-adjust" => |c, p| c.size_adjust = p.size_adjust,
        "font-palette" => |c, p| c.palette.clone_from(&p.palette),
        "font-variant-alternates" => |c, p| c.alternates.clone_from(&p.alternates),
        "font-variant-emoji" => |c, p| c.emoji = p.emoji,
        "font-language-override" => |c, p| c.language_override = p.language_override,
        _ => return None,
    })
}

/// Whether `name` is a font control property.
pub(super) fn names(name: &str) -> bool {
    copier(name).is_some()
}

/// Copies font control property `name` from `p` into `s`, for a CSS-wide keyword; false if it isn't one.
pub(super) fn copy(name: &str, s: &mut ComputedStyle, p: &ComputedStyle) -> bool {
    let Some(copy) = copier(name) else { return false };
    if s.font_control.is_some() || p.font_control.is_some() {
        s.set_font_controls(|c| copy(c, p.font_controls()));
    }
    true
}

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let mut push = |v| out.push(Decl::FontControl(v));
    let auto = |i: &mut Input<'_, '_>| match i.ident().map(lowercase).as_deref() {
        Some("auto") => Ok(true),
        Some("none") => Ok(false),
        _ => Err(None),
    };
    match name {
        "font-variation-settings" => push(FontControl::Variations(variations(i).ok_or(None)?)),
        "font-width" | "font-stretch" => {
            let v = match i.peek() {
                Some(Tok::Ident(k)) => {
                    i.next();
                    width_keyword(&lowercase(k)).ok_or(None)?
                }
                _ => match i.length_at_least_zero().ok_or(None)? {
                    Length::Percent(p) => p,
                    _ => return Err(None),
                },
            };
            push(FontControl::Width(v));
        }
        "font-language-override" => push(FontControl::LanguageOverride(language(i).ok_or(None)?)),
        "font-optical-sizing" => push(FontControl::OpticalSizing(auto(i)?)),
        "font-synthesis-weight" => push(FontControl::SynthesisWeight(auto(i)?)),
        "font-synthesis-small-caps" => push(FontControl::SynthesisSmallCaps(auto(i)?)),
        "font-synthesis-style" => {
            let v = match i.ident().map(lowercase).as_deref() {
                Some("auto") => SynthesisStyle::Auto,
                Some("none") => SynthesisStyle::None,
                Some("oblique-only") => SynthesisStyle::ObliqueOnly,
                _ => return Err(None),
            };
            push(FontControl::SynthesisStyle(v));
        }
        "font-synthesis" => {
            // Each kind that's named is made up; the rest aren't.
            let mut on = [false; 3];
            if !i.eat_ident("none") {
                let mut position = false;
                loop {
                    let word = i.ident().map(lowercase).ok_or(None)?;
                    let kind = match word.as_ref() {
                        "weight" => &mut on[0],
                        "style" => &mut on[1],
                        "small-caps" => &mut on[2],
                        // `font-synthesis-position`, which no browser but Firefox has: Ruin makes up none.
                        "position" => &mut position,
                        _ => return Err(None),
                    };
                    if std::mem::replace(kind, true) {
                        return Err(None);
                    }
                    if i.at_end() {
                        break;
                    }
                }
            }
            push(FontControl::SynthesisWeight(on[0]));
            push(FontControl::SynthesisStyle(if on[1] {
                SynthesisStyle::Auto
            } else {
                SynthesisStyle::None
            }));
            push(FontControl::SynthesisSmallCaps(on[2]));
        }
        "font-size-adjust" => {
            if i.eat_ident("none") {
                push(FontControl::SizeAdjust(FontSizeAdjust::None));
                return Ok(());
            }
            let mut metric = FontMetric::ExHeight;
            for (word, m) in [
                ("ex-height", FontMetric::ExHeight),
                ("cap-height", FontMetric::CapHeight),
                ("ch-width", FontMetric::ChWidth),
                ("ic-width", FontMetric::IcWidth),
                ("ic-height", FontMetric::IcHeight),
            ] {
                if i.eat_ident(word) {
                    metric = m;
                    break;
                }
            }
            let v = if i.eat_ident("from-font") {
                FontSizeAdjust::FromFont(metric)
            } else {
                FontSizeAdjust::To(metric, i.number().filter(|n| *n >= 0.0).ok_or(None)?)
            };
            push(FontControl::SizeAdjust(v));
        }
        "font-palette" => {
            if matches!(i.peek(), Some(Tok::Function(f)) if lowercase(f) == "palette-mix") {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "palettes aren't mixed: name one of the font's, or an `@font-palette-values` rule",
                }));
            }
            let word = i.ident().ok_or(None)?;
            let v = match lowercase(word).as_ref() {
                "normal" => FontPalette::Normal,
                "light" => FontPalette::Light,
                "dark" => FontPalette::Dark,
                k if k.starts_with("--") => {
                    FontPalette::Named(crate::style::token::name_value(word).as_ref().into(), Arc::from([]))
                }
                _ => return Err(None),
            };
            push(FontControl::Palette(v));
        }
        _ => return Err(None),
    }
    Ok(())
}

/// `normal`, or axis tags with their values: what `font-variation-settings` takes, here and in `@font-face`.
pub(crate) fn variations(i: &mut Input<'_, '_>) -> Option<FontVariations> {
    if i.eat_ident("normal") {
        return Some(None);
    }
    let mut settings: Vec<([u8; 4], f32)> = Vec::new();
    loop {
        let Some(Tok::Str(tag)) = i.next() else {
            return None;
        };
        let tag = unescape(tag);
        let tag: [u8; 4] = tag.as_bytes().try_into().ok()?;
        if !tag.iter().all(|b| (0x20..=0x7e).contains(b)) {
            return None;
        }
        let value = i.number()?;
        match settings.iter_mut().find(|(t, _)| *t == tag) {
            Some((_, old)) => *old = value,
            None => settings.push((tag, value)),
        }
        if !i.eat(Tok::Comma) {
            break;
        }
    }
    settings.sort_unstable_by_key(|s| s.0);
    Some(Some(settings.into()))
}

/// `normal`, or an OpenType language system's tag, of up to four letters: what `font-language-override` takes, here and
/// in `@font-face`.
pub(crate) fn language(i: &mut Input<'_, '_>) -> Option<Option<[u8; 4]>> {
    if i.eat_ident("normal") {
        return Some(None);
    }
    let Some(Tok::Str(name)) = i.next() else {
        return None;
    };
    let name = unescape(name);
    let mut tag = [b' '; 4];
    tag.get_mut(..name.len())?.copy_from_slice(name.as_bytes());
    // A tag has letters first, and spaces after them alone.
    let letters = name.trim_end_matches(' ');
    let valid = !letters.is_empty() && letters.bytes().all(|b| (0x21..=0x7e).contains(&b));
    valid.then_some(Some(tag))
}

/// `font-style`: `normal`, `italic`, or `oblique` with the angle it leans.
pub(crate) fn style(i: &mut Input<'_, '_>) -> Option<FontStyle> {
    match lowercase(i.ident()?).as_ref() {
        "normal" => Some(FontStyle::Normal),
        "italic" => Some(FontStyle::Italic),
        "oblique" => {
            let angle = match i.peek() {
                // A size may follow in the `font` shorthand, which isn't an angle and is left for it.
                Some(Tok::Dimension(..) | Tok::Function(_)) => i.angle().unwrap_or(OBLIQUE),
                _ => OBLIQUE,
            };
            (-90.0..=90.0)
                .contains(&angle)
                .then_some(FontStyle::Oblique(angle.round() as i8))
        }
        _ => None,
    }
}

/// How far `oblique` leans where it isn't said, and `italic` in a font with an axis for it, in degrees.
const OBLIQUE: f32 = 14.0;

/// What the `font` shorthand resets besides what it sets; `font-synthesis` stays as it was.
pub(super) fn reset(width: f32, out: &mut Vec<Decl>) {
    out.extend(
        [
            FontControl::Width(width),
            FontControl::Variations(None),
            FontControl::OpticalSizing(true),
            FontControl::SizeAdjust(FontSizeAdjust::None),
            FontControl::Palette(FontPalette::Normal),
            FontControl::LanguageOverride(None),
        ]
        .map(Decl::FontControl),
    );
}

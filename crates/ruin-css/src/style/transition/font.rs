//! The font properties that transition and animate. What's measured in `em` and every child's text follow them, so they
//! run as a registered custom property does: a sample is put in the element's own value's place as it's cascaded, and
//! the element is restyled and laid out again.

use std::sync::Arc;

use crate::style::ComputedStyle;
use crate::style::computed::{FontStyle, FontVariations};
use crate::style::property::{Item, Multiplier, Value};
use crate::style::props::{Decl, FontControl};

/// A font property that animates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimatedFont {
    Size,
    Weight,
    Style,
    Width,
    Variations,
}

/// What chooses an element's font from its family, of the properties that animate, but for its size.
#[derive(Clone, Debug, PartialEq)]
pub struct FontAxes {
    pub weight: u16,
    pub style: FontStyle,
    pub width: f32,
    pub variations: FontVariations,
}

impl FontAxes {
    /// Those `style` is drawn with.
    pub fn of(style: &ComputedStyle) -> FontAxes {
        let c = style.font_controls();
        FontAxes {
            weight: style.font_weight,
            style: style.font_style,
            width: c.width,
            variations: c.variations.clone(),
        }
    }

    /// Property `f` of it, to mix.
    pub fn value(&self, f: AnimatedFont) -> Value {
        match f {
            AnimatedFont::Size => Value::Raw("".into()),
            AnimatedFont::Weight => Value::One(Item::Number(f32::from(self.weight))),
            AnimatedFont::Width => Value::One(Item::Percentage(self.width)),
            AnimatedFont::Style => match self.style {
                FontStyle::Normal => Value::One(Item::Angle(0.0)),
                FontStyle::Oblique(d) => Value::One(Item::Angle(f32::from(d))),
                FontStyle::Italic => Value::Raw("italic".into()),
            },
            // Settings of the same axes mix; others don't.
            AnimatedFont::Variations => match &self.variations {
                None => Value::Raw("normal".into()),
                Some(v) => Value::List(
                    v.iter()
                        .flat_map(|&(tag, value)| {
                            let tag = format!("x{:08x}", u32::from_be_bytes(tag));
                            [Item::Ident(tag.into()), Item::Number(value)]
                        })
                        .collect(),
                    Multiplier::Space,
                ),
            },
        }
    }
}

impl AnimatedFont {
    pub const ALL: &'static [AnimatedFont] = &[
        AnimatedFont::Size,
        AnimatedFont::Weight,
        AnimatedFont::Style,
        AnimatedFont::Width,
        AnimatedFont::Variations,
    ];

    /// How many steps a transition, or the way from a keyframe to the next, is drawn in, but for a size's. A font at each
    /// place on its axes has glyphs of its own, so there are only so many, and the way back has the same.
    pub const STEPS: f32 = 64.0;

    pub fn name(self) -> &'static str {
        match self {
            AnimatedFont::Size => "font-size",
            AnimatedFont::Weight => "font-weight",
            AnimatedFont::Style => "font-style",
            AnimatedFont::Width => "font-width",
            AnimatedFont::Variations => "font-variation-settings",
        }
    }

    /// The property `name` is.
    pub fn named(name: &str) -> Option<AnimatedFont> {
        if !name.starts_with("font-") {
            return None;
        }
        let name = if name == "font-stretch" { "font-width" } else { name };
        Self::ALL.iter().copied().find(|f| f.name() == name)
    }

    /// Those `name` (lowercase) sets, as a longhand or a shorthand; none when it's no font property that animates.
    pub fn set_by(name: &str) -> &'static [AnimatedFont] {
        if name == "font" {
            return Self::ALL;
        }
        let of = Self::named(name).and_then(|f| Self::ALL.iter().position(|a| *a == f));
        of.map_or(&[], |i| &Self::ALL[i..=i])
    }

    /// The one `d` sets.
    pub fn of_decl(d: &Decl) -> Option<AnimatedFont> {
        Some(match d {
            Decl::FontSize(_) => AnimatedFont::Size,
            Decl::FontWeight(_) => AnimatedFont::Weight,
            Decl::FontStyle(_) => AnimatedFont::Style,
            Decl::FontControl(FontControl::Width(_)) => AnimatedFont::Width,
            Decl::FontControl(FontControl::Variations(_)) => AnimatedFont::Variations,
            _ => return None,
        })
    }

    /// Whether `d` sets it, to a CSS-wide keyword too.
    pub fn is_set_by(self, d: &Decl) -> bool {
        match d {
            Decl::Wide(name, _) | Decl::Pending { name, .. } => Self::set_by(name).contains(&self),
            d => Self::of_decl(d) == Some(self),
        }
    }

    /// How far along `t` (eased) is drawn: see [`AnimatedFont::STEPS`].
    pub fn stepped(name: &str, t: f32) -> f32 {
        match Self::named(name) {
            None | Some(AnimatedFont::Size) => t,
            Some(_) => (t * Self::STEPS).round() / Self::STEPS,
        }
    }

    /// Puts `sample`, a value of it as text, in the place of `style`'s own; false for one that isn't.
    pub(crate) fn put(self, sample: &str, style: &mut ComputedStyle) -> bool {
        let number = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
        match self {
            AnimatedFont::Size => {
                let Some(px) = sample.strip_suffix("px").and_then(number) else {
                    return false;
                };
                style.font_size = px.max(0.0);
            }
            AnimatedFont::Weight => {
                let Some(v) = number(sample) else { return false };
                style.font_weight = v.round().clamp(1.0, 1000.0) as u16;
            }
            AnimatedFont::Style => {
                style.font_style = match sample.strip_suffix("deg").and_then(number) {
                    Some(d) if d.round() == 0.0 => FontStyle::Normal,
                    Some(d) => FontStyle::Oblique(d.round().clamp(-90.0, 90.0) as i8),
                    None if sample == "italic" => FontStyle::Italic,
                    None => return false,
                };
            }
            AnimatedFont::Width => {
                let Some(v) = sample.strip_suffix('%').and_then(number) else {
                    return false;
                };
                style.set_font_controls(|c| c.width = v.max(0.0));
            }
            AnimatedFont::Variations => {
                let mut settings = Vec::new();
                if sample != "normal" {
                    let mut words = sample.split(' ');
                    while let (Some(tag), Some(value)) = (words.next(), words.next()) {
                        let tag = tag.strip_prefix('x').and_then(|t| u32::from_str_radix(t, 16).ok());
                        let (Some(tag), Some(value)) = (tag, number(value)) else {
                            return false;
                        };
                        settings.push((tag.to_be_bytes(), value));
                    }
                }
                let settings = (!settings.is_empty()).then(|| Arc::from(settings));
                style.set_font_controls(|c| c.variations = settings);
            }
        }
        true
    }
}

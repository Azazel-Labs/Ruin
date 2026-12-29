//! The font properties that transition and animate. What's measured in `em` and every child's text follow them, so they
//! run as a registered custom property does: a sample is put in the element's own value's place as it's cascaded, and
//! the element is restyled and laid out again.

use std::sync::Arc;

use super::{Timing, TransitionProperty, Transitions};
use crate::style::ComputedStyle;
use crate::style::computed::{FontStyle, FontVariations};
use crate::style::property::{Item, Multiplier, Sample, Value};
use crate::style::props::{Decl, FontDetailDecl};

/// A font property that animates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AnimatedFont {
    Size,
    Weight,
    Style,
    Width,
    Variations,
}

/// What chooses an element's font from its family, of the properties that animate, but for its size.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FontAxes {
    pub weight: u16,
    pub style: FontStyle,
    pub width: f32,
    pub variations: FontVariations,
}

impl FontAxes {
    /// Those `style` is drawn with.
    pub fn of(style: &ComputedStyle) -> FontAxes {
        let c = style.font_details();
        FontAxes {
            weight: style.font_weight,
            style: style.font_style,
            width: c.width,
            variations: c.variations.clone(),
        }
    }

    /// Property `f` of it, to mix; nothing for the size, which it hasn't.
    pub fn value(&self, f: AnimatedFont) -> Value {
        match f {
            AnimatedFont::Size => Value::Raw("".into()),
            AnimatedFont::Weight => Value::One(Item::Number(f32::from(self.weight))),
            AnimatedFont::Width => Value::One(Item::Percentage(self.width)),
            AnimatedFont::Style => match self.style {
                FontStyle::Normal => Value::One(Item::Angle(0.0)),
                FontStyle::Oblique(d) => Value::One(Item::Angle(d)),
                FontStyle::Italic => Value::Raw("italic".into()),
            },
            // Settings of the same axes mix; others don't.
            AnimatedFont::Variations if self.variations.is_empty() => Value::Raw("normal".into()),
            AnimatedFont::Variations => Value::List(
                self.variations
                    .iter()
                    .flat_map(|&(tag, value)| {
                        let tag = format!("x{:08x}", u32::from_be_bytes(tag));
                        [Item::Ident(tag.into()), Item::Number(value)]
                    })
                    .collect(),
                Multiplier::Space,
            ),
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
            Decl::FontDetail(FontDetailDecl::Width(_)) => AnimatedFont::Width,
            Decl::FontDetail(FontDetailDecl::Variations(_)) => AnimatedFont::Variations,
            _ => return None,
        })
    }

    /// Whether `d` sets it, to a CSS-wide keyword too.
    fn is_set_by(self, d: &Decl) -> bool {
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

    /// Puts `sample`, a value of it as text, in the place of `style`'s own, unless it isn't one.
    fn put(self, sample: &str, style: &mut ComputedStyle) {
        let number = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
        match self {
            AnimatedFont::Size => {
                if let Some(px) = sample.strip_suffix("px").and_then(number) {
                    style.font_size = px.max(0.0);
                }
            }
            AnimatedFont::Weight => {
                if let Some(v) = number(sample) {
                    style.font_weight = v.round().clamp(1.0, 1000.0) as u16;
                }
            }
            AnimatedFont::Style => match sample.strip_suffix("deg").and_then(number) {
                Some(0.0) => style.font_style = FontStyle::Normal,
                Some(d) => style.font_style = FontStyle::Oblique(d.clamp(-90.0, 90.0)),
                None if sample == "italic" => style.font_style = FontStyle::Italic,
                None => {}
            },
            AnimatedFont::Width => {
                if let Some(v) = sample.strip_suffix('%').and_then(number) {
                    style.set_font_details(|c| c.width = v.max(0.0));
                }
            }
            AnimatedFont::Variations => {
                let words: Vec<&str> = sample.split(' ').filter(|w| *w != "normal").collect();
                let settings: Option<Vec<_>> = words
                    .chunks(2)
                    .map(|c| {
                        let tag = u32::from_str_radix(c[0].strip_prefix('x')?, 16).ok()?;
                        Some((tag.to_be_bytes(), number(c.get(1)?)?))
                    })
                    .collect();
                if let Some(settings) = settings {
                    style.set_font_details(|c| c.variations = settings.into());
                }
            }
        }
    }
}

impl ComputedStyle {
    /// The weight, slant, width and axes it has without a running transition or animation of them, where those are others.
    pub fn font_axes_base(&self) -> Option<&FontAxes> {
        self.own.as_ref()?.font_axes.as_deref()
    }

    /// Gives the element the font that `samples` have for this time; an animation doesn't override what `important` says is
    /// set by an `!important` declaration.
    pub(crate) fn sample_font<'d>(&mut self, samples: &[Sample], important: impl Iterator<Item = &'d Decl> + Clone) {
        let mut own = None;
        for s in samples {
            if let Some(f) = AnimatedFont::named(&s.name)
                && (s.transition || !important.clone().any(|d| f.is_set_by(d)))
            {
                own.get_or_insert_with(|| (self.font_size, FontAxes::of(self)));
                f.put(&s.value, self);
            }
        }
        if let Some((size, axes)) = own {
            let size = Some(size).filter(|&own| own != self.font_size);
            let axes = (axes != FontAxes::of(self)).then(|| Arc::new(axes));
            self.set_own(|o| (o.font_size, o.font_axes) = (size, axes));
        }
    }
}

impl Transitions {
    /// Whether the property list still covers a running transition of `f`.
    pub fn covers_font(&self, f: AnimatedFont) -> bool {
        self.property
            .iter()
            .any(|q| matches!(q, TransitionProperty::All) || names(q, f))
    }

    /// How `f` transitions, if it does: as [`Transitions::of`].
    pub fn of_font(&self, f: AnimatedFont) -> Option<Timing> {
        self.timing(|q| names(q, f))
    }
}

fn names(q: &TransitionProperty, f: AnimatedFont) -> bool {
    match q {
        TransitionProperty::Font(of) => of.contains(&f),
        TransitionProperty::FontSize => f == AnimatedFont::Size,
        _ => false,
    }
}

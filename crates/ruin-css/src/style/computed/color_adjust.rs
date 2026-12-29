//! `color-scheme`, `accent-color`, `print-color-adjust` and `forced-color-adjust`: inherited, and kept together
//! in one shared group, absent while all four are initial. A color that others are forced over is there too.

use super::ComputedStyle;
use crate::style::media::ColorScheme;
use crate::style::values::{Color, ColorValue};
use std::sync::Arc;

/// The color schemes an element supports (`color-scheme`): none set is `normal`. Schemes Ruin doesn't know
/// (custom identifiers) are left out, as they choose nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ColorSchemes(pub u8);

impl ColorSchemes {
    pub const LIGHT: u8 = 1;
    pub const DARK: u8 = 2;
    /// `only`: the page forbids the user agent from recoloring the element, which
    /// it does only where colors are forced, whatever this says.
    pub const ONLY: u8 = 4;

    /// Whether the element's used color scheme is dark: the preferred scheme when it supports it, else the one it
    /// supports, and light for `normal`.
    pub fn dark(self, preferred: ColorScheme) -> bool {
        let (light, dark) = (self.0 & Self::LIGHT != 0, self.0 & Self::DARK != 0);
        dark && (!light || preferred == ColorScheme::Dark)
    }
}

/// `forced-color-adjust`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ForcedColorAdjust {
    #[default]
    Auto,
    None,
    PreserveParentColor,
}

/// The four properties' computed values, and the color that forced colors hide.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorAdjust {
    pub color_scheme: ColorSchemes,
    /// `None` for `auto`, Ruin's own blue.
    pub accent_color: Option<ColorValue>,
    /// `print-color-adjust: exact` (else `economy`).
    pub print_exact: bool,
    pub forced_color_adjust: ForcedColorAdjust,
    /// What `color` would be with no colors forced on the page, where that's another: an element inside that has its
    /// own colors (`forced-color-adjust: none`) inherits it.
    pub forced_from: Option<Color>,
}

static INITIAL: ColorAdjust = ColorAdjust {
    color_scheme: ColorSchemes(0),
    accent_color: None,
    print_exact: false,
    forced_color_adjust: ForcedColorAdjust::Auto,
    forced_from: None,
};

/// The controls' accent while `accent-color` is `auto`.
pub const DEFAULT_ACCENT: Color = Color::rgba(47.0 / 255.0, 111.0 / 255.0, 223.0 / 255.0, 1.0);

impl ComputedStyle {
    /// The element's `color-scheme`, `accent-color`, `print-color-adjust` and `forced-color-adjust`.
    pub fn color_adjust(&self) -> &ColorAdjust {
        self.color_adjust.as_deref().unwrap_or(&INITIAL)
    }

    /// Changes them, dropping the group when it's back to initial.
    pub fn set_color_adjust(&mut self, f: impl FnOnce(&mut ColorAdjust)) {
        let mut c = self.color_adjust().clone();
        f(&mut c);
        self.color_adjust = (c != INITIAL).then(|| Arc::new(c));
    }

    /// The color the element's controls are drawn in: its `accent-color`, or Ruin's own.
    pub fn accent(&self) -> ColorValue {
        self.color_adjust()
            .accent_color
            .unwrap_or(ColorValue::Color(DEFAULT_ACCENT))
    }
}

//! Host media state, independent of the page's styling and rendering backend.

use crate::style::values::Color;

/// Preferred page color scheme. Light also represents no expressed color-scheme preference in CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
}

/// The user's contrast preference, for `prefers-contrast`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Contrast {
    #[default]
    NoPreference,
    More,
    Less,
    /// A specific palette that is neither more nor less contrasting (as a forced-colors palette can be).
    Custom,
}

/// Preferences supplied by the application or platform adapter, never inferred from the page's colors.
/// Reduced motion is a query input, not an instruction to disable animations globally. `forced_colors` says the
/// player reads everything in a few colors of their own (a contrast theme of Windows): it selects `forced-colors: active`
/// rules, and Ruin puts those colors, [`Environment::theme`], in place of the page's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub color_scheme: ColorScheme,
    pub reduced_motion: bool,
    pub contrast: Contrast,
    pub forced_colors: bool,
}

/// The color the user picked for the system's controls, as CSS reads it: `AccentColor`, what a control in that color
/// is filled with, in a light and in a dark color scheme (some systems have the same for both). What's written on it,
/// `AccentColorText`, is black or white, whichever stands out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemAccent {
    pub light: Color,
    pub dark: Color,
}

impl SystemAccent {
    /// The same color in either color scheme.
    pub const fn both(color: Color) -> SystemAccent {
        SystemAccent {
            light: color,
            dark: color,
        }
    }

    /// Ruin's own blue, which its controls have where no system says otherwise.
    pub(crate) const OWN: SystemAccent =
        SystemAccent::both(Color::rgba(47.0 / 255.0, 111.0 / 255.0, 223.0 / 255.0, 1.0));
}

impl Default for SystemAccent {
    /// Ruin's own blue, which its controls have where no system says otherwise.
    fn default() -> Self {
        SystemAccent::OWN
    }
}

/// How the application is shown, for `display-mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayMode {
    Browser,
    MinimalUi,
    /// A window of its own with no browser interface: what a Ruin application is unless its host says otherwise.
    #[default]
    Standalone,
    Fullscreen,
    PictureInPicture,
    WindowControlsOverlay,
}

/// How often the screen can show something new, for `update`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdateRate {
    /// Never, once it's drawn: paper.
    None,
    /// Now and then, and not smoothly: electronic paper, or a watch whose screen is dimmed.
    Slow,
    /// As often as an animation needs.
    #[default]
    Fast,
}

/// The output device as a whole, beyond the viewport: its display mode, the screen's size in CSS pixels, which
/// `device-width`, `device-height` and `device-aspect-ratio` read (`None` for the viewport's size), how often it
/// can show something new, whether it's round, as a watch's is (`shape`), whether it has colors, and whether it draws
/// characters on a grid rather than pixels, as a terminal does (`grid`).
///
/// On a grid every page is laid out in whole cells of 8 by 16 CSS pixels ([`crate::style::cells`]): text in a font
/// that's one cell a character, borders and spacing a cell or more.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Screen {
    pub display_mode: DisplayMode,
    pub size: Option<(f32, f32)>,
    pub update: UpdateRate,
    pub round: bool,
    /// The bits of gray a pixel has on a screen without colors, for `monochrome`: 1 on black and white e-paper. 0, as
    /// it is at first, is a screen with colors, for `color`.
    pub monochrome: u8,
    pub grid: bool,
}

/// Accuracy of the primary pointing device, including a non-pointing primary input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerAccuracy {
    #[default]
    None,
    Coarse,
    Fine,
}

/// Host-reported primary and aggregate pointing capabilities. These are independent so a keyboard or
/// touch screen can remain primary while a secondary mouse is available. No input event changes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputCapabilities {
    pub pointer: PointerAccuracy,
    pub hover: bool,
    pub any_coarse: bool,
    pub any_fine: bool,
    pub any_hover: bool,
}

/// Output pixels per CSS pixel (dppx), including page zoom, independent of measured physical screen DPI.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resolution(f32);

impl Resolution {
    /// Resolution-independent vector output.
    pub const INFINITE: Self = Self(f32::INFINITY);

    /// Positive finite raster resolution. Zero, negative, NaN and infinity are rejected.
    pub fn dppx(value: f32) -> Option<Self> {
        (value.is_finite() && value > 0.0).then_some(Self(value))
    }

    /// Pixels per CSS pixel, or positive infinity for vector output.
    pub fn value(self) -> f32 {
        self.0
    }
}

impl Default for Resolution {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Inputs for screen media queries. Dimensions are CSS pixels, independent of physical screen density.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Environment {
    pub viewport: (f32, f32),
    pub preferences: Preferences,
    pub input: InputCapabilities,
    pub resolution: Resolution,
    pub screen: Screen,
    /// The values of `env()`'s variables. They don't change what queries match; the cascade reads them.
    pub variables: super::env::Variables,
    /// What `AccentColor` and `AccentColorText` read. The cascade reads it too, not the queries.
    pub accent: SystemAccent,
    /// The colors of the player's contrast theme, while [`Preferences::forced_colors`] is on. `None` where the host
    /// doesn't know them: then they're black and white, whichever way round the color scheme is.
    pub theme: Option<super::ContrastTheme>,
}

impl From<(f32, f32)> for Environment {
    fn from(viewport: (f32, f32)) -> Self {
        Self {
            viewport,
            ..Self::default()
        }
    }
}

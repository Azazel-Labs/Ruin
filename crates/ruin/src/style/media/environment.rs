//! Host media state, independent of the page's styling and rendering backend.

/// Preferred page color scheme. Light also represents no expressed color-scheme preference in CSS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
}

/// Preferences supplied by the application or platform adapter, never inferred from the page's colors.
/// Reduced motion is a query input, not an instruction to disable animations globally.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub color_scheme: ColorScheme,
    pub reduced_motion: bool,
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
}

impl From<(f32, f32)> for Environment {
    fn from(viewport: (f32, f32)) -> Self {
        Self {
            viewport,
            ..Self::default()
        }
    }
}

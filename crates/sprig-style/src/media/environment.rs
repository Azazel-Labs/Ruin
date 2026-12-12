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

/// Inputs for screen media queries. Dimensions are CSS pixels, independent of physical screen density.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Environment {
    pub viewport: (f32, f32),
    pub preferences: Preferences,
}

impl From<(f32, f32)> for Environment {
    fn from(viewport: (f32, f32)) -> Self {
        Self {
            viewport,
            preferences: Preferences::default(),
        }
    }
}

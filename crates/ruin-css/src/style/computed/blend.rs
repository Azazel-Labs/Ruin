//! `mix-blend-mode`'s values.

/// `mix-blend-mode`: how an element's colors mix with what's drawn under it, by CSS Compositing's formulas over
/// sRGB values. Other than `normal`, the element draws into a layer of its own, which is composited by them onto
/// what its layer, or the page, holds so far. Numbered in the order CSS lists them (as Lottie's blend modes are).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BlendMode {
    #[default]
    Normal = 0,
    Multiply = 1,
    Screen = 2,
    Overlay = 3,
    Darken = 4,
    Lighten = 5,
    ColorDodge = 6,
    ColorBurn = 7,
    HardLight = 8,
    SoftLight = 9,
    Difference = 10,
    Exclusion = 11,
    Hue = 12,
    Saturation = 13,
    Color = 14,
    Luminosity = 15,
    /// Not a mix but a sum, `plus-lighter`: what's under it and the layer added up, alpha too, to white at most. Two
    /// pictures of a page, one as it fades out and the other in, add up to one, not a dip between them.
    PlusLighter = 16,
}

impl BlendMode {
    /// Every mode, in their numbers' order.
    pub const ALL: [BlendMode; 17] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
        BlendMode::ColorDodge,
        BlendMode::ColorBurn,
        BlendMode::HardLight,
        BlendMode::SoftLight,
        BlendMode::Difference,
        BlendMode::Exclusion,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Color,
        BlendMode::Luminosity,
        BlendMode::PlusLighter,
    ];

    /// Its CSS keyword.
    pub fn name(self) -> &'static str {
        [
            "normal",
            "multiply",
            "screen",
            "overlay",
            "darken",
            "lighten",
            "color-dodge",
            "color-burn",
            "hard-light",
            "soft-light",
            "difference",
            "exclusion",
            "hue",
            "saturation",
            "color",
            "luminosity",
            "plus-lighter",
        ][self as usize]
    }

    /// The mode a CSS keyword names (lowercase).
    pub fn from_name(name: &str) -> Option<BlendMode> {
        BlendMode::ALL.into_iter().find(|m| m.name() == name)
    }
}

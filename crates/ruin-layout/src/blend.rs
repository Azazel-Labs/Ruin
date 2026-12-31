//! How the target blends: in sRGB, as browsers do, or in linear light. Colors are mixed, tinted and filtered in sRGB
//! either way, and converted as they're drawn; paint.wgsl's `ink` and `encoded` are [`Blend::ink`] and
//! [`Blend::encoded`].

use crate::style::values::Color;

/// How the target a page is drawn into blends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Blend {
    /// In sRGB, as browsers do: half-transparent black over white is `#808080`.
    #[default]
    Srgb,
    /// In linear light, as light adds up, and as most engines blend a scene: half-transparent black over white is
    /// `#bcbcbc`. Text drawn dark on light looks thinner than in a browser, and light on dark bolder.
    Linear,
}

/// Channel `v` of an sRGB color, 0 to 1, in linear light.
fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Channel `v` in linear light as sRGB: past 1 it goes on along the same curve.
fn srgb(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

impl Blend {
    /// Premultiplied sRGB color `c` as the target holds it: premultiplied still.
    #[doc(hidden)]
    #[inline]
    pub fn ink(self, c: [f32; 4]) -> [f32; 4] {
        match self {
            Blend::Srgb => c,
            Blend::Linear => {
                // Light, whose color is more than its alpha, has its brightest channel to divide by.
                let k = c[3].max(c[0]).max(c[1]).max(c[2]);
                if k <= 0.0 {
                    return c;
                }
                let at = |i: usize| linear(c[i] / k) * k;
                [at(0), at(1), at(2), c[3]]
            }
        }
    }

    /// Premultiplied color `c` of the target, in premultiplied sRGB.
    #[doc(hidden)]
    #[inline]
    pub fn encoded(self, c: [f32; 4]) -> [f32; 4] {
        match self {
            Blend::Srgb => c,
            Blend::Linear if c[3] <= 0.0 => c,
            Blend::Linear => {
                let at = |i: usize| srgb(c[i] / c[3]) * c[3];
                [at(0), at(1), at(2), c[3]]
            }
        }
    }

    /// What `f`, which changes premultiplied sRGB colors, makes of premultiplied color `c` of the target.
    #[doc(hidden)]
    #[inline]
    pub fn in_srgb(self, c: [f32; 4], f: impl FnOnce([f32; 4]) -> [f32; 4]) -> [f32; 4] {
        self.ink(f(self.encoded(c)))
    }

    /// A pixel of an sRGB format's texture that holds premultiplied light, with its color straight, in sRGB.
    #[doc(hidden)]
    pub fn straight_light([r, g, b, a]: [u8; 4]) -> [u8; 4] {
        let alpha = f32::from(a) / 255.0;
        let at = |c: u8| (srgb(linear(f32::from(c) / 255.0) / alpha).clamp(0.0, 1.0) * 255.0).round() as u8;
        [at(r), at(g), at(b), a]
    }

    /// `top` drawn over `under`, all three straight sRGB colors.
    #[doc(hidden)]
    pub fn over(self, top: Color, under: Color) -> Color {
        let a = top.a + under.a * (1.0 - top.a);
        if a <= 0.0 {
            return Color::TRANSPARENT;
        }
        let mix = |t: f32, u: f32| (t * top.a + u * under.a * (1.0 - top.a)) / a;
        let mix = |t: f32, u: f32| match self {
            Blend::Srgb => mix(t, u),
            Blend::Linear => srgb(mix(linear(t), linear(u))),
        };
        Color::rgba(mix(top.r, under.r), mix(top.g, under.g), mix(top.b, under.b), a)
    }
}

#[cfg(test)]
mod tests;

//! A page as people who see color another way see it: what `ruin view --color-vision` and `ruin render --color-vision`
//! show, to find out whether a page says something by color alone.

use crate::paint::cpu::Image;

/// How someone sees color. About 1 man in 12 and 1 woman in 200 has trouble telling red from green.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::vision::ColorVision;
///
/// // A health bar's green and a warning's red are both olive to someone with deuteranopia.
/// assert_eq!(ColorVision::Deuteranopia.sees([60, 170, 60]), [160, 145, 70]);
/// assert_eq!(ColorVision::Deuteranopia.sees([190, 60, 40]), [130, 116, 35]);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ColorVision {
    /// No red cones: red looks dark, and like green.
    Protanopia,
    /// No green cones, the most common kind with its milder form: red looks like green.
    Deuteranopia,
    /// No blue cones, which is rare: blue looks like green, and yellow like pink.
    Tritanopia,
    /// No cones that work, which is very rare: only light and dark.
    Achromatopsia,
}

impl ColorVision {
    pub const ALL: [ColorVision; 4] = [
        ColorVision::Protanopia,
        ColorVision::Deuteranopia,
        ColorVision::Tritanopia,
        ColorVision::Achromatopsia,
    ];

    /// Its name, as `--color-vision` takes it.
    pub fn name(self) -> &'static str {
        match self {
            ColorVision::Protanopia => "protanopia",
            ColorVision::Deuteranopia => "deuteranopia",
            ColorVision::Tritanopia => "tritanopia",
            ColorVision::Achromatopsia => "achromatopsia",
        }
    }

    /// The one with this [name](ColorVision::name).
    pub fn from_name(name: &str) -> Option<ColorVision> {
        ColorVision::ALL.into_iter().find(|v| v.name() == name)
    }

    /// What each of red, green and blue light is made of, by rows: the model of Machado, Oliveira and Fernandes, "A
    /// Physiologically-based Model for Simulation of Color Vision Deficiency" (2009), at its strongest, and for
    /// achromatopsia how bright the color is.
    fn matrix(self) -> [[f32; 3]; 3] {
        match self {
            ColorVision::Protanopia => [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
            ColorVision::Deuteranopia => [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_820, 0.042_940, 0.968_881],
            ],
            ColorVision::Tritanopia => [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_900],
            ],
            ColorVision::Achromatopsia => [[0.2126, 0.7152, 0.0722]; 3],
        }
    }

    /// The color that shows someone who sees every color what `color`, in sRGB, looks like with this vision.
    pub fn sees(self, color: [u8; 3]) -> [u8; 3] {
        let light = color.map(linear);
        self.matrix()
            .map(|row| encoded(row.iter().zip(light).map(|(m, l)| m * l).sum()))
    }

    /// Has a picture look as it does with this vision. How see-through it is stays.
    pub fn show(self, image: &mut Image) {
        let light = lights();
        let mut last = ([0; 3], self.sees([0; 3]));
        for [r, g, b, _] in image.pixels.as_chunks_mut::<4>().0 {
            let color = [*r, *g, *b];
            // Most of a page is runs of one color.
            if color != last.0 {
                last = (color, self.look_up(&light, color));
            }
            [*r, *g, *b] = last.1;
        }
    }

    /// [`ColorVision::show`], of a window's pixels, 0RGB each.
    #[doc(hidden)]
    pub fn show_buffer(self, buffer: &mut [u32]) {
        let mut last = (0, self.sees([0; 3]));
        let light = lights();
        for p in buffer {
            let color = *p & 0x00ff_ffff;
            if color != last.0 {
                let [_, r, g, b] = color.to_be_bytes();
                last = (color, self.look_up(&light, [r, g, b]));
            }
            let [r, g, b] = last.1;
            *p = u32::from_be_bytes([0, r, g, b]);
        }
    }

    /// [`ColorVision::sees`], with each byte's light worked out before.
    fn look_up(self, light: &[f32; 256], color: [u8; 3]) -> [u8; 3] {
        let [r, g, b] = color.map(|c| light[usize::from(c)]);
        self.matrix().map(|[x, y, z]| encoded(x * r + y * g + z * b))
    }
}

/// Each byte's light.
#[doc(hidden)]
pub fn lights() -> [f32; 256] {
    std::array::from_fn(|c| linear(c as u8))
}

/// How much light an sRGB byte is, from 0 to 1.
fn linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The sRGB byte of an amount of light.
fn encoded(l: f32) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.003_130_8 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grays_stay_gray() {
        for vision in ColorVision::ALL {
            for c in [0, 1, 17, 128, 200, 255] {
                let seen = vision.sees([c; 3]);
                assert!(seen.iter().all(|s| s.abs_diff(c) <= 1), "{vision:?} of {c}: {seen:?}");
            }
            assert_eq!(ColorVision::from_name(vision.name()), Some(vision));
        }
    }

    #[test]
    fn colors_that_look_alike_do() {
        /// How far two colors are apart, by their light.
        fn apart(a: [u8; 3], b: [u8; 3]) -> f32 {
            let sum: f32 = a.iter().zip(b).map(|(&a, b)| (linear(a) - linear(b)).powi(2)).sum();
            sum.sqrt()
        }
        // Each pair is as bright, and one kind can't tell them apart: the others see two colors.
        let pairs = [
            (ColorVision::Deuteranopia, [200, 80, 60], [120, 125, 50]),
            (ColorVision::Tritanopia, [0, 140, 150], [0, 145, 110]),
        ];
        for (vision, a, b) in pairs {
            let (plain, seen) = (apart(a, b), apart(vision.sees(a), vision.sees(b)));
            assert!(seen < plain * 0.45, "{vision:?}: {plain} {seen}");
        }
        // Pure red is much darker without red cones.
        assert!(ColorVision::Protanopia.sees([255, 0, 0])[0] < 120);
        let [r, g, b] = ColorVision::Achromatopsia.sees([200, 30, 90]);
        assert!(r == g && g == b);
    }

    #[test]
    fn a_picture_and_a_windows_pixels_look_the_same() {
        let colors = [[200, 80, 60], [200, 80, 60], [0, 0, 0], [12, 200, 90], [255, 255, 255]];
        for vision in ColorVision::ALL {
            let mut image = Image {
                width: 5,
                height: 1,
                pixels: colors.iter().flat_map(|&[r, g, b]| [r, g, b, 77]).collect(),
            };
            let mut buffer = colors.map(|[r, g, b]| u32::from_be_bytes([0, r, g, b]));
            vision.show(&mut image);
            vision.show_buffer(&mut buffer);
            for (i, color) in colors.into_iter().enumerate() {
                let [r, g, b] = vision.sees(color);
                assert_eq!(image.pixel(i as u32, 0), [r, g, b, 77]);
                assert_eq!(buffer[i], u32::from_be_bytes([0, r, g, b]));
            }
        }
    }
}

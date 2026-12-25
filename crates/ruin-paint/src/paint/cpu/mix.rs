//! `mix-blend-mode`: CSS Compositing's blend modes, over sRGB values as browsers mix them. `paint.wgsl`'s
//! `blend_mixed` ports [`mixed`]: change them together.

use crate::style::computed::BlendMode;

/// What a layer's premultiplied pixel `s` becomes over premultiplied backdrop `b` once `mode` has mixed them:
/// a premultiplied color with `s`'s alpha, to composite over `b` as any pixel is. CSS Compositing's
/// `Cs = (1 - ab) * Cs + ab * B(Cb, Cs)`, so where the backdrop is transparent the layer shows as it is.
///
/// Both are mixed as 8-bit values, as a GPU's (and a browser's) layers hold them: the dodges, the burns and
/// saturation divide by small differences, which would turn the rounding between f32 and 8 bits into visibly
/// different pixels.
pub fn mixed(mode: BlendMode, b: [f32; 4], s: [f32; 4]) -> [f32; 4] {
    if mode == BlendMode::Normal || s[3] <= 0.0 {
        return s;
    }
    let (b, s) = (eight_bit(b), eight_bit(s));
    if s[3] <= 0.0 {
        return s;
    }
    let unmul = |c: [f32; 4]| match c[3] > 0.0 {
        true => [c[0] / c[3], c[1] / c[3], c[2] / c[3]].map(|v| v.clamp(0.0, 1.0)),
        false => [0.0; 3],
    };
    let (cb, cs) = (unmul(b), unmul(s));
    if mode == BlendMode::PlusLighter {
        return added(b, s);
    }
    let m = blended(mode, cb, cs);
    let ab = b[3].clamp(0.0, 1.0);
    let at = |i: usize| ((1.0 - ab) * cs[i] + ab * m[i]) * s[3];
    [at(0), at(1), at(2), s[3]]
}

/// The pixel that composited over `b` leaves `b + s`, each channel at most 1 (`plus-lighter`).
fn added(b: [f32; 4], s: [f32; 4]) -> [f32; 4] {
    let left = 1.0 - b[3];
    let a = if s[3] < left { s[3] / left } else { 1.0 };
    let at = |i: usize| (s[i] + b[i]).min(1.0) - (1.0 - a) * b[i];
    [at(0), at(1), at(2), a]
}

/// `c` rounded to 8 bits a channel.
fn eight_bit(c: [f32; 4]) -> [f32; 4] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0)
}

/// `B(Cb, Cs)`: backdrop color `cb` and source `cs` (straight, 0 to 1) mixed by `mode`.
pub fn blended(mode: BlendMode, cb: [f32; 3], cs: [f32; 3]) -> [f32; 3] {
    let each = |f: fn(f32, f32) -> f32| [f(cb[0], cs[0]), f(cb[1], cs[1]), f(cb[2], cs[2])];
    match mode {
        BlendMode::Normal => cs,
        BlendMode::Multiply => each(|b, s| b * s),
        BlendMode::Screen => each(screen),
        BlendMode::Overlay => each(|b, s| hard_light(s, b)),
        BlendMode::Darken => each(f32::min),
        BlendMode::Lighten => each(f32::max),
        BlendMode::ColorDodge => each(|b, s| {
            if b <= 0.0 {
                0.0
            } else if s >= 1.0 {
                1.0
            } else {
                (b / (1.0 - s)).min(1.0)
            }
        }),
        BlendMode::ColorBurn => each(|b, s| {
            if b >= 1.0 {
                1.0
            } else if s <= 0.0 {
                0.0
            } else {
                1.0 - ((1.0 - b) / s).min(1.0)
            }
        }),
        BlendMode::HardLight => each(hard_light),
        BlendMode::SoftLight => each(|b, s| {
            if s <= 0.5 {
                b - (1.0 - 2.0 * s) * b * (1.0 - b)
            } else {
                let d = if b <= 0.25 {
                    ((16.0 * b - 12.0) * b + 4.0) * b
                } else {
                    b.sqrt()
                };
                b + (2.0 * s - 1.0) * (d - b)
            }
        }),
        BlendMode::Difference => each(|b, s| (b - s).abs()),
        BlendMode::Exclusion => each(|b, s| b + s - 2.0 * b * s),
        BlendMode::Hue => set_lum(set_sat(cs, sat(cb)), lum(cb)),
        BlendMode::Saturation => set_lum(set_sat(cb, sat(cs)), lum(cb)),
        BlendMode::Color => set_lum(cs, lum(cb)),
        BlendMode::Luminosity => set_lum(cb, lum(cs)),
        // Where both are opaque. [`mixed`] adds their alphas too.
        BlendMode::PlusLighter => each(|b, s| (b + s).min(1.0)),
    }
}

fn screen(b: f32, s: f32) -> f32 {
    b + s - b * s
}

/// `B(Cb, Cs)` for `hard-light`: `overlay` is it with the two swapped.
fn hard_light(b: f32, s: f32) -> f32 {
    if s <= 0.5 {
        b * 2.0 * s
    } else {
        screen(b, 2.0 * s - 1.0)
    }
}

fn lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - lum(c);
    clip_color(c.map(|v| v + d))
}

fn clip_color(c: [f32; 3]) -> [f32; 3] {
    let l = lum(c);
    let n = c[0].min(c[1]).min(c[2]);
    let x = c[0].max(c[1]).max(c[2]);
    let mut c = c;
    if n < 0.0 && l - n > 0.0 {
        c = c.map(|v| l + (v - l) * l / (l - n));
    }
    if x > 1.0 && x - l > 0.0 {
        c = c.map(|v| l + (v - l) * (1.0 - l) / (x - l));
    }
    c
}

fn sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

/// `c` with saturation `s`: its largest channel `s`, its smallest 0 and its middle in proportion (all 0 when
/// they're equal).
fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
    if x <= n {
        return [0.0; 3];
    }
    c.map(|v| (v - n) * s / (x - n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn the_separable_modes_match_css_compositing() {
        let (b, s) = ([0.2, 0.5, 0.8], [0.6, 0.5, 0.1]);
        let at = |m| blended(m, b, s);
        assert!(close(at(BlendMode::Multiply), [0.12, 0.25, 0.08]));
        assert!(close(at(BlendMode::Screen), [0.68, 0.75, 0.82]));
        assert!(close(at(BlendMode::Overlay), [0.24, 0.5, 0.64]));
        assert!(close(at(BlendMode::Darken), [0.2, 0.5, 0.1]));
        assert!(close(at(BlendMode::Lighten), [0.6, 0.5, 0.8]));
        assert!(close(at(BlendMode::ColorDodge), [0.5, 1.0, 0.8 / 0.9]));
        assert!(close(
            at(BlendMode::ColorBurn),
            [1.0 - 0.8 / 0.6, 0.0, 0.0].map(|v: f32| v.max(0.0))
        ));
        assert!(close(at(BlendMode::HardLight), [0.36, 0.5, 0.16]));
        assert!(close(at(BlendMode::Difference), [0.4, 0.0, 0.7]));
        assert!(close(at(BlendMode::Exclusion), [0.56, 0.5, 0.74]));
        // Soft light: darker below half a source, lighter above, by sqrt past a quarter of the backdrop.
        let soft = at(BlendMode::SoftLight);
        assert!((soft[0] - (0.2 + 0.2 * (((16.0 * 0.2 - 12.0) * 0.2 + 4.0) * 0.2 - 0.2))).abs() < 1e-5);
        assert!((soft[2] - (0.8 - 0.8 * 0.8 * 0.2)).abs() < 1e-5);
    }

    #[test]
    fn the_non_separable_modes_trade_hue_saturation_and_luminosity() {
        let (red, gray) = ([1.0, 0.0, 0.0], [0.5, 0.5, 0.5]);
        // Gray takes red's hue and saturation at its own luminosity, and red over gray in luminosity is gray.
        let c = blended(BlendMode::Color, gray, red);
        assert!((lum(c) - 0.5).abs() < 1e-5 && c[0] > c[1] && (c[1] - c[2]).abs() < 1e-5);
        assert!(close(blended(BlendMode::Luminosity, red, gray), set_lum(red, 0.5)));
        assert!(close(blended(BlendMode::Saturation, red, gray), set_lum([0.0; 3], 0.3)));
        let h = blended(BlendMode::Hue, [0.2, 0.6, 0.2], [0.0, 0.0, 1.0]);
        assert!((lum(h) - lum([0.2, 0.6, 0.2])).abs() < 1e-5 && h[2] > h[0] && (h[0] - h[1]).abs() < 1e-5);
    }

    #[test]
    fn plus_lighter_adds_premultiplied_colors_and_alphas() {
        let over = |b: [f32; 4], s: [f32; 4]| -> [f32; 4] {
            let m = mixed(BlendMode::PlusLighter, b, s);
            [0, 1, 2, 3].map(|i| m[i] + (1.0 - m[3]) * b[i])
        };
        let pairs: [([f32; 4], [f32; 4]); 4] = [
            ([0.2, 0.0, 0.4, 0.4], [0.0, 0.2, 0.4, 0.6]),
            ([0.2, 0.0, 0.2, 0.2], [0.0, 0.2, 0.2, 0.2]),
            ([0.8, 0.4, 0.0, 1.0], [0.4, 0.4, 0.0, 0.4]),
            ([1.0, 1.0, 1.0, 1.0], [0.4, 0.2, 0.0, 1.0]),
        ];
        for (b, s) in pairs {
            let sum: [f32; 4] = std::array::from_fn(|i| (b[i] + s[i]).min(1.0));
            let got = over(b, s);
            assert!(
                got.iter().zip(sum).all(|(a, b)| (a - b).abs() < 1e-5),
                "{got:?} for {sum:?}"
            );
        }
    }

    #[test]
    fn a_transparent_backdrop_shows_the_layer_as_it_is() {
        // 8-bit values, which mixing keeps as they are.
        let s = [51.0, 102.0, 25.0, 153.0].map(|v| v / 255.0);
        for mode in BlendMode::ALL {
            let m = mixed(mode, [0.0; 4], s);
            assert!(m.iter().zip(s).all(|(a, b)| (a - b).abs() < 1e-6), "{mode:?}");
        }
        // Over opaque white, multiply leaves the layer, and screen makes white.
        assert_eq!(
            mixed(BlendMode::Multiply, [1.0; 4], [0.4, 0.2, 0.0, 1.0]),
            [102.0 / 255.0, 51.0 / 255.0, 0.0, 1.0]
        );
        assert_eq!(
            mixed(BlendMode::Screen, [1.0; 4], [0.4, 0.2, 0.0, 1.0]),
            [1.0, 1.0, 1.0, 1.0]
        );
    }
}

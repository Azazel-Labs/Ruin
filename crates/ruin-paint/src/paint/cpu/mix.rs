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
#[inline(always)]
pub fn mixed(mode: BlendMode, b: [f32; 4], s: [f32; 4]) -> [f32; 4] {
    if mode == BlendMode::Normal || s[3] <= 0.0 {
        return s;
    }
    let (b, s) = (eight_bit(b), eight_bit(s));
    if mode == BlendMode::PlusLighter {
        // What composites over `b` to their sum: `s` as strong as what `b` leaves uncovered needs.
        let sum: [f32; 4] = std::array::from_fn(|i| (b[i] + s[i]).min(1.0));
        if sum[3] >= 1.0 {
            return sum;
        }
        let a = s[3] / (1.0 - b[3]);
        return [s[0] + b[0] * a, s[1] + b[1] * a, s[2] + b[2] * a, a];
    }
    if s[3] <= 0.0 {
        return s;
    }
    let unmul = |c: [f32; 4]| match c[3] > 0.0 {
        true => [c[0] / c[3], c[1] / c[3], c[2] / c[3]].map(|v| v.clamp(0.0, 1.0)),
        false => [0.0; 3],
    };
    let (cb, cs) = (unmul(b), unmul(s));
    let m = blended(mode, cb, cs);
    let ab = b[3].clamp(0.0, 1.0);
    let at = |i: usize| ((1.0 - ab) * cs[i] + ab * m[i]) * s[3];
    [at(0), at(1), at(2), s[3]]
}

/// `c` rounded to 8 bits a channel.
#[inline(always)]
fn eight_bit(c: [f32; 4]) -> [f32; 4] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0)
}

/// `B(Cb, Cs)`: backdrop color `cb` and source `cs` (straight, 0 to 1) mixed by `mode`.
#[inline(always)]
pub fn blended(mode: BlendMode, cb: [f32; 3], cs: [f32; 3]) -> [f32; 3] {
    let each = |f: fn(f32, f32) -> f32| [f(cb[0], cs[0]), f(cb[1], cs[1]), f(cb[2], cs[2])];
    match mode {
        BlendMode::Normal | BlendMode::PlusLighter => cs,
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
    }
}

#[inline(always)]
fn screen(b: f32, s: f32) -> f32 {
    b + s - b * s
}

/// `B(Cb, Cs)` for `hard-light`: `overlay` is it with the two swapped.
#[inline(always)]
fn hard_light(b: f32, s: f32) -> f32 {
    if s <= 0.5 {
        b * 2.0 * s
    } else {
        screen(b, 2.0 * s - 1.0)
    }
}

#[inline(always)]
fn lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

#[inline(always)]
fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - lum(c);
    clip_color(c.map(|v| v + d))
}

#[inline(always)]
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

#[inline(always)]
fn sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

/// `c` with saturation `s`: its largest channel `s`, its smallest 0 and its middle in proportion (all 0 when
/// they're equal).
#[inline(always)]
fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let (n, x) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
    if x <= n {
        return [0.0; 3];
    }
    c.map(|v| (v - n) * s / (x - n))
}

#[cfg(test)]
mod tests;

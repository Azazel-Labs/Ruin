//! `filter`: what an element's drawing passes through as a whole ([`Cmd::PushFilter`](crate::paint::Cmd::PushFilter)), as steps a renderer runs
//! in order.
//!
//! Color functions are each a matrix over premultiplied color, and blurs are Gaussian, so both are linear: they
//! commute, and a run of them between drop shadows is at most one blur (the root of the sum of their variances)
//! and one matrix. A browser clamps color after each function; a run's matrix is clamped once, at its end.

use std::sync::Arc;

use crate::style::values::{FilterFn, LengthCtx};

use crate::paint::Color;
use crate::paint::decor::px;

/// One step of a filter, in order (see [`Cmd::PushFilter`](crate::paint::Cmd::PushFilter)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FilterStep {
    /// A Gaussian blur of this standard deviation, in the list's pixels (see [`blur_weight`]).
    Blur(f32),
    /// Each premultiplied color (r, g, b, a) times this matrix, by rows, clamped (see [`apply_matrix`]).
    Matrix([f32; 16]),
    /// What came so far drawn over a shadow of it: its alpha, blurred by `sigma`, in `color`, moved by `offset`.
    Shadow { offset: [f32; 2], sigma: f32, color: Color },
    /// A shadow without the source over it, used by retained text-shadow passes.
    ShadowOnly { offset: [f32; 2], sigma: f32, color: Color },
    /// Each color mapped by its luminance: black to `dark`, middle gray to `midtone` and white to `bright`
    /// (their alphas left out), straight between them, then mixed `blend` of the way back to the color as it was
    /// (see [`apply_tritone`]). Lottie's tritone effect.
    Tritone {
        dark: Color,
        midtone: Color,
        bright: Color,
        blend: f32,
    },
}

impl FilterStep {
    /// The same step at `s` device pixels per CSS pixel.
    #[doc(hidden)]
    pub fn scaled(&self, s: f32) -> FilterStep {
        match *self {
            FilterStep::Blur(sigma) => FilterStep::Blur(sigma * s),
            FilterStep::Matrix(m) => FilterStep::Matrix(m),
            FilterStep::Shadow { offset, sigma, color } => FilterStep::Shadow {
                offset: [offset[0] * s, offset[1] * s],
                sigma: sigma * s,
                color,
            },
            FilterStep::ShadowOnly { offset, sigma, color } => FilterStep::ShadowOnly {
                offset: offset.map(|v| v * s),
                sigma: sigma * s,
                color,
            },
            tritone @ FilterStep::Tritone { .. } => tritone,
        }
    }
}

/// The furthest a blur of standard deviation `sigma` reaches, in whole pixels: three deviations, at most
/// [`MAX_BLUR_REACH`].
pub fn blur_reach(sigma: f32) -> u32 {
    if sigma.is_nan() || sigma <= 0.0 {
        return 0;
    }
    ((3.0 * sigma).ceil() as u32).min(MAX_BLUR_REACH)
}

/// How far, at most, a blur reaches each way: its kernel has at most twice this and one taps.
pub const MAX_BLUR_REACH: u32 = 512;

/// The weight of a blur's tap `i` pixels from the center, before the taps are scaled to sum to one:
/// `exp(-i² / 2σ²)`. Each pass of a blur sums the [`blur_reach`] taps each side and the center, reading
/// transparent past what it blurs, and divides by the sum of all their weights (the GPU's `BLUR` does the same).
pub fn blur_weight(i: i32, sigma: f32) -> f32 {
    let x = i as f32;
    (-(x * x) / (2.0 * sigma * sigma)).exp()
}

/// How far the steps can move what they draw, in pixels: what's this far outside an area may show in it.
pub fn filter_reach(steps: &[FilterStep]) -> f32 {
    scaled_filter_reach(steps, 1.0)
}

/// Filter reach after applying a transform's scale. Kernel rounding and the blur cap apply in device
/// pixels, after scaling the sigma; scaling an already capped reach can discard visible input.
pub fn scaled_filter_reach(steps: &[FilterStep], scale: f32) -> f32 {
    let scale = filter_scale(scale);
    steps
        .iter()
        .map(|s| match s.scaled(scale) {
            FilterStep::Blur(sigma) => blur_reach(sigma) as f32,
            FilterStep::Matrix(_) | FilterStep::Tritone { .. } => 0.0,
            FilterStep::Shadow { offset, sigma, .. } | FilterStep::ShadowOnly { offset, sigma, .. } => {
                offset[0].abs().max(offset[1].abs()).ceil() + blur_reach(sigma) as f32
            }
        })
        .sum()
}

/// What a filter's lengths are multiplied by where a transform scales distances by `scale`: so much and no more, or a shadow
/// moved by a few pixels is moved by more than a number of pixels can say.
#[doc(hidden)]
pub fn filter_scale(scale: f32) -> f32 {
    scale.min(1024.0)
}

/// How far past the edges of a `w` by `h` page a filter has what's drawn there, in pixels, when all of what it reaches would
/// be too big to keep: a shadow may be moved onto the page from any distance. It's what fits in 16 million pixels with the
/// page (a million where pointers are 32 bits), and at least as far as one blur reaches.
#[doc(hidden)]
pub fn filter_room(w: usize, h: usize) -> usize {
    let most = if cfg!(target_pointer_width = "64") {
        1u64 << 24
    } else {
        1 << 20
    };
    let (w, h) = (w as f64, h as f64);
    // (w + 2r)(h + 2r) = most
    let r = (((w - h) * (w - h) + 4.0 * most as f64).sqrt() - w - h) / 4.0;
    (r.max(0.0) as usize).max(MAX_BLUR_REACH as usize)
}

/// How many drop shadows one `filter` draws: each is drawn from all those before it.
pub(super) const MOST_SHADOWS: usize = 16;

/// How far a filter's shadow is moved each way at most, in CSS pixels.
pub(super) const MOST_MOVED: f32 = 65536.0;

/// `m` applied to premultiplied color `c`, clamped to a premultiplied color.
#[inline(always)]
pub fn apply_matrix(m: &[f32; 16], c: [f32; 4]) -> [f32; 4] {
    let row = |r: usize| m[r * 4] * c[0] + m[r * 4 + 1] * c[1] + m[r * 4 + 2] * c[2] + m[r * 4 + 3] * c[3];
    let a = row(3).clamp(0.0, 1.0);
    [row(0).clamp(0.0, a), row(1).clamp(0.0, a), row(2).clamp(0.0, a), a]
}

/// Luminance from color (Rec. 709), as a tritone step takes it.
pub const TRITONE_LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// A [`FilterStep::Tritone`] applied to premultiplied color `c`: its straight color's luminance `l` picks a tone
/// between `dark` and `midtone` (`l` below a half, `2l` of the way) or `midtone` and `bright` (`2l - 1` of the
/// way), which keeps `c`'s alpha and is mixed `blend` of the way back to `c`. The GPU's `tritone` does the same.
pub fn apply_tritone(dark: Color, midtone: Color, bright: Color, blend: f32, c: [f32; 4]) -> [f32; 4] {
    let a = c[3];
    if a <= 0.0 {
        return [0.0; 4];
    }
    let l = ((TRITONE_LUMA[0] * c[0] + TRITONE_LUMA[1] * c[1] + TRITONE_LUMA[2] * c[2]) / a).clamp(0.0, 1.0);
    let (from, to, t) = if l < 0.5 {
        (dark, midtone, 2.0 * l)
    } else {
        (midtone, bright, 2.0 * l - 1.0)
    };
    let tone = [
        from.r + (to.r - from.r) * t,
        from.g + (to.g - from.g) * t,
        from.b + (to.b - from.b) * t,
    ];
    let blend = blend.clamp(0.0, 1.0);
    let mix = |i: usize| (tone[i] * a + (c[i] - tone[i] * a) * blend).clamp(0.0, a);
    [mix(0), mix(1), mix(2), a]
}

/// A drop shadow's matrix: any color to `color` (straight) at its alpha.
pub fn shadow_matrix(color: Color) -> [f32; 16] {
    let (r, g, b, a) = (color.r * color.a, color.g * color.a, color.b * color.a, color.a);
    [0.0, 0.0, 0.0, r, 0.0, 0.0, 0.0, g, 0.0, 0.0, 0.0, b, 0.0, 0.0, 0.0, a]
}

/// `a` after `b`: `a · b`.
pub fn mul_matrix(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0; 16];
    let sum = |r: usize, c: usize| -> f64 { (0..4).map(|k| f64::from(a[r * 4 + k]) * f64::from(b[k * 4 + c])).sum() };
    // Far more than any color needs, and few enough that a color times it is always a number. More than that, all of the
    // colors' rows are made smaller alike: the numbers in them are then as far apart, which says what's black and what's not.
    let most = (0..12).map(|i| sum(i / 4, i % 4).abs()).fold(0.0, f64::max);
    let by = if most > 1e9 { 1e9 / most } else { 1.0 };
    for r in 0..4 {
        for c in 0..4 {
            let v = sum(r, c) * if r < 3 { by } else { 1.0 };
            out[r * 4 + c] = if v.is_nan() { 0.0 } else { v.clamp(-1e9, 1e9) as f32 };
        }
    }
    out
}

pub const IDENTITY_MATRIX: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// A color function's matrix over premultiplied color: its straight-color matrix `rgb` and offset `add` (times
/// alpha, premultiplied), alpha times `alpha`.
fn premultiplied(rgb: [[f32; 3]; 3], add: f32, alpha: f32) -> [f32; 16] {
    let [r, g, b] = rgb;
    [
        r[0] * alpha,
        r[1] * alpha,
        r[2] * alpha,
        add * alpha,
        g[0] * alpha,
        g[1] * alpha,
        g[2] * alpha,
        add * alpha,
        b[0] * alpha,
        b[1] * alpha,
        b[2] * alpha,
        add * alpha,
        0.0,
        0.0,
        0.0,
        alpha,
    ]
}

fn scale(k: f32) -> [[f32; 3]; 3] {
    [[k, 0.0, 0.0], [0.0, k, 0.0], [0.0, 0.0, k]]
}

/// A color function's matrix (Filter Effects 1, in sRGB, as browsers apply them), or `None` for a blur or a
/// drop shadow.
pub(crate) fn matrix(f: &FilterFn) -> Option<[f32; 16]> {
    Some(match *f {
        FilterFn::Brightness(k) => premultiplied(scale(k), 0.0, 1.0),
        FilterFn::Contrast(k) => premultiplied(scale(k), 0.5 - 0.5 * k, 1.0),
        FilterFn::Invert(k) => premultiplied(scale(1.0 - 2.0 * k), k, 1.0),
        FilterFn::Opacity(k) => premultiplied(scale(1.0), 0.0, k),
        FilterFn::Grayscale(k) => {
            let s = 1.0 - k;
            premultiplied(
                [
                    [0.2126 + 0.7874 * s, 0.7152 - 0.7152 * s, 0.0722 - 0.0722 * s],
                    [0.2126 - 0.2126 * s, 0.7152 + 0.2848 * s, 0.0722 - 0.0722 * s],
                    [0.2126 - 0.2126 * s, 0.7152 - 0.7152 * s, 0.0722 + 0.9278 * s],
                ],
                0.0,
                1.0,
            )
        }
        FilterFn::Sepia(k) => {
            let s = 1.0 - k;
            premultiplied(
                [
                    [0.393 + 0.607 * s, 0.769 - 0.769 * s, 0.189 - 0.189 * s],
                    [0.349 - 0.349 * s, 0.686 + 0.314 * s, 0.168 - 0.168 * s],
                    [0.272 - 0.272 * s, 0.534 - 0.534 * s, 0.131 + 0.869 * s],
                ],
                0.0,
                1.0,
            )
        }
        FilterFn::Saturate(s) => premultiplied(
            [
                [0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s],
                [0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s],
                [0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s],
            ],
            0.0,
            1.0,
        ),
        FilterFn::HueRotate(deg) => {
            let (s, c) = deg.to_radians().sin_cos();
            premultiplied(
                [
                    [
                        0.213 + 0.787 * c - 0.213 * s,
                        0.715 - 0.715 * c - 0.715 * s,
                        0.072 - 0.072 * c + 0.928 * s,
                    ],
                    [
                        0.213 - 0.213 * c + 0.143 * s,
                        0.715 + 0.285 * c + 0.140 * s,
                        0.072 - 0.072 * c - 0.283 * s,
                    ],
                    [
                        0.213 - 0.213 * c - 0.787 * s,
                        0.715 - 0.715 * c + 0.715 * s,
                        0.072 + 0.928 * c + 0.072 * s,
                    ],
                ],
                0.0,
                1.0,
            )
        }
        FilterFn::Blur(_) | FilterFn::DropShadow(_) => return None,
    })
}

/// A style's `filter` as steps, its lengths resolved with `ctx` and `currentcolor` as `current`: each run between
/// drop shadows folded into at most a blur and a matrix. Empty when it changes nothing.
pub fn filter_steps(fns: &[FilterFn], ctx: &LengthCtx, current: Color) -> Arc<[FilterStep]> {
    let mut out = Vec::new();
    let (mut variance, mut m) = (0.0f32, IDENTITY_MATRIX);
    let flush = |out: &mut Vec<FilterStep>, variance: &mut f32, m: &mut [f32; 16]| {
        if *variance > 0.0 {
            out.push(FilterStep::Blur(variance.sqrt()));
        }
        if *m != IDENTITY_MATRIX {
            out.push(FilterStep::Matrix(*m));
        }
        (*variance, *m) = (0.0, IDENTITY_MATRIX);
    };
    let mut shadows = 0;
    for f in fns {
        match f {
            FilterFn::DropShadow(_) if shadows == MOST_SHADOWS => {}
            FilterFn::Blur(l) => {
                let s = px(*l, ctx).max(0.0);
                variance += s * s;
            }
            FilterFn::DropShadow(s) => {
                shadows += 1;
                flush(&mut out, &mut variance, &mut m);
                out.push(FilterStep::Shadow {
                    offset: [s.x, s.y].map(|v| px(v, ctx).clamp(-MOST_MOVED, MOST_MOVED)),
                    // Filter Effects 1: drop-shadow's third length is sigma, not box-shadow's blur radius.
                    sigma: px(s.blur, ctx).max(0.0),
                    color: s.color.resolve(current),
                });
            }
            f => {
                if let Some(fm) = matrix(f) {
                    m = mul_matrix(&fm, &m);
                }
            }
        }
    }
    flush(&mut out, &mut variance, &mut m);
    out.into()
}

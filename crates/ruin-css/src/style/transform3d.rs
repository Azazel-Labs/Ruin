//! 3D transforms: 4×4 matrices, as `rotateX()`, `perspective()` and `matrix3d()` make them, and what they come
//! to on the page. A box's matrix is only ever applied to its own plane, z = 0, even in a 3D scene
//! (`transform-style: preserve-3d`), where it's the product of its own and its holders': what it draws lands on
//! the page through [`flatten`]'s 3×3 matrix, a projective map.

use crate::style::computed::{BlendMode, ClipPathValue, ComputedStyle, Isolation, MaskValue, TransformStyle};

impl ComputedStyle {
    /// Whether its children share the 3D space it's in rather than being flattened into its plane: the used
    /// `transform-style`. `preserve-3d` is used as `flat` when what it draws has to be flattened first for a
    /// property to apply (CSS Transforms 2's grouping properties): overflow that clips (`clip` too) or paint
    /// containment, opacity below 1, a filter or backdrop filter, a clip path, a mask, `isolation: isolate`, a blend mode, or
    /// a registered effect.
    pub fn preserves_3d(&self) -> bool {
        self.transform_style == TransformStyle::Preserve3d
            && !self.clips()
            && self.opacity >= 1.0
            && self.filter.is_empty()
            && self.backdrop_filter.is_empty()
            && self.clip_path == ClipPathValue::None
            && matches!(self.mask, MaskValue::None)
            && self.isolation == Isolation::Auto
            && self.mix_blend_mode == BlendMode::Normal
            && self.effect.is_none()
    }
}

/// A 4×4 matrix, column by column as `matrix3d()` lists it: entry (row r, column c) is `m[c * 4 + r]`. A point
/// (x, y, z) goes to (x', y', z') / w' with (x', y', z', w') = m (x, y, z, 1).
pub type M4 = [f32; 16];

pub const IDENTITY: M4 = [
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0, //
    0.0, 0.0, 0.0, 1.0,
];

/// A projective map of the plane: `[a, b, c, d, e, f, g, h, i]` takes (x, y) to
/// ((a x + c y + e) / w, (b x + d y + f) / w) with w = g x + h y + i. Its first six are a 2D matrix's
/// (`[a, b, c, d, e, f]`), and for one, g and h are 0 and i is 1.
pub type Projective = [f32; 9];

/// `a` after `b`: a point through `b`, then `a`.
pub fn mul(a: &M4, b: &M4) -> M4 {
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    m
}

/// The 2D matrix `[a, b, c, d, e, f]` (x' = a x + c y + e, y' = b x + d y + f).
pub fn from_2d(t: &[f32; 6]) -> M4 {
    let [a, b, c, d, e, f] = *t;
    [
        a, b, 0.0, 0.0, //
        c, d, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        e, f, 0.0, 1.0,
    ]
}

pub fn translate(x: f32, y: f32, z: f32) -> M4 {
    let mut m = IDENTITY;
    (m[12], m[13], m[14]) = (x, y, z);
    m
}

pub fn scale(x: f32, y: f32, z: f32) -> M4 {
    let mut m = IDENTITY;
    (m[0], m[5], m[10]) = (x, y, z);
    m
}

/// A turn of `deg` degrees about the axis (x, y, z), clockwise looking along it toward the origin as CSS has
/// it (`rotate3d()`): the identity for an axis of no length.
pub fn rotate(x: f32, y: f32, z: f32, deg: f32) -> M4 {
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 || !len.is_finite() {
        return IDENTITY;
    }
    let (x, y, z) = (x / len, y / len, z / len);
    let (s, c) = deg.to_radians().sin_cos();
    let t = 1.0 - c;
    [
        c + x * x * t,
        y * x * t + z * s,
        z * x * t - y * s,
        0.0,
        x * y * t - z * s,
        c + y * y * t,
        z * y * t + x * s,
        0.0,
        x * z * t + y * s,
        y * z * t - x * s,
        c + z * z * t,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

/// `perspective(d)`: the eye `d` pixels in front of the plane (`None`, `perspective(none)`, the identity).
/// Distances below a pixel are taken as one, as CSS does.
pub fn perspective(d: Option<f32>) -> M4 {
    let mut m = IDENTITY;
    if let Some(d) = d {
        m[11] = -1.0 / d.max(1.0);
    }
    m
}

/// What the matrix does to the plane z = 0: rows and columns x, y and w.
pub fn flatten(m: &M4) -> Projective {
    [m[0], m[1], m[4], m[5], m[12], m[13], m[3], m[7], m[15]]
}

/// The 2D matrix `p` is, when it's one (g and h 0, i not): `None` when it's projective.
pub fn as_2d(p: &Projective) -> Option<[f32; 6]> {
    let [a, b, c, d, e, f, g, h, i] = *p;
    (g == 0.0 && h == 0.0 && i != 0.0).then(|| {
        let k = 1.0 / i;
        [a * k, b * k, c * k, d * k, e * k, f * k]
    })
}

fn det3(p: &Projective) -> f32 {
    let [a, b, c, d, e, f, g, h, i] = *p;
    // Rows (a c e), (b d f), (g h i).
    a * (d * i - f * h) - c * (b * i - f * g) + e * (b * h - d * g)
}

fn det4(m: &M4) -> f32 {
    let e = |r: usize, c: usize| m[c * 4 + r];
    let minor = |skip: usize| {
        let cols: Vec<usize> = (0..4).filter(|&c| c != skip).collect();
        let (c0, c1, c2) = (cols[0], cols[1], cols[2]);
        e(1, c0) * (e(2, c1) * e(3, c2) - e(2, c2) * e(3, c1)) - e(1, c1) * (e(2, c0) * e(3, c2) - e(2, c2) * e(3, c0))
            + e(1, c2) * (e(2, c0) * e(3, c1) - e(2, c1) * e(3, c0))
    };
    (0..4)
        .map(|c| {
            let sign = if c % 2 == 0 { 1.0 } else { -1.0 };
            sign * e(0, c) * minor(c)
        })
        .sum()
}

/// Whether the plane shows its back through `m`, as `backface-visibility` asks: the inverse's (3, 3) entry is
/// negative. That entry is the minor of rows and columns x, y and w, [`flatten`]'s determinant, over `m`'s.
/// A matrix with no inverse shows its front.
pub fn back_facing(m: &M4) -> bool {
    let d = det4(m);
    d != 0.0 && det3(&flatten(m)) / d < 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn grouping_properties_flatten_preserve_3d() {
        let kept = ComputedStyle {
            transform_style: TransformStyle::Preserve3d,
            ..ComputedStyle::default()
        };
        assert!(kept.preserves_3d());
        assert!(!ComputedStyle::default().preserves_3d());
        let flattened = [
            ComputedStyle {
                opacity: 0.5,
                ..kept.clone()
            },
            ComputedStyle {
                isolation: Isolation::Isolate,
                ..kept.clone()
            },
            ComputedStyle {
                overflow_x: crate::style::computed::Overflow::Hidden,
                overflow_y: crate::style::computed::Overflow::Hidden,
                ..kept.clone()
            },
        ];
        for s in flattened {
            assert!(!s.preserves_3d());
        }
    }

    #[test]
    fn turning_about_y_shows_the_back_half_way_round() {
        assert!(!back_facing(&rotate(0.0, 1.0, 0.0, 30.0)));
        assert!(back_facing(&rotate(0.0, 1.0, 0.0, 120.0)));
        assert!(back_facing(&mul(
            &perspective(Some(500.0)),
            &rotate(0.0, 1.0, 0.0, 180.0)
        )));
        // A mirror isn't a turn: its front still faces the viewer.
        assert!(!back_facing(&scale(-1.0, 1.0, 1.0)));
    }

    #[test]
    fn a_turn_about_z_is_rotate() {
        let m = rotate(0.0, 0.0, 1.0, 90.0);
        let p = as_2d(&flatten(&m)).expect("2D");
        // rotate(90deg) takes x to y.
        assert!(close(p[0], 0.0) && close(p[1], 1.0) && close(p[2], -1.0) && close(p[3], 0.0));
    }

    #[test]
    fn perspective_shrinks_what_turns_away() {
        // rotateY(60deg) under perspective(100px): x = 50 goes back 43.3 px, so it's drawn nearer the middle
        // than without the eye (25).
        let m = mul(&perspective(Some(100.0)), &rotate(0.0, 1.0, 0.0, 60.0));
        let p = flatten(&m);
        let w = p[6] * 50.0 + p[8];
        let x = (p[0] * 50.0 + p[4]) / w;
        assert!(x > 0.0 && x < 25.0, "{x}");
        assert!(as_2d(&p).is_none());
        // Without perspective, the same turn is a squeeze.
        assert!(as_2d(&flatten(&rotate(0.0, 1.0, 0.0, 60.0))).is_some());
    }
}


use super::*;

fn near(a: [f32; 4], b: [f32; 4]) {
    assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-5), "{a:?} {b:?}");
}

#[test]
fn linear_colors_come_back_as_they_were() {
    for c in [
        [0.0; 4],
        [1.0; 4],
        [0.02, 0.3, 0.9, 1.0],
        [0.01, 0.2, 0.35, 0.4],
        [0.0, 0.0, 0.0, 0.7],
    ] {
        near(Blend::Linear.encoded(Blend::Linear.ink(c)), c);
        assert_eq!(Blend::Srgb.encoded(Blend::Srgb.ink(c)), c);
    }
}

#[test]
fn a_colors_light_is_its_straight_colors_times_its_alpha() {
    let c = Blend::Linear.ink([0.25, 0.5, 0.0, 0.5]);
    near(c, [0.214_041_14 * 0.5, 0.5, 0.0, 0.5]);
    // Light alone, with no alpha: its brightest channel keeps its value, and the others follow.
    near(Blend::Linear.ink([0.25, 0.5, 0.0, 0.0]), [0.107_020_57, 0.5, 0.0, 0.0]);
}

#[test]
fn half_black_over_white_is_lighter_in_light() {
    let (black, white) = (Color::rgba(0.0, 0.0, 0.0, 0.5), Color::rgba(1.0, 1.0, 1.0, 1.0));
    let at = |b: Blend| (b.over(black, white).r * 255.0).round();
    assert_eq!((at(Blend::Srgb), at(Blend::Linear)), (128.0, 188.0));
}

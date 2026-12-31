
use super::*;

/// How bright a color looks, from 0 to 100: CIE L*.
fn lightness(c: [u8; 3]) -> f32 {
    let linear = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let y = 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2]);
    if y <= 0.008856 {
        903.3 * y
    } else {
        116.0 * y.cbrt() - 16.0
    }
}

#[test]
fn more_is_evenly_brighter() {
    for i in 0..=100 {
        let l = lightness(heat(i as f32 / 100.0));
        assert!((l - i as f32).abs() < 2.0, "{i}: {l}");
    }
    assert_eq!((heat(-1.0), heat(2.0)), ([0; 3], [255; 3]));
}

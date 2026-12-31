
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

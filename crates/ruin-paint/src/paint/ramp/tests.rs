use super::*;

/// How bright a color looks, from 0 to 100: CIE L*.
fn lightness(c: Color) -> f32 {
    let y = luminance(c);
    if y <= 0.008856 {
        903.3 * y
    } else {
        116.0 * y.cbrt() - 16.0
    }
}

fn luminance(c: Color) -> f32 {
    let linear = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

#[test]
fn more_is_evenly_brighter() {
    for i in 0..=100 {
        let l = lightness(Ramp::BLACKBODY.at(i as f32 / 100.0));
        assert!((l - i as f32).abs() < 2.0, "{i}: {l}");
    }
    let ends = [Ramp::BLACKBODY.at(-1.0), Ramp::BLACKBODY.at(2.0)];
    assert_eq!(ends, [Color::BLACK, Color::WHITE]);
}

#[test]
fn a_scale_for_lines_shows_its_least_on_a_dark_background() {
    let scale = ColorScale::lines([0.0, 10.0]);
    let dark = luminance(Color::from_hex(0x0d1118));
    let mut last = 0.0;
    for v in 0..=10 {
        let y = luminance(scale.color(v as f32));
        assert!((y + 0.05) / (dark + 0.05) >= 3.0, "{v}");
        assert!(y > last, "{v} is brighter than what's less");
        last = y;
    }
}

#[test]
fn an_amount_has_its_place_on_a_scale() {
    let scale = ColorScale::new([20.0, 90.0]);
    assert_eq!(
        [0.0, 20.0, 55.0, 90.0, 400.0].map(|v| scale.share(v)),
        [0.0, 0.0, 0.5, 1.0, 1.0]
    );
    // A drop can be what's hot.
    assert_eq!(ColorScale::new([0.0, -10.0]).share(-5.0), 0.5);
    // One with no width has two colors, and what isn't a number is gray on any.
    let flat = ColorScale::over(&[3.0, 3.0]);
    assert_eq!((flat.share(3.0), flat.share(3.1)), (0.0, 1.0));
    assert_eq!([&scale, &flat].map(|s| s.color(f32::NAN)), [NO_DATA; 2]);
    let over = ColorScale::over(&[4.0, f32::NAN, -2.0, 9.0]);
    assert_eq!((over.from, over.to), (-2.0, 9.0));
    assert_eq!(ColorScale::over(&[]).color(0.0), Color::BLACK);
}

#[test]
fn an_app_can_have_its_own_ramp() {
    let (a, b) = (Color::from_hex(0x102040), Color::from_hex(0xd0e0ff));
    let own = Ramp::new([a, b]);
    assert_eq!([own.at(0.0), own.at(1.0)], [a, b]);
    assert_eq!(own.reversed().at(0.0), b);
    assert_eq!(own.css("to top"), "linear-gradient(to top, #102040 0%, #d0e0ff 100%)");
    assert_eq!(
        Ramp::new([a]).css("to right"),
        "linear-gradient(to right, #102040 0%, #102040 100%)"
    );
    assert_eq!(Ramp::new([a]).at(0.7), a);
    assert_eq!(Ramp::new([]), Ramp::BLACKBODY);
    let part = Ramp::BLACKBODY.part(0.5, 1.0);
    assert_eq!([part.at(0.0), part.at(1.0)], [Ramp::BLACKBODY.at(0.5), Color::WHITE]);
}

#[test]
fn ticks_are_round() {
    assert_eq!(ticks([0.0, 1.0], 5), [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!(ticks([20.0, 90.0], 5), [20.0, 40.0, 60.0, 80.0]);
    assert_eq!(ticks([-3.0, 3.0], 3), [-2.0, 0.0, 2.0]);
    assert_eq!(ticks([1030.0, 990.0], 4), [990.0, 1000.0, 1010.0, 1020.0, 1030.0]);
    assert_eq!(ticks([0.0, 0.0], 4), [0.0; 0]);
    assert_eq!(ticks([0.0, f32::INFINITY], 4), [0.0; 0]);
}

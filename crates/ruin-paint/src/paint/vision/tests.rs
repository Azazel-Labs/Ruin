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

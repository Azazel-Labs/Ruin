use super::*;

#[cfg(all(windows, feature = "screen"))]
#[test]
fn no_monitor_is_reported_for_a_null_window_handle() {
    assert!(crate::screen::of_native_window(std::ptr::null_mut()).is_none());
}

fn edid(dtd_mm: (u16, u16), cm: (u8, u8)) -> Vec<u8> {
    let mut e = vec![0u8; 128];
    e[..8].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
    (e[21], e[22]) = cm;
    (e[54], e[55]) = (0x02, 0x3a);
    e[66] = dtd_mm.0 as u8;
    e[67] = dtd_mm.1 as u8;
    e[68] = (((dtd_mm.0 >> 8) as u8) << 4) | (dtd_mm.1 >> 8) as u8;
    e
}

#[test]
fn an_edid_says_its_size() {
    assert_eq!(edid_size_mm(&edid((597, 336), (60, 34))), Some((597.0, 336.0)));
    // An aspect ratio where the millimeters go: the centimeters then.
    assert_eq!(edid_size_mm(&edid((16, 9), (60, 34))), Some((600.0, 340.0)));
    // A projector's: no size at all.
    assert_eq!(edid_size_mm(&edid((0, 0), (0, 0))), None);
    assert_eq!(edid_size_mm(&[0u8; 128]), None);
    assert_eq!(edid_size_mm(&edid((597, 336), (60, 34))[..100]), None);
}

#[test]
fn a_size_and_its_pixels_make_a_density() {
    // A 27-inch 4K monitor at 150%: 163 device pixels an inch, 109 CSS pixels.
    let d = ScreenDensity::of_size((3840, 2160), (597.0, 336.0), 1.5).unwrap();
    assert_eq!(d.source, DensitySource::Measured);
    assert!((d.css_px_per_inch - 108.9).abs() < 0.5, "{d:?}");
    // Turned on its side, the same.
    let turned = ScreenDensity::of_size((2160, 3840), (597.0, 336.0), 1.5).unwrap();
    assert!((turned.css_px_per_inch - d.css_px_per_inch).abs() < 0.01);
    // A shape that isn't the pixels', or nothing at all, is a wrong report.
    assert_eq!(ScreenDensity::of_size((3840, 2160), (597.0, 597.0), 1.0), None);
    assert_eq!(ScreenDensity::of_size((3840, 2160), (0.0, 0.0), 1.0), None);
    assert_eq!(ScreenDensity::of_size((3840, 2160), (5.0, 2.8), 1.0), None);
    assert_eq!(ScreenDensity::guessed(f32::NAN), ScreenDensity::UNKNOWN);
}

#[test]
fn input_distances_are_lengths_on_the_glass() {
    let mut doc = Document::new();
    assert_eq!(doc.screen_density(), ScreenDensity::UNKNOWN);
    assert_eq!(doc.inches(1.0), 96.0);
    assert_eq!(doc.density.drag_px, 4.0);
    // A phone's: 150 CSS pixels an inch, so a drag goes further in pixels.
    doc.set_screen_density(ScreenDensity::measured(450.0, 3.0).unwrap());
    assert_eq!(doc.density.drag_px, 6.25);
    assert_eq!(doc.density.slop_px, 12.5);
    doc.set_input_distances(InputDistances {
        drag: 0.15,
        ..InputDistances::default()
    });
    assert!((doc.density.drag_px - 22.5).abs() < 1e-4);
    assert_eq!(doc.inches(0.15), doc.density.drag_px);
}

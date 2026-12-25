//! Each kind of screen's pixels, as the inspector shows them.
use ruin_small_bake::Format;
use ruin_small_inspect::wire::{Screen, pixels};

fn shown(format: Format, bytes: &[u8], inverted: bool) -> Option<Vec<[u8; 3]>> {
    let screen = Screen {
        bytes: bytes.to_vec(),
        inverted,
    };
    let rgba = pixels(&screen, 2, 1, format)?;
    Some(rgba.chunks(4).map(|p| [p[0], p[1], p[2]]).collect())
}

#[test]
fn each_format_has_its_colors() {
    let (white, black, red, blue) = ([255; 3], [0; 3], [255, 0, 0], [0, 0, 255]);
    // A row is as long as the device has it: here, two bytes of dots.
    for format in [Format::Dots, Format::Paper] {
        assert_eq!(shown(format, &[0b1000_0000, 0], false), Some(vec![white, black]));
        assert_eq!(shown(format, &[0b1000_0000, 0], true), Some(vec![black, white]));
    }
    assert_eq!(shown(Format::Bgr555, &[0x1f, 0, 0, 0x7c], false), Some(vec![red, blue]));
    assert_eq!(shown(Format::Rgb565, &[0, 0xf8, 0x1f, 0], false), Some(vec![red, blue]));
    assert_eq!(shown(Format::Argb2222, &[0xf0, 0xc3], false), Some(vec![red, blue]));
    // Another format's screen has too few bytes.
    assert_eq!(shown(Format::Rgb565, &[0, 0], false), None);
}

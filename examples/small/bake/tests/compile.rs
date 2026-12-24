use ruin_small_bake::{Format, compile, picture};

const PAGE: &str = "<style>body { margin: 0; display: flex; background: #fff; font: 600 16px/20px Inter }</style>
<body><div id='room-1' data-also='0123'>Hall</div></body>";

#[test]
fn a_page_needs_nothing_that_scrolls_or_takes_the_focus() {
    let made = compile(PAGE, 200, 100, Format::Rgb565);
    assert!(made.contains("pub const LIST: usize = ruin_small::NONE as usize;"));
    assert!(made.contains("pub static ROWS: [u8; 0]"));
    assert!(made.contains("pub const ROOM_1: usize = 1;"));
    // Only the letters it may show.
    assert!(made.contains("letters: &['0', '1', '2', '3', 'H', 'a', 'l']"), "{made}");
}

#[test]
fn every_kind_of_color_compiles() {
    for format in [Format::Dots, Format::Bgr555, Format::Rgb565, Format::Argb2222] {
        assert!(compile(PAGE, 200, 100, format).contains("impl Compiled for Ui"));
    }
}

#[test]
fn a_picture_shows_changes() {
    let (before, after) = (
        picture(PAGE, 200, 100, &[]),
        picture(PAGE, 200, 100, &[("room-1", "10")]),
    );
    assert_eq!(before.len(), b"P6 200 100 255\n".len() + 200 * 100 * 3);
    assert!(before != after);
}

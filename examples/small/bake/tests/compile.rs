use ruin_small_bake::{Format, compile, picture, sheet};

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
    for format in [
        Format::Dots,
        Format::Bgr555,
        Format::Rgb565,
        Format::Argb2222,
        Format::Paper,
    ] {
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

/// With a picture that's black on its left half, and one that's black all over.
const PICTURES: &str = "<style>body { margin: 0; background: #808080 } img { display: block; width: 16px; height: 2px }
@media (monochrome) and (update: slow) { body { background: #fff } }</style>
<body><img id='sky' src='tests/half.svg' data-also='tests/full.svg tests/half.svg'></body>";

#[test]
fn electronic_paper_has_pictures_and_its_own_styles() {
    let made = compile(PICTURES, 32, 8, Format::Paper);
    assert!(made.contains("width: 16, height: 2, bits: &[0, 255, 0, 255]"), "{made}");
    assert!(made.contains("width: 16, height: 2, bits: &[0, 0, 0, 0]"));
    assert!(made.contains("pub const HALF_16: u8 = 0;") && made.contains("pub const FULL_16: u8 = 1;"));
    assert!(made.contains("picture: 0"));
    // Another screen has neither.
    let other = compile(PICTURES, 32, 8, Format::Rgb565);
    assert!(!other.contains("PICTURES") && !other.contains("picture: 0"));

    let rows = |s: ruin::epaper::Sheet| s.bytes().to_vec();
    let white = [255; 24];
    assert_eq!(
        rows(sheet(PICTURES, 32, 8, &[]))[..8],
        [0, 255, 255, 255, 0, 255, 255, 255]
    );
    assert_eq!(rows(sheet(PICTURES, 32, 8, &[]))[8..], white);
    let full = rows(sheet(PICTURES, 32, 8, &[("sky", "tests/full.svg")]));
    assert_eq!(full[..8], [0, 0, 255, 255, 0, 0, 255, 255]);
}

#[test]
fn letters_are_kerned_unless_the_page_says_not_to() {
    let page = |css: &str| {
        format!(
            "<style>body {{ font: 12px/16px Inter; font-feature-settings: 'calt' 0; {css} }}</style><body>AVA</body>"
        )
    };
    // In sixteenths of a pixel: how far each letter moves the pen, and how much further before each other.
    let made = |css: &str, format| {
        let made = compile(&page(css), 200, 100, format);
        let table = |name: &str| -> Vec<i32> {
            let from = made.split(name).nth(1).expect(name);
            let numbers = from.split(']').next().unwrap().split(", ");
            numbers.map(|n| n.parse().unwrap()).collect()
        };
        (table("advances: &["), table("kerns: &["), made.contains("fine: 2"))
    };
    // AA, AV, VA and VV.
    let (_, kerns, fine) = made("", Format::Bgr555);
    assert!(fine && kerns[1] < -4 && kerns[2] < -4, "{kerns:?}");
    assert_eq!(made("font-kerning: none", Format::Bgr555).1, [0; 4]);
    // A screen with few colors has its letters on whole pixels, and a whole number of them apart.
    let (advances, kerns, fine) = made("", Format::Dots);
    let steps: Vec<i32> = (0..4).map(|i| advances[i / 2] + kerns[i]).collect();
    assert!(
        !fine && steps.iter().all(|s| s % 16 == 0) && steps[1] < steps[0],
        "{steps:?}"
    );
}

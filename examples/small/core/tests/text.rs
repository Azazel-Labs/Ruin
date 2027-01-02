//! Where letters go, and where lines break, with a made-up font: `a`, `v` and a space.
use ruin_small::{AlignContent, AlignItems, Compiled, Face, Node, PARTS, St, lines};

/// Letters are 5.5 pixels and spaces 3, but an `a` and a `v` are 1 pixel closer.
const FINE: Face = Face {
    ascent: 8,
    descent: 2,
    letters: &[' ', 'a', 'v'],
    advances: &[48, 88, 88],
    kerns: &[0, 0, 0, 0, 0, -16, 0, -16, 0],
    fine: 2,
    starts: &[0, 1, 2, 3, 10, 11, 12, 13, 20, 21, 22, 23],
};

struct Ui;
impl Compiled for Ui {
    type Color = u8;
    const WIDTH: i32 = 100;
    const HEIGHT: i32 = 100;
    const LIST: usize = ruin_small::NONE as usize;
    const NODES: &'static [Node] = &[];
    const STYLES: &'static [St<u8>] = &[];
    const TEXTS: &'static [&'static str] = &[];
    const FACES: &'static [Face] = &[FINE];
    const GLYPHS: &'static [u8] = &[];
    const CORNERS: &'static [&'static [u8]] = &[];
    const CLEAR: u8 = 0;
}

const TEXT: St<u8> = St {
    row: true,
    border_box: false,
    scrolls: false,
    items: AlignItems::NORMAL,
    justify: AlignContent::NORMAL,
    grow: 0.0,
    shrink: 1.0,
    size: [ruin_small::AUTO; 2],
    pad: [0; 4],
    margin: [0; 4],
    gap: [0; 2],
    border: [0; 4],
    radius: 0,
    face: 0,
    line: 10,
    bg: 0,
    border_color: 0,
    color: 0,
};

fn place(face: &Face, text: &str) -> Vec<(usize, i32)> {
    face.place(text.chars().filter_map(|c| face.index(c))).collect()
}

fn broken(text: &str, most: i32) -> Vec<(String, i32)> {
    let mut all = Vec::new();
    lines::<Ui>(text, &TEXT, most, |line, width| all.push((line.to_string(), width)));
    all
}

#[test]
fn letters_are_kerned_and_drawn_at_the_nearest_quarter() {
    // At 0, 5.5 and 11 pixels.
    assert_eq!(place(&FINE, "aaa"), [(10, 0), (12, 5), (10, 11)]);
    // At 0, 4.5 and 9.
    assert_eq!(place(&FINE, "ava"), [(10, 0), (22, 4), (10, 9)]);
}

#[test]
fn letters_with_one_picture_go_on_whole_pixels() {
    let face = Face {
        fine: 0,
        starts: &[0, 1, 2],
        ..FINE
    };
    // What's left over isn't lost: the third is at 11 pixels, not 12.
    assert_eq!(place(&face, "aaa"), [(1, 0), (1, 6), (1, 11)]);
}

#[test]
fn lines_are_as_wide_as_their_letters() {
    assert_eq!(PARTS, 16);
    // 5.5 + 5.5 + 3 + 5.5, and the part of a pixel is rounded up.
    assert_eq!(broken("aa a", 100), [("aa a".to_string(), 20)]);
    assert_eq!(broken("ava", 100), [("ava".to_string(), 15)]);
}

#[test]
fn a_line_breaks_where_the_next_word_doesnt_fit() {
    let two = |a: &str, b: &str| [(a.to_string(), 10), (b.to_string(), 10)];
    // Each line's width is what it would be alone.
    assert_eq!(broken("av va", 22), two("av", "va"));
    // Both take 4.5 + 5.5 + 3 + 4.5 + 5.5 = 23.
    assert_eq!(broken("av va", 23), [("av va".to_string(), 23)]);
    // A word that's too long stays whole.
    assert_eq!(broken("av va", 3), two("av", "va"));
}

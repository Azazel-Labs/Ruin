
use super::*;
use crate::style::HighlightStyle;

/// Over each byte the color is the topmost highlight's that sets one.
#[test]
fn the_topmost_color_shows() {
    let (red, blue) = (Color::from_hex(0xff0000), Color::from_hex(0x0000ff));
    let mark = |range, ink| Highlight {
        text: 0,
        range,
        style: HighlightStyle {
            ink,
            ..HighlightStyle::default()
        },
    };
    let lit = [
        mark(2..8, Some(red)),
        mark(4..6, Some(blue)),
        mark(0..9, None),
        mark(8..9, Some(blue)),
    ];
    let inks = Inks::new(&lit);
    let at: Vec<_> = (0..10).map(|c| inks.at(c)).collect();
    let (r, b) = (Some(red), Some(blue));
    assert_eq!(at, [None, None, r, r, b, b, r, r, b, None]);
    assert!(Inks::new(&lit[2..3]).is_empty());
}

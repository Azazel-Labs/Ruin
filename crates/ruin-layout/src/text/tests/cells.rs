//! The font of a character grid.

use super::*;
use crate::style::cells::FAMILY;

/// `text` laid out in the grid's font at `weight`: each character, its column and how it's drawn.
fn columns(e: &mut TextEngine, text: &str, weight: u16, italic: bool) -> Vec<(char, f32, bool, bool)> {
    let font = e
        .choose(&[FAMILY.into(), "sans-serif".into()], weight, FontStyle::when(italic))
        .font;
    let runs = [TextRun {
        font,
        ..run(e, text, 16.0).remove(0)
    }];
    let p = e.layout(text, &runs, &unwrapped());
    assert_eq!(p.height, 16.0, "{text}");
    p.glyphs
        .iter()
        .map(|g| {
            let c = e.cell_char(g.font, g.glyph).expect("the grid's own glyph");
            (c.char, g.x / 8.0, c.bold, c.italic)
        })
        .collect()
}

#[test]
fn a_character_is_a_cell() {
    let mut e = TextEngine::new();
    e.add_cells();
    e.add_cells();
    let plain: Vec<_> = "Hi │é"
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as f32, false, false))
        .collect();
    assert_eq!(columns(&mut e, "Hi │é", 400, false), plain);
    assert_eq!(columns(&mut e, "b", 600, true), [('b', 0.0, true, true)]);
}

#[test]
fn ideographs_and_emoji_are_two_cells_and_marks_none() {
    let mut e = TextEngine::new();
    e.add_cells();
    let at = |e: &mut TextEngine, t: &str| -> Vec<(char, f32)> {
        columns(e, t, 400, false).into_iter().map(|c| (c.0, c.1)).collect()
    };
    assert_eq!(at(&mut e, "漢x𠀋y"), [('漢', 0.0), ('x', 2.0), ('𠀋', 3.0), ('y', 5.0)]);
    assert_eq!(at(&mut e, "🎉!"), [('🎉', 0.0), ('!', 2.0)]);
    // q with a dot under it has no character of its own.
    let marked = at(&mut e, "q\u{323}x");
    assert_eq!((marked[0], marked[2]), (('q', 0.0), ('x', 1.0)));
    assert_eq!(marked[1].0, '\u{323}');
}

#[test]
fn widths() {
    for (c, n) in [
        ('a', 1),
        ('é', 1),
        ('\u{301}', 0),
        ('漢', 2),
        ('ｱ', 1),
        ('Ａ', 2),
        ('🎉', 2),
        ('\u{200d}', 0),
        ('│', 1),
    ] {
        assert_eq!(cells_of(c), n, "{c:?}");
    }
}

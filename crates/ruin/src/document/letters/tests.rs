
use super::*;
use crate::style::computed::FontStyle;

/// Letters 10 pixels wide, drawn in the order `drawn` (each its bytes) has them.
fn line(text: &str, order: &[&str], rtl: bool) -> Vec<Letter> {
    let font = crate::text::TextEngine::new().choose(&[], 400, FontStyle::Normal).font;
    let glyphs = order.iter().enumerate().map(|(i, s)| crate::text::Glyph {
        font,
        glyph: 1,
        x: 10.0 * i as f32,
        y: 0.0,
        advance: 10.0,
        size: 10.0,
        style: 0,
        cluster: text.find(s).unwrap() as u32,
    });
    let p = Paragraph {
        glyphs: glyphs.collect(),
        ..Paragraph::default()
    };
    let l = Line {
        range: 0..text.len(),
        glyphs: 0..order.len(),
        x: 0.0,
        width: 10.0 * order.len() as f32,
        top: 0.0,
        baseline: 8.0,
        height: 10.0,
        inset: [0.0; 2],
        rtl,
    };
    letters(&p, &l, text)
}

#[test]
fn urdu_is_read_from_the_right() {
    let s = "اردو";
    let l = line(s, &["و", "د", "ر", "ا"], true);
    let carets: Vec<_> = (0..=4).map(|i| caret(&l, 2 * i, s.len()).unwrap()).collect();
    assert_eq!(carets, [40.0, 30.0, 20.0, 10.0, 0.0]);
    assert_eq!(nearest(&l, 100.0), Some(0));
    assert_eq!(
        nearest(&l, 31.0),
        Some(2),
        "the left half of the first letter is nearer the second"
    );
    assert_eq!(nearest(&l, 38.0), Some(0));
    assert_eq!(nearest(&l, -5.0), Some(8));
    assert_eq!(pieces(&l, 2..6), [[10.0, 30.0]]);
}

#[test]
fn a_selection_across_both_directions_is_in_pieces() {
    // Drawn "ab" then Hebrew from the right, as text from left to right has it.
    let s = "ab אבג";
    let l = line(s, &["a", "b", " ", "ג", "ב", "א"], false);
    assert_eq!(
        pieces(&l, 1..5),
        [[10.0, 30.0], [50.0, 60.0]],
        "b, the space and alef, the last drawn"
    );
    assert_eq!(caret(&l, 3, s.len()), Some(60.0), "before alef is its right side");
    assert_eq!(caret(&l, 2, s.len()), Some(20.0));
    assert_eq!(caret(&l, s.len(), s.len()), Some(30.0), "after gimel is its left side");
    // A number in Urdu is read from the left.
    let s = "ا 12 ب";
    let l = line(s, &["ب", " 1", "1", "2", " ب", "ا"], true);
    assert!(
        l.iter()
            .filter(|l| l.range.start == 3 || l.range.start == 4)
            .all(|l| !l.rtl)
    );
}

#[test]
fn letters_drawn_as_one_glyph_share_it() {
    let l = line("office\n", &["o", "ffi", "c", "e"], false);
    assert_eq!(caret(&l, 2, 6), Some(10.0 + 10.0 / 3.0));
    assert_eq!(l.last().unwrap().right, 40.0, "the line break has no share of the e");
    let l = line("لا", &["لا"], true);
    assert_eq!([0, 2, 4].map(|at| caret(&l, at, 4).unwrap()), [10.0, 5.0, 0.0]);
    // A syllable of Hindi is one character, however many letters it's written with.
    let l = line("न्दी", &["न्दी"], false);
    assert_eq!(l.len(), 1);
}

#[test]
fn touching_pieces_are_one() {
    assert_eq!(
        joined(vec![[30.0, 40.0], [0.0, 10.0], [10.0, 20.0], [5.0, 5.0]]),
        [[0.0, 20.0], [30.0, 40.0]]
    );
}

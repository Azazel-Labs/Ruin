use super::*;
use crate::style::computed::FontStyle;

fn engine() -> (TextEngine, FontId) {
    let mut e = TextEngine::new();
    let font = e.choose(&[MATH_FAMILY.into()], 400, FontStyle::Normal).font;
    (e, font)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_built_in_font_says_how_math_is_set() {
    let (mut e, font) = engine();
    let k = e.font_math(font).constants.clone();
    assert!(close(k.axis_height, 0.258), "{}", k.axis_height);
    assert!(close(k.fraction_rule_thickness, 0.068), "{}", k.fraction_rule_thickness);
    assert!(close(k.display_operator_min_height, 1.8));
    assert_eq!(k.radical_vertical_gap, [0.085, 0.17]);
    assert!(close(k.radical_kern_after_degree, -0.335));
    assert!(close(k.radical_degree_bottom_raise, 0.55));
}

#[test]
fn a_page_with_no_math_never_has_the_font() {
    let mut e = TextEngine::new();
    let count = e.faces.len();
    let inter = e.choose(&["Inter".into()], 400, FontStyle::Normal).font;
    assert_eq!(e.faces.len(), count);
    let math = e.choose(&[MATH_FAMILY.into()], 400, FontStyle::Normal).font;
    assert_eq!(e.faces.len(), count + 1);
    assert_ne!(inter, math);
    e.add_math_face();
    assert_eq!(e.faces.len(), count + 1, "once");
}

#[test]
fn a_slanted_letter_leans_and_a_round_one_takes_accents() {
    let (mut e, font) = engine();
    // Mathematical italic small f.
    let f = e.glyph_of(font, '\u{1d453}').unwrap();
    let g = e.glyph_math(font, f);
    assert!(g.italic > 0.0, "{g:?}");
    assert!(g.accent.is_some_and(|a| a > 0.0), "{g:?}");
    let plus = e.glyph_of(font, '+').unwrap();
    assert_eq!(e.glyph_math(font, plus).italic, 0.0);
}

#[test]
fn a_bracket_grows_through_variants_to_parts_put_together() {
    let (mut e, font) = engine();
    let paren = e.glyph_of(font, '(').unwrap();
    let mut last = 0.0;
    for target in [10.0, 40.0, 80.0, 200.0, 1000.0] {
        let s = e.stretch_glyph(font, paren, 20.0, target, true).unwrap();
        let tall = s.ascent + s.descent;
        assert!(tall >= target - 1.0, "{tall} for {target}");
        assert!(tall >= last, "{tall} after {last}");
        last = tall;
        // It's no taller than the next size up.
        assert!(tall < target.max(20.0) * 1.7, "{tall} for {target}");
    }
    let whole = e.stretch_glyph(font, paren, 20.0, 1000.0, true).unwrap();
    assert!(whole.pieces.len() > 3, "{:?}", whole.pieces);
    // Its parts go up without a gap.
    let ups: Vec<f32> = whole.pieces.iter().map(|p| p.2).collect();
    assert!(ups.windows(2).all(|w| w[0] < w[1]), "{ups:?}");
}

#[test]
fn an_arrow_grows_across() {
    let (mut e, font) = engine();
    let arrow = e.glyph_of(font, '\u{2192}').unwrap();
    let s = e.stretch_glyph(font, arrow, 20.0, 300.0, false).unwrap();
    // As near as its parts, which overlap by so much and no more, can be joined.
    assert!(s.width >= 299.0 && s.width < 320.0, "{}", s.width);
    let letter = e.glyph_of(font, 'x').unwrap();
    assert!(e.stretch_glyph(font, letter, 20.0, 300.0, false).is_none());
}

#[test]
fn a_font_with_no_math_table_gets_measures_from_its_others() {
    let mut e = TextEngine::new();
    let font = e.choose(&["Inter".into()], 400, FontStyle::Normal).font;
    let k = e.font_math(font).constants.clone();
    assert!(k.axis_height > 0.2 && k.axis_height < 0.35, "{}", k.axis_height);
    assert!(k.fraction_rule_thickness > 0.0);
    assert!(k.superscript_shift_up > 0.0 && k.subscript_shift_down > 0.0);
    let paren = e.glyph_of(font, '(').unwrap();
    assert!(e.stretch_glyph(font, paren, 20.0, 100.0, true).is_none());
    assert_eq!(e.glyph_math(font, paren), GlyphMath::default());
}

#[test]
fn a_stretched_glyph_is_a_line_as_tall_as_its_ink() {
    let (mut e, font) = engine();
    let paren = e.glyph_of(font, '(').unwrap();
    let s = e.stretch_glyph(font, paren, 20.0, 60.0, true).unwrap();
    let p = s.paragraph(font, 20.0, 3, 1, 4.0);
    assert!(close(p.height, s.ascent + s.descent));
    assert_eq!(p.content_width, s.width);
    // Moved down by 4, less of it is over the baseline.
    assert!(close(p.lines[0].baseline, s.ascent - 4.0));
    assert_eq!(p.lines[0].range, 0..1);
    assert!(p.glyphs.iter().all(|g| g.style == 3 && g.size == 20.0));
}

#[test]
fn a_cut_off_table_is_no_table() {
    let (e, font) = engine();
    let (face, _) = e.instance_of[font.0 as usize];
    let whole = e.faces[face].data.clone();
    let math = table_at(&whole, 0, b"MATH").unwrap();
    // At every length, reading says nothing rather than panicking.
    for cut in (math..math + 400).step_by(7).chain([0, 3, 11, 40]) {
        let data = Arc::new(whole[..cut].to_vec()).into();
        if let Some(t) = MathTable::read(&data, 0, 1000.0) {
            _ = t.constants();
            for glyph in 0..50 {
                _ = t.glyph(glyph);
                if let Some(at) = t.construction(glyph, true) {
                    _ = t.assembly(at);
                }
            }
        }
    }
}

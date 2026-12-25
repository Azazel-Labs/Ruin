use super::super::tests::{run, unwrapped};
use super::*;

const FONT: &[u8] = include_bytes!("../../../../ruin/fonts/vertical/Vertical.ttf");

/// `text` at 100 pixels per em in the test font (see its README), its characters standing as `standing` says.
fn set(e: &mut TextEngine, text: &str, standing: Standing) -> (Vec<TextRun>, Paragraph) {
    e.add_face("vertical", FONT.to_vec(), FaceInfo::default()).unwrap();
    let mut runs = run(e, text, 100.0);
    runs[0].font = e.choose(&[Arc::from("vertical")], 400, false).font;
    runs[0].spacing.standing = standing;
    let p = e.layout(text, &runs, &unwrapped());
    (runs, p)
}

fn advances(p: &Paragraph) -> Vec<f32> {
    p.glyphs.iter().map(|g| (g.advance * 10.0).round() / 10.0).collect()
}

#[test]
fn orientations_are_unicodes() {
    use Orientation::*;
    for (c, o) in [
        ('A', R),
        ('1', R),
        ('…', R),
        ('©', U),
        ('★', U),
        ('①', U),
        ('剣', U),
        ('あ', U),
        ('한', U),
        ('😀', U),
        ('ょ', Tu),
        ('、', Tu),
        ('！', Tu),
        ('ー', Tr),
        ('「', Tr),
        ('〜', Tr),
        ('：', Tr),
        ('ｱ', R),
        ('\u{10ffff}', R),
    ] {
        assert_eq!(orientation(c), o, "{c}");
    }
    let ranges = orientations::ORIENTATIONS;
    assert!(ranges.windows(2).all(|w| w[0].0 <= w[0].1 && w[0].1 < w[1].0));
}

/// Upright letters take their height down the line, each alike: not their widths, nor the kerning between them.
#[test]
fn upright_letters_take_their_height() {
    let mut e = TextEngine::new();
    let (_, along) = set(&mut e, "AVI", Standing::Along);
    assert_eq!(advances(&along), [50.0, 70.0, 30.0], "kerned across the page");
    let (_, p) = set(&mut e, "AVI", Standing::Upright);
    assert_eq!(advances(&p), [100.0; 3]);
    assert_eq!(p.content_width, 300.0);
    // The built-in font has no vertical metrics: its ascent and descent.
    let mut runs = run(&mut e, "WI", 100.0);
    runs[0].spacing.standing = Standing::Upright;
    let p = e.layout("WI", &runs, &unwrapped());
    let (ascent, descent, _) = e.metrics(runs[0].font);
    for g in &p.glyphs {
        assert!((g.advance - 100.0 * (ascent + descent)).abs() < 0.01);
    }
}

/// Characters get the font's forms for vertical lines, and their heights; letters keep to the line.
#[test]
fn mixed_text_takes_vertical_forms() {
    let mut e = TextEngine::new();
    let text = "「あょー（AV。";
    let (runs, p) = set(&mut e, text, Standing::Mixed);
    assert_eq!(advances(&p), [50.0, 100.0, 100.0, 100.0, 100.0, 50.0, 70.0, 100.0]);
    let font = runs[0].font;
    for (g, (_, c)) in p.glyphs.iter().zip(text.char_indices()) {
        let formed = matches!(c, '「' | 'ょ' | 'ー' | '。');
        let plain = e.fonts[font.0 as usize].glyph(c).unwrap();
        assert_eq!(g.glyph != plain, formed, "{c}");
        // A bracket the font has no vertical form of turns with the line, as the letters do.
        assert_eq!(
            e.stands(font, c, Standing::Mixed),
            !matches!(c, '（' | 'A' | 'V'),
            "{c}"
        );
    }
}

/// Lines break by the room characters take down them.
#[test]
fn lines_break_by_height() {
    let mut e = TextEngine::new();
    let (runs, _) = set(&mut e, "II II", Standing::Upright);
    let params = ParagraphParams {
        width: Some(250.0),
        wrap: true,
        ..unwrapped()
    };
    assert_eq!(e.layout("II II", &runs, &params).lines.len(), 2);
    let (runs, _) = set(&mut e, "II II", Standing::Along);
    assert_eq!(e.layout("II II", &runs, &params).lines.len(), 1);
}

/// Combined characters take one em, whatever they add up to, in the font's forms for as many.
#[test]
fn combined_text_takes_one_em() {
    let mut e = TextEngine::new();
    for text in ["1", "12", "121", "1212", "12121"] {
        let (runs, p) = set(&mut e, text, Standing::Combined);
        assert!((p.content_width - 100.0).abs() < 0.01, "{text}: {}", p.content_width);
        let half = p.glyphs[0].glyph != e.fonts[runs[0].font.0 as usize].glyph('1').unwrap();
        assert_eq!(half, text.len() == 2, "{text}");
    }
}

/// A soft hyphen takes no room until its line breaks there: then its hyphen takes a character's, down the line.
#[test]
fn a_soft_hyphen_takes_its_height_where_it_breaks() {
    let mut e = TextEngine::new();
    let mut runs = run(&mut e, "II\u{ad}II", 100.0);
    runs[0].spacing.standing = Standing::Upright;
    runs[0].spacing.hyphen = Some('\u{2010}');
    let (ascent, descent, _) = e.metrics(runs[0].font);
    let em = 100.0 * (ascent + descent);
    let whole = e.layout("II\u{ad}II", &runs, &unwrapped());
    assert!((whole.content_width - 4.0 * em).abs() < 0.1, "{}", whole.content_width);
    let params = ParagraphParams {
        width: Some(3.5 * em),
        wrap: true,
        ..unwrapped()
    };
    let broken = e.layout("II\u{ad}II", &runs, &params);
    let widths: Vec<f32> = broken.lines.iter().map(|l| (l.width / em).round()).collect();
    assert_eq!(widths, [3.0, 2.0]);
}

/// A font's `VORG` table says where each glyph's baseline is, or where the rest's are.
#[test]
fn origins_are_read() {
    let mut data: Vec<u8> = Vec::new();
    for v in [1i16, 0, 880, 2, 5, 700, 9, -20] {
        data.extend(v.to_be_bytes());
    }
    let t = VerticalTables {
        vmtx: 0,
        heights: 1,
        vorg: Some(0),
        unit: 1.0,
    };
    for (glyph, y) in [(4, 880.0), (5, 700.0), (6, 880.0), (9, -20.0), (10, 880.0)] {
        assert_eq!(t.origin(&data, glyph), Some(y), "{glyph}");
    }
    data.truncate(9);
    assert_eq!(t.origin(&data, 5), None, "cut short");
}

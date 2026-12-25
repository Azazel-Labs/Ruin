use super::*;

/// Each glyph of `text` in `caps`, with its size and where it's from.
fn drawn(e: &mut TextEngine, text: &str, caps: SmallCaps) -> Vec<(u32, f32, u32)> {
    let mut runs = run(e, text, 20.0);
    runs[0].spacing.caps = caps;
    let p = e.layout(text, &runs, &unwrapped());
    p.glyphs.iter().map(|g| (g.glyph, g.size, g.cluster)).collect()
}

/// The glyphs of `text`, some of its characters drawn small.
fn expected(e: &mut TextEngine, text: &str, small: &[usize]) -> Vec<(u32, f32, u32)> {
    let mut all = drawn(e, text, SmallCaps::None);
    for g in &mut all {
        if small.contains(&(g.2 as usize)) {
            g.1 = 20.0 * 0.7;
        }
    }
    all
}

/// Letters become smaller capitals and keep their places in the text, whatever they take there.
#[test]
fn small_capitals_are_made_of_capitals() {
    let e = &mut TextEngine::new();
    let want = expected(e, "A\u{c9}X 1", &[1, 3]);
    assert_eq!(drawn(e, "A\u{e9}x 1", SmallCaps::Small), want);
    assert_eq!(drawn(e, "A\u{e9}x 1", SmallCaps::Petite), want);
    let want = expected(e, "AX 1", &[0, 1, 2, 3]);
    assert_eq!(drawn(e, "Ax 1", SmallCaps::AllSmall), want);
    // Inter has unicase letters of its own, asked for by the run's features.
    let want = expected(e, "Ax 1", &[]);
    assert_eq!(drawn(e, "Ax 1", SmallCaps::Unicase), want);
    // One whose capital is two letters stays as it is, and a mark goes with its letter.
    let want = expected(e, "\u{df}", &[]);
    assert_eq!(drawn(e, "\u{df}", SmallCaps::Small), want);
    let marked = drawn(e, "q\u{301}", SmallCaps::Small);
    assert!(marked.iter().all(|g| g.1 == 14.0), "{marked:?}");
}

/// A font's own small capitals are used, for petite ones too.
#[test]
fn a_font_with_small_capitals_keeps_its_own() {
    let e = &mut TextEngine::new();
    let data = include_bytes!("../../../../ruin/fonts/features/Features.ttf").to_vec();
    let info = FaceInfo {
        weight: 400,
        italic: false,
        variable_weight: None,
    };
    assert!(e.add_face("features", data, info).is_some());
    let font = e.choose(&[Arc::from("features")], 400, false).font;
    assert!(e.has_feature(font, *b"smcp") && !e.has_feature(font, *b"nope"));
    let builtin = e.choose(&[Arc::from("sans-serif")], 400, false).font;
    assert!(!e.has_feature(builtin, *b"smcp"));
    let mut runs = run(e, "a", 20.0);
    runs[0].font = font;
    runs[0].spacing.caps = SmallCaps::Small;
    assert_eq!(e.layout("a", &runs, &unwrapped()).glyphs[0].size, 20.0);
}

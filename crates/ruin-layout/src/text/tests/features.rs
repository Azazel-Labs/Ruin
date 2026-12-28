use super::*;

#[test]
fn feature_sets_are_canonical_and_cache_keys_include_values() {
    let a = FontFeatures::new([(*b"zero", 1), (*b"kern", 1), (*b"kern", 0)]);
    let b = FontFeatures::new([(*b"kern", 0), (*b"zero", 1)]);
    assert_eq!(a, b);
    let mut e = TextEngine::new();
    let mut runs = run(&mut e, "AV", 40.0);
    let normal = e.layout("AV", &runs, &unwrapped());
    runs[0].features = FontFeatures::new([(*b"kern", 0)]);
    let unkerned = e.layout("AV", &runs, &unwrapped());
    assert!(unkerned.content_width > normal.content_width + 0.1);
    runs[0].features = FontFeatures::new([(*b"kern", 1)]);
    let kerned = e.layout("AV", &runs, &unwrapped());
    assert!((kerned.content_width - normal.content_width).abs() < 0.001);
    assert_eq!(e.layout("AV", &runs, &unwrapped()).id, kerned.id);
    runs[0].features = FontFeatures::default();
    assert_eq!(e.layout("AV", &runs, &unwrapped()).id, normal.id);
}

#[test]
fn features_apply_only_to_their_byte_ranges_and_do_not_leak() {
    let mut e = TextEngine::new();
    // UTF-8 before the feature boundary catches accidentally interpreting ranges as character indices.
    let text = "é00";
    let mut runs = run(&mut e, text, 24.0);
    let normal = e.layout(text, &runs, &unwrapped());
    let mut last = runs[0].clone();
    runs[0].range = 0..3;
    last.range = 3..4;
    last.features = FontFeatures::new([(*b"zero", 1)]);
    runs.push(last);
    let changed = e.layout(text, &runs, &unwrapped());
    let glyphs = |p: &Paragraph| p.glyphs.iter().map(|g| g.glyph).collect::<Vec<_>>();
    assert_eq!(&glyphs(&normal)[..2], &glyphs(&changed)[..2]);
    assert_ne!(normal.glyphs[2].glyph, changed.glyphs[2].glyph);
    let clean_runs = run(&mut e, text, 24.0);
    assert_eq!(
        glyphs(&normal),
        glyphs(&e.layout_uncached(text, &clean_runs, &unwrapped()).0)
    );
    // CSS allows punctuation in tags. Absent custom features simply leave the font's glyphs unchanged.
    runs[1].features = FontFeatures::new([(*b" ![]", 2)]);
    assert_eq!(glyphs(&normal), glyphs(&e.layout(text, &runs, &unwrapped())));
}

#[test]
fn inter_stylistic_set_changes_glyphs() {
    let mut e = TextEngine::new();
    let text = "0123456789";
    let mut runs = run(&mut e, text, 24.0);
    let normal = e.layout(text, &runs, &unwrapped());
    runs[0].features = FontFeatures::new([(*b"ss01", 1)]);
    let alternate = e.layout(text, &runs, &unwrapped());
    assert_ne!(
        normal.glyphs.iter().map(|g| g.glyph).collect::<Vec<_>>(),
        alternate.glyphs.iter().map(|g| g.glyph).collect::<Vec<_>>()
    );
}

#[test]
fn workers_apply_features_and_clear_them_between_paragraphs() {
    let mut e = TextEngine::new();
    let text = "AV 000";
    let mut runs = run(&mut e, text, 24.0);
    for features in [
        FontFeatures::new([(*b"kern", 0), (*b"zero", 1)]),
        FontFeatures::default(),
    ] {
        runs[0].features = features;
        let expected = e.layout(text, &runs, &unwrapped());
        let (fonts, workers) = e.workers(1);
        let mut actual = Paragraph::default();
        assert!(fonts.unwrapped_into(&mut workers[0], text, &runs[0], None, None, &mut actual));
        assert_eq!(actual.glyphs, expected.glyphs);
        assert_eq!(actual.content_width, expected.content_width);
    }
}

#[test]
fn features_after_a_line_break_are_where_their_run_is() {
    let mut e = TextEngine::new();
    let text = "ab 00\n00";
    let mut runs = run(&mut e, text, 24.0);
    let glyphs = |p: &Paragraph| p.glyphs.iter().map(|g| g.glyph).collect::<Vec<_>>();
    let plain = glyphs(&e.layout(text, &runs, &unwrapped()));
    let mut last = runs[0].clone();
    runs[0].range = 0..7;
    last.range = 7..8;
    last.features = FontFeatures::new([(*b"zero", 1)]);
    runs.push(last);
    let changed = glyphs(&e.layout(text, &runs, &unwrapped()));
    let n = plain.len() - 1;
    assert_eq!(changed[..n], plain[..n]);
    assert_ne!(changed[n], plain[n]);
}

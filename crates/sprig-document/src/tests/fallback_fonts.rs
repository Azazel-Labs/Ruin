//! Fonts a host adds for the scripts the built-in lacks draw them, from the next update on.

use super::*;

#[test]
fn a_fallback_font_draws_what_the_built_in_lacks() {
    let mut doc = Document::from_html(
        "fallback.html",
        "<p dir='rtl' style='font-weight: 700'>\u{0645}\u{0631}\u{062d}\u{0628}\u{0627} Sprig</p>",
    );
    let missing = |doc: &Document| {
        doc.current()
            .unwrap()
            .display_list
            .glyphs
            .iter()
            .filter(|g| g.glyph == 0)
            .count()
    };
    step(&mut doc, |_| {});
    assert!(missing(&doc) > 0, "Inter has no Arabic");
    let font = FallbackFont::new(include_bytes!("../../../sprig-text/fonts/NotoSansArabic.ttf").to_vec());
    step(&mut doc, |d| assert!(d.add_fallback_font(&font)));
    assert_eq!(missing(&doc), 0);
    assert!(!doc.add_fallback_font(&font), "added once");
}

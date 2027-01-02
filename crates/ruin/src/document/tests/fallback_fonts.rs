//! Fonts a host adds for the scripts the built-in lacks: they draw them from the next update on, and leave a set line
//! height alone.

use super::*;

#[test]
fn a_fallback_font_draws_what_the_built_in_lacks() {
    let mut doc = Document::from_html(
        "fallback.html",
        "<p dir='rtl' style='font-weight: 700'>\u{0645}\u{0631}\u{062d}\u{0628}\u{0627} Ruin</p>",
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
    let font = FallbackFont::new(include_bytes!("../../../fonts/NotoSansArabic.woff2").to_vec());
    step(&mut doc, |d| assert!(d.add_fallback_font(&font)));
    assert_eq!(missing(&doc), 0);
    assert!(!doc.add_fallback_font(&font), "added once");
}

/// Noto Sans Arabic is 2.112 times its size tall, and Inter 1.21.
#[test]
fn a_fallback_font_grows_only_lines_of_normal_height() {
    let mut doc = Document::from_html(
        "lines.html",
        "<style>p { font-size: 20px }</style>
         <p id='alone'>Hxg</p> <p id='mixed'>Hxg \u{0633}\u{0644}</p>",
    );
    let font = FallbackFont::new(include_bytes!("../../../fonts/NotoSansArabic.woff2").to_vec());
    assert!(doc.add_fallback_font(&font));
    let mut heights = |line_height: &str| {
        ["alone", "mixed"].map(|id| {
            let p = doc.element_by_id(id).unwrap();
            step(&mut doc, |d| {
                d.set_attr(p, "style", Some(&format!("line-height: {line_height}")));
            });
            doc.element_rect(p).unwrap().h
        })
    };
    for (line_height, expected) in [("1", 20.0), ("24px", 24.0), ("150%", 30.0), ("2", 40.0)] {
        assert_eq!(heights(line_height), [expected; 2], "{line_height}");
    }
    let [alone, mixed] = heights("normal");
    assert!((alone - 24.2).abs() < 0.1, "{alone}");
    assert!((mixed - 42.24).abs() < 0.1, "{mixed}");
}

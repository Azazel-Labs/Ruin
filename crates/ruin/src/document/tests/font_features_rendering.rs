use super::*;

#[path = "../../../fonts/features/cases.rs"]
mod fixture;

fn document(css: &str, text: &str, svg: bool) -> Document {
    let mut doc = Document::from_html("features.html", &fixture::html(css, text, svg));
    doc.load_fonts_with(|src| {
        assert_eq!(src, "features.ttf");
        Ok(fixture::FONT.to_vec())
    });
    doc
}

fn viewport() -> Viewport {
    Viewport {
        width: 200.0,
        height: 80.0,
        auto_height: false,
    }
}

fn glyphs(frame: &Frame) -> Vec<(u32, f32, f32)> {
    frame.display_list.glyphs.iter().map(|g| (g.glyph, g.x, g.y)).collect()
}

#[test]
fn font_features_select_known_glyphs_and_pixels_in_html_and_svg() {
    for &(css, text, expected) in fixture::CASES {
        for svg in [false, true] {
            let mut actual = document(css, text, svg);
            let mut oracle = document(fixture::ORACLE_CSS, expected, svg);
            let actual_frame = actual.frame(viewport());
            let oracle_frame = oracle.frame(viewport());
            assert!(actual.diagnostics().is_empty(), "{css}: {:?}", actual.diagnostics());
            assert!(oracle.diagnostics().is_empty(), "{:?}", oracle.diagnostics());
            assert!(!glyphs(&actual_frame).is_empty(), "{css}, svg={svg}");
            assert_eq!(glyphs(&actual_frame), glyphs(&oracle_frame), "{css}, svg={svg}");
            assert_eq!(
                actual.render(&actual_frame, 1.0).pixels,
                oracle.render(&oracle_frame, 1.0).pixels,
                "pixels: {css}, svg={svg}"
            );
        }
    }
}

#[test]
fn kerning_moves_glyphs_by_the_fonts_known_pair_adjustment() {
    for svg in [false, true] {
        let mut plain = document("font-kerning:none", "AV", svg);
        let unkerned = glyphs(&plain.frame(viewport()));
        assert_eq!(unkerned.len(), 2);
        for css in [
            "font-kerning:auto",
            "font-kerning:normal",
            "font-kerning:none;font-feature-settings:'kern' on",
        ] {
            let mut doc = document(css, "AV", svg);
            let kerned = glyphs(&doc.frame(viewport()));
            assert_eq!(kerned[0], unkerned[0]);
            assert_eq!(kerned[1].0, unkerned[1].0);
            assert_eq!(kerned[1].1, unkerned[1].1 - 8.0, "{css}, svg={svg}");
        }
        let mut overridden = document("font-kerning:normal;font-feature-settings:'kern' off", "AV", svg);
        assert_eq!(glyphs(&overridden.frame(viewport())), unkerned);
    }
}

#[test]
fn equal_advance_feature_changes_repaint_and_restore_original_pixels() {
    for svg in [false, true] {
        let mut doc = document("", "a0", svg);
        doc.update(viewport());
        let original = doc.current().unwrap().clone();
        let original_pixels = doc.render(&original, 1.0).pixels;
        let subject = doc.element_by_id("subject").unwrap();
        for (css, expected) in [
            ("font-variant:small-caps slashed-zero", "\u{e000}\u{e00f}"),
            ("font-feature-settings:'cv01' 2", "\u{e020}0"),
            ("font-feature-settings:'cv01' 1", "\u{e01f}0"),
            ("font:40px 'Ruin Features'", "a0"),
        ] {
            doc.set_attr(subject, "style", Some(css));
            let damage = doc.update(viewport());
            assert_ne!(damage, Damage::None, "{css}, svg={svg}");
            let live = doc.current().unwrap().clone();
            // All these substitutions have equal advances. A geometry-only test cannot catch them.
            let positions = |f: &Frame| glyphs(f).iter().map(|g| (g.1, g.2)).collect::<Vec<_>>();
            assert_eq!(positions(&live), positions(&original), "{css}, svg={svg}");
            let pixels = doc.render(&live, 1.0).pixels;
            let fresh = doc.frame(viewport());
            assert_eq!(pixels, doc.render(&fresh, 1.0).pixels, "fresh: {css}");
            let mut oracle = document(fixture::ORACLE_CSS, expected, svg);
            let frame = oracle.frame(viewport());
            assert_eq!(pixels, oracle.render(&frame, 1.0).pixels, "oracle: {css}");
            if expected == "a0" {
                assert_eq!(pixels, original_pixels);
            } else {
                assert_ne!(pixels, original_pixels, "must visibly change: {css}");
            }
        }
    }
}

#[test]
fn missing_caps_are_made_of_capitals_and_leave_the_text() {
    // Inter has no smcp/c2sc/pcap/c2pc: the letters are its capitals, smaller.
    for svg in [false, true] {
        let make = |css: &str| {
            let html = fixture::html(css, "aA", svg)
                .replace("@font-face{font-family:'Ruin Features';src:url(features.ttf)}", "")
                .replace("'Ruin Features'", "sans-serif");
            Document::from_html("missing-features.html", &html)
        };
        let mut normal = make("");
        let frame = normal.frame(viewport());
        let plain = glyphs(&frame);
        let mut inks = Vec::new();
        for caps in ["small-caps", "petite-caps", "all-small-caps", "all-petite-caps"] {
            let mut doc = make(&format!("font-variant-caps:{caps}"));
            let actual = doc.frame(viewport());
            assert!(doc.diagnostics().is_empty());
            let made = glyphs(&actual);
            // Both are the capital A, the first narrower than the `a` it's in place of.
            assert_eq!((made[0].0, made[1].0), (plain[1].0, plain[1].0), "{caps}, svg={svg}");
            assert!(made[1].1 < plain[1].1, "{caps}, svg={svg}");
            let image = doc.render(&actual, 1.0);
            inks.push(
                image
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|p| 255 - u64::from(p[1]))
                    .sum::<u64>(),
            );
        }
        // The second is as big as it was, or small too.
        assert!(
            inks[0] == inks[1] && inks[1] > inks[2] && inks[2] == inks[3],
            "svg={svg}: {inks:?}"
        );
    }
}

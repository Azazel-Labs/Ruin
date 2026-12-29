use super::*;

#[path = "../../../fonts/features/cases.rs"]
mod fixture;
use fixture::TextIn;

fn document(css: &str, text: &str, within: TextIn) -> Document {
    let mut doc = Document::from_html("features.html", &fixture::html(css, text, within));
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
        for within in [TextIn::Html, TextIn::Svg] {
            let mut actual = document(css, text, within);
            let mut oracle = document(fixture::ORACLE_CSS, expected, within);
            let actual_frame = actual.frame(viewport());
            let oracle_frame = oracle.frame(viewport());
            assert!(actual.diagnostics().is_empty(), "{css}: {:?}", actual.diagnostics());
            assert!(oracle.diagnostics().is_empty(), "{:?}", oracle.diagnostics());
            assert!(!glyphs(&actual_frame).is_empty(), "{css}, {within:?}");
            assert_eq!(glyphs(&actual_frame), glyphs(&oracle_frame), "{css}, {within:?}");
            assert_eq!(
                actual.render(&actual_frame, 1.0).pixels,
                oracle.render(&oracle_frame, 1.0).pixels,
                "pixels: {css}, {within:?}"
            );
        }
    }
}

#[test]
fn letters_set_apart_join_only_when_told_to() {
    for within in [TextIn::Html, TextIn::Svg] {
        let ids = |css: &str, text: &str| -> Vec<u32> {
            let mut doc = document(css, text, within);
            glyphs(&doc.frame(viewport())).iter().map(|g| g.0).collect()
        };
        let apart = ids(fixture::ORACLE_CSS, "fi fl st");
        for (css, joined) in [
            ("letter-spacing:0", 2),
            ("letter-spacing:1px", 0),
            (
                "letter-spacing:1px;font-variant-ligatures:common-ligatures discretionary-ligatures",
                0,
            ),
            ("letter-spacing:1px;font-feature-settings:'liga'", 1),
        ] {
            let drawn = ids(css, "fi fl st");
            assert_eq!(apart.len() - drawn.len(), joined, "{css}, {within:?}");
        }
    }
}

#[test]
fn kerning_moves_glyphs_by_the_fonts_known_pair_adjustment() {
    for within in [TextIn::Html, TextIn::Svg] {
        let mut plain = document("font-kerning:none", "AV", within);
        let unkerned = glyphs(&plain.frame(viewport()));
        assert_eq!(unkerned.len(), 2);
        for css in [
            "font-kerning:auto",
            "font-kerning:normal",
            "font-kerning:none;font-feature-settings:'kern' on",
        ] {
            let mut doc = document(css, "AV", within);
            let kerned = glyphs(&doc.frame(viewport()));
            assert_eq!(kerned[0], unkerned[0]);
            assert_eq!(kerned[1].0, unkerned[1].0);
            assert_eq!(kerned[1].1, unkerned[1].1 - 8.0, "{css}, {within:?}");
        }
        let mut overridden = document("font-kerning:normal;font-feature-settings:'kern' off", "AV", within);
        assert_eq!(glyphs(&overridden.frame(viewport())), unkerned);
    }
}

#[test]
fn equal_advance_feature_changes_repaint_and_restore_original_pixels() {
    for within in [TextIn::Html, TextIn::Svg] {
        let mut doc = document("", "a0", within);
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
            assert_ne!(damage, Damage::None, "{css}, {within:?}");
            let live = doc.current().unwrap().clone();
            // All these substitutions have equal advances. A geometry-only test cannot catch them.
            let positions = |f: &Frame| glyphs(f).iter().map(|g| (g.1, g.2)).collect::<Vec<_>>();
            assert_eq!(positions(&live), positions(&original), "{css}, {within:?}");
            let pixels = doc.render(&live, 1.0).pixels;
            let fresh = doc.frame(viewport());
            assert_eq!(pixels, doc.render(&fresh, 1.0).pixels, "fresh: {css}");
            let mut oracle = document(fixture::ORACLE_CSS, expected, within);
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
fn small_capitals_a_font_lacks_are_made_of_its_capitals_unless_told_not_to() {
    // Inter has no smcp/c2sc/pcap/c2pc.
    for within in [TextIn::Html, TextIn::Svg] {
        let drawn = |css: &str, text: &str| {
            let html = fixture::html(css, text, within)
                .replace("@font-face{font-family:'Ruin Features';src:url(features.ttf)}", "")
                .replace("'Ruin Features'", "sans-serif");
            let mut doc = Document::from_html("missing-features.html", &html);
            let frame = doc.frame(viewport());
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            doc.render(&frame, 1.0).pixels
        };
        let normal = drawn("", "aA");
        let small = |t: &str| {
            let tag = if matches!(within, TextIn::Svg) { "tspan" } else { "span" };
            format!("<{tag} style=\"font-size: 0.7em\">{t}</{tag}>")
        };
        for (caps, made) in [
            ("small-caps", format!("{}A", small("A"))),
            ("all-small-caps", small("AA")),
            ("petite-caps", format!("{}A", small("A"))),
            ("all-petite-caps", small("AA")),
            ("unicase", format!("a{}", small("A"))),
        ] {
            let css = format!("font-variant-caps:{caps}");
            assert!(drawn(&css, "aA") == drawn("", &made), "{caps}, {within:?}");
            let css = format!("{css};font-synthesis-small-caps:none");
            assert!(drawn(&css, "aA") == normal, "{caps}, {within:?}");
        }
    }
}

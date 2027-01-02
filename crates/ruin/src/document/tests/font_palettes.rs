//! `font-palette` and the letters `@font-feature-values` names, drawn from a font with three palettes: its rocket is red
//! in the first, green in the one for dark backgrounds and blue in the one for light ones, and its second stylistic set has
//! a green grin for it.

use super::*;

const EMOJI: &[u8] = include_bytes!("../../../fonts/emoji/Emoji.ttf");

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 170, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const NAVY: [u8; 4] = [0, 0, 128, 255];
const WHITE: [u8; 4] = [255; 4];

/// A page with a rocket 20px wide in its top left corner.
fn page(css: &str) -> Document {
    let html = format!(
        r#"<html><head><style>
        @font-face {{ font-family: Emoji; src: url(emoji.ttf) }}
        body {{ margin: 0; font: 20px/20px Emoji }}
        {css}
        </style></head><body id="b">🚀</body></html>"#
    );
    let mut doc = Document::from_html("palettes.html", &html);
    doc.load_fonts_with(|_| Ok(EMOJI.to_vec()));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// The rocket's color, after a frame that's checked against a fresh one.
fn rocket(doc: &mut Document) -> [u8; 4] {
    step(doc, |_| {});
    let frame = doc.frame(viewport());
    doc.render_on_white(&frame, 1.0).pixel(10, 10)
}

#[test]
fn a_color_font_draws_in_the_palette_asked_for() {
    let rules = "@font-palette-values --navy { font-family: other, emoji; override-colors: 7 red, 2 navy }
        @font-palette-values --second { font-family: 'Emoji'; base-palette: 1 }
        @font-palette-values --gone { font-family: Emoji; base-palette: 9 }
        @font-palette-values --clear { font-family: Emoji; override-colors: 2 transparent }
        @font-palette-values --other { font-family: other; base-palette: dark }
        #b { font-palette: ";
    for (palette, color) in [
        ("normal", RED),
        ("dark", GREEN),
        ("light", BLUE),
        ("--navy", NAVY),
        ("--second", GREEN),
        ("--gone", RED),
        ("--clear", WHITE),
        ("--other", RED),
        ("--missing", RED),
        ("palette-mix(in srgb, --navy, --navy)", NAVY),
        ("palette-mix(in srgb, normal, light)", [128, 0, 128, 255]),
        (
            "palette-mix(in srgb, normal, light, light, light 50%)",
            [43, 0, 213, 255],
        ),
        ("palette-mix(in srgb, normal 10%, light 10%)", [230, 204, 230, 255]),
        ("palette-mix(normal 0%)", WHITE),
    ] {
        let mut doc = page(&format!("{rules}{palette} }}"));
        let drawn = rocket(&mut doc);
        let near = drawn.iter().zip(color).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(near, "{palette}: {drawn:?}, not {color:?}");
    }
}

#[test]
fn a_palette_changes_on_a_live_page() {
    let mut doc = page(
        "@font-palette-values --a { font-family: Emoji; override-colors: 2 navy }
        @media (min-width: 500px) { @font-palette-values --a { font-family: Emoji; base-palette: dark } }
        .a { font-palette: --a } .dark { font-palette: dark } .font { font: 20px/20px Emoji }",
    );
    let body = doc.element_by_id("b").unwrap();
    let mut with = |class: &str| {
        step(&mut doc, |doc| {
            doc.set_attr(body, "class", Some(class));
        });
        rocket(&mut doc)
    };
    assert_eq!(with(""), RED);
    let named = with("a");
    assert_eq!(with("dark"), GREEN);
    assert_eq!(with("dark font"), GREEN, "`font` leaves it");
    assert_eq!(with("a"), named);
    assert_eq!(with(""), RED);
    // Its rule follows the media queries.
    with("a");
    let at = |doc: &mut Document, width| {
        let viewport = Viewport { width, ..viewport() };
        doc.update(viewport);
        let frame = doc.frame(viewport);
        doc.render_on_white(&frame, 1.0).pixel(10, 10)
    };
    assert_eq!(at(&mut doc, 400.0), NAVY);
    assert_eq!(at(&mut doc, 600.0), GREEN);
    assert_eq!(at(&mut doc, 400.0), NAVY);
}

#[test]
fn an_emoji_from_a_fallback_font_has_the_palette_too() {
    let mut doc = page("#b { font-family: sans-serif; font-palette: dark }");
    assert_eq!(rocket(&mut doc), GREEN);
}

#[test]
fn letters_of_other_shapes_go_by_the_names_the_page_gives_them() {
    let rules = "@font-feature-values Other { @styleset { smile: 1 } }
        @font-feature-values emoji { @styleset { smile: 2; none: 3 } }";
    for (css, color) in [
        ("font-variant-alternates: styleset(smile)", GREEN),
        ("font-variant: styleset(none, smile)", GREEN),
        ("font-variant-alternates: styleset(none)", RED),
        ("font-variant-alternates: styleset(Smile)", RED),
        ("font-variant-alternates: swash(smile)", RED),
        (
            "font-variant-alternates: styleset(smile); font-feature-settings: 'ss02' 0",
            RED,
        ),
        ("font-variant-alternates: styleset(smile); font: 20px/20px Emoji", RED),
    ] {
        let mut doc = page(&format!("{rules} #b {{ {css} }}"));
        assert_eq!(rocket(&mut doc), color, "{css}");
    }
}

#[test]
fn a_font_face_sets_features_that_text_may_change() {
    let html = |css: &str| {
        format!(
            r#"<html><head><style>
            @font-face {{ font-family: Set; src: url(emoji.ttf); font-feature-settings: "ss02" }}
            body {{ margin: 0; font: 20px/20px Set; {css} }}
            </style></head><body>🚀</body></html>"#
        )
    };
    for (css, color) in [
        ("", GREEN),
        ("font-feature-settings: normal", GREEN),
        ("font-feature-settings: 'ss02' off", RED),
        ("font-family: Set, sans-serif; font-palette: dark", GREEN),
    ] {
        let mut doc = Document::from_html("set.html", &html(css));
        doc.load_fonts_with(|_| Ok(EMOJI.to_vec()));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(rocket(&mut doc), color, "{css}");
    }
}

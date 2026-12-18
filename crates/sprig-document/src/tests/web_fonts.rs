//! `@font-face` rules' fonts, read through the host: each face draws its family's text, a file that can't be read
//! leaves the next, and a rule none of whose files loads is an error.

use super::*;

const AHEM: &[u8] = include_bytes!("../../../../conform/fonts/Ahem.ttf");
const SUBSET: &[u8] = include_bytes!("../../../sprig-text/fonts/InterSubset.woff2");

fn width(doc: &Document, id: &str) -> f32 {
    let node = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(node).unwrap().rect.w
}

#[test]
fn a_font_face_draws_its_familys_text_from_the_first_file_that_loads() {
    let html = r#"<html><head><style>
        @font-face { font-family: Box; src: url(gone.woff2) format("woff2"), url("fonts/ahem.ttf") }
        body { margin: 0; font-size: 10px }
        span { display: inline-block }
        #box { font-family: Box, sans-serif }
    </style></head><body><span id="box">xxxx</span> <span id="plain" style="font-family: sans-serif">xxxx</span></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    assert_eq!(doc.wanted_fonts(), ["gone.woff2"]);
    step(&mut doc, |_| {});
    let before = width(&doc, "box");
    assert_eq!(before, width(&doc, "plain"), "drawn in the next font while it loads");
    let mut read = Vec::new();
    doc.load_fonts_with(|src| {
        read.push(src.to_string());
        match src {
            "fonts/ahem.ttf" => Ok(AHEM.to_vec()),
            _ => Err("not here".into()),
        }
    });
    assert_eq!(read, ["gone.woff2", "fonts/ahem.ttf"]);
    assert!(doc.wanted_fonts().is_empty());
    assert!(
        doc.diagnostics().is_empty(),
        "the next file loaded: {:?}",
        doc.diagnostics()
    );
    step(&mut doc, |_| {});
    assert_eq!(width(&doc, "box"), 40.0, "Ahem's glyphs are 1em squares");
    assert_eq!(width(&doc, "plain"), before);
}

#[test]
fn a_woff2_face_for_some_characters_draws_those_and_the_next_font_the_rest() {
    let html = r#"<html><head><style>
        @font-face { font-family: Part; src: url(part.woff2) format("woff2"); unicode-range: U+41 }
        p { font-family: Part, sans-serif }
    </style></head><body><p>AB</p></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    doc.load_fonts_with(|_| Ok(SUBSET.to_vec()));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let list = &doc.current().unwrap().display_list;
    let fonts: Vec<_> = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Glyphs { font, .. } => Some(*font),
            _ => None,
        })
        .collect();
    assert_eq!(fonts.len(), 2, "A from the face, B from the built-in");
    assert_ne!(fonts[0], fonts[1]);
    assert!(list.glyphs.iter().all(|g| g.glyph != 0));
}

#[test]
fn a_font_face_none_of_whose_files_loads_is_an_error() {
    let html = r#"<html><head><style>
        @font-face { font-family: Gone; src: url(a.ttf), url(b.woff2) }
        @font-face { font-family: Junk; src: url(junk.ttf) }
        p { font-family: Gone, Junk, sans-serif }
    </style></head><body><p>x</p></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    doc.load_fonts_with(|src| match src {
        "junk.ttf" => Ok(b"not a font at all".to_vec()),
        _ => Err("not here".into()),
    });
    let messages: Vec<_> = doc.diagnostics().iter().map(|d| (d.code, d.message.clone())).collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages.iter().all(|(c, _)| *c == "missing-font"));
    let says = |family: &str, why: &str| messages.iter().any(|(_, m)| m.contains(family) && m.contains(why));
    assert!(says("`Gone`", "`a.ttf`: not here; `b.woff2`: not here"), "{messages:?}");
    assert!(says("`Junk`", "not a font file"), "{messages:?}");
    assert!(doc.wanted_fonts().is_empty(), "each tried once");
    step(&mut doc, |_| {});
}

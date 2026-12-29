//! Which text is drawn from its letters' distance fields ([`Document::set_text_fields`]).

use super::*;
use crate::text::TextFields;
use crate::{Change, SetError};

const PAGE: &str =
    "<style>body { margin: 0; font-size: 14px } h1 { font-size: 24px }</style><h1>Title</h1><p id='p'>Text</p>";

fn list(doc: &Document) -> DisplayList {
    doc.current().unwrap().display_list.clone()
}

#[test]
fn a_page_that_draws_other_text_from_fields_is_drawn_whole_again() {
    let mut doc = Document::from_html("fields", PAGE);
    step(&mut doc, |_| {});
    assert_eq!(doc.text_fields(), TextFields::default());
    assert_eq!(list(&doc).text_fields, TextFields::default());
    let fields = TextFields {
        from: 32.0,
        zoomed_from: 16.0,
        em: 48.0,
    };
    assert_eq!(doc.set_text_fields(fields), Change::Changed);
    assert_eq!(doc.set_text_fields(fields), Change::Unchanged);
    assert!(matches!(step(&mut doc, |_| {}), Damage::Full), "the whole page");
    assert_eq!(list(&doc).text_fields, fields);
    // What changes after that is a part of it.
    let p = doc.element_by_id("p").unwrap();
    let damage = step(&mut doc, |d| _ = d.set_text(p, "Other"));
    assert!(!matches!(damage, Damage::Full | Damage::None), "{damage:?}");
    assert_eq!(list(&doc).text_fields, fields);
    // A page loaded again has them too.
    let mut again = Document::from_html("fields", PAGE);
    again.keep_state_from(&doc);
    assert_eq!(again.text_fields(), fields);
}

#[test]
fn fields_there_cannot_be_are_refused() {
    let mut doc = Document::from_html("fields", PAGE);
    let set = |doc: &mut Document, from: f32, em: f32| {
        let zoomed_from = TextFields::default().zoomed_from;
        doc.set_text_fields(TextFields { from, zoomed_from, em })
    };
    for (from, em) in [
        (-1.0, 64.0),
        (f32::NAN, 64.0),
        (20.0, 8.0),
        (20.0, 512.0),
        (20.0, f32::NAN),
    ] {
        assert_eq!(
            set(&mut doc, from, em),
            Change::Failed(SetError::Invalid),
            "{from}, {em}"
        );
    }
    let zoomed = TextFields {
        zoomed_from: -1.0,
        ..TextFields::default()
    };
    assert_eq!(doc.set_text_fields(zoomed), Change::Failed(SetError::Invalid));
    assert_eq!(doc.text_fields(), TextFields::default());
    // All text, and none.
    assert_eq!(set(&mut doc, 0.0, 16.0), Change::Changed);
    assert_eq!(set(&mut doc, f32::INFINITY, 256.0), Change::Changed);
}

/// Ahem's letters are squares. Where their sides are on pixels' sides, each pixel is covered whole or not at all, as by a
/// box, whether they're drawn from masks, as vertical, mirrored and turned text is, or from fields, as zoomed text is.
#[test]
fn square_letters_turned_mirrored_or_zoomed_cover_whole_pixels() {
    for (size, zoom, style) in [
        (
            10,
            2,
            "margin-bottom: 200px; transform-origin: 0 0; transform: scale(2)",
        ),
        (
            10,
            3,
            "margin-bottom: 200px; transform-origin: 0 0; transform: scale(3)",
        ),
        (
            20,
            2,
            "margin-bottom: 200px; transform-origin: 0 0; transform: scale(2)",
        ),
        (20, 1, "writing-mode: vertical-rl"),
        (20, 1, "writing-mode: vertical-lr"),
        (20, 1, "writing-mode: sideways-lr"),
        (30, 1, "writing-mode: vertical-rl"),
        (40, 1, "writing-mode: vertical-lr"),
        (20, 1, "width: 200px; transform: scaleX(-1)"),
        (
            20,
            1,
            "margin: 80px 8px; width: 200px; height: 100px; transform: rotate(90deg)",
        ),
    ] {
        let html = format!("<style>p {{ margin: 8px; font: {size}px/1 Ahem; {style} }}</style><p>XX XXX<br>X X</p>");
        let mut doc = Document::from_html("squares", &html);
        doc.add_font(
            "Ahem",
            include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
            FaceInfo::default(),
        );
        step(&mut doc, |_| {});
        let list = list(&doc);
        let image = crate::paint::cpu::render(&list, doc.engine_mut());
        let mut seen = std::collections::BTreeMap::new();
        for p in image.pixels.as_chunks::<4>().0 {
            *seen.entry(p[3]).or_insert(0) += 1;
        }
        let side = size * zoom;
        let covered = seen.remove(&255);
        seen.remove(&0);
        assert_eq!(
            (covered, seen),
            (Some(7 * side * side), Default::default()),
            "{size} pixels, {style}"
        );
    }
}

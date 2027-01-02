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

/// Choosing them lays nothing out and starts nothing again.
#[test]
fn choosing_fields_only_draws_the_page_again() {
    let mut doc = Document::from_html("fields", PAGE);
    _ = doc.set_frame_history(true);
    step(&mut doc, |_| {});
    let fields = TextFields {
        from: 10.0,
        ..TextFields::default()
    };
    let damage = step(&mut doc, |d| _ = d.set_text_fields(fields));
    assert!(matches!(damage, Damage::Full), "{damage:?}");
    let record = doc.frame_history().last().unwrap();
    assert_eq!((record.restyled, record.relaid, record.texts), (0, 0, 0));
    assert_eq!(record.fallback, Some(Fallback::TextFieldsChanged));
    assert!(matches!(step(&mut doc, |_| {}), Damage::None));
    // With a change of its own in the same update.
    let p = doc.element_by_id("p").unwrap();
    let damage = step(&mut doc, |d| {
        _ = d.set_text_fields(TextFields::default());
        _ = d.set_text(p, "Other words");
    });
    assert!(matches!(damage, Damage::Full), "{damage:?}");
}

/// A picture made once has the text a kept one has.
#[test]
fn a_picture_made_once_draws_text_from_fields_too() {
    let mut doc = Document::from_html("fields", PAGE);
    let mut pictures = Vec::new();
    for from in [f32::INFINITY, 0.0] {
        _ = doc.set_text_fields(TextFields {
            from,
            em: 16.0,
            ..TextFields::default()
        });
        step(&mut doc, |_| {});
        let list = list(&doc);
        let once = crate::paint::cpu::render(&list, doc.engine_mut());
        let mut kept = crate::paint::cpu::Renderer::new();
        kept.render(&list, doc.engine_mut(), None);
        assert_eq!(once.pixels, kept.image().pixels, "from {from}");
        pictures.push(once.pixels);
    }
    assert_ne!(pictures[0], pictures[1], "text from fields is drawn otherwise");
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
/// box, in vertical text and mirrored or turned text too.
#[test]
fn square_letters_turned_or_mirrored_cover_whole_pixels() {
    for (size, style) in [
        (20, "writing-mode: vertical-rl"),
        (20, "writing-mode: vertical-lr"),
        (20, "writing-mode: sideways-lr"),
        (30, "writing-mode: vertical-rl"),
        (40, "writing-mode: vertical-lr"),
        (20, "width: 200px; transform: scaleX(-1)"),
        (
            20,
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
        let covered = seen.remove(&255);
        seen.remove(&0);
        assert_eq!(
            (covered, seen),
            (Some(7 * size * size), Default::default()),
            "{size} pixels, {style}"
        );
    }
}

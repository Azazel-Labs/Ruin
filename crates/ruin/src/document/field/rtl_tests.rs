//! Fields of text read from the right, and of both directions.

use super::tests::{has_class, id, step};
use super::*;
use crate::Modifiers;
use crate::document::focus::{FocusFrom, Key};
use crate::text::FallbackFont;

const P1: User = User::FIRST;

/// Each letter of this is two bytes, and no two are drawn as one.
const URDU: &str = "اردو";

fn doc(html: &str) -> Document {
    let mut doc = Document::from_html("rtl.html", html);
    let font = include_bytes!("../../../fonts/NotoSansArabic.woff2");
    assert!(doc.add_fallback_font(&FallbackFont::new(font.to_vec())));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| ());
    doc
}

fn marks(doc: &Document, node: NodeId) -> (&Field, Marks) {
    let f = &doc.fields.list[doc.field_index(node).unwrap()];
    (f, f.marks[0].unwrap())
}

/// Where the caret is, from the left of the field's text box as it's seen.
fn caret(doc: &Document, node: NodeId) -> f32 {
    marks(doc, node).0.carets[0]
}

/// A selection box's left, top and style, if it's shown.
fn shown(doc: &Document, n: NodeId) -> Option<(f32, f32, String)> {
    let (x, y) = doc.translate(n)?;
    has_class(doc, n, "on").then(|| (x, y, doc.attr(n, "style").unwrap().to_string()))
}

fn at(doc: &Document) -> usize {
    doc.selection(P1).unwrap().caret
}

fn key(doc: &mut Document, k: Key, shift: bool) {
    step(doc, |d| d.key_down(P1, k, Modifiers::NONE.with_shift(shift)));
}

fn width(style: &str) -> f32 {
    let w = style.split("width: ").nth(1).unwrap();
    w.split("px").next().unwrap().parse().unwrap()
}

#[test]
fn a_caret_in_urdu_starts_at_the_right_and_goes_on_to_the_left() {
    let mut doc = doc(&format!(
        "<style>input {{ width: 200px }}</style><input id='a' dir='rtl' value='{URDU}'>"
    ));
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    assert_eq!(at(&doc), 8, "after the last letter");
    let end = caret(&doc, a);
    key(&mut doc, Key::Home, false);
    assert_eq!((at(&doc), caret(&doc, a)), (0, 199.0), "in view at the right edge");
    // Left goes on through the text, each step to the left, and Right back.
    let mut before = caret(&doc, a);
    for i in 1..=4 {
        key(&mut doc, Key::Left, false);
        assert_eq!(at(&doc), 2 * i);
        assert!(caret(&doc, a) < before, "letter {i}");
        before = caret(&doc, a);
    }
    assert_eq!(before, end);
    key(&mut doc, Key::Right, false);
    assert_eq!(at(&doc), 6);
    key(&mut doc, Key::WordRight, false);
    assert_eq!(at(&doc), 0);
    key(&mut doc, Key::WordLeft, false);
    assert_eq!(at(&doc), 8);
    // Selected from its start, two letters are lit from the right edge.
    key(&mut doc, Key::Home, false);
    key(&mut doc, Key::Left, true);
    key(&mut doc, Key::Left, true);
    let (x, _, style) = shown(&doc, marks(&doc, a).1.selection).unwrap();
    assert!((x + width(&style) - 200.0).abs() < 0.01, "{x} {style}");
    assert!((x - caret(&doc, a)).abs() < 1.0, "{x}");
    // Backspace after the first letter takes it, and typing goes where the caret is.
    key(&mut doc, Key::Left, false);
    key(&mut doc, Key::Backspace, false);
    step(&mut doc, |d| d.insert_text(P1, "ز"));
    assert_eq!(doc.value(a), Some("ازدو"));
}

#[test]
fn a_click_lands_by_the_letter_under_it() {
    let mut doc = doc(&format!(
        "<style>body {{ margin: 0 }} input {{ width: 200px; border: 0; padding: 0 }}</style>\
         <input id='a' dir='rtl' value='{URDU}'>"
    ));
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    let y = doc.drawn_rect(a).unwrap().h / 2.0;
    assert_eq!(doc.field_byte_at(a, 199.0, y), Some(0), "the start is at the right");
    assert_eq!(doc.field_byte_at(a, 2.0, y), Some(8), "and past the end, the left");
    // Where each caret goes is where a click there puts it.
    for i in 0..=4 {
        step(&mut doc, |d| d.select(P1, 2 * i, 2 * i));
        assert_eq!(doc.field_byte_at(a, caret(&doc, a), y), Some(2 * i));
    }
}

#[test]
fn a_long_urdu_field_scrolls_to_its_left() {
    let long = "کتاب گھر ".repeat(8);
    let mut doc = doc(&format!(
        "<style>input {{ width: 80px }}</style><input id='a' dir='rtl' value='{long}'>"
    ));
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    assert!(marks(&doc, a).0.scroll < 0.0, "{}", marks(&doc, a).0.scroll);
    let seen = |doc: &Document| (0.0..80.0).contains(&caret(doc, a));
    assert!(seen(&doc), "{}", caret(&doc, a));
    key(&mut doc, Key::Home, false);
    assert_eq!((marks(&doc, a).0.scroll, caret(&doc, a)), (0.0, 79.0));
    for _ in 0..20 {
        key(&mut doc, Key::Left, false);
        assert!(seen(&doc), "{}", caret(&doc, a));
    }
    assert!(marks(&doc, a).0.scroll < 0.0);
}

#[test]
fn a_selection_across_both_directions_leaves_out_what_is_between() {
    let mut doc = doc(&format!(
        "<style>input {{ width: 200px }}</style><input id='a' value='ab {URDU}'>"
    ));
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    // "b", the space, and the first Urdu letter, which is drawn last.
    step(&mut doc, |d| d.select(P1, 1, 5));
    let (_, _, style) = shown(&doc, marks(&doc, a).1.selection).unwrap();
    assert!(style.contains("clip-path: polygon("), "{style}");
    assert_eq!(style.matches("100%").count(), 4, "two pieces: {style}");
    // All of it is one piece again.
    step(&mut doc, |d| d.select(P1, 0, 11));
    let (x, _, style) = shown(&doc, marks(&doc, a).1.selection).unwrap();
    assert!(x == 0.0 && !style.contains("clip-path"), "{style}");
}

#[test]
fn a_text_area_of_urdu_is_selected_to_the_left_edge() {
    let mut doc = doc(&format!(
        "<style>textarea {{ width: 200px; height: 80px }}</style><textarea id='a' dir='rtl'>{URDU}\n{URDU}\n{URDU}</textarea>"
    ));
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    // From after the first line's first letter to after the last line's.
    step(&mut doc, |d| d.select(P1, 2, 20));
    let m = marks(&doc, a).1;
    let [first, between, last] = [m.selection, m.more.unwrap()[0], m.more.unwrap()[1]].map(|n| shown(&doc, n).unwrap());
    let w = 200.0;
    assert!(first.0 == 0.0 && width(&first.2) < w, "{first:?}");
    assert!(between.0 == 0.0 && width(&between.2) == w, "{between:?}");
    assert!(last.0 > 0.0 && (last.0 + width(&last.2) - w).abs() < 0.01, "{last:?}");
    assert!((width(&first.2) - last.0).abs() < 0.01, "the same letter on both");
    // Down keeps to the caret's place across, and End goes to the line's left.
    step(&mut doc, |d| d.select(P1, 2, 2));
    key(&mut doc, Key::Down, false);
    assert_eq!(at(&doc), 11);
    key(&mut doc, Key::End, false);
    assert_eq!(at(&doc), 17);
}

#[test]
fn an_empty_field_has_its_caret_where_its_text_will_start() {
    let mut doc = doc("<style>input { width: 200px }</style><input id='a' dir='rtl'>");
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    assert_eq!(caret(&doc, a), 199.0);
    step(&mut doc, |d| d.insert_text(P1, "ا"));
    assert!((180.0..199.0).contains(&caret(&doc, a)), "{}", caret(&doc, a));
}

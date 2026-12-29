//! The parts of form controls by the standard's names (`::checkmark`, `::picker(select)`) and the proposed ones
//! (`::-ruin-slider-thumb`): each styles the element in the control that it did by its tag, as specifically.

use super::*;
use crate::document::focus::{FocusFrom, User};
use crate::document::{Input, KeyEvent};

const BODY: &str = r#"<input id="box" type="checkbox" checked><input id="radio" type="radio"><input id="range" type="range">
    <input id="switch" type="checkbox" role="switch"><select id="sel"><option>One</option><option>Two</option></select>"#;

fn page(css: &str) -> Document {
    let mut doc = Document::from_html(
        "parts",
        &format!(
            "<html><style>body {{ margin: 0 }} * {{ box-sizing: border-box; border: 0 }} {css}</style><body>{BODY}</body></html>"
        ),
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    let select = doc.element_by_id("sel").unwrap();
    doc.focus(User::FIRST, Some(select), FocusFrom::Keyboard);
    _ = doc.input(User::FIRST, Input::Key(KeyEvent::down(" ", "Space")));
    doc.update(viewport());
    doc
}

/// The size of every part under `id`, by its tag, the deepest last.
fn parts(doc: &Document, id: &str) -> Vec<(String, f32, f32)> {
    let mut out = Vec::new();
    let mut left = vec![doc.element_by_id(id).unwrap()];
    while let Some(n) = left.pop() {
        if let Some(tag) = doc.tag_name(n).filter(|t| t.starts_with("ruin-")) {
            let r = doc.element_rect(n).unwrap_or_default();
            out.push((tag.to_owned(), r.w, r.h));
        }
        left.extend(doc.tree.children(n));
    }
    out
}

fn size(doc: &Document, id: &str, tag: &str) -> (f32, f32) {
    let found = parts(doc, id).into_iter().find(|p| p.0 == tag);
    let (_, w, h) = found.unwrap_or_else(|| panic!("no {tag} in {id}"));
    (w, h)
}

#[test]
fn the_new_names_style_what_the_elements_names_did() {
    let old = page(
        "input:not([role=switch]) > ruin-check { width: 21px; height: 5px } input:checked > ruin-check { height: 6px }
         [role=switch] > ruin-check, ruin-thumb { width: 23px; height: 7px } ruin-track { height: 9px }
         ruin-fill { height: 3px } ruin-arrow { width: 25px; height: 11px } ruin-picker { width: 170px }",
    );
    let new = page(
        "input::checkmark { width: 21px; height: 5px } input:checked::checkmark { height: 6px }
         ::-ruin-slider-thumb { width: 23px; height: 7px } ::-ruin-slider-track { height: 9px }
         ::-ruin-slider-fill { height: 3px } select::picker-icon { width: 25px; height: 11px }
         select::picker(select) { width: 170px }",
    );
    for id in ["box", "radio", "range", "switch", "sel"] {
        assert_eq!(parts(&old, id), parts(&new, id), "{id}");
    }
    assert_eq!(size(&new, "box", "ruin-check"), (21.0, 6.0));
    assert_eq!(size(&new, "radio", "ruin-check"), (21.0, 5.0));
    assert_eq!(size(&new, "switch", "ruin-check"), (23.0, 7.0));
    assert_eq!(size(&new, "range", "ruin-thumb"), (23.0, 7.0));
    assert_eq!(size(&new, "range", "ruin-track").1, 9.0);
    assert_eq!(size(&new, "range", "ruin-fill").1, 3.0);
    assert_eq!(size(&new, "sel", "ruin-arrow"), (25.0, 11.0));
    assert_eq!(size(&new, "sel", "ruin-picker").0, 170.0);
}

#[test]
fn a_checkbox_that_becomes_a_switch_has_a_thumb() {
    let mut doc = page("::checkmark { width: 21px } ::-ruin-slider-thumb { width: 23px }");
    let node = doc.element_by_id("box").unwrap();
    assert_eq!(size(&doc, "box", "ruin-check").0, 21.0);
    assert!(doc.set_attr(node, "role", Some("switch")).changed());
    doc.update(viewport());
    assert_eq!(size(&doc, "box", "ruin-check").0, 23.0);
}

/// A part has states of its own, and `::before`, as the element it is.
#[test]
fn a_part_has_states_and_boxes() {
    let mut doc = page(
        "select::picker(select) { width: 170px } select::picker(select):hover { width: 180px }
         select::picker-icon { width: auto; height: auto }
         select::picker-icon::before { content: ''; display: block; width: 31px; height: 9px }
         ::-ruin-slider-thumb { width: 20px } ::-ruin-slider-thumb:not(:hover) { width: 26px }",
    );
    assert_eq!(size(&doc, "sel", "ruin-arrow"), (31.0, 9.0));
    assert_eq!(size(&doc, "range", "ruin-thumb").0, 26.0);
    assert_eq!(size(&doc, "switch", "ruin-check").0, 26.0);
    assert_eq!(size(&doc, "sel", "ruin-picker").0, 170.0);
    // The picker is under its select.
    let at = doc.element_rect(doc.element_by_id("sel").unwrap()).unwrap();
    _ = doc.input(
        User::FIRST,
        Input::PointerMove(Pointer::mouse(at.x + 5.0, at.y + at.h + 10.0)),
    );
    doc.update(viewport());
    assert_eq!(size(&doc, "sel", "ruin-picker").0, 180.0);
}

//! The existing C keyboard/text ABI drives the same select search as Rust hosts.
#![allow(unsafe_code)]

use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{controls::*, document::*, domain::*, ffi::*, input::*, text::*};

#[test]
fn committed_text_searches_once_per_key_and_expires_on_the_host_clock() {
    // SAFETY: every string is nul-terminated and the document lives until the final free. No
    // borrowed strings or slices are retained over calls that mutate it.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<select id='s'><option>Zero</option><option id='a'>Apple</option><option id='b'>Banana</option><option id='blue'>Blueberry</option></select>",
        ));
        assert!(!doc.is_null());
        assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
        let [s, a, b, blue] = ["s", "a", "b", "blue"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        assert_eq!(ruin_document_focus(doc, 1, s), RUIN_CHANGED);
        assert!(!ruin_document_text_input(doc, &mut RuinTextInput::default()));
        let r = ruin_document_key(doc, RuinStr::of("b"), RuinStr::of("KeyB"), RUIN_PRESS_DOWN, 0);
        assert!(r.taken);
        assert_ne!(ruin_document_selected_option(doc, s), b);
        let r = ruin_document_text(doc, RuinStr::of("b"));
        assert_eq!((r.outcome, r.node), (RUIN_OUTCOME_EDITED, s));
        assert_eq!(ruin_document_selected_option(doc, s), b);
        ruin_document_text(doc, RuinStr::of("l"));
        assert_eq!(ruin_document_selected_option(doc, s), blue);
        ruin_document_set_time(doc, 2.0);
        ruin_document_text(doc, RuinStr::of("a"));
        assert_eq!(ruin_document_selected_option(doc, s), a);
        assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
        ruin_document_free(doc);
    }
}

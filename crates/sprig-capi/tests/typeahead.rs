//! The existing C keyboard/text ABI drives the same select search as Rust hosts.
#![allow(unsafe_code)]

use sprig_capi::{controls::*, document::*, domain::*, ffi::*, input::*, text::*};

#[test]
fn committed_text_searches_once_per_key_and_expires_on_the_host_clock() {
    // SAFETY: every string is nul-terminated and the document lives until the final free. No
    // borrowed strings or slices are retained over calls that mutate it.
    unsafe {
        let doc = sprig_document_from_html(
            c"<select id='s'><option>Zero</option><option id='a'>Apple</option><option id='b'>Banana</option><option id='blue'>Blueberry</option></select>".as_ptr(),
            SPRIG_NUL,
        );
        assert!(!doc.is_null());
        assert_ne!(sprig_document_update(doc, 400, 300, 1.0), SPRIG_DAMAGE_ERROR);
        let [s, a, b, blue] = [c"s", c"a", c"b", c"blue"].map(|id| sprig_document_element(doc, id.as_ptr(), SPRIG_NUL));
        assert!(sprig_document_focus(doc, 1, s));
        assert!(!sprig_document_text_input(doc, &mut SprigTextInput::default()));
        let r = sprig_document_key(
            doc,
            c"b".as_ptr(),
            SPRIG_NUL,
            c"KeyB".as_ptr(),
            SPRIG_NUL,
            true,
            false,
            0,
        );
        assert!(r.taken);
        assert_ne!(sprig_document_selected_option(doc, s), b);
        let r = sprig_document_text(doc, c"b".as_ptr(), SPRIG_NUL);
        assert_eq!((r.outcome, r.node), (SPRIG_OUTCOME_EDITED, s));
        assert_eq!(sprig_document_selected_option(doc, s), b);
        sprig_document_text(doc, c"l".as_ptr(), SPRIG_NUL);
        assert_eq!(sprig_document_selected_option(doc, s), blue);
        sprig_document_set_time(doc, 2.0);
        sprig_document_text(doc, c"a".as_ptr(), SPRIG_NUL);
        assert_eq!(sprig_document_selected_option(doc, s), a);
        assert_ne!(sprig_document_update(doc, 400, 300, 1.0), SPRIG_DAMAGE_ERROR);
        sprig_document_free(doc);
    }
}

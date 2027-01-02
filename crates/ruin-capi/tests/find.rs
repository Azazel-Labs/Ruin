//! `ruin_document_find`: an element by a name that's kept.
#![allow(unsafe_code)]
use ruin_capi::{document::*, ffi::*, tree::*};

#[test]
fn a_kept_name_finds_its_element_again() {
    let page = |html: &str| {
        // SAFETY: the string is live for the call.
        let doc = unsafe { ruin_document_from_html(RuinStr::of(html)) };
        assert!(!doc.is_null());
        doc
    };
    let none = RuinStr {
        ptr: std::ptr::null(),
        len: 0,
    };
    let (play, shop, potion) = (RuinStr::of("play"), RuinStr::of("shop"), RuinStr::of("potion"));
    let first = page("<b id=play>Play</b><b id=quit>Quit</b><ul id=shop><li data-key=potion>Potion</ul>");
    let again = page("<b id=quit>Quit</b><b id=play>Play</b><ul id=shop><li>Rope<li data-key=potion>Potion</ul>");
    // SAFETY: both documents are live until they're freed at the end, and so are the strings.
    unsafe {
        let (a, row) = (
            ruin_document_find(first, play, none, RUIN_NO_NODE),
            ruin_document_find(first, shop, potion, RUIN_NO_NODE),
        );
        assert_eq!(a, ruin_document_element(first, play));
        assert_ne!(row, RUIN_NO_NODE);
        assert_eq!(ruin_document_find(first, play, none, a), a);
        assert_eq!(ruin_document_find(first, shop, potion, row), row);
        // Another element's number leads to the one that's named.
        assert_eq!(ruin_document_find(first, play, none, row), a);

        // In another page, the numbers of the first name nothing.
        assert_eq!(
            ruin_document_find(again, play, none, a),
            ruin_document_element(again, play)
        );
        assert_ne!(ruin_document_find(again, shop, potion, row), RUIN_NO_NODE);

        // One that's gone isn't there, and that's no failure.
        ruin_clear_last_error();
        assert_eq!(ruin_document_remove(first, row), RUIN_OK);
        assert_eq!(ruin_document_find(first, shop, potion, row), RUIN_NO_NODE);
        assert_eq!(
            ruin_document_find(first, RuinStr::of("sohp"), none, RUIN_NO_NODE),
            RUIN_NO_NODE
        );
        assert_eq!(ruin_last_status(), RUIN_OK);
        ruin_document_free(first);
        ruin_document_free(again);
    }
}

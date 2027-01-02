//! Dialogs and popovers through the C API.

#![allow(unsafe_code)]

use ruin_capi::dialogs::*;
use ruin_capi::document::*;
use ruin_capi::events::*;
use ruin_capi::ffi::*;

const PAGE: &str = "<body><dialog id=d><button id=ok value=yes>OK</button></dialog><div id=p popover>Hi</div></body>";

fn string(s: &str) -> RuinStr {
    RuinStr {
        ptr: s.as_ptr().cast(),
        len: s.len(),
    }
}

fn text(s: RuinStr) -> String {
    // SAFETY: the string is one the document gave just now.
    unsafe { std::str::from_utf8(std::slice::from_raw_parts(s.ptr.cast(), s.len)) }
        .unwrap()
        .to_string()
}

/// The kinds of the events logged since the last call, of those that dialogs and popovers log.
fn logged(doc: *mut RuinDocument) -> Vec<u32> {
    let mut kinds = Vec::new();
    // SAFETY: `doc` is live, and the event is written before it's read.
    unsafe {
        for i in 0..ruin_document_event_count(doc) {
            let mut event = RuinEvent::default();
            assert!(ruin_document_event(doc, i, &mut event, size_of::<RuinEvent>()));
            kinds.push(event.kind);
        }
        ruin_document_update(doc, 300, 200, 1.0);
    }
    kinds.retain(|k| (RUIN_EVENT_OPENED..=RUIN_EVENT_CLOSE).contains(k));
    kinds
}

#[test]
fn dialogs_open_over_the_page_and_say_what_closed_them() {
    // SAFETY: the document is live until it's freed at the end, and every string is readable for its length.
    unsafe {
        let doc = ruin_document_from_html(string(PAGE));
        ruin_document_update(doc, 300, 200, 1.0);
        ruin_document_set_event_log(doc, true);
        let d = ruin_document_element(doc, string("d"));

        assert_eq!(ruin_document_show_modal(doc, 1, d), RUIN_CHANGED);
        assert_eq!(ruin_document_show_modal(doc, 1, d), RUIN_UNCHANGED, "it's open");
        assert!(ruin_document_is_modal(doc, d));
        assert_eq!(logged(doc), [RUIN_EVENT_OPENED]);
        assert_eq!(ruin_document_close_dialog(doc, 1, d, string("yes")), RUIN_CHANGED);
        assert_eq!(logged(doc), [RUIN_EVENT_HIDDEN, RUIN_EVENT_CLOSE]);
        assert_eq!(text(ruin_document_dialog_return_value(doc, d)), "yes");

        assert_eq!(ruin_document_show_dialog(doc, 1, d), RUIN_CHANGED);
        assert!(!ruin_document_is_modal(doc, d));
        assert_eq!(ruin_document_close_dialog(doc, 1, d, RuinStr::EMPTY), RUIN_CHANGED);
        assert_eq!(ruin_document_close_dialog(doc, 1, d, RuinStr::EMPTY), RUIN_UNCHANGED);
        ruin_document_free(doc);
    }
}

#[test]
fn popovers_show_hide_and_toggle() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(string(PAGE));
        ruin_document_update(doc, 300, 200, 1.0);
        let p = ruin_document_element(doc, string("p"));
        assert!(ruin_document_toggle_popover(doc, 1, p, RUIN_NO_NODE));
        assert!(ruin_document_is_popover_open(doc, p));
        assert_eq!(ruin_document_show_popover(doc, 1, p, RUIN_NO_NODE), RUIN_UNCHANGED);
        assert_eq!(ruin_document_hide_popover(doc, 1, p), RUIN_CHANGED);
        assert_eq!(ruin_document_hide_popover(doc, 1, p), RUIN_UNCHANGED);
        assert_eq!(ruin_document_show_popover(doc, 1, p, RUIN_NO_NODE), RUIN_CHANGED);
        assert!(!ruin_document_toggle_popover(doc, 1, p, RUIN_NO_NODE));
        ruin_document_free(doc);
    }
}

#[test]
fn what_cant_be_opened_fails_and_says_why() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(string(PAGE));
        ruin_document_update(doc, 300, 200, 1.0);
        let [d, p] = ["d", "p"].map(|id| ruin_document_element(doc, string(id)));
        let failed = |change: RuinChange| {
            assert_eq!(change, RUIN_CHANGE_FAILED);
            assert!(!text(ruin_last_error()).is_empty());
        };
        failed(ruin_document_show_modal(doc, 9, d));
        failed(ruin_document_show_modal(doc, 1, p));
        failed(ruin_document_show_popover(doc, 1, d, RUIN_NO_NODE));
        assert_eq!(ruin_document_show_modal(doc, 1, d), RUIN_CHANGED);
        failed(ruin_document_show_dialog(doc, 1, d));
        ruin_document_free(doc);
    }
}

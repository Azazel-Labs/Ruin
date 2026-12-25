//! Dialogs, popovers and forms through the C API.

#![allow(unsafe_code)]

use ruin_capi::controls::ruin_document_is_valid;
use ruin_capi::dialogs::*;
use ruin_capi::document::*;
use ruin_capi::events::*;
use ruin_capi::ffi::RuinStr;
use ruin_capi::forms::*;

const PAGE: &str = "<body><dialog id=d><button id=ok value=yes>OK</button></dialog><div id=p popover>Hi</div>\
    <form id=form><input id=code pattern='[A-Z]+' value=AB><input id=file type=file></form></body>";

fn id(doc: *mut RuinDocument, id: &str) -> RuinNode {
    // SAFETY: `doc` is live and `id` is `len` readable bytes.
    unsafe { ruin_document_element(doc, id.as_ptr().cast(), id.len()) }
}

fn text(s: RuinStr) -> String {
    // SAFETY: the string is one the document gave just now.
    unsafe { std::str::from_utf8(std::slice::from_raw_parts(s.ptr.cast(), s.len)) }
        .unwrap()
        .to_string()
}

fn string(s: &str) -> RuinStr {
    RuinStr {
        ptr: s.as_ptr().cast(),
        len: s.len(),
    }
}

#[test]
fn dialogs_open_over_the_page_and_say_what_closed_them() {
    // SAFETY: the document is live until it's freed at the end, and every string is readable for its length.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len());
        ruin_document_update(doc, 300, 200, 1.0);
        let (d, p) = (id(doc, "d"), id(doc, "p"));
        assert!(ruin_document_show_modal(doc, 1, d));
        assert!(!ruin_document_show_modal(doc, 1, d), "it's open");
        assert!(ruin_document_is_modal(doc, d));
        assert!(!ruin_document_show_modal(doc, 9, d), "there's no user 9");
        assert!(ruin_document_close_dialog(doc, 1, d, "yes".as_ptr().cast(), 3));
        assert_eq!(text(ruin_document_dialog_return_value(doc, d)), "yes");
        assert!(ruin_document_show_dialog(doc, 1, d));
        assert!(ruin_document_close_dialog(doc, 1, d, std::ptr::null(), 0));
        assert_eq!(text(ruin_document_dialog_return_value(doc, d)), "yes");

        assert!(ruin_document_toggle_popover(doc, 1, p, RUIN_NO_NODE));
        assert!(ruin_document_is_popover_open(doc, p));
        assert!(ruin_document_hide_popover(doc, 1, p));
        assert_eq!(ruin_document_set_event_log(doc, true), 0);
        assert!(ruin_document_show_popover(doc, 1, p, RUIN_NO_NODE));
        assert!(!ruin_document_toggle_popover(doc, 1, p, RUIN_NO_NODE));
        ruin_document_free(doc);
    }
}

#[test]
fn a_form_says_what_is_wrong_and_is_reset() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len());
        ruin_document_update(doc, 300, 200, 1.0);
        let (form, code, file) = (id(doc, "form"), id(doc, "code"), id(doc, "file"));
        assert_eq!(ruin_document_is_valid(doc, form), 1);
        let small = "ab";
        ruin_capi::markup::ruin_document_set_value(doc, code, small.as_ptr().cast(), small.len());
        assert_eq!(ruin_document_why_invalid(doc, code), RUIN_INVALID_PATTERN_MISMATCH);
        assert!(!ruin_document_report_validity(doc, 1, form));
        assert_eq!(ruin_capi::domain::ruin_document_focused(doc, 1), code);
        let files = ["/a/cat.png", "/a/dog.png"].map(string);
        assert!(ruin_document_choose_files(doc, 1, file, files.as_ptr(), files.len()));
        assert_eq!(ruin_document_file_count(doc, file), 1, "it isn't `multiple`");
        assert_eq!(text(ruin_document_file(doc, file, 0)), "/a/cat.png");
        assert!(ruin_document_reset_form(doc, 1, form));
        assert_eq!(
            (ruin_document_is_valid(doc, form), ruin_document_file_count(doc, file)),
            (1, 0)
        );
        let taken = "Taken";
        assert!(ruin_document_set_custom_validity(
            doc,
            code,
            taken.as_ptr().cast(),
            taken.len()
        ));
        assert_eq!(ruin_document_why_invalid(doc, code), RUIN_INVALID_CUSTOM);
        assert_eq!(text(ruin_document_custom_validity(doc, code)), taken);
        ruin_document_free(doc);
    }
}

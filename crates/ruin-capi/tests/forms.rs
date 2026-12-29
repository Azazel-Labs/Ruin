//! Forms through the C API.

#![allow(unsafe_code)]

use ruin_capi::controls::*;
use ruin_capi::document::*;
use ruin_capi::ffi::*;
use ruin_capi::forms::*;
use ruin_capi::markup::ruin_document_attr;

const PAGE: &str = "<body><form id=form><input id=code pattern='[a-z]{3}'><input id=file type=file>
    <input id=day type=date></form></body>";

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

#[test]
fn a_form_says_what_is_wrong_and_is_reset() {
    // SAFETY: the document is live until it's freed at the end, and every string is readable for its length.
    unsafe {
        let doc = ruin_document_from_html(string(PAGE));
        ruin_document_update(doc, 300, 200, 1.0);
        let [form, code, file] = ["form", "code", "file"].map(|id| ruin_document_element(doc, string(id)));
        assert!(ruin_document_is_valid(doc, form));
        ruin_capi::markup::ruin_document_set_value(doc, code, string("ab"));
        assert_eq!(ruin_document_why_invalid(doc, code), RUIN_INVALID_PATTERN_MISMATCH);
        assert!(!ruin_document_report_validity(doc, 1, form));
        assert_eq!(ruin_capi::domain::ruin_document_focused(doc, 1), code);

        let files = ["/a/cat.png", "/a/dog.png"].map(string);
        let chosen = ruin_document_choose_files(doc, 1, file, files.as_ptr(), files.len());
        assert_eq!(chosen, RUIN_CHANGED);
        assert_eq!(ruin_document_file_count(doc, file), 1, "it isn't `multiple`");
        assert_eq!(text(ruin_document_file(doc, file, 0)), "/a/cat.png");
        let on_a_field = ruin_document_choose_files(doc, 1, code, files.as_ptr(), files.len());
        assert_eq!(on_a_field, RUIN_CHANGE_FAILED);

        assert_eq!(ruin_document_reset_form(doc, 1, form), RUIN_CHANGED);
        assert!(ruin_document_is_valid(doc, form));
        assert_eq!(ruin_document_file_count(doc, file), 0);

        assert_eq!(
            ruin_document_set_custom_validity(doc, code, string("Taken")),
            RUIN_CHANGED
        );
        assert_eq!(ruin_document_why_invalid(doc, code), RUIN_INVALID_CUSTOM);
        assert_eq!(text(ruin_document_custom_validity(doc, code)), "Taken");
        ruin_document_free(doc);
    }
}

#[test]
fn a_calendar_opens_in_the_hosts_words() {
    // SAFETY: as above.
    unsafe {
        let doc = ruin_document_from_html(string(PAGE));
        ruin_document_update(doc, 300, 200, 1.0);
        let [code, day] = ["code", "day"].map(|id| ruin_document_element(doc, string(id)));
        let months = [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ]
        .map(string);
        let weekdays = ["di", "lu", "ma", "me", "je", "ve", "sa"].map(string);
        let name = |first| ruin_document_set_calendar_names(doc, months.as_ptr(), weekdays.as_ptr(), first);
        assert_eq!(name(1), RUIN_CHANGED);
        assert_eq!(name(1), RUIN_UNCHANGED);
        assert_eq!(name(7), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_document_set_today(doc, string("2026-12-25")), RUIN_CHANGED);
        assert_eq!(ruin_document_set_today(doc, string("Friday")), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_document_show_picker(doc, 1, day), RUIN_CHANGED);
        assert_eq!(ruin_document_show_picker(doc, 1, day), RUIN_UNCHANGED);
        assert_eq!(
            ruin_document_show_picker(doc, 1, code),
            RUIN_CHANGE_FAILED,
            "it has none"
        );
        let focused = ruin_capi::domain::ruin_document_focused(doc, 1);
        let said = ruin_document_attr(doc, focused, string("aria-label"));
        assert_eq!(text(said), "25 décembre 2026");
        ruin_document_free(doc);
    }
}

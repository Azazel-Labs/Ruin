//! C callers can combine retained markup and immediate UI without rebuilding or losing input.
#![cfg(feature = "im")]
#![allow(unsafe_code)]

use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{
    document::*, ffi::*, immediate::*, immediate_layout::*, immediate_widgets::*, input::*, markup::*, strings::*,
    theme::*, tree::*,
};
use std::ffi::{CStr, c_void};
use std::ptr;

fn s(s: &CStr) -> RuinStr {
    RuinStr {
        ptr: s.as_ptr(),
        len: RUIN_NUL,
    }
}
fn text(s: RuinStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: copies a freshly returned view before its owner is used again.
    String::from_utf8(unsafe { std::slice::from_raw_parts(s.ptr.cast(), s.len) }.to_vec()).unwrap()
}

struct State {
    button: RuinNode,
    label: RuinNode,
    clicks: usize,
    checked: bool,
    text: *mut RuinString,
    hide: bool,
    error: bool,
}

unsafe extern "C" fn body(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test passes a live State and the builder is scoped to this callback.
    unsafe {
        let state = &mut *data.cast::<State>();
        state.label = ruin_ui_text(ui, s(c"Immediate label")).node;
        if !state.hide {
            let r = ruin_ui_button(ui, s(c"Click###button"));
            state.button = r.node;
            state.clicks += usize::from(r.clicked);
        }
        ruin_ui_checkbox(ui, s(c"Enabled"), &mut state.checked);
        ruin_ui_input_text(ui, s(c"Name"), state.text);
        if state.error {
            ruin_ui_progress(ui, f32::NAN);
        }
    }
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the frame callback lends its builder to the synchronous nested callback.
    unsafe {
        ruin_ui_group(ui, Some(body), data);
    }
}

#[test]
fn markup_and_immediate_mode_share_input_and_incremental_rendering() {
    // SAFETY: all handles live until the frees below; strings and output/value pointers are valid.
    unsafe {
        let doc=ruin_document_from_html(c"<body><p id=\"retained\" data-empty=\"\">Retained <b>markup</b></p><input id=\"field\" value=\"before\"><div id=\"im\"></div></body>".as_ptr(),RUIN_NUL);
        let root = ruin_document_element(doc, c"im".as_ptr(), RUIN_NUL);
        let retained = ruin_document_element(doc, c"retained".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, root);
        assert!(!im.is_null());
        let mut state = State {
            button: 0,
            label: 0,
            clicks: 0,
            checked: false,
            text: ruin_string_new(c"one".as_ptr(), RUIN_NUL),
            hide: false,
            error: false,
        };
        let data = (&mut state as *mut State).cast();
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_ne!(ruin_document_update(doc, 600, 500, 1.0), RUIN_DAMAGE_ERROR);
        let button = state.button;
        let label = state.label;
        assert_eq!(text(ruin_document_text_content(doc, retained)), "Retained markup");
        let empty = ruin_document_attr(doc, retained, c"data-empty".as_ptr(), RUIN_NUL);
        assert!(!empty.ptr.is_null());
        assert_eq!(empty.len, 0);
        assert!(
            ruin_document_attr(doc, retained, c"missing".as_ptr(), RUIN_NUL)
                .ptr
                .is_null()
        );
        let field = ruin_document_element(doc, c"field".as_ptr(), RUIN_NUL);
        assert_eq!(
            ruin_document_set_value(doc, field, c"after".as_ptr(), RUIN_NUL),
            RUIN_CHANGED
        );
        assert_eq!(text(ruin_document_value(doc, field)), "after");
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        ruin_document_update(doc, 600, 500, 1.0);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_eq!(ruin_document_update(doc, 600, 500, 1.0), RUIN_DAMAGE_NONE);
        assert_eq!((state.button, state.label), (button, label));
        let mut rect = RuinRect::default();
        assert_eq!(ruin_document_element_rect(doc, button, &mut rect), RUIN_OK);
        ruin_document_pointer_down(
            doc,
            rect.x + rect.width / 2.0,
            rect.y + rect.height / 2.0,
            RUIN_BUTTON_PRIMARY,
        );
        ruin_document_pointer_up(
            doc,
            rect.x + rect.width / 2.0,
            rect.y + rect.height / 2.0,
            RUIN_BUTTON_PRIMARY,
        );
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_eq!(state.clicks, 1);
        ruin_document_update(doc, 600, 500, 1.0);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_eq!(state.clicks, 1, "input is consumed once");
        state.hide = true;
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_eq!(ruin_document_parent(doc, button), RUIN_NO_NODE);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_element(doc, c"retained".as_ptr(), RUIN_NUL), retained);
        assert!(text(ruin_im_problems(im)).is_empty());
        ruin_string_free(state.text);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

#[test]
fn frame_errors_wrong_documents_and_stale_roots_are_reported() {
    // SAFETY: all handles and strings remain live for their calls; no callback retains its builder.
    unsafe {
        let doc = ruin_document_from_html(c"<body><div id=\"im\"></div></body>".as_ptr(), RUIN_NUL);
        let other = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let root = ruin_document_element(doc, c"im".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, root);
        let mut state = State {
            button: 0,
            label: 0,
            clicks: 0,
            checked: false,
            text: ruin_string_new(ptr::null(), 0),
            hide: false,
            error: true,
        };
        let data = (&mut state as *mut State).cast();
        assert_eq!(ruin_im_frame(ptr::null_mut(), doc, Some(build), data), RUIN_ERROR_NULL);
        assert_eq!(ruin_im_frame(im, other, Some(build), data), RUIN_ERROR_STATE);
        assert_eq!(ruin_im_frame(im, doc, None, data), RUIN_ERROR_NULL);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_ERROR_RANGE);
        assert!(text(ruin_last_error()).contains("finite"));
        state.error = false;
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_eq!(ruin_document_remove(doc, root), RUIN_OK);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_ERROR_STATE);
        ruin_string_free(state.text);
        ruin_im_free(im);
        ruin_document_free(doc);
        ruin_document_free(other);
    }
}

#[test]
fn growable_strings_preserve_unicode_and_reject_invalid_utf8() {
    // SAFETY: buffers have their declared lengths and the string is used until freed.
    unsafe {
        let value = "漢字🙂".repeat(8192);
        let owned = ruin_string_new(value.as_ptr().cast(), value.len());
        assert_eq!(text(ruin_string_get(owned)), value);
        assert_eq!(ruin_string_set(owned, [0xffu8].as_ptr().cast(), 1), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_UTF8);
        assert_eq!(text(ruin_string_get(owned)), value);
        ruin_string_free(owned);
    }
}

#[test]
fn markup_scrolling_and_hit_tests_use_target_pixels() {
    // SAFETY: the document, strings and writable outputs stay live throughout each call.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style=\"margin:0\"><div id=\"scroll\" style=\"width:100px;height:50px;overflow:scroll\"><div id=\"child\" style=\"width:80px;height:200px\">Before <b>inside</b> after</div></div></body>".as_ptr(),
            RUIN_NUL,
        );
        assert!(!doc.is_null());
        assert_eq!(ruin_document_set_theme(doc, c"editor".as_ptr(), RUIN_NUL), RUIN_CHANGED);
        let scroll = ruin_document_element(doc, c"scroll".as_ptr(), RUIN_NUL);
        let child = ruin_document_element(doc, c"child".as_ptr(), RUIN_NUL);
        assert_ne!(ruin_document_update(doc, 400, 400, 2.0), RUIN_DAMAGE_ERROR);
        assert_eq!(text(ruin_document_text_content(doc, child)), "Before inside after");
        assert_eq!(ruin_document_scroll_to(doc, scroll, 0.0, 60.0), RUIN_CHANGED);
        assert_ne!(ruin_document_update(doc, 400, 400, 2.0), RUIN_DAMAGE_ERROR);
        let (mut x, mut y) = (-1.0, -1.0);
        assert_eq!(ruin_document_scroll_offset(doc, scroll, &mut x, &mut y), RUIN_OK);
        assert_eq!((x, y), (0.0, 60.0));
        assert_eq!(ruin_document_hit_test(doc, 40.0, 40.0), child);
        assert_ne!(ruin_document_scroll_to(doc, scroll, 0.0, 60.0), RUIN_CHANGED);
        assert_ne!(ruin_document_scroll_to(doc, scroll, 0.0, f32::NAN), RUIN_CHANGED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_free(doc);
    }
}

#[test]
fn multiline_rejects_invalid_strings_without_changing_the_value() {
    struct Args {
        value: *mut RuinString,
        label: RuinStr,
        response: RuinUiResponse,
    }
    unsafe extern "C" fn invalid(ui: *mut RuinUi, data: *mut c_void) {
        // SAFETY: the test supplies live Args and buffers; null handles and invalid UTF-8 are checked errors.
        unsafe {
            let args = &mut *data.cast::<Args>();
            args.response = ruin_ui_input_text_multiline(ui, args.label, args.value);
        }
    }
    // SAFETY: handles remain live until freed; the callback does not retain the builder.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, 0);
        let value = ruin_string_new(c"unchanged".as_ptr(), RUIN_NUL);
        let mut args = Args {
            value: ptr::null_mut(),
            label: s(c"Notes"),
            response: RuinUiResponse::default(),
        };
        assert_eq!(
            ruin_im_frame(im, doc, Some(invalid), (&mut args as *mut Args).cast()),
            RUIN_ERROR_NULL
        );
        assert_eq!(args.response.node, 0);
        let invalid_utf8 = [0xffu8];
        args.value = value;
        args.label = RuinStr {
            ptr: invalid_utf8.as_ptr().cast(),
            len: 1,
        };
        assert_eq!(
            ruin_im_frame(im, doc, Some(invalid), (&mut args as *mut Args).cast()),
            RUIN_ERROR_UTF8
        );
        assert_eq!(args.response.node, 0);
        assert_eq!(text(ruin_string_get(value)), "unchanged");
        assert!(text(ruin_im_problems(im)).is_empty());
        ruin_string_free(value);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

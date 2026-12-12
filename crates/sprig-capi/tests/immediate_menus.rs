//! Menu keyboard behavior through the exported C ABI and host input route.
#![allow(unsafe_code)]
use sprig_capi::{
    document::*, domain::*, ffi::*, immediate::*, immediate_layout::*, immediate_widgets::*, input::*, tree::*,
};
use std::ffi::{CStr, c_void};

fn s(text: &CStr) -> SprigStr {
    SprigStr {
        ptr: text.as_ptr(),
        len: SPRIG_NUL,
    }
}
#[derive(Default)]
struct State {
    first: SprigNode,
    checked: SprigNode,
    last: SprigNode,
    after: SprigNode,
    context_action: SprigNode,
    on: bool,
}
unsafe extern "C" fn items(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: the test owns State and each builder is scoped to its callback.
    unsafe {
        let state = &mut *data.cast::<State>();
        state.first = sprig_ui_menu_item(ui, s(c"First"), s(c"")).node;
        state.checked = sprig_ui_menu_check(ui, s(c"Checked"), s(c""), &mut state.on).node;
        state.last = sprig_ui_menu_item(ui, s(c"Last"), s(c"")).node;
    }
}
unsafe extern "C" fn menus(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: the builder is live for this synchronous callback.
    unsafe {
        sprig_ui_menu(ui, s(c"File"), Some(items), data);
    }
}
unsafe extern "C" fn context_items(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: the test owns State and the builder is borrowed only for this callback.
    unsafe {
        (*data.cast::<State>()).context_action = sprig_ui_menu_item(ui, s(c"Context"), s(c"")).node;
    }
}
unsafe extern "C" fn build(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: the test owns State and callbacks borrow the builder synchronously.
    unsafe {
        sprig_ui_menu_bar(ui, Some(menus), data);
        (*data.cast::<State>()).after = sprig_ui_button(ui, s(c"After")).node;
        sprig_ui_context_menu(ui, (*data.cast::<State>()).after, Some(context_items), data);
    }
}
unsafe fn step(im: *mut SprigIm, doc: *mut SprigDocument, state: &mut State) {
    // SAFETY: the test keeps both handles alive; State is exclusively borrowed through the callback.
    unsafe {
        for _ in 0..3 {
            assert_eq!(
                sprig_im_frame(im, doc, Some(build), (state as *mut State).cast()),
                SPRIG_OK
            );
            assert_ne!(sprig_document_update(doc, 500, 400, 1.0), SPRIG_DAMAGE_ERROR);
        }
    }
}
unsafe fn key(im: *mut SprigIm, doc: *mut SprigDocument, state: &mut State, key: &CStr) {
    // SAFETY: handles and key string are live; step borrows State only during callbacks.
    unsafe {
        for down in [true, false] {
            sprig_document_key(doc, key.as_ptr(), SPRIG_NUL, key.as_ptr(), SPRIG_NUL, down, false, 0);
        }
        step(im, doc, state);
    }
}
#[test]
fn menus_accept_host_keys_and_deliver_check_activation_once() {
    // SAFETY: all handles are used only until their frees below; no callback retains any borrow.
    unsafe {
        let doc = sprig_document_from_html(c"<body><div id=ui></div></body>".as_ptr(), SPRIG_NUL);
        let root = sprig_document_element(doc, c"ui".as_ptr(), SPRIG_NUL);
        let im = sprig_im_new(doc, root);
        let mut state = State::default();
        step(im, doc, &mut state);
        let bar = sprig_document_first_child(doc, root);
        let menu = sprig_document_first_child(doc, bar);
        let head = sprig_document_first_child(doc, menu);
        assert!(sprig_document_focus(doc, 1, head));
        key(im, doc, &mut state, c"ArrowDown");
        assert_eq!(sprig_document_focused(doc, 1), state.first);
        // A committed prefix and Enter can arrive before the immediate frame.
        sprig_document_text(doc, c"ch".as_ptr(), SPRIG_NUL);
        use sprig_capi::events::*;
        let mut event = SprigEvent::default();
        assert!(sprig_document_event(
            doc,
            sprig_document_event_count(doc) - 1,
            &mut event
        ));
        assert_eq!(event.kind, SPRIG_EVENT_TEXT);
        assert_eq!(event.node, state.first);
        assert_eq!(
            std::slice::from_raw_parts(event.text.cast::<u8>(), event.text_len),
            b"ch"
        );
        sprig_document_key(
            doc,
            c"Enter".as_ptr(),
            SPRIG_NUL,
            c"Enter".as_ptr(),
            SPRIG_NUL,
            true,
            false,
            0,
        );
        let count = sprig_document_event_count(doc);
        assert!(sprig_document_event(doc, count - 2, &mut event));
        assert_eq!((event.kind, event.key), (SPRIG_EVENT_KEY, SPRIG_NAV_ENTER));
        step(im, doc, &mut state);
        assert!(state.on);
        assert_eq!(sprig_document_focused(doc, 1), head);
        key(im, doc, &mut state, c"ArrowUp");
        assert_eq!(sprig_document_focused(doc, 1), state.last);
        key(im, doc, &mut state, c"Tab");
        assert_eq!(sprig_document_focused(doc, 1), state.after);
        sprig_document_set_input_user(doc, 2);
        for name in [c"ContextMenu", c"F10"] {
            sprig_document_focus(doc, 2, state.after);
            assert_eq!(sprig_document_focused(doc, 2), state.after);
            let mods = if name == c"F10" { SPRIG_MOD_SHIFT } else { 0 };
            sprig_document_key(
                doc,
                name.as_ptr(),
                SPRIG_NUL,
                name.as_ptr(),
                SPRIG_NUL,
                true,
                false,
                mods,
            );
            step(im, doc, &mut state);
            assert_eq!(sprig_document_focused(doc, 2), state.context_action);
            assert_eq!(sprig_document_focused(doc, 1), state.after);
            key(im, doc, &mut state, c"Escape");
            assert_eq!(sprig_document_focused(doc, 2), state.after);
        }
        assert_eq!(sprig_im_problems(im).len, 0);
        sprig_im_free(im);
        sprig_document_free(doc);
    }
}

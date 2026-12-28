//! Menu keyboard behavior through the exported C ABI and host input route.
#![cfg(feature = "im")]
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{
    document::*, domain::*, ffi::*, immediate::*, immediate_layout::*, immediate_widgets::*, input::*, tree::*,
};
use std::ffi::{CStr, c_void};

fn s(text: &CStr) -> RuinStr {
    RuinStr {
        ptr: text.as_ptr(),
        len: RUIN_NUL,
    }
}
#[derive(Default)]
struct State {
    first: RuinNode,
    checked: RuinNode,
    last: RuinNode,
    after: RuinNode,
    context_action: RuinNode,
    on: bool,
}
unsafe extern "C" fn items(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test owns State and each builder is scoped to its callback.
    unsafe {
        let state = &mut *data.cast::<State>();
        state.first = ruin_ui_menu_item(ui, s(c"First"), s(c"")).node;
        state.checked = ruin_ui_menu_check(ui, s(c"Checked"), s(c""), &mut state.on).node;
        state.last = ruin_ui_menu_item(ui, s(c"Last"), s(c"")).node;
    }
}
unsafe extern "C" fn menus(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the builder is live for this synchronous callback.
    unsafe {
        ruin_ui_menu(ui, s(c"File"), Some(items), data);
    }
}
unsafe extern "C" fn context_items(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test owns State and the builder is borrowed only for this callback.
    unsafe {
        (*data.cast::<State>()).context_action = ruin_ui_menu_item(ui, s(c"Context"), s(c"")).node;
    }
}
unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test owns State and callbacks borrow the builder synchronously.
    unsafe {
        ruin_ui_menu_bar(ui, Some(menus), data);
        (*data.cast::<State>()).after = ruin_ui_button(ui, s(c"After")).node;
        ruin_ui_context_menu(ui, (*data.cast::<State>()).after, Some(context_items), data);
    }
}
unsafe fn step(im: *mut RuinIm, doc: *mut RuinDocument, state: &mut State) {
    // SAFETY: the test keeps both handles alive; State is exclusively borrowed through the callback.
    unsafe {
        for _ in 0..3 {
            assert_eq!(
                ruin_im_frame(im, doc, Some(build), (state as *mut State).cast()),
                RUIN_OK
            );
            assert_ne!(ruin_document_update(doc, 500, 400, 1.0), RUIN_DAMAGE_ERROR);
        }
    }
}
unsafe fn key(im: *mut RuinIm, doc: *mut RuinDocument, state: &mut State, key: &CStr) {
    // SAFETY: handles and key string are live; step borrows State only during callbacks.
    unsafe {
        for down in [true, false] {
            ruin_document_key(
                doc,
                key.as_ptr(),
                RUIN_NUL,
                key.as_ptr(),
                RUIN_NUL,
                if down { RUIN_PRESS_DOWN } else { RUIN_PRESS_UP },
                0,
            );
        }
        step(im, doc, state);
    }
}
#[test]
fn menus_accept_host_keys_and_deliver_check_activation_once() {
    // SAFETY: all handles are used only until their frees below; no callback retains any borrow.
    unsafe {
        let doc = ruin_document_from_html(c"<body><div id=ui></div></body>".as_ptr(), RUIN_NUL);
        let root = ruin_document_element(doc, c"ui".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, root);
        let mut state = State::default();
        step(im, doc, &mut state);
        let bar = ruin_document_first_child(doc, root);
        let menu = ruin_document_first_child(doc, bar);
        let head = ruin_document_first_child(doc, menu);
        assert_eq!(ruin_document_focus(doc, 1, head), RUIN_CHANGED);
        key(im, doc, &mut state, c"ArrowDown");
        assert_eq!(ruin_document_focused(doc, 1), state.first);
        // A committed prefix and Enter can arrive before the immediate frame.
        ruin_document_text(doc, c"ch".as_ptr(), RUIN_NUL);
        use ruin_capi::events::*;
        let mut event = RuinEvent::default();
        assert!(ruin_document_event(doc, ruin_document_event_count(doc) - 1, &mut event));
        assert_eq!(event.kind, RUIN_EVENT_TEXT);
        assert_eq!(event.node, state.first);
        assert_eq!(
            std::slice::from_raw_parts(event.text.cast::<u8>(), event.text_len),
            b"ch"
        );
        ruin_document_key(
            doc,
            c"Enter".as_ptr(),
            RUIN_NUL,
            c"Enter".as_ptr(),
            RUIN_NUL,
            RUIN_PRESS_DOWN,
            0,
        );
        let count = ruin_document_event_count(doc);
        assert!(ruin_document_event(doc, count - 2, &mut event));
        assert_eq!((event.kind, event.key), (RUIN_EVENT_KEY, RUIN_NAV_ENTER));
        step(im, doc, &mut state);
        assert!(state.on);
        assert_eq!(ruin_document_focused(doc, 1), head);
        key(im, doc, &mut state, c"ArrowUp");
        assert_eq!(ruin_document_focused(doc, 1), state.last);
        key(im, doc, &mut state, c"Tab");
        assert_eq!(ruin_document_focused(doc, 1), state.after);
        ruin_document_set_input_user(doc, 2);
        for name in [c"ContextMenu", c"F10"] {
            ruin_document_focus(doc, 2, state.after);
            assert_eq!(ruin_document_focused(doc, 2), state.after);
            let mods = if name == c"F10" { RUIN_MOD_SHIFT } else { 0 };
            ruin_document_key(
                doc,
                name.as_ptr(),
                RUIN_NUL,
                name.as_ptr(),
                RUIN_NUL,
                RUIN_PRESS_DOWN,
                mods,
            );
            step(im, doc, &mut state);
            assert_eq!(ruin_document_focused(doc, 2), state.context_action);
            assert_eq!(ruin_document_focused(doc, 1), state.after);
            key(im, doc, &mut state, c"Escape");
            assert_eq!(ruin_document_focused(doc, 2), state.after);
        }
        assert_eq!(ruin_im_problems(im).len, 0);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

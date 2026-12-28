#![cfg(feature = "im")]
#![allow(unsafe_code)]

use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{document::*, domain::*, ffi::*, immediate::*, immediate_spin::*, input::*, tree::*};
use std::{ffi::c_void, ptr};

struct State {
    value: f64,
    node: RuinNode,
    changed: bool,
    invalid: bool,
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test passes a live State for the callback and uses the scoped builder synchronously.
    unsafe {
        let state = &mut *data.cast::<State>();
        let spec = RuinSpinSpec {
            step: if state.invalid { 0.0 } else { 0.5 },
            min: 0.0,
            max: 10.0,
            decimals: 1,
        };
        let response = ruin_ui_spin(
            ui,
            RuinStr {
                ptr: c"Number".as_ptr(),
                len: RUIN_NUL,
            },
            &mut state.value,
            spec,
        );
        state.node = response.node;
        state.changed = response.changed;
    }
}

#[test]
fn c_spin_box_clicks_types_reuses_and_rejects_invalid_settings() {
    // SAFETY: pointers are live for each call; callback userdata and output storage remain exclusively owned.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, RUIN_NO_NODE);
        let mut state = State {
            value: 2.0,
            node: 0,
            changed: false,
            invalid: false,
        };
        let data = (&mut state as *mut State).cast();
        assert_eq!(ruin_ui_spin_defaults().step, 1.0);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_ne!(ruin_document_update(doc, 400, 200, 1.0), RUIN_DAMAGE_ERROR);
        let control = ruin_document_first_child(doc, state.node);
        let field = ruin_document_first_child(doc, control);
        let buttons = ruin_document_next_sibling(doc, field);
        let increase = ruin_document_first_child(doc, buttons);
        let mut rect = RuinRect::default();
        assert_eq!(ruin_document_element_rect(doc, increase, &mut rect), RUIN_OK);
        assert!(rect.width > 0.0 && rect.height > 0.0);
        let (x, y) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert!(state.changed);
        assert_eq!(state.value, 2.5);
        ruin_document_update(doc, 400, 200, 1.0);
        assert_eq!(ruin_document_focus(doc, 1, field), RUIN_CHANGED);
        // Select all through the same native key path a C host uses.
        ruin_document_key(
            doc,
            c"a".as_ptr(),
            RUIN_NUL,
            c"KeyA".as_ptr(),
            RUIN_NUL,
            RUIN_PRESS_DOWN,
            RUIN_MOD_CTRL,
        );
        ruin_document_key(
            doc,
            c"a".as_ptr(),
            RUIN_NUL,
            c"KeyA".as_ptr(),
            RUIN_NUL,
            RUIN_PRESS_UP,
            0,
        );
        ruin_document_text(doc, c"4.74".as_ptr(), RUIN_NUL);
        for down in [true, false] {
            ruin_document_key(
                doc,
                c"Enter".as_ptr(),
                RUIN_NUL,
                ptr::null(),
                0,
                if down { RUIN_PRESS_DOWN } else { RUIN_PRESS_UP },
                0,
            );
        }
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert_eq!(state.value, 4.7);
        assert!(state.changed);
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
        assert!(!state.changed, "the C frame consumes events only once");
        state.invalid = true;
        assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_ERROR_RANGE);
        assert_eq!(state.value, 4.7);
        assert_eq!(state.node, RUIN_NO_NODE);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

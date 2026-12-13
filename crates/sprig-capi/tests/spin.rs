#![allow(unsafe_code)]

use sprig_capi::{document::*, domain::*, ffi::*, immediate::*, immediate_spin::*, input::*, tree::*};
use std::{ffi::c_void, ptr};

struct State {
    value: f64,
    node: SprigNode,
    changed: bool,
    invalid: bool,
}

unsafe extern "C" fn build(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: the test passes a live State for the callback and uses the scoped builder synchronously.
    unsafe {
        let state = &mut *data.cast::<State>();
        let spec = SprigSpinSpec {
            step: if state.invalid { 0.0 } else { 0.5 },
            min: 0.0,
            max: 10.0,
            decimals: 1,
        };
        let response = sprig_ui_spin(
            ui,
            SprigStr {
                ptr: c"Number".as_ptr(),
                len: SPRIG_NUL,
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
        let doc = sprig_document_from_html(c"<body></body>".as_ptr(), SPRIG_NUL);
        let im = sprig_im_new(doc, SPRIG_NO_NODE);
        let mut state = State {
            value: 2.0,
            node: 0,
            changed: false,
            invalid: false,
        };
        let data = (&mut state as *mut State).cast();
        assert_eq!(sprig_ui_spin_defaults().step, 1.0);
        assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_OK);
        assert_ne!(sprig_document_update(doc, 400, 200, 1.0), SPRIG_DAMAGE_ERROR);
        let control = sprig_document_first_child(doc, state.node);
        let field = sprig_document_first_child(doc, control);
        let buttons = sprig_document_next_sibling(doc, field);
        let increase = sprig_document_first_child(doc, buttons);
        let mut rect = SprigRect::default();
        assert_eq!(sprig_document_element_rect(doc, increase, &mut rect), SPRIG_OK);
        assert!(rect.width > 0.0 && rect.height > 0.0);
        let (x, y) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        sprig_document_pointer_down(doc, x, y, SPRIG_BUTTON_PRIMARY);
        sprig_document_pointer_up(doc, x, y, SPRIG_BUTTON_PRIMARY);
        assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_OK);
        assert!(state.changed);
        assert_eq!(state.value, 2.5);
        sprig_document_update(doc, 400, 200, 1.0);
        assert!(sprig_document_focus(doc, 1, field));
        // Select all through the same native key path a C host uses.
        sprig_document_key(
            doc,
            c"a".as_ptr(),
            SPRIG_NUL,
            c"KeyA".as_ptr(),
            SPRIG_NUL,
            true,
            false,
            SPRIG_MOD_CTRL,
        );
        sprig_document_key(
            doc,
            c"a".as_ptr(),
            SPRIG_NUL,
            c"KeyA".as_ptr(),
            SPRIG_NUL,
            false,
            false,
            0,
        );
        sprig_document_text(doc, c"4.74".as_ptr(), SPRIG_NUL);
        for down in [true, false] {
            sprig_document_key(doc, c"Enter".as_ptr(), SPRIG_NUL, ptr::null(), 0, down, false, 0);
        }
        assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_OK);
        assert_eq!(state.value, 4.7);
        assert!(state.changed);
        assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_OK);
        assert!(!state.changed, "the C frame consumes events only once");
        state.invalid = true;
        assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_ERROR_RANGE);
        assert_eq!(state.value, 4.7);
        assert_eq!(state.node, SPRIG_NO_NODE);
        sprig_im_free(im);
        sprig_document_free(doc);
    }
}

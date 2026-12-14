#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, immediate::*, immediate_dock::*, immediate_widgets::*, input::*, strings::*};
use std::ffi::{CStr, c_void};

fn s(value: &CStr) -> SprigStr {
    SprigStr {
        ptr: value.as_ptr(),
        len: SPRIG_NUL,
    }
}

/// What the frame builds from, and what it saw.
struct State {
    layout: *mut SprigString,
    names: Vec<String>,
    response: SprigUiResponse,
}

unsafe extern "C" fn panel(ui: *mut SprigUi, name: SprigStr, data: *mut c_void) {
    // SAFETY: data is the live State, and name is readable for its length and NUL-terminated.
    unsafe {
        let state = data.cast::<State>();
        let bytes = std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len);
        assert_eq!(*name.ptr.add(name.len), 0);
        (*state).names.push(String::from_utf8(bytes.to_vec()).unwrap());
        sprig_ui_text(ui, name);
    }
}

unsafe extern "C" fn build(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: data is the live State; the dock borrows only the layout string, which the panels don't touch.
    unsafe {
        let state = data.cast::<State>();
        (*state).response = sprig_ui_dock(ui, s(c"dock"), (*state).layout, Some(panel), data);
    }
}

unsafe fn text(layout: *mut SprigString) -> String {
    // SAFETY: the caller gives a live string; the view is copied before the next call.
    unsafe {
        let v = sprig_string_get(layout);
        String::from_utf8(std::slice::from_raw_parts(v.ptr.cast::<u8>(), v.len).to_vec()).unwrap()
    }
}

#[test]
fn a_dock_builds_its_shown_panels_and_writes_back_what_the_user_changes() {
    // SAFETY: the document, context, string and state stay live for all the calls below.
    unsafe {
        let doc = sprig_document_from_html(c"<body></body>".as_ptr(), SPRIG_NUL);
        let im = sprig_im_new(doc, 0);
        let start = c"h0.5([A|B],[C])";
        let layout = sprig_string_new(start.as_ptr(), SPRIG_NUL);
        let mut state = State {
            layout,
            names: Vec::new(),
            response: SprigUiResponse::default(),
        };
        let data = (&raw mut state).cast();
        let frame = |state: *mut State| {
            (*state).names.clear();
            assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_OK);
            assert_ne!(sprig_document_update(doc, 800, 600, 1.0), SPRIG_DAMAGE_ERROR);
        };
        frame(&raw mut state);
        frame(&raw mut state);
        assert_eq!(state.names, ["A", "C"], "only the shown panels are built");
        assert!(!state.response.changed);

        // Tab A, at the dock's top left, dragged onto the right edge of C's stack.
        let mut r = SprigRect::default();
        assert_eq!(
            sprig_document_element_rect(doc, state.response.node, &raw mut r),
            SPRIG_OK
        );
        let (from, to) = ((r.x + 12.0, r.y + 10.0), (r.x + r.width - 10.0, r.y + r.height * 0.5));
        sprig_document_pointer_down(doc, from.0, from.1, 0);
        frame(&raw mut state);
        sprig_document_pointer_move(doc, (from.0 + to.0) / 2.0, to.1);
        frame(&raw mut state);
        sprig_document_pointer_move(doc, to.0, to.1);
        frame(&raw mut state);
        sprig_document_pointer_up(doc, to.0, to.1, 0);
        frame(&raw mut state);
        assert!(state.response.changed);
        assert_eq!(text(layout), "h0.5([B],h0.5([C],[A]))");
        frame(&raw mut state);
        assert_eq!(state.names, ["B", "C", "A"]);

        // The host sets a layout of its own.
        let reset = c"v0.3([*A|B|C],[D])";
        assert_eq!(sprig_string_set(layout, reset.as_ptr(), SPRIG_NUL), SPRIG_OK);
        frame(&raw mut state);
        assert_eq!(state.names, ["A", "D"]);

        // A string that isn't a layout fails, saying so.
        let bad = c"h0.5([A]";
        assert_eq!(sprig_string_set(layout, bad.as_ptr(), SPRIG_NUL), SPRIG_OK);
        assert_eq!(sprig_im_frame(im, doc, Some(build), data), SPRIG_ERROR_FORMAT);
        sprig_string_free(layout);
        sprig_im_free(im);
        sprig_document_free(doc);
    }
}

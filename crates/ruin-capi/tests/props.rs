//! Property grids from C: the host keeps the divider and the search, and hears of resets.
#![cfg(feature = "im")]
#![allow(unsafe_code)]

use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{document::*, ffi::*, immediate::*, immediate_layout::*, immediate_props::*, input::*};
use ruin_capi::{immediate_widgets::*, strings::*, tree::*};
use std::ffi::{CStr, c_void};
use std::ptr;

fn text(s: &'static CStr) -> RuinStr {
    RuinStr {
        ptr: s.as_ptr(),
        len: RUIN_NUL,
    }
}

const NONE: RuinStr = RuinStr {
    ptr: ptr::null(),
    len: 0,
};

struct State {
    view: RuinPropsView,
    speed: f32,
    fog: bool,
    /// The nodes of the values built this frame: speed's, fog's and the one under it.
    built: Vec<RuinNode>,
    wide: u32,
}

fn prop(name: &'static CStr) -> RuinProp {
    RuinProp {
        name: text(name),
        tip: NONE,
        when: ptr::null_mut(),
        has_default: false,
        modified: false,
        disabled: false,
        mixed: false,
    }
}

unsafe extern "C" fn speed(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test passes a live State for the callback and uses the scoped builder synchronously.
    unsafe {
        let s = &mut *data.cast::<State>();
        let r = ruin_ui_drag(ui, text(c"##speed"), &mut s.speed, ruin_ui_drag_defaults());
        s.built.push(r.node);
    }
}

unsafe extern "C" fn label(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: as above.
    unsafe {
        let s = &mut *data.cast::<State>();
        s.built.push(ruin_ui_text(ui, text(c"thick")).node);
    }
}

unsafe extern "C" fn under(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: as above.
    unsafe {
        assert_eq!(ruin_ui_prop(ui, text(c"Density"), Some(label), data), RUIN_OK);
    }
}

unsafe extern "C" fn wide(_: *mut RuinUi, data: *mut c_void) {
    // SAFETY: as above.
    unsafe { (*data.cast::<State>()).wide += 1 };
}

unsafe extern "C" fn rows(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: as above.
    unsafe {
        let s = data.cast::<State>();
        let row = RuinProp {
            has_default: true,
            modified: (*s).speed != 1.0,
            tip: text(c"Meters a second"),
            ..prop(c"Speed")
        };
        let mut reset = false;
        assert_eq!(ruin_ui_prop_row(ui, &row, Some(speed), data, &mut reset), RUIN_OK);
        if reset {
            (*s).speed = 1.0;
        }
        let row = RuinProp {
            when: &raw mut (*s).fog,
            ..prop(c"Fog")
        };
        assert_eq!(ruin_ui_default_open(ui), RUIN_OK);
        let r = ruin_ui_prop_node(ui, &row, Some(label), Some(under), data, ptr::null_mut());
        assert_eq!(r, RUIN_OK);
        assert_eq!(ruin_ui_prop_wide(ui, Some(wide), data), RUIN_OK);
        assert_eq!(ruin_ui_prop_group_closed(ui, text(c"More"), Some(wide), data), RUIN_OK);
    }
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: as above; the view is copied out, so the callback's use of the state doesn't overlap it.
    unsafe {
        let s = data.cast::<State>();
        (*s).built.clear();
        let mut view = (*s).view;
        ruin_ui_props_bar(ui, &mut view);
        ruin_ui_props_view(ui, &mut view, Some(rows), data);
        (*s).view = view;
    }
}

fn rect(doc: *mut RuinDocument, node: RuinNode) -> RuinRect {
    let mut r = RuinRect::default();
    // SAFETY: the document is live and the rectangle writable.
    unsafe { ruin_document_element_rect(doc, node, &mut r) };
    r
}

#[test]
fn c_keeps_the_divider_and_the_search() {
    // SAFETY: pointers are live for each call; callback userdata and output storage remain exclusively owned.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, RUIN_NO_NODE);
        let filter = ruin_string_new(c"".as_ptr(), RUIN_NUL);
        let mut s = State {
            view: RuinPropsView {
                split: 0.0,
                modified_only: false,
                filter,
            },
            speed: 3.0,
            fog: true,
            built: Vec::new(),
            wide: 0,
        };
        let data: *mut c_void = (&raw mut s).cast();
        let step = || {
            let r = ruin_im_frame(im, doc, Some(build), data);
            assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
            r
        };
        assert_eq!(step(), RUIN_OK);
        assert_eq!(
            ((*data.cast::<State>()).built.len(), (*data.cast::<State>()).wide),
            (3, 1)
        );
        // The divider ends where the value's cell starts: pressed there, it's the host's from then on.
        let cell = |i: usize| rect(doc, ruin_document_parent(doc, (&(*data.cast::<State>()).built)[i]));
        let (from, y) = (cell(0).x - 1.0, cell(0).y + 8.0);
        assert_eq!(cell(2).x, cell(0).x, "a row further in parts at the same place");
        ruin_document_pointer_down(doc, from, y, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_move(doc, 240.0, y);
        ruin_document_pointer_up(doc, 240.0, y, RUIN_BUTTON_PRIMARY);
        assert_eq!(step(), RUIN_OK);
        let split = (*data.cast::<State>()).view.split;
        assert!(split > 0.55 && split < 0.65, "{split}");
        assert!(cell(0).x > from + 40.0 && cell(2).x == cell(0).x);
        // The arrow at the row's end asks for the default.
        let r = cell(0);
        let at = (r.x + r.width - 10.0, r.y + r.height / 2.0);
        ruin_document_pointer_down(doc, at.0, at.1, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, at.0, at.1, RUIN_BUTTON_PRIMARY);
        assert_eq!(step(), RUIN_OK);
        assert_eq!((*data.cast::<State>()).speed, 1.0);
        // A search leaves the rows out of the page.
        assert_eq!(ruin_string_set(filter, c"dens".as_ptr(), RUIN_NUL), RUIN_CHANGED);
        assert_eq!(step(), RUIN_OK);
        assert_eq!(cell(0).width, 0.0);
        assert!(cell(2).width > 0.0);
        (*data.cast::<State>()).view.split = 2.0;
        assert_eq!(step(), RUIN_ERROR_RANGE);
        ruin_string_free(filter);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

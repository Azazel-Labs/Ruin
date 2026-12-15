//! C callers say where in their code widgets and nodes are built, for the inspector.
#![allow(unsafe_code)]

use sprig_capi::{document::*, ffi::*, immediate::*, immediate_widgets::*, site::*};
use std::ffi::{CStr, c_void};

fn s(s: &CStr) -> SprigStr {
    SprigStr {
        ptr: s.as_ptr(),
        len: SPRIG_NUL,
    }
}

fn text(s: SprigStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: copies a freshly returned view before its owner is used again.
    String::from_utf8(unsafe { std::slice::from_raw_parts(s.ptr.cast(), s.len) }.to_vec()).unwrap()
}

#[derive(Default)]
struct Built {
    placed: SprigNode,
    unplaced: SprigNode,
}

unsafe extern "C" fn build(ui: *mut SprigUi, data: *mut c_void) {
    // SAFETY: the test passes a live Built and the builder is scoped to this callback.
    unsafe {
        let built = &mut *data.cast::<Built>();
        let site = SprigSite {
            file: c"menu.c".as_ptr(),
            line: 42,
            column: 0,
            function: c"draw_menu".as_ptr(),
        };
        assert_eq!(sprig_ui_site(ui, site), SPRIG_OK);
        built.placed = sprig_ui_button(ui, s(c"Placed")).node;
        built.unplaced = sprig_ui_button(ui, s(c"Unplaced")).node;
    }
}

#[test]
fn widgets_and_nodes_built_from_c_say_where() {
    // SAFETY: all handles live until the frees below; strings and outputs are valid.
    unsafe {
        let doc = sprig_document_from_html(c"<body><div id=\"im\"></div></body>".as_ptr(), SPRIG_NUL);
        let root = sprig_document_element(doc, c"im".as_ptr(), SPRIG_NUL);
        let im = sprig_im_new(doc, root);
        let mut built = Built::default();
        assert_eq!(
            sprig_im_frame(im, doc, Some(build), (&mut built as *mut Built).cast()),
            SPRIG_OK
        );
        let (mut line, mut column) = (0, 0);
        let file = text(sprig_document_site(doc, built.placed, &mut line, &mut column));
        assert_eq!((file.as_str(), line, column), ("menu.c", 42, 0));
        // A widget given no site records none, not the binding's own place in Rust.
        assert_eq!(
            text(sprig_document_site(doc, built.unplaced, &mut line, &mut column)),
            ""
        );
        assert_eq!((line, column), (0, 0));
        // Any node, as retained code builds them.
        let site = SprigSite {
            file: c"hud.cpp".as_ptr(),
            line: 7,
            column: 12,
            function: std::ptr::null(),
        };
        assert_eq!(sprig_document_set_site(doc, root, site), SPRIG_OK);
        assert_eq!(text(sprig_document_site(doc, root, &mut line, &mut column)), "hud.cpp");
        assert_eq!((line, column), (7, 12));
        let bad = SprigSite {
            file: std::ptr::null(),
            ..site
        };
        assert_eq!(sprig_document_set_site(doc, root, bad), SPRIG_ERROR_NULL);
        sprig_im_free(im);
        sprig_document_free(doc);
    }
}

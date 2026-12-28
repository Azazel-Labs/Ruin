//! C callers say where in their code widgets and nodes are built, for the inspector.
#![cfg(feature = "im")]
#![allow(unsafe_code)]

use ruin_capi::{document::*, ffi::*, immediate::*, immediate_site::*, immediate_widgets::*, site::*, tree::*};
use std::ffi::{CStr, c_void};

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

#[derive(Default)]
struct Built {
    placed: RuinNode,
    unplaced: RuinNode,
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test passes a live Built and the builder is scoped to this callback.
    unsafe {
        let built = &mut *data.cast::<Built>();
        let site = RuinSite {
            file: c"menu.c".as_ptr(),
            line: 42,
            column: 0,
            function: c"draw_menu".as_ptr(),
        };
        assert_eq!(ruin_ui_site(ui, site), RUIN_OK);
        built.placed = ruin_ui_button(ui, s(c"Placed")).node;
        built.unplaced = ruin_ui_button(ui, s(c"Unplaced")).node;
    }
}

#[test]
fn widgets_and_nodes_built_from_c_say_where() {
    // SAFETY: all handles live until the frees below; strings and outputs are valid.
    unsafe {
        let doc = ruin_document_from_html(c"<body><div id=\"im\"></div></body>".as_ptr(), RUIN_NUL);
        let root = ruin_document_element(doc, c"im".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, root);
        let mut built = Built::default();
        assert_eq!(
            ruin_im_frame(im, doc, Some(build), (&mut built as *mut Built).cast()),
            RUIN_OK
        );
        let (mut line, mut column) = (0, 0);
        let file = text(ruin_document_site(doc, built.placed, &mut line, &mut column));
        assert_eq!((file.as_str(), line, column), ("menu.c", 42, 0));
        // A widget given no site records none, not the binding's own place in Rust.
        assert_eq!(
            text(ruin_document_site(doc, built.unplaced, &mut line, &mut column)),
            ""
        );
        assert_eq!((line, column), (0, 0));
        // Any node, as retained code builds them.
        let site = RuinSite {
            file: c"hud.cpp".as_ptr(),
            line: 7,
            column: 12,
            function: std::ptr::null(),
        };
        assert_eq!(ruin_document_set_site(doc, root, site), RUIN_OK);
        assert_eq!(text(ruin_document_site(doc, root, &mut line, &mut column)), "hud.cpp");
        assert_eq!((line, column), (7, 12));
        let bad = RuinSite {
            file: std::ptr::null(),
            ..site
        };
        assert_eq!(ruin_document_set_site(doc, root, bad), RUIN_ERROR_NULL);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

#[test]
fn whats_wrong_with_a_node_made_from_c_is_told_at_its_site() {
    // SAFETY: the document lives until it's freed below; strings and attributes are valid.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let attr = |name: &'static CStr, value: &'static CStr| RuinAttr {
            name: name.as_ptr(),
            name_len: RUIN_NUL,
            value: value.as_ptr(),
            value_len: RUIN_NUL,
        };
        let attrs = [attr(c"clas", c"x"), attr(c"style", c"colr: red")];
        let body = ruin_document_body(doc);
        let node = ruin_document_create_element(doc, body, RUIN_NO_NODE, c"div".as_ptr(), RUIN_NUL, attrs.as_ptr(), 2);
        let site = RuinSite {
            file: c"menu.lua".as_ptr(),
            line: 7,
            column: 0,
            function: std::ptr::null(),
        };
        assert_eq!(ruin_document_set_site(doc, node, site), RUIN_OK);
        ruin_document_update(doc, 400, 240, 1.0);
        let told = text(ruin_document_diagnostics(doc));
        assert!(told.contains("menu.lua:7:1: warning[unknown-attribute]"), "{told}");
        assert!(told.contains("menu.lua:7:1: error[unknown-property]"), "{told}");
        ruin_document_free(doc);
    }
}

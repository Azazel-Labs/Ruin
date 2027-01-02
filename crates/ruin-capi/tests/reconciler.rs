//! A front end in C says its page again and again, and only what differs changes.
#![allow(unsafe_code)]

use std::ptr::null;

use ruin_capi::{document::*, ffi::*, reconciler::*, site::*, tree::*};

const NOWHERE: RuinSite = RuinSite {
    file: null(),
    line: 0,
    column: 0,
    function: null(),
};

fn s(s: &str) -> RuinStr {
    RuinStr::of(s)
}

fn read(s: RuinStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: copies a freshly returned view before its owner is used again.
    String::from_utf8(unsafe { std::slice::from_raw_parts(s.ptr.cast(), s.len) }.to_vec()).unwrap()
}

fn attr(name: &str, value: &str) -> RuinAttr {
    RuinAttr {
        name: s(name),
        value: s(value),
    }
}

fn element(tag: &str) -> RuinElement {
    RuinElement {
        tag: s(tag),
        key: RuinStr::EMPTY,
        attrs: null(),
        attr_count: 0,
        site: NOWHERE,
    }
}

fn page(html: &str) -> (*mut RuinDocument, *mut RuinReconciler) {
    // SAFETY: the page is readable, and the document live.
    unsafe {
        let doc = ruin_document_from_html(s(html));
        let r = ruin_reconciler_new(doc, RUIN_NO_NODE);
        assert!(!r.is_null());
        (doc, r)
    }
}

/// Builds a list of `items`, and returns what changed and the items' nodes.
unsafe fn list(r: *mut RuinReconciler, doc: *mut RuinDocument, items: &[&str]) -> (RuinChange, Vec<RuinNode>) {
    // SAFETY: the caller's handles are live, and all that's named is readable.
    unsafe {
        assert_eq!(ruin_reconciler_begin(r, doc), RUIN_OK);
        let attrs = [attr("class", "shop")];
        let ul = RuinElement {
            attrs: attrs.as_ptr(),
            attr_count: 1,
            ..element("ul")
        };
        assert_ne!(ruin_reconciler_open(r, doc, &ul), RUIN_NO_NODE);
        let mut nodes = Vec::new();
        for item in items {
            let li = RuinElement {
                key: s(item),
                ..element("li")
            };
            nodes.push(ruin_reconciler_open(r, doc, &li));
            assert_ne!(ruin_reconciler_text(r, doc, s(item)), RUIN_NO_NODE);
            assert_eq!(ruin_reconciler_close(r, doc), RUIN_OK);
        }
        assert_eq!(ruin_reconciler_close(r, doc), RUIN_OK);
        (ruin_reconciler_end(r, doc), nodes)
    }
}

#[test]
fn a_page_said_again_changes_only_what_differs() {
    // SAFETY: the handles live until they're freed below.
    unsafe {
        let (doc, r) = page("<body></body>");
        let (changed, first) = list(r, doc, &["sword", "potion", "shield"]);
        assert_eq!(changed, RUIN_CHANGED);
        assert_eq!(
            list(r, doc, &["sword", "potion", "shield"]),
            (RUIN_UNCHANGED, first.clone())
        );
        let (changed, moved) = list(r, doc, &["shield", "sword"]);
        assert_eq!((changed, moved), (RUIN_CHANGED, vec![first[2], first[0]]));
        assert_eq!(ruin_document_parent(doc, first[1]), RUIN_NO_NODE);
        assert_eq!(read(ruin_reconciler_diagnostics(r, doc)), "");
        assert_eq!(read(ruin_document_diagnostics(doc)), "");

        // Given up halfway, what was there stays.
        assert_eq!(ruin_reconciler_begin(r, doc), RUIN_OK);
        assert_ne!(ruin_reconciler_open(r, doc, &element("ul")), RUIN_NO_NODE);
        assert_eq!(ruin_reconciler_cancel(r, doc), RUIN_CHANGED);
        assert_ne!(ruin_document_parent(doc, first[0]), RUIN_NO_NODE);

        assert_eq!(ruin_reconciler_clear(r, doc), RUIN_OK);
        assert_eq!(ruin_document_first_child(doc, ruin_document_body(doc)), RUIN_NO_NODE);
        ruin_reconciler_free(r);
        ruin_document_free(doc);
    }
}

#[test]
fn whats_wrong_is_told_at_the_authors_line() {
    // SAFETY: the handles live until they're freed below, and all that's named is readable.
    unsafe {
        let (doc, r) = page("<body></body>");
        let text = "local ui = 1\nreturn <button clas=\"big\"/>\n";
        assert_eq!(
            ruin_document_set_source_text(doc, s("menu.luax"), s(text)),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_source_text(doc, s("menu.luax"), s(text)),
            RUIN_UNCHANGED
        );
        assert_eq!(
            ruin_document_set_source_text(doc, RuinStr::EMPTY, s(text)),
            RUIN_CHANGE_FAILED
        );
        let attrs = [attr("clas", "big")];
        let button = RuinElement {
            key: s("play"),
            attrs: attrs.as_ptr(),
            attr_count: 1,
            site: RuinSite {
                file: c"menu.luax".as_ptr(),
                line: 2,
                column: 8,
                function: c"Menu".as_ptr(),
            },
            ..element("button")
        };
        assert_eq!(ruin_reconciler_begin(r, doc), RUIN_OK);
        for _ in 0..2 {
            assert_ne!(ruin_reconciler_open(r, doc, &button), RUIN_NO_NODE);
            assert_eq!(ruin_reconciler_close(r, doc), RUIN_OK);
        }
        assert_eq!(ruin_reconciler_close(r, doc), RUIN_OK);
        assert_eq!(ruin_reconciler_end(r, doc), RUIN_CHANGED);
        let told = read(ruin_document_diagnostics(doc));
        assert!(told.contains("menu.luax:2:8: warning[unknown-attribute]"), "{told}");
        assert!(told.contains("2 | return <button clas=\"big\"/>"), "{told}");
        let told = read(ruin_reconciler_diagnostics(r, doc));
        assert!(told.contains("menu.luax:2:8: warning[duplicate-key]"), "{told}");
        assert!(told.contains("warning[close-without-open]"), "{told}");
        ruin_reconciler_free(r);
        ruin_document_free(doc);
    }
}

#[test]
fn more_attributes_than_most_have_are_all_set() {
    // SAFETY: the handles live until they're freed below, and all that's named is readable.
    unsafe {
        let (doc, r) = page("<body></body>");
        let names: Vec<String> = (0..40).map(|i| format!("data-n{i}")).collect();
        let attrs: Vec<RuinAttr> = names.iter().map(|n| attr(n, n)).collect();
        let div = RuinElement {
            attrs: attrs.as_ptr(),
            attr_count: attrs.len(),
            ..element("div")
        };
        ruin_reconciler_begin(r, doc);
        let node = ruin_reconciler_open(r, doc, &div);
        ruin_reconciler_close(r, doc);
        assert_eq!(ruin_reconciler_end(r, doc), RUIN_CHANGED);
        let last = &names[39];
        assert_eq!(read(ruin_capi::markup::ruin_document_attr(doc, node, s(last))), *last);
        ruin_reconciler_free(r);
        ruin_document_free(doc);
    }
}

#[test]
fn what_cant_be_built_says_why() {
    // SAFETY: the handles are null or live until they're freed below.
    unsafe {
        let (doc, r) = page("<body><div id=\"hud\"></div></body>");
        // No build under way.
        assert_eq!(ruin_reconciler_open(r, doc, &element("p")), RUIN_NO_NODE);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(ruin_reconciler_begin(r, doc), RUIN_OK);
        assert_eq!(ruin_reconciler_open(r, doc, null()), RUIN_NO_NODE);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(ruin_reconciler_open(r, doc, &element("")), RUIN_NO_NODE);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_reconciler_end(r, doc), RUIN_UNCHANGED);

        // Another document isn't its own.
        let (other, its) = page("<body></body>");
        assert_eq!(ruin_reconciler_begin(r, other), RUIN_ERROR_STATE);
        assert!(read(ruin_last_error()).contains("another document"));
        assert_eq!(ruin_reconciler_begin(std::ptr::null_mut(), doc), RUIN_ERROR_NULL);
        assert_eq!(ruin_reconciler_begin(r, std::ptr::null_mut()), RUIN_ERROR_NULL);

        // What it builds in is gone.
        let hud = ruin_document_element(doc, s("hud"));
        let on_hud = ruin_reconciler_new(doc, hud);
        assert_eq!(ruin_document_remove(doc, hud), RUIN_OK);
        assert_eq!(ruin_reconciler_begin(on_hud, doc), RUIN_ERROR_STATE);
        assert!(ruin_reconciler_new(doc, hud).is_null());

        for r in [r, on_hud, its] {
            ruin_reconciler_free(r);
        }
        ruin_document_free(doc);
        ruin_document_free(other);
    }
}

#[test]
fn a_component_has_styles_of_its_own() {
    // SAFETY: the handles live until they're freed below, and all that's named is readable.
    unsafe {
        let (doc, r) = page("<body style='margin: 8px'></body>");
        let css = "\n  p { width: 50px; colr: red }";
        let boat = |css: &str| ruin_document_set_component_stylesheet(doc, s("Boat"), s("boat.luax"), s(css));
        assert_eq!(boat(css), RUIN_CHANGED);
        assert_eq!(boat(css), RUIN_UNCHANGED);
        let nameless = ruin_document_set_component_stylesheet(doc, RuinStr::EMPTY, s("boat.luax"), s(css));
        assert_eq!(nameless, RUIN_CHANGE_FAILED);

        assert_eq!(ruin_reconciler_begin(r, doc), RUIN_OK);
        let mut made = [RUIN_NO_NODE; 2];
        for n in &mut made {
            *n = ruin_reconciler_open(r, doc, &element("p"));
            assert_eq!(ruin_reconciler_close(r, doc), RUIN_OK);
        }
        assert_eq!(ruin_reconciler_end(r, doc), RUIN_CHANGED);
        let by = [s("Boat")];
        assert_eq!(ruin_document_set_styled_by(doc, made[0], by.as_ptr(), 1), RUIN_CHANGED);
        assert_eq!(
            ruin_document_set_styled_by(doc, made[0], by.as_ptr(), 1),
            RUIN_UNCHANGED
        );
        assert_eq!(ruin_document_set_styled_by(doc, made[1], null(), 1), RUIN_CHANGE_FAILED);
        assert_eq!(
            ruin_document_set_styled_by(doc, RUIN_NO_NODE, null(), 0),
            RUIN_CHANGE_FAILED
        );

        let widths = || {
            ruin_document_update(doc, 316, 200, 1.0);
            made.map(|n| {
                let mut rect = RuinRect::default();
                assert_eq!(ruin_document_element_rect(doc, n, &mut rect), RUIN_OK);
                rect.width
            })
        };
        assert_eq!(widths(), [50.0, 300.0]);
        let told = read(ruin_document_diagnostics(doc));
        assert!(told.contains("boat.luax:2:20: error[unknown-property]"), "{told}");
        assert_eq!(ruin_document_set_styled_by(doc, made[0], null(), 0), RUIN_CHANGED);
        assert_eq!(widths(), [300.0, 300.0]);
        ruin_reconciler_free(r);
        ruin_document_free(doc);
    }
}

#[test]
fn one_can_build_after_what_others_made() {
    // SAFETY: the handles live until they're freed below.
    unsafe {
        let (doc, app) = page("<body></body>");
        let over = ruin_reconciler_at_end(doc, RUIN_NO_NODE);
        assert!(!over.is_null());
        let menu = list(over, doc, &["menu"]).1[0];
        let sword = list(app, doc, &["sword"]).1[0];
        let (menu, app_list) = (ruin_document_parent(doc, menu), ruin_document_parent(doc, sword));
        assert_eq!(ruin_document_next_sibling(doc, app_list), menu);
        ruin_reconciler_free(over);
        ruin_reconciler_free(app);
        ruin_document_free(doc);
    }
}

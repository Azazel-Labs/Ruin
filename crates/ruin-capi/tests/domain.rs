//! Focus domains through the C API: an editor's two panels share the focus, and a game playing inside keeps its
//! own.

#![allow(unsafe_code)]

use ruin_capi::document::*;
use ruin_capi::domain::*;
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::input::{RUIN_PRESS_DOWN, RUIN_PRESS_UP};

const PAGE: &str = "<body style='margin: 0'><button id=a>A</button><input id=t></body>";

fn page() -> *mut RuinDocument {
    // SAFETY: the HTML is `len` readable bytes.
    let doc = unsafe { ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len()) };
    assert!(!doc.is_null());
    // SAFETY: `doc` is live.
    unsafe { ruin_document_update(doc, 300, 200, 1.0) };
    doc
}

fn id(doc: *mut RuinDocument, id: &str) -> RuinNode {
    // SAFETY: `doc` is live and `id` is `len` readable bytes.
    unsafe { ruin_document_element(doc, id.as_ptr().cast(), id.len()) }
}

#[test]
fn panels_share_the_focus_and_a_game_keeps_its_own() {
    // SAFETY: every handle is live until freed at the end, and freed once.
    unsafe {
        let (editor, play) = (ruin_focus_domain_new(), ruin_focus_domain_new());
        let (outliner, details, game) = (page(), page(), page());
        assert_eq!(ruin_document_join_focus_domain(outliner, editor), 0);
        assert_eq!(ruin_document_join_focus_domain(details, editor), 0);
        assert_eq!(ruin_document_join_focus_domain(game, play), 0);
        assert!(!ruin_focus_domain_is_focused(editor, 1));

        let t = id(outliner, "t");
        assert_eq!(ruin_document_focus(outliner, 1, t), RUIN_CHANGED);
        assert_eq!(ruin_document_focused(outliner, 1), t);
        assert!(ruin_focus_domain_is_focused(editor, 1));
        // The game focusing its own button leaves the editor's focus alone.
        assert_eq!(ruin_document_focus(game, 1, id(game, "a")), RUIN_CHANGED);
        assert_eq!(ruin_document_focused(outliner, 1), t);
        // The other panel focusing takes it.
        let a = id(details, "a");
        assert_eq!(ruin_document_focus(details, 1, a), RUIN_CHANGED);
        assert_eq!(ruin_document_focused(outliner, 1), RUIN_NO_NODE);
        assert_eq!(ruin_document_focused(details, 1), a);
        // Out of range users and null handles fail softly.
        assert_eq!(ruin_document_focused(details, 9), RUIN_NO_NODE);
        assert!(!ruin_focus_domain_is_focused(std::ptr::null(), 1));
        // Leaving with a null domain keeps the focus as the document's own; the domain is left without it.
        assert_eq!(ruin_document_join_focus_domain(details, std::ptr::null()), 0);
        assert_eq!(ruin_document_focused(details, 1), a);
        assert!(!ruin_focus_domain_is_focused(editor, 1));
        // A domain freed while documents are in it goes on for them.
        ruin_focus_domain_free(editor);
        assert_eq!(ruin_document_focus(outliner, 1, t), RUIN_CHANGED);
        ruin_focus_domain_free(play);
        for doc in [outliner, details, game] {
            ruin_document_free(doc);
        }
    }
}

#[test]
fn css_directional_routes_work_through_host_keyboard_events() {
    use ruin_capi::input::ruin_document_key;
    let html = "<style>#a {nav-right:#target} #target {nav-left:#a}</style>\
                <button id='a'>A</button><div id='target'>Ordinary element</div>";
    // SAFETY: all strings are readable for the supplied lengths. The document remains live
    // until freed once at the end; no borrowed result is retained across a mutation.
    unsafe {
        let doc = ruin_document_from_html(html.as_ptr().cast(), html.len());
        assert!(!doc.is_null());
        ruin_document_update(doc, 300, 200, 1.0);
        let a = id(doc, "a");
        let target = id(doc, "target");
        assert_ne!(ruin_document_focus(doc, 1, target), RUIN_CHANGED);
        assert_eq!(ruin_document_focus(doc, 1, a), RUIN_CHANGED);
        for (key, expected) in [("ArrowRight", target), ("ArrowLeft", a)] {
            ruin_document_key(
                doc,
                key.as_ptr().cast(),
                key.len(),
                key.as_ptr().cast(),
                key.len(),
                RUIN_PRESS_DOWN,
                0,
            );
            ruin_document_update(doc, 300, 200, 1.0);
            assert_eq!(ruin_document_focused(doc, 1), expected);
            ruin_document_key(
                doc,
                key.as_ptr().cast(),
                key.len(),
                key.as_ptr().cast(),
                key.len(),
                RUIN_PRESS_UP,
                0,
            );
        }
        assert_eq!(ruin_document_focused(doc, 2), RUIN_NO_NODE);
        ruin_document_free(doc);
    }
}

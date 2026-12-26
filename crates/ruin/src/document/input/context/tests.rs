use crate::document::{
    Document, EventKind, FocusDomain, FocusFrom, Input, Key, KeyEvent, KeyOutcome, Modifiers, Pointer, User, Viewport,
};
const U: User = User::FIRST;
fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}
fn page() -> Document {
    let mut doc = Document::from_html(
        "context.html",
        "<body style='margin:0'><div id=scroll style='height:60px;overflow:auto;transform:translate(20px,15px)'><div style='height:120px'></div><button id=b style='height:30px'>Button</button></div><input id=f value=keep></body>",
    );
    doc.update(viewport());
    doc.set_event_log(true);
    doc
}
fn id(doc: &Document, name: &str) -> crate::document::NodeId {
    doc.element_by_id(name).unwrap()
}
fn requests(doc: &Document) -> Vec<(crate::document::NodeId, User, f32, f32, bool)> {
    doc.events()
        .iter()
        .filter_map(|e| {
            if let EventKind::ContextMenu { x, y, keyboard } = e.kind {
                Some((e.node, e.user, x, y, keyboard))
            } else {
                None
            }
        })
        .collect()
}
#[test]
fn keyboard_requests_follow_focus_transforms_scroll_and_users() {
    let mut doc = page();
    let b = id(&doc, "b");
    let f = id(&doc, "f");
    let two = User::new(2).unwrap();
    doc.focus(U, Some(f), FocusFrom::Keyboard);
    doc.focus(two, Some(b), FocusFrom::Keyboard);
    doc.input(two, Input::PointerMove(Pointer::mouse(390.0, 290.0)));
    let out = doc.input(two, Input::Key(KeyEvent::down("ContextMenu", "ContextMenu")));
    assert_eq!(out.outcome, KeyOutcome::Pressed);
    assert!(doc.scroll_offset(id(&doc, "scroll")).1 > 0.0);
    let r = doc.drawn_rect(b).unwrap();
    assert_eq!(requests(&doc), vec![(b, two, r.x, r.bottom(), true)]);
    assert_eq!(doc.focused(U), Some(f));
    assert_eq!(doc.focused(two), Some(b));
    assert_eq!(doc.pointer(two).unwrap().x, 390.0);
    doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(viewport()).display_list);
    let shift = Modifiers::new(true, false, false, false);
    doc.input(U, Input::Key(KeyEvent::down("F10", "F10").with_mods(shift)));
    let r = doc.drawn_rect(f).unwrap();
    assert_eq!(requests(&doc), vec![(f, U, r.x, r.bottom(), true)]);
    assert_eq!(doc.value(f), Some("keep"));
    doc.input(U, Input::Key(KeyEvent::up("F10", "F10")));
    doc.input(
        U,
        Input::Key(KeyEvent::down("F10", "F10").with_mods(shift).repeated(true)),
    );
    assert_eq!(requests(&doc).len(), 1);
    doc.update(viewport());
    doc.input(
        U,
        Input::Nav {
            key: Key::ContextMenu,
            down: true,
            shift: false,
        },
    );
    assert_eq!(requests(&doc).len(), 1);
}
#[test]
fn reserved_shortcuts_missing_focus_and_lost_domains_do_not_invoke() {
    let mut doc = page();
    assert_eq!(
        doc.input(U, Input::Key(KeyEvent::down("ContextMenu", "ContextMenu")))
            .outcome,
        KeyOutcome::Ignored
    );
    let b = id(&doc, "b");
    doc.focus(U, Some(b), FocusFrom::Keyboard);
    for (name, mods) in [
        ("F10", Modifiers::NONE),
        ("F10", Modifiers::new(true, true, false, false)),
        ("F10", Modifiers::new(true, false, true, false)),
        ("ContextMenu", Modifiers::new(false, false, false, true)),
        ("ContextMenu", Modifiers::NONE.with_alt_graph(true)),
    ] {
        assert!(
            !doc.input(U, Input::Key(KeyEvent::down(name, name).with_mods(mods)))
                .taken
        );
    }
    assert!(requests(&doc).is_empty());
    doc.set_attr(b, "disabled", Some(""));
    doc.update(viewport());
    doc.input(U, Input::Key(KeyEvent::down("ContextMenu", "ContextMenu")));
    assert!(requests(&doc).is_empty());
    doc.set_attr(b, "disabled", None);
    doc.update(viewport());
    doc.focus(U, Some(b), FocusFrom::Keyboard);
    let domain = FocusDomain::new();
    doc.join_focus_domain(&domain);
    let mut other = page();
    other.join_focus_domain(&domain);
    let f = id(&other, "f");
    other.focus(U, Some(f), FocusFrom::Keyboard);
    doc.input(
        U,
        Input::Nav {
            key: Key::ContextMenu,
            down: true,
            shift: false,
        },
    );
    assert!(requests(&doc).is_empty());
}
#[test]
fn fallback_names_log_disable_and_viewport_clamping() {
    let mut doc = page();
    // Without a transformed containing block, a fixed control is anchored to the viewport.
    let scroll = id(&doc, "scroll");
    doc.set_attr(scroll, "style", None);
    let b = id(&doc, "b");
    doc.set_attr(
        b,
        "style",
        Some("position:fixed;left:500px;top:400px;width:40px;height:30px"),
    );
    doc.update(viewport());
    doc.focus(U, Some(b), FocusFrom::Keyboard);
    doc.input(U, Input::Key(KeyEvent::down("Unidentified", "ContextMenu")));
    assert_eq!(requests(&doc), vec![(b, U, 400.0, 300.0, true)]);
    doc.set_event_log(false);
    assert_eq!(
        doc.input(
            U,
            Input::Nav {
                key: Key::ContextMenu,
                down: true,
                shift: false
            }
        )
        .outcome,
        KeyOutcome::Pressed
    );
    assert!(doc.events().is_empty());
}

#[test]
fn hidden_and_removed_controls_do_not_request_a_menu() {
    for remove in [false, true] {
        let mut doc = page();
        let b = id(&doc, "b");
        doc.focus(U, Some(b), FocusFrom::Keyboard);
        if remove {
            doc.remove(b).unwrap();
        } else {
            doc.set_attr(b, "style", Some("display:none"));
        }
        doc.update(viewport());
        let r = doc.input(U, Input::Key(KeyEvent::down("ContextMenu", "ContextMenu")));
        assert_eq!(r.outcome, KeyOutcome::Ignored);
        assert!(requests(&doc).is_empty());
    }
}

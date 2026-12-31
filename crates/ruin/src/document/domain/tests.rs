
use super::*;
use crate::document::{ElementState, NodeId, Viewport};

const PAGE: &str = "<body style='margin: 0'><button id=a>A</button><input id=t value=hi></body>";

fn viewport() -> Viewport {
    Viewport {
        width: 300.0,
        height: 200.0,
        auto_height: false,
    }
}

fn page() -> Document {
    let mut doc = Document::from_html("panel.html", PAGE);
    doc.update(viewport());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn has_focus(doc: &Document, node: NodeId) -> bool {
    doc.tree().node(node).state.contains(ElementState::FOCUS)
}

const U: User = User::FIRST;

#[test]
fn documents_in_a_domain_share_each_users_focus() {
    let editor = FocusDomain::new();
    let (mut outliner, mut details) = (page(), page());
    outliner.join_focus_domain(&editor);
    details.join_focus_domain(&editor);
    let (t, a) = (id(&outliner, "t"), id(&details, "a"));
    assert!(outliner.focus(U, Some(t), FocusFrom::Pointer).changed());
    assert_eq!(outliner.editing(U), Some(t));
    assert!(editor.is_focused(U));
    // Focusing in the other panel takes it: at once for what the first reports, and its element lets go at
    // its next update.
    assert!(details.focus(U, Some(a), FocusFrom::Keyboard).changed());
    assert_eq!(outliner.focused(U), None);
    assert_eq!(details.focused(U), Some(a));
    outliner.update(viewport());
    assert!(!has_focus(&outliner, t));
    assert_eq!(outliner.editing(U), None);
    // Focusing the same element again takes it back.
    assert!(outliner.focus(U, Some(t), FocusFrom::Pointer).changed());
    assert_eq!(details.focused(U), None);
    details.update(viewport());
    assert!(!has_focus(&details, a) && has_focus(&outliner, t));
    // Taking the focus away leaves the domain without it.
    outliner.focus(U, None, FocusFrom::Script);
    assert!(!editor.is_focused(U));
}

#[test]
fn other_domains_and_users_keep_their_own_focus() {
    let (editor, play) = (FocusDomain::new(), FocusDomain::new());
    let (mut details, mut game, mut loose) = (page(), page(), page());
    details.join_focus_domain(&editor);
    game.join_focus_domain(&play);
    let a = id(&details, "a");
    details.focus(U, Some(a), FocusFrom::Keyboard);
    // The game playing in the editor focuses its own elements without moving the editor's focus, as does a
    // document in no domain.
    game.focus(U, Some(id(&game, "a")), FocusFrom::Pointer);
    loose.focus(U, Some(id(&loose, "t")), FocusFrom::Pointer);
    details.update(viewport());
    assert_eq!(details.focused(U), Some(a));
    assert!(has_focus(&details, a));
    // A second user in the other panel doesn't take the first's.
    let mut outliner = page();
    outliner.join_focus_domain(&editor);
    let second = User::new(2).unwrap();
    outliner.focus(second, Some(id(&outliner, "t")), FocusFrom::Pointer);
    details.update(viewport());
    assert_eq!(details.focused(U), Some(a));
    assert_eq!(details.focused(second), None);
}

#[test]
fn joining_leaving_and_dropping() {
    let editor = FocusDomain::new();
    let (mut first, mut second) = (page(), page());
    first.join_focus_domain(&editor);
    first.focus(U, Some(id(&first, "a")), FocusFrom::Keyboard);
    // A document joining with a focus another there holds gives its own up.
    let t = id(&second, "t");
    second.focus(U, Some(t), FocusFrom::Pointer);
    second.join_focus_domain(&editor);
    assert_eq!(second.focused(U), None);
    assert!(!has_focus(&second, t));
    assert!(first.focused(U).is_some());
    // Leaving lets go of the domain's focus, and the document keeps it as its own.
    first.leave_focus_domain();
    assert!(!editor.is_focused(U));
    assert!(first.focused(U).is_some() && first.focus_domain().is_none());
    // A dropped document lets go too.
    second.focus(U, Some(t), FocusFrom::Pointer);
    assert!(editor.is_focused(U));
    assert!(second.focus_domain().is_some_and(|d| d.same(&editor)));
    drop(second);
    assert!(!editor.is_focused(U));
}

#[test]
fn a_reloaded_page_takes_over_the_focus_in_its_domain() {
    let editor = FocusDomain::new();
    let (mut old, mut other) = (page(), page());
    old.join_focus_domain(&editor);
    other.join_focus_domain(&editor);
    old.focus(U, Some(id(&old, "t")), FocusFrom::Pointer);
    let mut new = Document::from_html("panel.html", PAGE);
    new.keep_state_from(&old);
    drop(old);
    assert!(new.focus_domain().is_some_and(|d| d.same(&editor)));
    assert_eq!(new.focused(U), new.element_by_id("t"));
    assert!(editor.is_focused(U));
    other.focus(U, Some(id(&other, "a")), FocusFrom::Keyboard);
    assert_eq!(new.focused(U), None);
    // A version without the focused element lets go of the domain's focus.
    let mut gone = Document::from_html("panel.html", "<body><p>no fields</p></body>");
    gone.keep_state_from(&other);
    drop(other);
    assert!(!editor.is_focused(U));
}

#[test]
fn domains_go_to_other_threads() {
    fn send_sync<T: Send + Sync>() {}
    fn send<T: Send>() {}
    send_sync::<FocusDomain>();
    send::<Document>();
}

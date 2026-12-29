use super::*;
use crate::document::{Button, FocusFrom, Input, Key, Modifiers, Pointer};
use crate::layout::Viewport;

const VP: Viewport = Viewport {
    width: 600.0,
    height: 400.0,
    auto_height: false,
};

fn open(body: &str) -> Document {
    let mut doc = Document::from_html("t.html", &format!("<!doctype html><body>{body}</body>"));
    let found: Vec<_> = doc.diagnostics().iter().map(|d| d.message.clone()).collect();
    assert!(found.is_empty(), "{found:?}");
    doc.update(VP);
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap_or_else(|| panic!("no #{name}"))
}

fn click(doc: &mut Document, name: &str) -> KeyOutcome {
    let n = id(doc, name);
    let r = doc.frame(VP).layout.box_of(n).unwrap().rect;
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.update(VP);
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(User::FIRST, Input::PointerDown { pointer, button });
    doc.input(User::FIRST, Input::PointerUp { pointer, button }).outcome
}

#[test]
fn inputs_that_are_buttons_say_what_they_do_and_are_pressed() {
    let mut doc = open(
        r#"<form><input id="a" type="submit"><input id="b" type="reset"><input id="c" type="button" value="More">
        <input id="d" type="submit" value="Send it" disabled></form><button id="like">Send it</button>"#,
    );
    let said = |doc: &Document, name| doc.text_of(id(doc, name));
    let all = ["a", "b", "c", "d"].map(|n| said(&doc, n));
    assert_eq!(all, ["Submit", "Reset", "More", "Send it"]);
    let width = |doc: &mut Document, name| {
        let n = id(doc, name);
        doc.frame(VP).layout.box_of(n).unwrap().rect.w
    };
    assert_eq!(width(&mut doc, "d"), width(&mut doc, "like"), "as wide as what it says");
    let (a, c) = (id(&doc, "a"), id(&doc, "c"));
    assert_eq!(click(&mut doc, "a"), KeyOutcome::Activated(a));
    assert_eq!(click(&mut doc, "d"), KeyOutcome::Ignored);
    doc.focus(User::FIRST, Some(c), FocusFrom::Keyboard);
    assert_eq!(
        doc.key_down(User::FIRST, Key::Enter, Modifiers::NONE),
        KeyOutcome::Activated(c)
    );
    assert_eq!(
        doc.key_down(User::FIRST, Key::Space, Modifiers::NONE),
        KeyOutcome::Pressed
    );
    assert_eq!(doc.key_up(User::FIRST, Key::Space), KeyOutcome::Activated(c));
    assert_eq!(doc.value(c), Some("More"));
    doc.set_attr(c, "value", Some("Less"));
    assert_eq!(said(&doc, "c"), "Less");
    // It becomes a text field, and a button again.
    doc.set_attr(c, "type", Some("text"));
    assert!(doc.is_text_field(c));
    doc.set_attr(c, "type", Some("button"));
    assert!(!doc.is_text_field(c));
    assert_eq!(said(&doc, "c"), "Less");
}

#[test]
fn a_file_input_shows_what_was_chosen() {
    let mut doc = open(
        r#"<style>#f::file-selector-button { width: 90px; color: #ff0000 }</style>
        <form id="form"><input id="f" type="file" required><label id="l" for="f" style="display: inline-block">Picture</label></form>"#,
    );
    let f = id(&doc, "f");
    assert_eq!(doc.text_of(f), "Choose file No file chosen");
    let button = doc.tree().node(f).first_child().unwrap();
    assert_eq!(doc.frame(VP).layout.box_of(button).unwrap().rect.w, 90.0);
    // The app is told, and answers once its own dialog has.
    assert_eq!(click(&mut doc, "f"), KeyOutcome::Activated(f));
    assert_eq!(click(&mut doc, "l"), KeyOutcome::Activated(f));
    doc.set_event_log(true);
    assert!(
        doc.choose_files(User::FIRST, f, &["/home/ada/cat.png", "/home/ada/dog.png"])
            .changed()
    );
    assert!(doc.events().iter().any(|e| e.node == f && e.kind == EventKind::Edited));
    assert_eq!(doc.files(f), ["/home/ada/cat.png"]);
    assert_eq!(doc.text_of(f), "Choose file cat.png");
    assert_eq!(doc.is_valid(id(&doc, "form")), Some(true));
    doc.set_attr(f, "multiple", Some(""));
    assert!(doc.choose_files(User::FIRST, f, &["a", "b"]).changed());
    assert_eq!(doc.text_of(f), "Choose files 2 files");
    assert!(doc.choose_files(User::FIRST, f, &[]).changed());
    assert_eq!(doc.why_invalid(f), Some(crate::document::Invalid::ValueMissing));
}

#[test]
fn an_image_input_shows_its_picture() {
    let mut doc = open(r#"<input id="i" type="image" src="go.png" alt="Go">"#);
    let i = id(&doc, "i");
    let img = doc.tree().node(i).first_child().unwrap();
    assert_eq!(
        (doc.tag_name(img), doc.attr(img, "src"), doc.attr(img, "alt")),
        (Some("img"), Some("go.png"), Some("Go"))
    );
    doc.set_attr(i, "src", Some("stop.png"));
    doc.set_attr(i, "alt", None);
    assert_eq!((doc.attr(img, "src"), doc.attr(img, "alt")), (Some("stop.png"), None));
    doc.focus(User::FIRST, Some(i), FocusFrom::Keyboard);
    assert_eq!(
        doc.key_down(User::FIRST, Key::Enter, Modifiers::NONE),
        KeyOutcome::Activated(i)
    );
}

#[test]
fn a_hidden_input_takes_no_room_and_keeps_its_value() {
    let mut doc = open(r#"<input id="h" type="hidden" value="42" required>"#);
    let h = id(&doc, "h");
    assert!(doc.frame(VP).layout.box_of(h).is_none());
    assert_eq!((doc.value(h), doc.is_valid(h)), (Some("42"), Some(true)));
}

#[test]
fn a_label_puts_the_focus_in_its_field() {
    let mut doc = open(
        r#"<label id="l">Name <input id="n"></label><label id="m" for="t" style="display: inline-block">Notes</label><textarea id="t"></textarea>"#,
    );
    let t = id(&doc, "t");
    assert_eq!(click(&mut doc, "m"), KeyOutcome::Focused(t));
    assert_eq!(doc.editing(User::FIRST), Some(t));
}

#[test]
fn a_screen_reader_says_what_input_buttons_are() {
    use crate::document::Role;
    let mut doc = open(
        r#"<label for="f">Picture</label><input id="f" type="file"><input id="i" type="image" src="go.png" alt="Go">
        <input id="s" type="submit">"#,
    );
    let [f, i, s] = ["f", "i", "s"].map(|n| id(&doc, n));
    doc.choose_files(User::FIRST, f, &["cat.png"]);
    let tree = doc.access_tree(User::FIRST);
    let said = |n| tree.get(n).map(|a| (a.role, a.name.clone()));
    assert_eq!(said(f), Some((Role::Button, "Picture Choose file cat.png".into())));
    assert_eq!(said(i), Some((Role::Button, "Go".into())));
    assert_eq!(said(s), Some((Role::Button, "Submit".into())));
}

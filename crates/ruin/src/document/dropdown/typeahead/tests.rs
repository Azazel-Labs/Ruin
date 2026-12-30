use crate::document::{Document, FocusFrom, Input, Key, KeyEvent, KeyOutcome, Modifiers, User};
use crate::document::{NodeId, Viewport};
fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}
fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}
fn step<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> T {
    let out = change(doc);
    doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(viewport()).display_list);
    out
}

const U: User = User::FIRST;
const PAGE: &str = r#"<select id="s">
<option selected>Zero</option><option id="apple">Apple</option><option>Apricot</option>
<option id="banana" value="b">Banana</option><option>Blueberry</option><option>Blackberry</option>
<option disabled>Cherry</option><optgroup disabled><option>Chocolate</option></optgroup>
<option id="label" label="Citrus" value="c">hidden text</option><option>New York</option>
<option>New Zealand</option><option>Éclair</option><option>東京</option>
</select><select id="other"><option>Zero</option><option>Banana</option><option>Blueberry</option></select>
<input id="field">"#;

fn page() -> Document {
    let mut doc = Document::from_html("typeahead.html", PAGE);
    doc.update(viewport());
    assert!(doc.focus(U, Some(id(&doc, "s")), FocusFrom::Keyboard).changed());
    doc
}

fn typed(doc: &mut Document, text: &str) -> KeyOutcome {
    step(doc, |d| d.input(U, Input::Text(text)).outcome)
}

fn value(doc: &Document) -> &str {
    doc.value(id(doc, "s")).unwrap()
}

#[test]
fn prefixes_cycle_wrap_and_expire() {
    let mut doc = page();
    let s = id(&doc, "s");
    assert_eq!(typed(&mut doc, "b"), KeyOutcome::Edited(s));
    assert_eq!(value(&doc), "b");
    typed(&mut doc, "l");
    assert_eq!(value(&doc), "Blueberry");
    typed(&mut doc, "a");
    assert_eq!(value(&doc), "Blackberry");
    // A timeout starts a new search after the current option and wraps at the end.
    doc.set_time(1.0);
    typed(&mut doc, "B");
    assert_eq!(value(&doc), "b");
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "Blueberry");
    typed(&mut doc, "B");
    assert_eq!(value(&doc), "Blackberry");
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "b");
    assert_eq!(typed(&mut doc, "xyz"), KeyOutcome::Pressed);
    assert_eq!(value(&doc), "b");
    doc.set_time(2.0);
    typed(&mut doc, "c");
    assert_eq!(
        value(&doc),
        "c",
        "skip disabled options/groups; search label, not value/text"
    );
}

#[test]
fn key_then_text_applies_once_and_space_can_extend_a_prefix() {
    let mut doc = page();
    let key = |d: &mut Document, key| d.input(U, Input::Key(KeyEvent::down(key, "")));
    assert!(key(&mut doc, "b").taken);
    assert_eq!(value(&doc), "Zero");
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "b");
    doc.set_time(2.0);
    typed(&mut doc, "new");
    assert!(key(&mut doc, " ").taken);
    typed(&mut doc, " ");
    typed(&mut doc, "z");
    assert_eq!(value(&doc), "New Zealand");
    assert_eq!(doc.is_open(id(&doc, "s")), Some(false));
    doc.set_time(4.0);
    step(&mut doc, |d| key(d, " "));
    typed(&mut doc, " ");
    assert_eq!(doc.is_open(id(&doc, "s")), Some(true));
}

#[test]
fn open_picker_highlights_then_commits_or_cancels() {
    let mut doc = page();
    let s = id(&doc, "s");
    step(&mut doc, |d| d.key_down(U, Key::Enter, Modifiers::NONE));
    assert_eq!(typed(&mut doc, "blue"), KeyOutcome::Pressed);
    assert_eq!(value(&doc), "Zero");
    let i = doc.select_index(s).unwrap();
    assert_eq!(doc.option_label(doc.selects.list[i].active.unwrap()), "Blueberry");
    assert_eq!(
        step(&mut doc, |d| d.key_down(U, Key::Enter, Modifiers::NONE)),
        KeyOutcome::Edited(s)
    );
    assert_eq!(value(&doc), "Blueberry");
    step(&mut doc, |d| d.key_down(U, Key::Enter, Modifiers::NONE));
    typed(&mut doc, "a");
    step(&mut doc, |d| d.key_down(U, Key::Escape, Modifiers::NONE));
    assert_eq!(value(&doc), "Blueberry");
}

#[test]
fn listboxes_choose_scroll_and_replace_multiple_selection() {
    for multiple in [false, true] {
        let mut doc = page();
        let s = id(&doc, "s");
        step(&mut doc, |d| {
            d.set_attr(s, "size", Some("2"));
            if multiple {
                d.set_attr(s, "multiple", Some(""));
            }
        });
        if multiple {
            step(&mut doc, |d| d.key_down(U, Key::SelectAll, Modifiers::NONE));
        }
        typed(&mut doc, "東京");
        assert_eq!(value(&doc), "東京");
        assert_eq!(doc.selected_options(s).len(), 1);
        let i = doc.select_index(s).unwrap();
        assert_eq!(doc.selects.list[i].active, doc.selected_option(s));
        assert!(doc.scroll_offset(doc.selects.list[i].shown).1 > 0.0);
    }
}

#[test]
fn unicode_commits_search_but_preedit_controls_and_shortcuts_do_not() {
    let mut doc = page();
    assert!(
        !doc.input(
            U,
            Input::Compose {
                text: "é",
                cursor: None
            }
        )
        .taken
    );
    assert_eq!(value(&doc), "Zero");
    typed(&mut doc, "ÉC");
    assert_eq!(value(&doc), "Éclair");
    assert_eq!(typed(&mut doc, "\n"), KeyOutcome::Ignored);
    let shortcut = KeyEvent::down("b", "KeyB").with_mods(Modifiers::CTRL);
    assert!(!doc.input(U, Input::Key(shortcut)).taken);
    doc.set_time(2.0);
    typed(&mut doc, "東京");
    assert_eq!(value(&doc), "東京");
}

#[test]
fn users_focus_navigation_and_blur_have_independent_searches() {
    let mut doc = page();
    let u2 = User::new(2).unwrap();
    let (s, other) = (id(&doc, "s"), id(&doc, "other"));
    doc.focus(u2, Some(other), FocusFrom::Keyboard);
    typed(&mut doc, "b");
    step(&mut doc, |d| d.input(u2, Input::Text("b")));
    typed(&mut doc, "l");
    assert_eq!(value(&doc), "Blueberry");
    assert_eq!(doc.value(other), Some("Banana"));
    step(&mut doc, |d| d.input(u2, Input::Text("l")));
    assert_eq!(doc.value(other), Some("Blueberry"));
    step(&mut doc, |d| d.key_down(U, Key::Home, Modifiers::NONE));
    typed(&mut doc, "a");
    assert_eq!(value(&doc), "Apple");
    doc.input(U, Input::Blur);
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "b");
    doc.focus(U, Some(other), FocusFrom::Keyboard);
    doc.focus(U, Some(s), FocusFrom::Keyboard);
    typed(&mut doc, "a");
    assert_eq!(value(&doc), "Apple");
    // Going backwards in time also starts a new search.
    doc.set_time(-1.0);
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "b");
}

#[test]
fn current_labels_and_disabled_state_are_used_before_update() {
    let mut doc = page();
    let label = id(&doc, "label");
    doc.set_attr(label, "label", Some("Pear"));
    assert_eq!(
        doc.input(U, Input::Text("pea")).outcome,
        KeyOutcome::Edited(id(&doc, "s"))
    );
    step(&mut doc, |_| ());
    assert_eq!(value(&doc), "c");
    doc.set_time(2.0);
    doc.set_attr(id(&doc, "banana"), "disabled", Some(""));
    assert!(doc.input(U, Input::Text("b")).taken);
    step(&mut doc, |_| ());
    assert_eq!(value(&doc), "Blueberry");
}

#[test]
fn no_match_is_bounded_and_does_not_edit_fields_or_empty_lists() {
    let mut doc = page();
    typed(&mut doc, &"x".repeat(100_000));
    assert_eq!(value(&doc), "Zero");
    assert!(doc.selects.searches[U.index()].prefix.is_empty());
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "Zero");
    doc.set_time(2.0);
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "b");
    let field = id(&doc, "field");
    doc.focus(U, Some(field), FocusFrom::Keyboard);
    typed(&mut doc, "hello");
    assert_eq!(doc.value(field), Some("hello"));
    let mut empty = Document::from_html("empty.html", "<select id='s'></select>");
    empty.update(viewport());
    empty.focus(U, Some(id(&empty, "s")), FocusFrom::Keyboard);
    assert!(empty.input(U, Input::Text("x")).taken);
}

#[test]
fn users_on_the_same_select_keep_separate_prefixes_and_log_edits() {
    let mut doc = page();
    let s = id(&doc, "s");
    let u2 = User::new(2).unwrap();
    doc.focus(u2, Some(s), FocusFrom::Keyboard);
    doc.set_event_log(true);
    doc.input(U, Input::Text("b"));
    doc.input(u2, Input::Text("a"));
    doc.input(U, Input::Text("l"));
    assert_eq!(value(&doc), "Blueberry");
    doc.input(u2, Input::Text("p"));
    assert_eq!(value(&doc), "Apple");
    let edits: Vec<_> = doc
        .events()
        .iter()
        .filter(|e| e.kind == crate::document::EventKind::Edited)
        .map(|e| e.user)
        .collect();
    assert_eq!(edits, [U, u2, U, u2]);
    step(&mut doc, |_| ());
}

#[test]
fn domain_focus_loss_and_pointer_presses_clear_the_prefix() {
    let mut doc = page();
    let mut other = page();
    let domain = crate::document::FocusDomain::new();
    doc.join_focus_domain(&domain);
    other.join_focus_domain(&domain);
    typed(&mut doc, "b");
    other.focus(U, Some(id(&other, "s")), FocusFrom::Keyboard);
    assert!(!doc.input(U, Input::Text("l")).taken);
    doc.focus(U, Some(id(&doc, "s")), FocusFrom::Keyboard);
    typed(&mut doc, "a");
    assert_eq!(value(&doc), "Apple");
    doc.input(
        U,
        Input::PointerDown {
            pointer: crate::document::Pointer::mouse(390.0, 290.0),
            button: crate::document::Button::Secondary,
        },
    );
    typed(&mut doc, "b");
    assert_eq!(value(&doc), "b");
}

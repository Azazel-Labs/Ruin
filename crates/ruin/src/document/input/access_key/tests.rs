
use super::*;
use crate::Viewport;
use crate::document::{EventKind, Modifiers, Takes};

const U: User = User::FIRST;

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("hud", html);
    update(&mut doc);
    doc
}

fn update(doc: &mut Document) {
    doc.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
}

fn key(name: &str) -> Input<'_> {
    Input::Key(KeyEvent::down(name, ""))
}

fn pad(button: PadButton) -> Input<'static> {
    Input::Pad { button, down: true }
}

/// The `id`s of what was activated since this was last asked.
fn activated(doc: &mut Document) -> Vec<String> {
    let pressed = doc.events().iter().filter(|e| matches!(e.kind, EventKind::Activated));
    let ids = pressed
        .filter_map(|e| doc.attr(e.node, "id").map(str::to_owned))
        .collect();
    update(doc);
    ids
}

const HUD: &str = r#"<button id="map" accesskey="m pad:select pad:key/Tab">Map</button>
        <button id="bag" accesskey="I pad:north">Bag</button> <input id="say" accesskey="t">"#;

#[test]
fn a_key_or_a_gamepads_button_presses_its_element() {
    let mut doc = page(HUD);
    for (input, id) in [
        (key("m"), "map"),
        (key("M"), "map"),
        (pad(PadButton::Select), "map"),
        (key("i"), "bag"),
        (pad(PadButton::North), "bag"),
        // On a Cyrillic layout, by where it is.
        (Input::Key(KeyEvent::down("ь", "KeyM")), "map"),
    ] {
        let r = doc.input(U, input);
        assert!(r.taken, "{input:?}");
        assert_eq!(activated(&mut doc), [id], "{input:?}");
        assert_eq!(doc.focused(U), None, "a HUD's button doesn't take the focus");
    }
}

#[test]
fn what_is_not_an_access_key_presses_nothing() {
    let mut doc = page(HUD);
    let ctrl = KeyEvent::down("m", "KeyM").with_mods(Modifiers::CTRL);
    let up = Input::Pad {
        button: PadButton::Select,
        down: false,
    };
    for input in [key("x"), Input::Key(ctrl), up, pad(PadButton::Start)] {
        assert!(!doc.input(U, input).taken, "{input:?}");
    }
    assert!(activated(&mut doc).is_empty());
}

#[test]
fn typing_is_typing() {
    let mut doc = page(HUD);
    assert_eq!(
        doc.input(U, key("t")).outcome,
        KeyOutcome::Focused(doc.element_by_id("say").unwrap())
    );
    activated(&mut doc);
    assert!(doc.input(U, Input::Text("t")).taken);
    assert!(doc.input(U, key("m")).taken, "the field has it");
    doc.input(U, Input::Text("m"));
    let say = doc.element_by_id("say").unwrap();
    assert_eq!(doc.value(say), Some("m"), "and not the T that led to it");
    assert!(activated(&mut doc).is_empty());
}

#[test]
fn what_cannot_be_clicked_leaves_the_key_to_the_next() {
    let mut doc = page(
        r#"<button id="a" accesskey="m" disabled>A</button><button id="b" accesskey="m" hidden>B</button>
            <button id="c" accesskey="m" style="visibility: hidden">C</button><button id="d" accesskey="m">D</button>"#,
    );
    doc.input(U, key("m"));
    assert_eq!(activated(&mut doc), ["d"]);
    let d = doc.element_by_id("d").unwrap();
    doc.set_attr(d, "disabled", Some(""));
    update(&mut doc);
    assert!(!doc.input(U, key("m")).taken, "the game has it back");
}

#[test]
fn a_modal_dialog_keeps_them_from_the_page_behind_it() {
    let mut doc = page(&format!(
        r#"{HUD}<dialog id="d"><button id="ok" accesskey="o">OK</button></dialog>"#
    ));
    let dialog = doc.element_by_id("d").unwrap();
    doc.show_modal(U, dialog);
    update(&mut doc);
    activated(&mut doc);
    doc.input(U, key("m"));
    doc.input(U, key("o"));
    assert_eq!(activated(&mut doc), ["ok"]);
}

/// Several pages on the screen hear their keys as one: each is offered what the others left.
#[test]
fn a_page_without_the_keyboard_hears_only_its_access_keys() {
    let mut doc = page(HUD);
    assert!(doc.access_key(U, key("m")).taken);
    assert_eq!(activated(&mut doc), ["map"]);
    // A direction moves the focus of a page that has the keyboard, and not here.
    for input in [key("ArrowDown"), pad(PadButton::Down), pad(PadButton::South)] {
        assert!(!doc.access_key(U, input).taken, "{input:?}");
    }
    assert_eq!(doc.focused(U), None);
    // One that only watches does the same, and leaves the key to the game.
    doc.set_takes(Takes::Nothing);
    assert!(!doc.access_key(U, key("m")).taken);
    assert_eq!(activated(&mut doc), ["map"]);
}

#[test]
fn one_that_names_no_key_is_an_error_with_its_fix() {
    let help = |keys: &str| {
        let doc = Document::from_html("hud", &format!(r#"<button accesskey="{keys}">Map</button>"#));
        let found = doc.diagnostics();
        let d = found.iter().find(|d| d.code == "access-key");
        d.map(|d| d.help.as_deref().unwrap_or_default().to_owned())
    };
    assert_eq!(help("m 1 ? é pad:key/F1 pad:key/m pad:dpad-up"), None);
    for (wrong, meant) in [
        ("Tab", "pad:key/Tab"),
        ("pad:a", "pad:south"),
        ("pad:key/tab", "pad:key/Tab"),
        ("pad:selct", "pad:select"),
    ] {
        let said = help(wrong).unwrap_or_default();
        assert!(said.starts_with(&format!("did you mean `{meant}`?")), "{wrong}: {said}");
    }
    assert!(help("ctrl+m").is_some());
}

#[test]
fn screen_readers_say_the_key() {
    let doc = page(HUD);
    let map = doc.element_by_id("map").unwrap();
    let tree = doc.access_tree(U);
    assert_eq!(tree.get(map).unwrap().key_shortcuts.as_deref(), Some("M Tab"));
}

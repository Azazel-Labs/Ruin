//! With XKB's own layouts, which CI's Linux has (xkb-data) and a machine without a keyboard may not.

use super::*;

/// evdev's numbers of the keys used here.
const Q: u32 = 16;
const Y: u32 = 21;
const E: u32 = 18;
const EQUAL: u32 = 13;
const LEFT_SHIFT: u32 = 42;
const LEFT_CTRL: u32 = 29;
const LEFT_ALT: u32 = 56;
const RIGHT_ALT: u32 = 100;
const CAPS: u32 = 58;
const F2: u32 = 60;
const ENTER: u32 = 28;

fn keyboard(layout: &str) -> Keyboard {
    Keyboard::new(&KeyboardNames::layout(layout)).expect("the layout, from Debian's xkb-data")
}

/// A key's name, where it is and what it types.
fn told(key: Key) -> (String, String, Option<String>) {
    match key.input {
        Input::Key { key, code, text, .. } => (key, code, text.map(|t| t.to_string())),
        other => panic!("{other:?}"),
    }
}

fn typed(keyboard: &mut Keyboard, evdev: u32) -> (String, String, Option<String>) {
    let down = told(keyboard.key(evdev, true));
    keyboard.key(evdev, false);
    down
}

fn is(key: &str, code: &str, text: Option<&str>) -> (String, String, Option<String>) {
    (key.into(), code.into(), text.map(Into::into))
}

#[test]
fn keys_mean_what_the_layout_says_and_are_where_they_are() {
    assert_eq!(typed(&mut keyboard("us"), Y), is("y", "KeyY", Some("y")));
    assert_eq!(typed(&mut keyboard("de"), Y), is("z", "KeyY", Some("z")));
    assert_eq!(typed(&mut keyboard("fr"), Q), is("a", "KeyQ", Some("a")));
    let mut us = keyboard("us");
    us.key(LEFT_SHIFT, true);
    assert_eq!(us.modifiers(), ModifiersState::SHIFT);
    assert_eq!(typed(&mut us, Y), is("Y", "KeyY", Some("Y")));
    us.key(LEFT_SHIFT, false);
    assert_eq!(us.modifiers(), ModifiersState::empty());
    let (key, code, _) = typed(&mut us, ENTER);
    assert_eq!((key.as_str(), code.as_str()), ("Enter", "Enter"));
    assert_eq!(typed(&mut us, F2).0, "F2");
}

#[test]
fn a_dead_key_and_a_letter_make_one() {
    let mut de = keyboard("de");
    assert_eq!(typed(&mut de, EQUAL), is("Dead", "Equal", None));
    assert_eq!(typed(&mut de, E), is("é", "KeyE", Some("é")));
    // On its own the letter's itself again.
    assert_eq!(typed(&mut de, E), is("e", "KeyE", Some("e")));
}

#[test]
fn altgr_types_the_third_letter_and_is_no_shortcut() {
    let mut de = keyboard("de");
    de.key(RIGHT_ALT, true);
    assert_eq!(typed(&mut de, Q), is("@", "KeyQ", Some("@")));
    assert_eq!(de.modifiers(), ModifiersState::empty());
}

#[test]
fn a_shortcut_types_nothing_and_keeps_its_letter() {
    let mut us = keyboard("us");
    us.key(LEFT_CTRL, true);
    assert_eq!(us.modifiers(), ModifiersState::CONTROL);
    assert_eq!(typed(&mut us, Q), is("q", "KeyQ", None));
}

#[test]
fn ctrl_alt_and_a_function_key_ask_for_a_console() {
    let mut us = keyboard("us");
    us.key(LEFT_CTRL, true);
    us.key(LEFT_ALT, true);
    assert_eq!(us.key(F2, true).console, Some(2));
    assert_eq!(us.key(F2, false).console, None);
}

#[test]
fn letters_repeat_and_modifiers_do_not() {
    let mut us = keyboard("us");
    assert!(us.key(Q, true).repeats);
    assert!(!us.key(Q, false).repeats);
    assert!(!us.key(LEFT_SHIFT, true).repeats);
}

#[test]
fn caps_lock_lights_up_and_stays_through_a_change_of_layout() {
    let mut keyboard = keyboard("us");
    typed(&mut keyboard, CAPS);
    assert!(keyboard.lights().caps);
    keyboard.change(&KeyboardNames::layout("de")).unwrap();
    assert!(keyboard.lights().caps);
    assert_eq!(typed(&mut keyboard, Y).0, "Z");
}

#[test]
fn a_layout_there_is_none_of_is_an_error_and_changes_nothing() {
    let mut keyboard = keyboard("de");
    let error = keyboard.change(&KeyboardNames::layout("nowhere")).unwrap_err();
    assert!(error.contains("nowhere"), "{error}");
    assert_eq!(typed(&mut keyboard, Y).0, "z");
    assert!(KeyboardNames::layout("d\0e").check().is_err());
}

//! The on-screen keyboard's layouts: a region's rows, and grids for a d-pad.

use super::keyboard_tests::{key, keyboard_attr, label, rows};
use super::tests::{id, step};
use super::*;
use crate::Modifiers;
use crate::document::focus::{FocusFrom, Key};

const P1: User = User::FIRST;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    input { display: block; margin: 4px; width: 200px }
</style></head><body>
    <input id="find" autocapitalize="none">
    <input id="mail" type="email">
    <input id="pin" inputmode="numeric">
</body></html>"#;

/// A page with user 1's keyboard open on field `field`, in `layout`.
fn open(layout: KeyboardLayout, field: &str) -> Document {
    let mut doc = Document::from_html("layouts.html", PAGE);
    step(&mut doc, |_| ());
    doc.set_keyboard_mode(P1, KeyboardMode::OnScreen);
    doc.set_keyboard_layout(P1, layout);
    let f = id(&doc, field);
    step(&mut doc, |d| d.focus(P1, Some(f), FocusFrom::Keyboard));
    step(&mut doc, |d| d.key_down(P1, Key::Enter, Modifiers::NONE));
    assert!(doc.keyboard_open(P1));
    doc
}

fn keys(row: &str) -> Vec<String> {
    row.chars().map(String::from).collect()
}

/// Every layout has a name of its own that reads back, and each lays out a keyboard with a key for every
/// letter of its rows.
#[test]
fn every_layout_is_named_and_lays_out_its_letters() {
    let mut names = std::collections::HashSet::new();
    for layout in KeyboardLayout::ALL {
        assert!(names.insert(layout.name()), "{} named twice", layout.name());
        assert_eq!(KeyboardLayout::from_name(layout.name()), Some(layout));
        assert_eq!(KeyboardLayout::from_name(&layout.name().to_uppercase()), Some(layout));
        let doc = open(layout, "find");
        assert_eq!(keyboard_attr(&doc, P1, "data-layout"), Some(layout.name()));
        let all: Vec<String> = rows(&doc, P1).concat();
        for c in layout.letters().concat().chars().filter(|c| c.is_alphabetic()) {
            assert!(all.contains(&c.to_string()), "{}: no key {c}", layout.name());
        }
        for k in ["shift", "symbols", "backspace", "space", "enter"] {
            assert!(all.iter().any(|n| n == k), "{}: no {k} key", layout.name());
        }
    }
    assert_eq!(KeyboardLayout::from_name("klingon"), None);
}

/// The regional layouts keep the digits above their letters, Shift before the last row of letters and
/// backspace after it.
#[test]
fn regional_layouts_are_their_regions_rows() {
    let doc = open(KeyboardLayout::Azerty, "find");
    let r = rows(&doc, P1);
    assert_eq!(r[0], keys("1234567890"));
    assert_eq!(r[1], keys("azertyuiop"));
    assert_eq!(r[2], keys("qsdfghjklm"));
    let mut third = vec!["shift".to_string()];
    third.extend(keys("wxcvbn'"));
    third.push("backspace".into());
    assert_eq!(r[3], third);
    assert_eq!(r[4], ["symbols", ",", "space", ".", "enter"]);

    let doc = open(KeyboardLayout::Qwertz, "find");
    assert_eq!(rows(&doc, P1)[1], keys("qwertzuiopü"));
    let doc = open(KeyboardLayout::Dvorak, "find");
    assert_eq!(rows(&doc, P1)[2], keys("aoeuidhtns"));
}

/// Changing the layout of an open keyboard remakes the rows that differ and keeps the rest, digits included,
/// and the focus moves to the first letter only if its key went.
#[test]
fn changing_the_layout_remakes_only_the_rows_that_differ() {
    let mut doc = open(KeyboardLayout::Qwerty, "find");
    let one = key(&doc, P1, "1");
    let z = key(&doc, P1, "z");
    let space = key(&doc, P1, "space");
    step(&mut doc, |d| d.focus(P1, Some(space), FocusFrom::Keyboard));
    step(&mut doc, |d| d.set_keyboard_layout(P1, KeyboardLayout::Spanish));
    assert_eq!(keyboard_attr(&doc, P1, "data-layout"), Some("spanish"));
    assert_eq!(key(&doc, P1, "1"), one, "the digits row stays");
    assert_eq!(key(&doc, P1, "z"), z, "so does the row of z, the same in Spanish");
    assert_eq!(key(&doc, P1, "space"), space);
    assert_eq!(doc.focused(P1), Some(space), "the focus stays on a key that stays");
    assert_eq!(rows(&doc, P1)[2], keys("asdfghjklñ"));

    let a = key(&doc, P1, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    step(&mut doc, |d| d.set_keyboard_layout(P1, KeyboardLayout::Azerty));
    let first = key(&doc, P1, "a");
    assert_ne!(first, a, "the row of a went");
    assert_eq!(
        doc.focused(P1),
        Some(first),
        "and the focus with it, to the first letter"
    );
    assert_eq!(doc.keyboard_layout(P1), KeyboardLayout::Azerty);
}

/// Shift capitalizes letters outside ASCII, and leaves those with no single capital alone.
#[test]
fn shift_capitalizes_every_alphabet() {
    let mut doc = open(KeyboardLayout::Russian, "find");
    let shift = key(&doc, P1, "shift");
    let y = key(&doc, P1, "й");
    step(&mut doc, |d| d.focus(P1, Some(shift), FocusFrom::Keyboard));
    step(&mut doc, |d| d.key_down(P1, Key::Enter, Modifiers::NONE));
    assert_eq!(label(&doc, y), "Й");
    step(&mut doc, |d| d.focus(P1, Some(y), FocusFrom::Keyboard));
    step(&mut doc, |d| d.key_down(P1, Key::Enter, Modifiers::NONE));
    step(&mut doc, |d| d.key_down(P1, Key::Enter, Modifiers::NONE));
    let find = id(&doc, "find");
    assert_eq!(doc.value(find), Some("Йй"), "Shift held for one letter");

    let mut doc = open(KeyboardLayout::Qwertz, "find");
    let shift = key(&doc, P1, "shift");
    step(&mut doc, |d| d.focus(P1, Some(shift), FocusFrom::Keyboard));
    step(&mut doc, |d| d.key_down(P1, Key::Enter, Modifiers::NONE));
    assert_eq!(label(&doc, key(&doc, P1, "ü")), "Ü");
    assert_eq!(label(&doc, key(&doc, P1, "ß")), "ß");
}

/// The A to Z grid: its focus starts on a, a space bar and backspace over the letters, digits after z.
#[test]
fn the_alphabetical_grid_reads_in_order() {
    let mut doc = open(KeyboardLayout::Alphabetical, "find");
    let r = rows(&doc, P1);
    assert_eq!(r[0], ["space", "backspace"]);
    assert_eq!(r[1], keys("abcdef"));
    assert_eq!(r[5], keys("yz1234"));
    assert_eq!(r[6], keys("567890"));
    assert_eq!(r[7], ["shift", "symbols", ",", ".", "enter"]);
    let a = key(&doc, P1, "a");
    assert_eq!(doc.focused(P1), Some(a));
    step(&mut doc, |d| d.key_down(P1, Key::Up, Modifiers::NONE));
    assert_eq!(
        doc.focused(P1),
        Some(key(&doc, P1, "space")),
        "up from a is the space bar"
    );
    // An address's keys go beside Enter.
    let doc = open(KeyboardLayout::Alphabetical, "mail");
    assert_eq!(rows(&doc, P1).last().unwrap(), &["shift", "symbols", "@", ".", "enter"]);
}

/// The d-pad grid starts on e and types common words in few steps: t and h are to its left, the space key
/// under it, and n and i over it.
#[test]
fn the_dpad_grid_types_common_letters_in_few_steps() {
    let mut doc = open(KeyboardLayout::Dpad, "find");
    let e = key(&doc, P1, "e");
    assert_eq!(doc.focused(P1), Some(e), "the focus starts on e");
    let r = rows(&doc, P1);
    assert_eq!(r[3], ["w", "s", "space", "a", "p", "y"]);
    assert_eq!(r[5], ["shift", "symbols", ",", ".", "enter"]);
    let press = |doc: &mut Document, moves: &[Key]| {
        for &m in moves {
            step(doc, |d| d.key_down(P1, m, Modifiers::NONE));
        }
        step(doc, |d| d.key_down(P1, Key::Enter, Modifiers::NONE));
    };
    // t, h, e, then a space and "in".
    press(&mut doc, &[Key::Left]);
    press(&mut doc, &[Key::Left]);
    press(&mut doc, &[Key::Right, Key::Right]);
    press(&mut doc, &[Key::Down]);
    press(&mut doc, &[Key::Up, Key::Up, Key::Left]);
    press(&mut doc, &[Key::Right]);
    let find = id(&doc, "find");
    assert_eq!(doc.value(find), Some("the in"));
}

/// Pads of digits are the same in every layout.
#[test]
fn digit_pads_ignore_the_layout() {
    let qwerty = rows(&open(KeyboardLayout::Qwerty, "pin"), P1);
    for layout in [KeyboardLayout::Dpad, KeyboardLayout::Greek] {
        let doc = open(layout, "pin");
        assert_eq!(rows(&doc, P1), qwerty, "{}", layout.name());
        assert_eq!(doc.attr(doc.focused(P1).unwrap(), "data-key"), Some("1"));
    }
}

/// In split screen, each player's keyboard stays in their own view, the field's nearest ancestor that clips:
/// over a field near the view's bottom, even with room below it on the page.
#[test]
fn a_keyboard_stays_in_the_view_that_clips_its_field() {
    let page = r#"<html><head><style>
        body { margin: 0; font-size: 14px }
        .view { position: relative; width: 500px; height: 300px; overflow: hidden }
        input { position: absolute; left: 20px; top: 220px; width: 160px }
    </style></head><body>
        <div class="view"><input id="top"></div>
        <div class="view"><input id="bottom"></div>
    </body></html>"#;
    let mut doc = Document::from_html("split.html", page);
    step(&mut doc, |_| ());
    let p2 = User::new(2).unwrap();
    for (user, field, view) in [(P1, "top", 0.0), (p2, "bottom", 300.0)] {
        doc.set_keyboard_mode(user, KeyboardMode::OnScreen);
        let f = id(&doc, field);
        step(&mut doc, |d| d.focus(user, Some(f), FocusFrom::Keyboard));
        step(&mut doc, |d| d.key_down(user, Key::Enter, Modifiers::NONE));
        let root = doc.fields.keyboards[user.index()].as_ref().unwrap().root;
        let k = doc.drawn_rect(root).unwrap();
        let input = doc.drawn_rect(f).unwrap();
        assert!(k.y >= view && k.bottom() <= view + 300.0, "{field}: {k:?} in its view");
        assert!(k.bottom() <= input.y, "{field}: above its field, {k:?} over {input:?}");
    }
}

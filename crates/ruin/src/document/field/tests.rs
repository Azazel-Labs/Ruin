use super::*;
use crate::document::Platform;
use crate::document::Viewport;
use crate::document::focus::{FocusFrom, Key};

const P1: User = User::FIRST;

fn p2() -> User {
    User::new(2).unwrap()
}

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

/// Makes a change, brings the frame up to date and checks it against a fresh one.
pub(super) fn step<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> T {
    let out = change(doc);
    let damage = doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    let fresh = doc.frame(viewport()).display_list;
    assert_eq!(live, fresh, "after {damage:?}");
    out
}

pub(super) fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn field(doc: &Document, node: NodeId) -> &Field {
    &doc.fields.list[doc.field_index(node).unwrap()]
}

/// The text a field's text box shows.
fn shown(doc: &Document, node: NodeId) -> String {
    let f = field(doc, node);
    let of = |n: NodeId| doc.tree().node(n).text().unwrap().to_owned();
    of(f.text) + &f.placeholder.map(of).unwrap_or_default()
}

/// Where a user's caret is drawn in its field's text box.
fn caret_x(doc: &Document, user: User) -> f32 {
    let e = doc.selection(user).unwrap();
    let caret = field(doc, e.field).marks[user.index()].unwrap().caret;
    doc.translate(caret).unwrap().0
}

pub(super) fn has_class(doc: &Document, node: NodeId, class: &str) -> bool {
    doc.tree()
        .element(node)
        .unwrap()
        .has_class(doc.atoms().get(class).unwrap())
}

const FORM: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    input { display: block; margin: 4px }
</style></head><body>
    <input id="a" value="hi">
    <input id="b" placeholder="Name">
    <input id="p" type="password" value="abc">
    <input id="m" maxlength="5">
    <input id="w" style="width: 40px">
    <button id="go">Go</button>
</body></html>"#;

/// A field shows its value, its placeholder (`:placeholder-shown`) when empty, or dots for a password; scripts
/// read and set the value, and an unbuilt type is a warning.
#[test]
fn fields_show_values_and_placeholders() {
    let mut doc = Document::from_html("form.html", FORM);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| ());
    let (a, b, p) = (id(&doc, "a"), id(&doc, "b"), id(&doc, "p"));
    assert_eq!((doc.value(a), shown(&doc, a).as_str()), (Some("hi"), "hi"));
    assert_eq!((doc.value(b), shown(&doc, b).as_str()), (Some(""), "Name"));
    let placeholder = |doc: &Document, n: NodeId| doc.tree().node(n).state.contains(ElementState::PLACEHOLDER_SHOWN);
    assert!(placeholder(&doc, b) && !placeholder(&doc, a));
    assert_eq!(shown(&doc, p), "\u{2022}\u{2022}\u{2022}");
    // The placeholder is dimmer than a value.
    let color = |doc: &Document, n: NodeId| doc.current().unwrap().styles.get(n).unwrap().color;
    let holder = doc.tree().node(field(&doc, b).placeholder.unwrap()).parent().unwrap();
    assert_ne!(color(&doc, a), color(&doc, holder));
    assert!(step(&mut doc, |d| d.set_value(b, "Ada\n")));
    assert_eq!((doc.value(b), shown(&doc, b).as_str()), (Some("Ada"), "Ada"));
    assert!(!placeholder(&doc, b));
    step(&mut doc, |d| d.set_attr(a, "value", Some("")));
    assert!(!placeholder(&doc, a));
    step(&mut doc, |d| d.set_attr(a, "placeholder", Some("Say hi")));
    assert_eq!(shown(&doc, a), "Say hi");
    assert!(placeholder(&doc, a));
    step(&mut doc, |d| d.set_attr(p, "type", Some("text")));
    assert_eq!(shown(&doc, p), "abc");

    let doc = Document::from_html(
        "check.html",
        r#"<input type="color"><input type="date"><input type="submit"><input type="checkbox"><input type="range">"#,
    );
    let d = doc.diagnostics();
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code, "planned-input-type");

    // A type HTML doesn't have isn't planned: it's a mistake, likely a typo.
    let doc = Document::from_html(
        "check.html",
        r#"<input type="chekbox"><input type="zzz"><input type="">"#,
    );
    let d = doc.diagnostics();
    assert_eq!(d.iter().map(|d| d.code).collect::<Vec<_>>(), ["unknown-input-type"; 3]);
    assert_eq!(d[0].help.as_deref(), Some("did you mean `checkbox`?"));
}

/// Users type into one field at once, each with their own caret: an insert or delete by one keeps the others'
/// place in the text, and each step matches a fresh frame.
#[test]
fn users_edit_a_field_together() {
    let mut doc = Document::from_html("form.html", FORM);
    step(&mut doc, |_| ());
    let a = id(&doc, "a");
    assert!(step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard)));
    assert_eq!(doc.editing(P1), Some(a));
    assert_eq!(doc.selection(P1).map(|s| (s.anchor, s.caret)), Some((2, 2)));
    let end = caret_x(&doc, P1);
    assert!(end > 5.0, "{end}");
    // The caret is a box as tall as the line, painted where the field's text starts and moved by its translate.
    let caret = field(&doc, a).marks[0].unwrap().caret;
    let text = field(&doc, a).text;
    let inner = doc.tree().node(text).parent().unwrap();
    let layout = &doc.current().unwrap().layout;
    let (c, t) = (layout.box_of(caret).unwrap().rect, layout.box_of(inner).unwrap().rect);
    assert_eq!((c.x, c.y, c.w), (t.x, t.y, 1.0));
    assert!(c.h > 10.0, "{c:?}");
    step(&mut doc, |d| d.focus(p2(), Some(a), FocusFrom::Keyboard));
    assert_eq!(
        step(&mut doc, |d| d.key_down(p2(), Key::Home, false)),
        KeyOutcome::Caret(a)
    );
    assert_eq!(caret_x(&doc, p2()), 0.0);
    // The second user types at the start; the first's caret stays after "hi".
    assert!(step(&mut doc, |d| d.insert_text(p2(), "oh ")));
    assert_eq!(doc.value(a), Some("oh hi"));
    assert_eq!(doc.selection(P1).unwrap().caret, 5);
    assert_eq!(doc.selection(p2()).unwrap().caret, 3);
    assert!(caret_x(&doc, P1) > end && caret_x(&doc, p2()) > 0.0);
    // The first types at the end.
    step(&mut doc, |d| d.insert_text(P1, "!"));
    assert_eq!(doc.value(a), Some("oh hi!"));
    assert_eq!(doc.selection(p2()).unwrap().caret, 3);
    // Shift+Left selects back; Backspace deletes the selection.
    step(&mut doc, |d| d.key_down(P1, Key::Left, true));
    step(&mut doc, |d| d.key_down(P1, Key::Left, true));
    assert_eq!(doc.selected_text(P1), Some("i!"));
    let sel = field(&doc, a).marks[0].unwrap().selection;
    assert!(has_class(&doc, sel, "on"));
    assert_eq!(
        step(&mut doc, |d| d.key_down(P1, Key::Backspace, false)),
        KeyOutcome::Edited(a)
    );
    assert_eq!(doc.value(a), Some("oh h"));
    assert!(!has_class(&doc, sel, "on"));
    // Deleting over the second user's caret moves it to where the deletion was.
    step(&mut doc, |d| d.select(P1, 1, 4));
    step(&mut doc, |d| d.key_down(P1, Key::Delete, false));
    assert_eq!(doc.value(a), Some("o"));
    assert_eq!(doc.selection(p2()).unwrap().caret, 1);
    // Left and Right move the caret, not the focus; Down moves the focus to the next field, editing there.
    step(&mut doc, |d| d.key_down(p2(), Key::Left, false));
    assert_eq!(doc.selection(p2()).unwrap().caret, 0);
    assert_eq!(doc.focused(p2()), Some(a));
    let b = id(&doc, "b");
    assert_eq!(
        step(&mut doc, |d| d.key_down(p2(), Key::Down, false)),
        KeyOutcome::Focused(b)
    );
    assert_eq!(doc.editing(p2()), Some(b));
    let caret2 = field(&doc, a).marks[1].unwrap().caret;
    assert!(!has_class(&doc, caret2, "on"));
    // Enter submits for a user on the host's keyboard.
    assert_eq!(
        step(&mut doc, |d| d.key_down(P1, Key::Enter, false)),
        KeyOutcome::Submitted(a)
    );
    // Select all, then type over it; the caret steps over a whole character.
    step(&mut doc, |d| d.key_down(P1, Key::SelectAll, false));
    step(&mut doc, |d| d.insert_text(P1, "n\u{e9}"));
    assert_eq!(doc.value(a), Some("n\u{e9}"));
    step(&mut doc, |d| d.key_down(P1, Key::Left, false));
    assert_eq!(doc.selection(P1).unwrap().caret, 1);
}

/// `maxlength` caps what's typed, a password's caret follows its dots, a long value scrolls to keep the caret
/// in view, and a click puts the caret by the point.
#[test]
fn limits_passwords_scrolling_and_clicks() {
    let mut doc = Document::from_html("form.html", FORM);
    step(&mut doc, |_| ());
    let (m, p, w) = (id(&doc, "m"), id(&doc, "p"), id(&doc, "w"));
    step(&mut doc, |d| d.focus(P1, Some(m), FocusFrom::Keyboard));
    step(&mut doc, |d| d.insert_text(P1, "abcdefgh"));
    assert_eq!(doc.value(m), Some("abcde"));
    assert!(!step(&mut doc, |d| d.insert_text(P1, "x")));

    step(&mut doc, |d| d.focus(P1, Some(p), FocusFrom::Keyboard));
    let three = caret_x(&doc, P1);
    step(&mut doc, |d| d.key_down(P1, Key::Left, false));
    let two = caret_x(&doc, P1);
    assert!(two < three && two > 0.0, "{two} {three}");
    step(&mut doc, |d| d.key_down(P1, Key::SelectAll, false));
    assert_eq!(doc.selected_text(P1), None);

    step(&mut doc, |d| d.focus(P1, Some(w), FocusFrom::Keyboard));
    step(&mut doc, |d| d.insert_text(P1, "a long name that overflows"));
    let inner = field(&doc, w).inner;
    let (dx, _) = doc.translate(inner).unwrap();
    assert!(dx < -50.0, "{dx}");
    // The caret, moved with its text box, is inside the field's 40px content box.
    let caret = caret_x(&doc, P1) + dx;
    assert!((0.0..=40.0).contains(&caret), "{caret}");
    step(&mut doc, |d| d.key_down(P1, Key::Home, false));
    assert_eq!(doc.translate(inner), None);

    // A click puts the caret at the nearest character boundary.
    let a = id(&doc, "a");
    let r = doc.element_rect(a).unwrap();
    let got = step(&mut doc, |d| d.focus_at(P1, r.x + 4.5, r.y + r.h / 2.0));
    assert_eq!(got, Some(a));
    assert_eq!(doc.selection(P1).unwrap().caret, 0);
    step(&mut doc, |d| d.focus_at(P1, r.x + 60.0, r.y + r.h / 2.0));
    assert_eq!(doc.selection(P1).unwrap().caret, 2);
}

/// A field in a window placed with a translate (as an immediate-mode window is) is where it's seen: a click
/// puts the caret by the character under it, the on-screen keyboard opens below it, and a host's input method
/// goes over it.
#[test]
fn a_translated_fields_keyboard_and_caret_follow_it() {
    let html = r#"<div id="w" style="position: absolute; left: 0; top: 0"><input id="f" value="abcdefgh" style="width: 120px"></div>"#;
    let mut doc = Document::from_html("window.html", html);
    step(&mut doc, |_| ());
    let (w, f) = (id(&doc, "w"), id(&doc, "f"));
    step(&mut doc, |d| {
        d.set_offset(w, Some(crate::document::Translate::px(150.0, 40.0)))
    });
    let laid = doc.element_rect(f).unwrap();
    let seen = doc.drawn_rect(f).unwrap();
    assert_eq!(
        (seen.x - laid.x, seen.y - laid.y, seen.w, seen.h),
        (150.0, 40.0, laid.w, laid.h)
    );
    // A click by the field's left edge, where it's seen, is before the first character.
    step(&mut doc, |d| d.focus_at(P1, seen.x + 4.0, seen.y + seen.h / 2.0));
    assert_eq!(doc.focused(P1), Some(f));
    assert_eq!(doc.selection(P1).unwrap().caret, 0);
    let input = doc.text_input(P1).unwrap();
    assert_eq!(input.rect, seen);
    assert!(input.caret.x >= seen.x, "{:?}", input.caret);
    // Text past the field's end scrolls it: a click by its right edge is then at the end, the scroll counted once.
    step(&mut doc, |d| d.key_down(P1, Key::End, false));
    step(&mut doc, |d| d.insert_text(P1, " and a long tail that overflows"));
    let len = doc.value(f).unwrap().len();
    step(&mut doc, |d| d.key_down(P1, Key::Home, false));
    step(&mut doc, |d| d.key_down(P1, Key::End, false));
    step(&mut doc, |d| d.focus_at(P1, seen.right() - 3.0, seen.y + seen.h / 2.0));
    assert_eq!(doc.selection(P1).unwrap().caret, len);
    let caret = doc.text_input(P1).unwrap().caret;
    assert!(caret.x > seen.x && caret.x <= seen.right(), "{caret:?} {seen:?}");
    // The on-screen keyboard opens below the field as it's seen.
    let two = p2();
    doc.set_keyboard_mode(two, KeyboardMode::OnScreen);
    step(&mut doc, |d| d.focus(two, Some(f), FocusFrom::Keyboard));
    step(&mut doc, |d| d.key_down(two, Key::Enter, false));
    assert!(doc.keyboard_open(two));
    let root = doc.fields.keyboards[1].as_ref().unwrap().root;
    let (_, ky) = doc.translate(root).unwrap();
    assert!(ky >= seen.bottom(), "{ky} {seen:?}");
}

/// A user on the on-screen keyboard opens it with Enter, moves through its keys alone, types with them, and
/// closes it with Done; nobody else's focus reaches their keys.
#[test]
fn on_screen_keyboards_type_for_their_user() {
    let mut doc = Document::from_html("form.html", FORM);
    step(&mut doc, |_| ());
    let (b, go) = (id(&doc, "b"), id(&doc, "go"));
    let two = p2();
    doc.set_keyboard_mode(two, KeyboardMode::OnScreen);
    step(&mut doc, |d| d.focus(two, Some(b), FocusFrom::Keyboard));
    let KeyOutcome::Focused(q) = step(&mut doc, |d| d.key_down(two, Key::Enter, false)) else {
        panic!("Enter didn't open the keyboard")
    };
    assert!(doc.keyboard_open(two));
    assert_eq!(doc.focused(two), Some(q));
    assert_eq!(doc.editing(two), Some(b));
    // Placed below the field.
    let root = doc.fields.keyboards[1].as_ref().unwrap().root;
    let (kx, ky) = doc.translate(root).unwrap();
    let rect = doc.element_rect(b).unwrap();
    assert!(ky >= rect.bottom() && kx >= 0.0, "{kx} {ky} {rect:?}");
    // Tab goes around the keyboard's keys alone.
    for _ in 0..50 {
        step(&mut doc, |d| d.key_down(two, Key::Tab, false));
        assert!(doc.os_key(two, doc.focused(two).unwrap()).is_some());
    }
    // So do the arrow keys.
    step(&mut doc, |d| d.key_down(two, Key::Down, false));
    assert!(doc.os_key(two, doc.focused(two).unwrap()).is_some());
    // Type "Qw": Shift, q, w.
    let key = |doc: &Document, a: Action| {
        let k = doc.fields.keyboards[1].as_ref().unwrap();
        k.keys().find(|k| k.action == a).unwrap().node
    };
    let (shift, qk, wk) = (
        key(&doc, Action::Shift),
        key(&doc, Action::Char('q', '!')),
        key(&doc, Action::Char('w', '@')),
    );
    for k in [shift, qk, wk] {
        step(&mut doc, |d| d.focus(two, Some(k), FocusFrom::Keyboard));
        step(&mut doc, |d| d.key_down(two, Key::Enter, false));
    }
    assert_eq!(doc.value(b), Some("Qw"));
    // The symbols page, by clicks.
    let symbols = key(&doc, Action::Symbols);
    step(&mut doc, |d| d.activate(two, symbols));
    assert_eq!(step(&mut doc, |d| d.activate(two, qk)), KeyOutcome::Edited(b));
    assert_eq!(doc.value(b), Some("Qw!"));
    let back = key(&doc, Action::Backspace);
    step(&mut doc, |d| d.activate(two, back));
    assert_eq!(doc.value(b), Some("Qw"));
    // The first user can't focus the second's keys, by keys, a script or the pointer.
    step(&mut doc, |d| d.focus(P1, Some(go), FocusFrom::Keyboard));
    assert!(!step(&mut doc, |d| d.focus(P1, Some(qk), FocusFrom::Script)));
    for _ in 0..8 {
        step(&mut doc, |d| d.key_down(P1, Key::Tab, false));
        assert!(!doc.fields.keyboards[1].as_ref().unwrap().has(doc.focused(P1).unwrap()));
    }
    let r = doc.element_rect(qk).unwrap();
    step(&mut doc, |d| d.focus_at(P1, r.x + 2.0, r.y + 2.0));
    assert_ne!(doc.focused(P1), Some(qk));
    assert_eq!(doc.activate(P1, qk), KeyOutcome::Ignored);
    // Done closes it and gives the focus back to the field.
    let done = key(&doc, Action::Enter);
    assert_eq!(step(&mut doc, |d| d.activate(two, done)), KeyOutcome::Focused(b));
    assert!(!doc.keyboard_open(two));
    assert_eq!((doc.focused(two), doc.editing(two)), (Some(b), Some(b)));
    // Escape closes it too; the focus moving away closes it and ends the edit.
    step(&mut doc, |d| d.key_down(two, Key::Enter, false));
    assert_eq!(
        step(&mut doc, |d| d.key_down(two, Key::Escape, false)),
        KeyOutcome::Focused(b)
    );
    step(&mut doc, |d| d.key_down(two, Key::Enter, false));
    step(&mut doc, |d| d.focus(two, Some(go), FocusFrom::Pointer));
    assert!(!doc.keyboard_open(two));
    assert_eq!(doc.editing(two), None);
    // A click on a field opens it, the focus staying on the field.
    let r = doc.element_rect(b).unwrap();
    step(&mut doc, |d| d.focus_at(two, r.x + 5.0, r.y + 5.0));
    assert!(doc.keyboard_open(two));
    assert_eq!(doc.focused(two), Some(b));
}

/// Damage from two passes joins into sorted, separate ranges.
#[test]
fn damage_joins() {
    let one = |r: Range<usize>| Damage::Paint(std::iter::once(r).collect());
    assert_eq!(join(Damage::None, one(1..2), 9), one(1..2));
    assert_eq!(join(one(5..8), Damage::Full, 9), Damage::Full);
    assert_eq!(
        join(Damage::Paint(vec![5..8, 1..2]), Damage::Paint(vec![7..9, 3..4]), 9),
        Damage::Paint(vec![1..2, 3..4, 5..9])
    );
}

/// What changed before commands were cut and added moves with them, and two splices are one.
#[test]
fn damage_joins_through_splices() {
    let one = |r: Range<usize>| -> Vec<_> { std::iter::once(r).collect() };
    // Of a list 6 long, command 2 is cut and another takes its place, and command 5 changes.
    let mut next = Splice::redrawn(one(2..3));
    next.change(&one(5..6));
    let Damage::Splice(joined) = join(Damage::Paint(one(1..4)), Damage::Splice(next.clone()), 6) else {
        panic!("a splice");
    };
    assert_eq!((joined.cut(), joined.added()), (&*one(2..3), &*one(2..3)));
    assert_eq!(joined.changed(), [1..2, 3..4, 5..6], "what was cut is gone");
    let Damage::Splice(twice) = join(Damage::Splice(joined), Damage::Splice(next), 6) else {
        panic!("a splice");
    };
    assert_eq!((twice.cut(), twice.added()), (&*one(2..3), &*one(2..3)));
    assert_eq!(twice.changed(), [1..2, 3..4, 5..6]);
}

/// A field's text is centered in it top to bottom, as in browsers, though the field is a block taller than it.
#[test]
fn field_text_is_centered_top_to_bottom() {
    let mut doc = Document::from_html(
        "tall.html",
        r#"<html><head><style>
            body { margin: 0; font-size: 14px }
            input { display: block; height: 40px; padding: 0 8px; border: 1px solid; box-sizing: border-box }
        </style></head><body><input id="a" value="hi"></body></html>"#,
    );
    step(&mut doc, |_| ());
    let a = id(&doc, "a");
    let (outer, inner) = (
        doc.element_rect(a).unwrap(),
        doc.element_rect(field(&doc, a).inner).unwrap(),
    );
    let above = inner.y - outer.y;
    let below = outer.bottom() - inner.bottom();
    assert!(inner.h > 10.0 && (above - below).abs() < 1.0, "{outer:?} {inner:?}");
}

/// The caret blinks: on for half a second, off for half, and on again at once when it moves, as keyframes the
/// renderers play (nothing changes on the CPU as it blinks).
#[test]
fn carets_blink_and_wake_when_they_move() {
    use crate::style::transition::{Animatable, AnimatedValue};
    let mut doc = Document::from_html("form.html", FORM);
    step(&mut doc, |_| ());
    let a = id(&doc, "a");
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    let caret = field(&doc, a).marks[0].unwrap().caret;
    // Whether the caret shows at `time`: its color then isn't transparent.
    let shows = |doc: &Document, time: f64| {
        let t = doc
            .transitions()
            .iter()
            .find(|t| t.node == caret && t.property == Animatable::BackgroundColor)
            .expect("the caret blinks");
        assert!(t.animation.is_some());
        match t.at(time) {
            AnimatedValue::Colors(c) => c[0].a > 0.0,
            v => panic!("{v:?}"),
        }
    };
    assert!(shows(&doc, 0.0) && shows(&doc, 0.4));
    assert!(!shows(&doc, 0.6) && shows(&doc, 1.1) && !shows(&doc, 1.6));
    // Nothing to do on the CPU while it blinks.
    for time in [0.6, 1.1, 1.6] {
        doc.set_time(time);
        assert_eq!(doc.update(viewport()), Damage::None, "at {time}");
    }
    // Typing moves the caret, which shows again from then, and blinks off once it's been still half a second.
    step(&mut doc, |d| d.insert_text(P1, "!"));
    assert!(shows(&doc, 1.6) && shows(&doc, 2.0) && !shows(&doc, 2.2) && shows(&doc, 2.7));
    // Out of the field, nothing blinks.
    step(&mut doc, |d| d.focus(P1, None, FocusFrom::Keyboard));
    assert!(!doc.transitions().iter().any(|t| t.node == caret));
}

/// While a user's on-screen keyboard is open, their real keyboard still types into the field: arrows move the
/// caret, Backspace deletes, text types, and the on-screen keyboard keeps its focus for their gamepad. Escape
/// closes it.
#[test]
fn real_keyboards_type_while_the_on_screen_one_is_open() {
    use crate::document::{Input, KeyEvent};
    let mut doc = Document::from_html("form.html", FORM);
    step(&mut doc, |_| ());
    let a = id(&doc, "a");
    doc.set_keyboard_mode(P1, KeyboardMode::OnScreen);
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    let Some(q) = step(&mut doc, |d| d.open_keyboard(P1, true)) else {
        panic!("no keyboard")
    };
    let key = |doc: &mut Document, k: &str| {
        step(doc, |d| {
            let r = d.input(P1, Input::Key(KeyEvent::down(k, k)));
            d.input(P1, Input::Key(KeyEvent::up(k, k)));
            r
        })
    };
    assert!(key(&mut doc, "ArrowLeft").taken);
    assert_eq!(doc.selection(P1).unwrap().caret, 1);
    assert_eq!(doc.focused(P1), Some(q));
    step(&mut doc, |d| d.input(P1, Input::Key(KeyEvent::down("x", "KeyX"))));
    step(&mut doc, |d| d.input(P1, Input::Text("x")));
    assert_eq!(doc.value(a), Some("hxi"));
    key(&mut doc, "Backspace");
    key(&mut doc, "Backspace");
    assert_eq!(doc.value(a), Some("i"));
    // Space types, rather than pressing the focused key.
    assert!(key(&mut doc, " ").taken);
    step(&mut doc, |d| d.input(P1, Input::Text(" ")));
    assert_eq!(doc.value(a), Some(" i"));
    assert!(doc.keyboard_open(P1));
    assert_eq!(doc.focused(P1), Some(q));
    // The gamepad's d-pad still moves among the keys, and its South presses them.
    step(&mut doc, |d| {
        d.input(
            P1,
            Input::Pad {
                button: crate::document::PadButton::South,
                down: true,
            },
        )
    });
    step(&mut doc, |d| {
        d.input(
            P1,
            Input::Pad {
                button: crate::document::PadButton::South,
                down: false,
            },
        )
    });
    assert_eq!(doc.value(a), Some(" qi"));
    key(&mut doc, "Escape");
    assert!(!doc.keyboard_open(P1));
    assert_eq!(doc.focused(P1), Some(a));
}

#[test]
fn pages_are_searched_for_fields_only_with_their_tags() {
    // The style sheet names `input`, `select` and `textarea`, so their atoms are always there.
    let mut doc = Document::from_html("p.html", r#"<body><p id="p">No fields</p></body></html>"#);
    assert!(doc.fields.list.is_empty());
    let body = doc.body().unwrap();
    step(&mut doc, |doc| {
        doc.insert_html(body, None, r#"<input id="a" value="later">"#).unwrap();
    });
    assert_eq!(doc.value(id(&doc, "a")), Some("later"));
    for (html, value) in [
        (r#"<input id="a" value="one">"#, "one"),
        (r#"<textarea id="a">two</textarea>"#, "two"),
        (r#"<select id="a"><option>three</option></select>"#, "three"),
    ] {
        let doc = Document::from_html("p.html", &format!("<body>{html}</body>"));
        assert_eq!(doc.value(id(&doc, "a")), Some(value), "{html}");
    }
}

/// An empty field's caret waits where its first character will go: at the side its text is aligned to. The empty line
/// after a text area's last line break does the same.
#[test]
fn an_empty_fields_caret_is_where_its_text_is_aligned() {
    let html = |style: &str| {
        format!(
            r#"<html><head><style>input, textarea {{ width: 200px; padding: 0; border: none; {style} }}</style></head>
            <body><input id="a"><textarea id="t"></textarea></body></html>"#
        )
    };
    for (style, x) in [
        ("", 0.0),
        ("text-align: right", 200.0),
        ("text-align: center", 100.0),
        ("text-align: end", 200.0),
        ("direction: rtl", 200.0),
        ("direction: rtl; text-align: end", 0.0),
    ] {
        let mut doc = Document::from_html("p.html", &html(style));
        step(&mut doc, |_| ());
        for name in ["a", "t"] {
            let node = id(&doc, name);
            step(&mut doc, |d| d.focus(P1, Some(node), FocusFrom::Keyboard));
            assert_eq!(caret_x(&doc, P1), x, "{name}, {style:?}");
        }
        let area = id(&doc, "t");
        step(&mut doc, |d| d.set_value(area, "one\n"));
        step(&mut doc, |d| d.select(P1, 4, 4));
        assert_eq!(caret_x(&doc, P1), x, "after a line break, {style:?}");
    }
}

/// A field is as tall empty as with text in it, with or without a placeholder, and lines up with the text beside
/// it the same way, as in browsers: emptying it moves nothing. So in the native style's looks too.
#[test]
fn an_emptied_field_keeps_its_size_and_baseline() {
    const FIELDS: &str = r#"
        <p id="line">Name <input id="i"> and <input id="ph" placeholder="Ada"> or <input id="pw" type="password">
            <span id="after">after</span></p>
        <div style="display: flex; align-items: baseline"><span id="beside">Note</span><textarea id="t"></textarea>
            <input id="e" type="email" style="line-height: 30px"></div>
        <input id="big" style="font-size: 24px; line-height: 2">
        <div id="below">below</div>"#;
    let ids = ["i", "ph", "pw", "t", "e", "big", "after", "beside", "below"];
    let looks = [
        ("plain", None),
        ("android", Some(Platform::Android)),
        ("ios", Some(Platform::Ios)),
        ("windows", Some(Platform::Windows)),
    ];
    for (look, platform) in looks {
        let head = match platform {
            Some(_) => "<link rel='stylesheet' href='ruin:native'>",
            None => "<style>body { margin: 0; font-size: 14px }</style>",
        };
        let html = format!(
            "<html><head>{head}<style>#line input {{ display: inline-block }}</style></head><body>{FIELDS}</body></html>"
        );
        let mut doc = Document::from_html("fields.html", &html);
        doc.set_platform(platform);
        doc.load_links_with(|href| Err(format!("asked for {href}")));
        step(&mut doc, |_| ());
        let rects = |doc: &Document| {
            ids.iter()
                .map(|&i| (i, doc.element_rect(id(doc, i)).unwrap()))
                .collect::<Vec<_>>()
        };
        let fields = ["i", "ph", "pw", "t", "e", "big"];
        let empty = rects(&doc);
        for f in fields {
            step(&mut doc, |d| d.set_value(id(d, f), "Hello"));
        }
        let filled = rects(&doc);
        assert_eq!(empty, filled, "{look}: empty, then filled");
        // Cut back out, as a user deletes it.
        for f in fields {
            step(&mut doc, |d| d.set_value(id(d, f), ""));
        }
        assert_eq!(rects(&doc), filled, "{look}: emptied again");
        // An empty field's text box is a line of its text tall, as a filled one's is.
        for f in fields {
            let inner = doc.element_rect(field(&doc, id(&doc, f)).inner).unwrap();
            assert!(inner.h > 10.0, "{look}: {f}'s text box is {inner:?}");
        }
    }
}

/// The caret steps over a whole emoji, flag or accented letter; Delete takes one whole, Backspace an emoji whole
/// and an accent alone; a click lands beside one, never in it; and a password shows a dot for each.
#[test]
fn carets_move_by_whole_characters() {
    let family = "👨\u{200d}👩\u{200d}👧";
    let html = format!(
        r#"<html><body><input id="a" value="a{family}e&#x301;b"><input id="p" type="password" value="{family}🇫🇷c">
        <textarea id="t">{family}x</textarea></body></html>"#
    );
    let mut doc = Document::from_html("chars.html", &html);
    let (a, p, t) = (id(&doc, "a"), id(&doc, "p"), id(&doc, "t"));
    let emoji = 1 + family.len();
    step(&mut doc, |d| d.focus(P1, Some(a), FocusFrom::Keyboard));
    step(&mut doc, |d| d.select(P1, 0, 0));
    let mut stops = Vec::new();
    for _ in 0..5 {
        stops.push(doc.selection(P1).unwrap().caret);
        step(&mut doc, |d| d.key_down(P1, Key::Right, false));
    }
    assert_eq!(stops, [0, 1, emoji, emoji + 3, emoji + 4]);
    step(&mut doc, |d| d.key_down(P1, Key::Left, false));
    step(&mut doc, |d| d.key_down(P1, Key::Backspace, false));
    assert_eq!(doc.value(a).unwrap(), format!("a{family}eb"));
    step(&mut doc, |d| d.key_down(P1, Key::Backspace, false));
    step(&mut doc, |d| d.key_down(P1, Key::Backspace, false));
    assert_eq!(doc.value(a), Some("ab"));
    step(&mut doc, |d| d.set_value(a, &format!("{family}ab")));
    step(&mut doc, |d| d.select(P1, 0, 0));
    step(&mut doc, |d| d.key_down(P1, Key::Delete, false));
    assert_eq!(doc.value(a), Some("ab"));

    assert_eq!(shown(&doc, p).chars().count(), 3);
    step(&mut doc, |d| d.focus(P1, Some(p), FocusFrom::Keyboard));
    step(&mut doc, |d| d.select(P1, 0, 0));
    step(&mut doc, |d| d.key_down(P1, Key::Right, false));
    assert_eq!(doc.selection(P1).unwrap().caret, family.len());
    let before = caret_x(&doc, P1);
    step(&mut doc, |d| d.key_down(P1, Key::Right, false));
    assert!(caret_x(&doc, P1) > before);

    let v = doc.value(t).unwrap().to_owned();
    let rect = doc.element_rect(t).unwrap();
    for x in 0..rect.w as usize {
        doc.pointer_in_field(P1, t, rect.x + x as f32, rect.y + 6.0);
        if let Some(e) = doc.selection(P1).filter(|e| e.field == t) {
            assert!(grapheme::is_boundary(&v, e.caret), "{x}: {}", e.caret);
        }
    }
}

/// `::placeholder` styles the placeholder and nothing else: the value and the caret keep the field's color.
#[test]
fn the_placeholder_has_a_style_of_its_own() {
    let css = "body { margin: 0 } input { color: #00f; padding: 0; border: 0 } input::placeholder { color: #f00; font-style: italic }
               textarea:focus::placeholder { opacity: 0.5 }";
    let html = format!(
        r#"<html><head><style>{css}</style></head><body><input id="a" placeholder="Name"><input id="b"><textarea id="t" placeholder="Notes"></textarea></body></html>"#
    );
    let mut doc = Document::from_html("placeholder.html", &html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let vp = Viewport {
        width: 300.0,
        height: 200.0,
        auto_height: false,
    };
    let settle = |doc: &mut Document| {
        doc.update(vp);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(vp).display_list);
    };
    settle(&mut doc);
    let [a, b, t] = ["a", "b", "t"].map(|n| doc.element_by_id(n).unwrap());
    let red = |doc: &Document, n: NodeId| {
        let frame = doc.current().unwrap();
        let holder = doc
            .tree()
            .descendants(n)
            .find(|&c| doc.tag_name(c) == Some("ruin-placeholder"));
        holder.map(|h| {
            let color = frame.styles.get(h).unwrap().color;
            (color.r > 0.9, doc.text_of(h))
        })
    };
    assert_eq!(red(&doc, a), Some((true, "Name".into())));
    assert_eq!(red(&doc, b), None);
    let user = User::FIRST;
    doc.focus(user, Some(a), FocusFrom::Script);
    settle(&mut doc);
    doc.insert_text(user, "Ada");
    settle(&mut doc);
    assert_eq!((doc.value(a), red(&doc, a)), (Some("Ada"), Some((true, String::new()))));
    doc.set_value(a, "");
    doc.set_attr(a, "placeholder", Some("Your name"));
    doc.set_attr(b, "placeholder", Some("Later"));
    doc.focus(user, Some(t), FocusFrom::Script);
    settle(&mut doc);
    assert_eq!(red(&doc, a), Some((true, "Your name".into())));
    assert_eq!(red(&doc, b), Some((true, "Later".into())));
    doc.set_attr(a, "placeholder", None);
    doc.set_value(t, "Two\nlines");
    settle(&mut doc);
    assert_eq!(red(&doc, a), Some((true, String::new())));
}

/// `field-sizing: content` makes a field as wide as its text, or its placeholder, and a text area as tall too; `rows`
/// says how tall one that isn't is.
#[test]
fn a_field_can_be_as_big_as_its_text() {
    let html = r#"<html><head><style>body { margin: 0 } input, textarea { field-sizing: content; padding: 0 5px; border: 0; vertical-align: top }
        textarea { max-width: 100px; min-height: 3em } #r { field-sizing: fixed; min-height: 0; line-height: 20px; box-sizing: border-box; padding: 2px }</style></head>
        <body><input id="a" placeholder="Type"><input id="b" value="W"><textarea id="t">One</textarea><textarea id="r" rows="3"></textarea></body></html>"#;
    let mut doc = Document::from_html("sizing.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| ());
    let [a, b, t, r] = ["a", "b", "t", "r"].map(|n| id(&doc, n));
    let size = |doc: &Document, n: NodeId| {
        let r = doc.element_rect(n).unwrap();
        (r.w, r.h)
    };
    let hint = size(&doc, a).0;
    assert!(hint > 25.0 && hint < 60.0, "{hint}");
    let user = User::FIRST;
    doc.focus(user, Some(a), FocusFrom::Script);
    step(&mut doc, |d| d.insert_text(user, "i"));
    let one = size(&doc, a).0;
    assert!(one < hint && one > 10.0, "{one}");
    step(&mut doc, |d| d.insert_text(user, "mmmmmmmmmmmmmmmmmmmmmmmm"));
    // Past the 150 pixels it would have, and showing all of it from its start.
    assert!(size(&doc, a).0 > 200.0);
    let inner = field(&doc, a).inner;
    assert_eq!(doc.translate(inner).unwrap_or_default().0, 0.0);
    assert!(size(&doc, b).0 < 30.0);
    let small = size(&doc, t);
    assert!((small.1 - 40.0).abs() < 0.1, "{small:?}");
    step(&mut doc, |d| {
        d.set_value(t, "One\ntwo\nthree\nfour and a line long enough to wrap")
    });
    let big = size(&doc, t);
    assert_eq!(big.0, 110.0);
    assert!(big.1 > 80.0, "{big:?}");
    assert_eq!(size(&doc, r).1, 64.0);
    step(&mut doc, |d| d.set_attr(r, "rows", None));
    assert_eq!(size(&doc, r).1, 44.0);
}

use super::*;
use crate::document::{Button, EventKind, Input, KeyEvent, KeyboardMode, Modifiers, Pointer, Viewport};

const U: User = User::FIRST;
const VP: Viewport = Viewport {
    width: 500.0,
    height: 500.0,
    auto_height: false,
};

fn open(body: &str) -> Document {
    let mut doc = Document::from_html("t.html", &format!("<!doctype html><body>{body}</body>"));
    let found: Vec<_> = doc.diagnostics().iter().map(|d| d.message.clone()).collect();
    assert!(found.is_empty(), "{found:?}");
    doc.set_today("2026-12-25");
    doc.update(VP);
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap_or_else(|| panic!("no #{name}"))
}

fn press(doc: &mut Document, node: NodeId) -> KeyOutcome {
    let r = doc.drawn_rect(node).unwrap_or_else(|| panic!("not drawn"));
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.input(U, Input::PointerMove(pointer));
    doc.input(U, Input::PointerDown { pointer, button });
    let out = doc.input(U, Input::PointerUp { pointer, button }).outcome;
    settle(doc);
    out
}

/// Updates `doc`, which must then be as a fresh frame of it is.
fn settle(doc: &mut Document) {
    doc.update(VP);
    let fresh = doc.frame(VP);
    let live = doc.current().unwrap().clone();
    assert_eq!(doc.render(&live, 1.0).pixels, doc.render(&fresh, 1.0).pixels);
}

fn part(doc: &Document, input: NodeId, tag: &str, nth: usize) -> NodeId {
    let mut all = doc.tree.descendants(input).filter(|&n| doc.tag_name(n) == Some(tag));
    all.nth(nth).unwrap_or_else(|| panic!("no {tag} {nth}"))
}

/// The day of `input`'s calendar's page that says `label`.
fn day(doc: &Document, input: NodeId, label: &str) -> NodeId {
    let days = doc
        .tree
        .descendants(input)
        .filter(|&n| doc.tag_name(n) == Some("ruin-day"));
    let mut named = days.filter(|&n| doc.attr(n, "aria-label") == Some(label));
    named.next().unwrap_or_else(|| panic!("no {label}"))
}

#[test]
fn a_calendar_opens_under_its_field_and_chooses_a_day() {
    // The page's own popovers have their looks, and its picker isn't one.
    let mut doc = open(
        r#"<style>[popover] { width: 20px; inset: 200px; background: red }</style>
        <input id="d" type="date" value="2026-02-10">"#,
    );
    doc.set_event_log(true);
    let d = id(&doc, "d");
    let icon = part(&doc, d, "ruin-picker-icon", 0);
    assert_eq!(press(&mut doc, icon), KeyOutcome::Pressed);
    let panel = part(&doc, d, "ruin-chooser", 0);
    assert!(doc.drawn_rect(panel).unwrap().w > 190.0);
    let (field, at) = (doc.drawn_rect(d).unwrap(), doc.drawn_rect(panel).unwrap());
    assert!(
        (at.x - field.x).abs() < 0.01 && (at.y - field.bottom()).abs() < 0.01,
        "under the field"
    );
    assert_eq!(doc.text_of(part(&doc, d, "ruin-calendar-title", 0)), "February 2026");
    assert_eq!(doc.text_of(part(&doc, d, "ruin-weekday", 0)), "Su");
    // February 2026 starts on a Sunday, and the day chosen shows.
    assert_eq!(doc.text_of(part(&doc, d, "ruin-day", 0)), "1");
    let tenth = day(&doc, d, "10 February 2026");
    assert!(doc.tree.node(tenth).state.contains(ElementState::CHECKED));
    assert_eq!(doc.focused(U), Some(tenth));

    let on = part(&doc, d, "ruin-calendar-step", 1);
    press(&mut doc, on);
    assert_eq!(doc.text_of(part(&doc, d, "ruin-calendar-title", 0)), "March 2026");
    let to = day(&doc, d, "3 March 2026");
    assert_eq!(press(&mut doc, to), KeyOutcome::Edited(d));
    assert_eq!(doc.value(d), Some("2026-03-03"));
    assert!(doc.drawn_rect(panel).is_none(), "it closes");
    assert_eq!(doc.editing(U), Some(d), "and the field has the focus back");
}

#[test]
fn the_keys_move_through_the_days_and_choose_one() {
    let mut doc = open(r#"<input id="d" type="date" min="2026-12-20" max="2027-02-10">"#);
    let d = id(&doc, "d");
    doc.focus(U, Some(d), FocusFrom::Keyboard);
    assert!(doc.show_picker(U, d).changed());
    assert!(!doc.show_picker(U, d).changed(), "it's open");
    settle(&mut doc);
    let at = |doc: &Document| {
        doc.focused(U)
            .and_then(|n| doc.attr(n, "aria-label"))
            .unwrap()
            .to_owned()
    };
    assert_eq!(at(&doc), "25 December 2026", "today");
    for (key, to) in [
        (Key::Right, "26 December 2026"),
        (Key::Down, "2 January 2027"),
        (Key::Home, "27 December 2026"),
        (Key::End, "2 January 2027"),
        (Key::PageDown, "2 February 2027"),
        (Key::Up, "26 January 2027"),
        (Key::PageUp, "26 December 2026"),
        (Key::PageUp, "26 November 2026"),
    ] {
        doc.key_down(U, key, Modifiers::NONE);
        settle(&mut doc);
        assert_eq!(at(&doc), to, "{key:?}");
    }
    assert_eq!(
        doc.key_down(U, Key::Enter, Modifiers::NONE),
        KeyOutcome::Pressed,
        "it's before `min`"
    );
    assert_eq!(doc.value(d), Some(""));
    doc.key_down(U, Key::PageDown, Modifiers::NONE);
    assert_eq!(doc.key_down(U, Key::Enter, Modifiers::NONE), KeyOutcome::Edited(d));
    assert_eq!(doc.value(d), Some("2026-12-26"));
    // Escape closes it, choosing nothing.
    doc.show_picker(U, d);
    doc.key_down(U, Key::Escape, Modifiers::NONE);
    assert_eq!(doc.open_panel_of(d), None);
    assert_eq!(doc.value(d), Some("2026-12-26"));
}

#[test]
fn weeks_months_and_times_of_day_keep_their_own_form() {
    let mut doc = open(
        r#"<input id="w" type="week" value="2026-W01"><input id="m" type="month" value="2026-05">
        <input id="t" type="datetime-local" value="2026-05-06T09:30"><input id="n" type="time">"#,
    );
    doc.set_calendar_names(CalendarNames {
        first_day: 1,
        ..CalendarNames::default()
    });
    let [w, m, t, n] = ["w", "m", "t", "n"].map(|n| id(&doc, n));
    doc.show_picker(U, w);
    settle(&mut doc);
    assert_eq!(doc.text_of(part(&doc, w, "ruin-weekday", 0)), "Mo");
    let marked = |doc: &Document| {
        let days = doc.tree.descendants(w).filter(|&n| doc.tag_name(n) == Some("ruin-day"));
        days.filter(|&n| doc.tree.node(n).state.contains(ElementState::CHECKED))
            .count()
    };
    assert_eq!(marked(&doc), 7, "the whole week");
    let to = day(&doc, w, "7 January 2026");
    assert_eq!(press(&mut doc, to), KeyOutcome::Edited(w));
    assert_eq!(doc.value(w), Some("2026-W02"));

    doc.show_picker(U, m);
    settle(&mut doc);
    assert_eq!(doc.text_of(part(&doc, m, "ruin-calendar-title", 0)), "2026");
    doc.key_down(U, Key::Down, Modifiers::NONE);
    doc.key_down(U, Key::Enter, Modifiers::NONE);
    assert_eq!(doc.value(m), Some("2026-08"));

    doc.show_picker(U, t);
    doc.key_down(U, Key::Right, Modifiers::NONE);
    doc.key_down(U, Key::Enter, Modifiers::NONE);
    assert_eq!(doc.value(t), Some("2026-05-07T09:30"), "with the time it had");
    assert!(!doc.show_picker(U, n).changed(), "a time is typed");
}

#[test]
fn a_color_is_chosen_with_sliders_or_its_code() {
    let mut doc =
        open(r##"<form id="f"><input id="c" type="color" value="#FF0000"><input type="color" id="none"></form>"##);
    doc.set_event_log(true);
    let c = id(&doc, "c");
    assert_eq!(doc.value(c), Some("#ff0000"));
    assert_eq!(doc.value(id(&doc, "none")), Some("#000000"));
    press(&mut doc, c);
    let panel = part(&doc, c, "ruin-chooser", 0);
    assert_eq!(doc.open_panel_of(c), Some(panel));
    let [hue, saturation] = [0, 1].map(|k| part(&doc, c, "ruin-slider", k));
    assert_eq!(doc.focused(U), Some(hue));
    assert_eq!(
        doc.key_down(U, Key::End, Modifiers::NONE),
        KeyOutcome::Pressed,
        "all the way around is red again"
    );
    doc.set_value(hue, "119");
    assert_eq!(doc.key_down(U, Key::Right, Modifiers::NONE), KeyOutcome::Edited(c));
    assert_eq!(doc.value(c), Some("#00ff00"));
    assert_eq!(
        doc.key_down(U, Key::Down, Modifiers::NONE),
        KeyOutcome::Focused(saturation)
    );
    doc.key_down(U, Key::Home, Modifiers::NONE);
    assert_eq!(doc.value(c), Some("#ffffff"));
    doc.key_down(U, Key::End, Modifiers::NONE);
    assert_eq!(doc.value(c), Some("#00ff00"), "white keeps the hue it had");
    settle(&mut doc);
    // Dragged there.
    press(&mut doc, saturation);
    assert!(doc.value(c).unwrap() != "#00ff00", "pressed halfway along");
    let hex = part(&doc, c, "ruin-field", 0);
    doc.focus(U, Some(hex), FocusFrom::Keyboard);
    doc.input(
        U,
        Input::Nav {
            key: Key::SelectAll,
            down: true,
            shift: false,
        },
    );
    let r = doc.input(U, Input::Text("#336699"));
    assert_eq!(r.outcome, KeyOutcome::Edited(c));
    assert_eq!(doc.value(c), Some("#336699"));
    assert!(doc.events().iter().any(|e| e.node == c && e.kind == EventKind::Edited));
    doc.key_down(U, Key::Enter, Modifiers::NONE);
    assert_eq!(doc.open_panel_of(c), None);
    // It opens again, and a press on it closes it.
    press(&mut doc, c);
    assert!(doc.open_panel_of(c).is_some());
    press(&mut doc, c);
    assert!(doc.open_panel_of(c).is_none());
    assert!(doc.set_value(c, "#ABCDEF").changed());
    assert_eq!(doc.value(c), Some("#abcdef"));
    // Any CSS color, less its alpha.
    assert_eq!(doc.set_value(c, "rgb(171 205 239 / 50%)"), Change::Unchanged);
    doc.set_value(c, "rebeccapurple");
    assert_eq!(doc.value(c), Some("#663399"));
    doc.set_value(c, "#ABCDEF");
    assert_eq!(doc.value(c), Some("#abcdef"));
    let f = id(&doc, "f");
    assert!(doc.reset_form(U, f).changed());
    assert_eq!(doc.value(c), Some("#ff0000"));
}

#[test]
fn a_calendar_opens_by_key_and_where_the_on_screen_keyboard_would() {
    let mut doc = open(r#"<input id="d" type="date"><input id="r" type="date" readonly value="2026-01-01">"#);
    let [d, r] = ["d", "r"].map(|n| id(&doc, n));
    doc.focus(U, Some(d), FocusFrom::Keyboard);
    let alt = Modifiers {
        alt: true,
        ..Modifiers::NONE
    };
    let mut down = KeyEvent::down("ArrowDown", "ArrowDown");
    down.mods = alt;
    doc.input(U, Input::Key(down));
    assert!(doc.open_panel_of(d).is_some());
    doc.key_down(U, Key::Escape, Modifiers::NONE);
    assert!(!doc.show_picker(U, r).changed(), "it can't be changed");
    doc.set_keyboard_mode(U, KeyboardMode::OnScreen);
    doc.focus(U, Some(d), FocusFrom::Keyboard);
    doc.key_down(U, Key::Enter, Modifiers::NONE);
    assert!(doc.open_panel_of(d).is_some());
}

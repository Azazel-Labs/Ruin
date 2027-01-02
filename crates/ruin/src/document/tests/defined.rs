//! Elements the app defines ([`Document::define_element`]): filled in from their template once, wherever they
//! come from, matched by `:defined`, styled by their sheet, and driven by their [`Behavior`], each change as a
//! fresh frame has it.

use super::*;
use crate::document::focus::{FocusFrom, Key, User};
use crate::document::{Behavior, DefineError, ElementDef, EventKind, Handled, Pointed};
use crate::document::{Button, Input, PadAxis, PadButton, Pointer, Stick};

const U: User = User::FIRST;

const PAGE: &str = r#"<style>
    body { margin: 0 }
    my-card:not(:defined) { display: none }
    p { display: block; height: 10px; margin: 0 }
</style>
<my-card id="a"><p id="inside">a</p></my-card>
<div id="box"></div>"#;

fn card() -> ElementDef {
    ElementDef::new()
        .template(r#"<header class="top">Card</header><section class="body"><slot></slot></section>"#)
        .css("my-card { display: block; width: 80px } my-card .top { display: block; height: 6px } my-card section { display: block; padding: 2px }")
        .attr("role", "group")
}

fn tags(d: &Document, n: NodeId) -> Vec<String> {
    d.tree.children(n).map(|c| d.selector(c)).collect()
}

#[test]
fn a_definition_fills_in_what_the_page_has_and_what_comes_later() {
    let mut d = Document::from_html("cards.html", PAGE);
    d.update(viewport());
    let a = d.element_by_id("a").unwrap();
    // Not defined yet: `:not(:defined)` hides it.
    assert_eq!(d.element_rect(a).map(|r| r.h), None);
    assert!(!d.is_defined("my-card"));

    step(&mut d, |d| d.define_element("my-card", card()).unwrap());
    assert!(d.is_defined("my-card"));
    assert_eq!(tags(&d, a), ["header.top", "section.body"]);
    let inside = d.element_by_id("inside").unwrap();
    let section = d.tree.node(inside).parent().unwrap();
    assert_eq!(d.selector(section), "section.body");
    assert_eq!(d.attr(a, "role"), Some("group"));
    // 6px header, the section's 2px padding around the slotted 10px paragraph.
    assert_eq!(d.element_rect(a).map(|r| (r.w, r.h)), Some((80.0, 20.0)));

    // One inserted later is filled in as it goes in, and keeps a role it has.
    let boxed = d.element_by_id("box").unwrap();
    let mut made = Vec::new();
    step(&mut d, |d| {
        made = d
            .insert_html(boxed, None, r#"<my-card role="note">b</my-card>"#)
            .unwrap();
    });
    assert_eq!(tags(&d, made[0]), ["header.top", "section.body"]);
    assert_eq!(d.attr(made[0], "role"), Some("note"));

    // A copy copies what was filled in, once.
    let mut copy = None;
    step(&mut d, |d| copy = Some(d.insert_clone(boxed, None, made[0]).unwrap()));
    assert_eq!(tags(&d, copy.unwrap()), ["header.top", "section.body"]);
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn an_attribute_with_capitals_is_found_lowercase() {
    for (css, wide) in [
        ("x-gauge[maxvalue='40'] { width: 40px }", 40.0),
        ("x-gauge[maxValue='40'] { width: 40px }", 40.0),
        ("x-gauge { width: attr(maxValue px, 7px) }", 40.0),
        ("x-gauge[maxvalue='9'] { width: 90px }", 7.0),
    ] {
        let page = format!(
            "<style>x-gauge {{ display: block; width: 7px; height: 10px }} {css}</style><x-gauge id='g' maxValue='40'></x-gauge>"
        );
        let mut d = Document::from_html("gauge.html", &page);
        let def = ElementDef::new().attr("maxValue", "100");
        d.define_element("x-gauge", def).unwrap();
        d.update(viewport());
        let g = d.element_by_id("g").unwrap();
        assert_eq!(d.element_rect(g).map(|r| r.w), Some(wide), "{css}");
        assert_eq!(d.attr(g, "maxvalue"), Some("40"));
        step(&mut d, |d| assert!(d.set_attr(g, "maxValue", Some("9")).changed()));
        assert_eq!(d.attr(g, "maxvalue"), Some("9"));
        assert_eq!(d.tree.element(g).unwrap().attrs.len(), 2, "its id, and the one value");
    }
}

#[test]
fn names_must_be_custom_and_defined_once() {
    let mut d = Document::from_html("cards.html", PAGE);
    assert_eq!(
        d.define_element("card", ElementDef::new()),
        Err(DefineError::NotCustomName("card".into()))
    );
    assert!(matches!(
        d.define_element("ruin-card", ElementDef::new()),
        Err(DefineError::NotCustomName(_))
    ));
    d.define_element("my-card", ElementDef::new()).unwrap();
    assert_eq!(
        d.define_element("my-card", card()),
        Err(DefineError::AlreadyDefined("my-card".into()))
    );
}

#[test]
fn a_template_that_holds_itself_stops() {
    let mut d = Document::from_html("loop.html", "<my-loop id=l></my-loop>");
    d.define_element("my-loop", ElementDef::new().template("<my-loop></my-loop>"))
        .unwrap();
    d.update(viewport());
    let l = d.element_by_id("l").unwrap();
    assert!(d.tree.descendants(l).count() < 40);
}

/// A dial: a press or drag sets `value` from 0 to 100 across it and holds `:state(dragging)`; the arrow keys step
/// it by 10; the wheel by 1.
struct Dial;

fn set_value(doc: &mut Document, node: NodeId, v: i32) -> Handled {
    let v = v.clamp(0, 100).to_string();
    if doc.set_attr(node, "value", Some(&v)).changed() {
        doc.emit(User::FIRST, node, "dial-change", &v);
        Handled::Edited
    } else {
        Handled::Taken
    }
}

fn value(doc: &Document, node: NodeId) -> i32 {
    doc.attr(node, "value").and_then(|v| v.parse().ok()).unwrap_or(0)
}

impl Behavior for Dial {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        doc.set_custom_state(at.node, "dragging", true);
        set_value(doc, at.node, (at.across * 100.0).round() as i32)
    }

    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        set_value(doc, at.node, (at.across * 100.0).round() as i32)
    }

    fn release(&self, doc: &mut Document, _: User, node: NodeId) {
        doc.set_custom_state(node, "dragging", false);
    }

    fn key(&self, doc: &mut Document, _: User, node: NodeId, key: Key, _: bool) -> Handled {
        let v = value(doc, node);
        match key {
            Key::Right | Key::Up => set_value(doc, node, v + 10),
            Key::Left | Key::Down => set_value(doc, node, v - 10),
            _ => Handled::No,
        }
    }

    fn wheel(&self, doc: &mut Document, at: &Pointed, _: f32, dy: f32) -> Handled {
        let v = value(doc, at.node);
        set_value(doc, at.node, v - dy.signum() as i32)
    }
}

const DIALS: &str = r#"<style>
    body { margin: 0; height: 2000px }
    my-dial { display: block; width: 100px; height: 20px; background: gray }
    my-dial:state(dragging) { height: 30px }
    my-dial[value="100"] { width: 120px }
</style>
<my-dial id="d" value="40"><b>knob</b></my-dial>
<button id="after">after</button>"#;

fn input(d: &mut Document, i: Input<'_>) -> KeyOutcome {
    let mut out = KeyOutcome::Ignored;
    step(d, |d| out = d.input(U, i).outcome);
    out
}

#[test]
fn a_behavior_takes_the_press_the_drag_and_the_release() {
    let mut d = Document::from_html("dials.html", DIALS);
    d.define_element("my-dial", ElementDef::new().focusable().behavior(Dial))
        .unwrap();
    d.set_event_log(true);
    d.update(viewport());
    let dial = d.element_by_id("d").unwrap();
    assert_eq!(d.attr(dial, "tabindex"), Some("0"));
    let press = |x, y| Input::PointerDown {
        pointer: Pointer::mouse(x, y),
        button: Button::Primary,
    };
    // A press on the knob inside is the dial's.
    assert_eq!(input(&mut d, press(25.0, 10.0)), KeyOutcome::Edited(dial));
    assert_eq!(value(&d, dial), 25);
    assert!(d.has_custom_state(dial, "dragging"));
    assert_eq!(d.element_rect(dial).unwrap().h, 30.0);
    // Dragged past its end, it holds there.
    input(&mut d, Input::PointerMove(Pointer::mouse(400.0, 10.0)));
    assert_eq!(value(&d, dial), 100);
    assert_eq!(d.element_rect(dial).unwrap().w, 120.0);
    input(
        &mut d,
        Input::PointerUp {
            pointer: Pointer::mouse(400.0, 10.0),
            button: Button::Primary,
        },
    );
    assert!(!d.has_custom_state(dial, "dragging"));
    assert_eq!(d.element_rect(dial).unwrap().h, 20.0);
}

#[test]
fn a_behavior_takes_keys_while_focused_and_the_wheel_before_the_page_scrolls() {
    let mut d = Document::from_html("dials.html", DIALS);
    d.define_element("my-dial", ElementDef::new().focusable().behavior(Dial))
        .unwrap();
    d.set_event_log(true);
    d.update(viewport());
    let dial = d.element_by_id("d").unwrap();
    d.focus(U, Some(dial), FocusFrom::Keyboard);
    let nav = |key| Input::Nav {
        key,
        down: true,
        shift: false,
    };
    // The app reads the frame's events between the input and the update.
    let (mut out, mut logged) = (KeyOutcome::Ignored, false);
    step(&mut d, |d| {
        out = d.input(U, nav(Key::Right)).outcome;
        logged = d.events().iter().any(|e| {
            e.node == dial
                && matches!(&e.kind, EventKind::Custom { name, detail } if &**name == "dial-change" && &**detail == "50")
        });
    });
    assert_eq!(out, KeyOutcome::Edited(dial));
    assert_eq!(value(&d, dial), 50);
    assert!(logged);
    // A key it doesn't take goes on: Tab moves the focus off.
    input(&mut d, nav(Key::Tab));
    assert_eq!(d.focused(U), d.element_by_id("after"));

    input(&mut d, Input::PointerMove(Pointer::mouse(50.0, 10.0)));
    assert_eq!(
        input(&mut d, Input::Wheel { dx: 0.0, dy: 30.0 }),
        KeyOutcome::Edited(dial)
    );
    assert_eq!(value(&d, dial), 49);
    assert_eq!(d.scroll_offset(d.tree.root()), (0.0, 0.0));
}

/// An aiming wheel: South held opens it, a stick past half way aims it (`aim` is the stick's quarter, 0 up and
/// clockwise), and South let go picks the aim. Shut, it takes nothing.
struct Aim;

impl Behavior for Aim {
    fn pad(&self, doc: &mut Document, user: User, node: NodeId, button: PadButton, down: bool) -> Handled {
        if button != PadButton::South {
            return Handled::No;
        }
        doc.set_custom_state(node, "open", down);
        if !down && let Some(aim) = doc.attr(node, "aim").map(str::to_owned) {
            doc.emit(user, node, "aim-pick", &aim);
        }
        Handled::Taken
    }

    fn stick(&self, doc: &mut Document, _: User, node: NodeId, _: Stick, x: f32, y: f32) -> Handled {
        if !doc.has_custom_state(node, "open") {
            return Handled::No;
        }
        if x.hypot(y) > 0.5 {
            let quarter = ((x.atan2(-y).to_degrees().rem_euclid(360.0) / 90.0).round() as i32 % 4).to_string();
            doc.set_attr(node, "aim", Some(&quarter));
        }
        Handled::Taken
    }
}

#[test]
fn a_behavior_aims_with_the_sticks_and_takes_the_buttons_while_focused() {
    let mut d = Document::from_html("dials.html", DIALS.replace("my-dial", "my-aim").as_str());
    d.define_element("my-aim", ElementDef::new().focusable().behavior(Aim))
        .unwrap();
    d.set_event_log(true);
    d.update(viewport());
    let aim = d.element_by_id("d").unwrap();
    let after = d.element_by_id("after");
    d.focus(U, Some(aim), FocusFrom::Keyboard);
    let pad = |button, down| Input::Pad { button, down };
    let axis = |axis, value| Input::Axis { axis, value };
    assert_eq!(input(&mut d, pad(PadButton::South, true)), KeyOutcome::Pressed);
    assert!(d.has_custom_state(aim, "open"));
    // Pushed right, the left stick aims the wheel and leaves the focus where it is, held as long as it's held.
    input(&mut d, axis(PadAxis::LeftX, 0.9));
    assert_eq!(d.attr(aim, "aim"), Some("1"));
    d.set_time(1.0);
    assert_eq!(d.focused(U), Some(aim));
    input(&mut d, axis(PadAxis::LeftX, 0.0));
    // The right stick aims too, and scrolls nothing.
    input(&mut d, axis(PadAxis::RightY, 1.0));
    assert_eq!(d.attr(aim, "aim"), Some("2"));
    d.set_time(1.5);
    assert_eq!(d.scroll_offset(d.tree.root()), (0.0, 0.0));
    input(&mut d, axis(PadAxis::RightY, 0.0));
    let mut picked = false;
    step(&mut d, |d| {
        d.input(U, pad(PadButton::South, false));
        picked = d.events().iter().any(
            |e| matches!(&e.kind, EventKind::Custom { name, detail } if &**name == "aim-pick" && &**detail == "2"),
        );
    });
    assert!(picked);
    assert!(!d.has_custom_state(aim, "open"));
    // Shut, it takes nothing: the left stick moves the focus on, as it would anywhere.
    input(&mut d, axis(PadAxis::LeftY, 1.0));
    assert_eq!(d.focused(U), after);
}

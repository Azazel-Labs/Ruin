use super::*;
use crate::document::{Damage, Viewport};
use crate::{Input, KeyEvent, PadButton};

const U: User = User::FIRST;

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

/// Makes a change, brings the frame up to date and checks it against a fresh one.
fn step<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> T {
    let out = change(doc);
    let damage = doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    let fresh = doc.frame(viewport()).display_list;
    assert_eq!(live, fresh, "after {damage:?}");
    out
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn has(doc: &Document, node: NodeId, state: ElementState) -> bool {
    doc.tree().node(node).state.contains(state)
}

const TAB: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    button { display: block; width: 80px; height: 30px; padding: 0; border: 0 }
    .group:focus-within { background: #eef }
    :focus { color: red }
    button:focus-visible { outline: 3px solid blue }
    #list { height: 60px; overflow: auto }
</style></head><body>
    <div class="group" id="top"><button id="a">A</button><button id="b">B</button><button id="c" disabled>C</button></div>
    <div><button id="d">D</button><span id="s" tabindex="-1">span</span><p id="e" tabindex="0">E</p></div>
    <p>Read <a id="l" href="x">a link</a> and <a id="n">not one</a>.</p>
    <div id="list"><button id="b1">1</button><button id="b2">2</button><button id="b3">3</button></div>
    <button id="first" tabindex="2">first</button>
    <button style="display: none">none</button><button style="visibility: hidden">hidden</button>
    <canvas><button id="fallback">f</button></canvas>
</body></html>"#;

/// Tab goes through positive tabindexes first, then the rest in document order, skipping what's disabled,
/// not rendered or out of the order, and wraps; Shift+Tab goes back. Each step matches a fresh frame.
#[test]
fn tab_order() {
    let mut doc = Document::from_html("tab.html", TAB);
    assert_eq!(doc.update(viewport()), Damage::Full);
    let order = ["first", "a", "b", "d", "e", "l", "b1", "b2", "b3", "first"];
    for want in order {
        let got = step(&mut doc, |d| d.key_down(U, Key::Tab, Modifiers::NONE));
        assert_eq!(got, KeyOutcome::Focused(id(&doc, want)), "{want}");
        assert!(has(&doc, id(&doc, want), ElementState::FOCUS_VISIBLE));
    }
    for want in ["b3", "b2"] {
        let got = step(&mut doc, |d| d.key_down(U, Key::Tab, Modifiers::SHIFT));
        assert_eq!(got, KeyOutcome::Focused(id(&doc, want)), "back to {want}");
    }
    // The list scrolled to show the third button, and the second shows without scrolling back.
    let list = id(&doc, "list");
    assert_eq!(doc.scroll_offset(list), (0.0, 30.0));
    // Out of the order, an element focused by a script is where Tab goes on from.
    let s = id(&doc, "s");
    assert!(step(&mut doc, |d| d.focus(U, Some(s), FocusFrom::Script)).changed());
    assert_eq!(
        step(&mut doc, |d| d.key_down(U, Key::Tab, Modifiers::NONE)),
        KeyOutcome::Focused(id(&doc, "e"))
    );
    // What can't be focused isn't.
    let n = id(&doc, "n");
    assert!(!doc.is_focusable(n));
    assert!(!doc.is_focusable(id(&doc, "c")));
    assert!(!doc.is_focusable(id(&doc, "fallback")));
    assert!(!step(&mut doc, |d| d.focus(U, Some(n), FocusFrom::Script)).changed());
    assert_eq!(doc.focused(U), Some(id(&doc, "e")));
}

/// `:focus-within` is on the focused element and its ancestors only, `:focus-visible` only for focus from the
/// keyboard (or a script after it), and disabling the focused element takes the focus away.
#[test]
fn focus_states() {
    let mut doc = Document::from_html("tab.html", TAB);
    doc.update(viewport());
    let (top, a, d) = (id(&doc, "top"), id(&doc, "a"), id(&doc, "d"));
    step(&mut doc, |doc| doc.focus(U, Some(a), FocusFrom::Keyboard));
    assert!(has(&doc, top, ElementState::FOCUS_WITHIN) && has(&doc, a, ElementState::FOCUS_WITHIN));
    assert!(has(&doc, a, ElementState::FOCUS) && has(&doc, a, ElementState::FOCUS_VISIBLE));
    step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Keyboard));
    assert!(!has(&doc, top, ElementState::FOCUS_WITHIN));
    assert!(!has(&doc, a, ElementState::FOCUS) && !has(&doc, a, ElementState::FOCUS_VISIBLE));
    // A click on a button focuses it, unshown; on nothing focusable, takes the focus away.
    let r = doc.element_rect(a).unwrap();
    let got = step(&mut doc, |doc| doc.focus_at(U, r.x + 5.0, r.y + 5.0));
    assert_eq!(got, Some(a));
    assert!(has(&doc, a, ElementState::FOCUS) && !has(&doc, a, ElementState::FOCUS_VISIBLE));
    // A script's focus after the pointer's isn't shown either; after the keyboard's it is.
    step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Script));
    assert!(!has(&doc, d, ElementState::FOCUS_VISIBLE));
    step(&mut doc, |doc| doc.key_down(U, Key::Tab, Modifiers::NONE));
    step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Script));
    assert!(has(&doc, d, ElementState::FOCUS_VISIBLE));
    // Focused again, shown as it is, nothing changes.
    assert!(!doc.focus(U, Some(d), FocusFrom::Keyboard).changed());
    assert_eq!(step(&mut doc, |doc| doc.focus_at(U, 390.0, 290.0)), None);
    assert!(!has(&doc, d, ElementState::FOCUS) && !has(&doc, top, ElementState::FOCUS_WITHIN));
    // Disabled while focused, it loses the focus.
    step(&mut doc, |doc| doc.focus(U, Some(a), FocusFrom::Keyboard));
    step(&mut doc, |doc| doc.set_attr(a, "disabled", Some("")));
    assert_eq!(doc.focused(U), None);
    assert!(!has(&doc, a, ElementState::FOCUS) && !has(&doc, top, ElementState::FOCUS_WITHIN));
}

/// A text field's focus is always shown, as the keyboard is about to be used; a checkbox's as a button's is.
#[test]
fn a_text_fields_focus_shows() {
    let html = r#"<style>body { margin: 0 } input, textarea { display: block; width: 90px; height: 20px }</style>
        <input id="a"><textarea id="b"></textarea><input id="c" type="checkbox"><button id="d">D</button>"#;
    let mut doc = Document::from_html("fields.html", html);
    doc.update(viewport());
    for (name, shown) in [("a", true), ("b", true), ("c", false), ("d", false), ("a", true)] {
        let node = id(&doc, name);
        let r = doc.element_rect(node).unwrap();
        step(&mut doc, |doc| doc.focus_at(U, r.x + 5.0, r.y + 5.0));
        assert_eq!(doc.focused(U), Some(node), "{name}");
        assert_eq!(has(&doc, node, ElementState::FOCUS_VISIBLE), shown, "{name}");
    }
    // As the field's focus was shown, a script's after it is too.
    let d = id(&doc, "d");
    step(&mut doc, |doc| doc.focus(U, Some(d), FocusFrom::Script));
    assert!(has(&doc, d, ElementState::FOCUS_VISIBLE));
}

/// Enter activates a button or a link, Space a button once it's let go (pressing it meanwhile), and neither
/// anything else.
#[test]
fn activation() {
    let mut doc = Document::from_html("tab.html", TAB);
    doc.update(viewport());
    let (a, l, e) = (id(&doc, "a"), id(&doc, "l"), id(&doc, "e"));
    step(&mut doc, |doc| doc.focus(U, Some(a), FocusFrom::Keyboard));
    assert_eq!(
        step(&mut doc, |doc| doc.key_down(U, Key::Enter, Modifiers::NONE)),
        KeyOutcome::Activated(a)
    );
    assert_eq!(
        step(&mut doc, |doc| doc.key_down(U, Key::Space, Modifiers::NONE)),
        KeyOutcome::Pressed
    );
    assert!(has(&doc, a, ElementState::ACTIVE) && has(&doc, id(&doc, "top"), ElementState::ACTIVE));
    assert_eq!(
        step(&mut doc, |doc| doc.key_up(U, Key::Space)),
        KeyOutcome::Activated(a)
    );
    assert!(!has(&doc, a, ElementState::ACTIVE));
    // Focus moving away while Space is down lets the button go, unactivated.
    step(&mut doc, |doc| doc.key_down(U, Key::Space, Modifiers::NONE));
    step(&mut doc, |doc| doc.key_down(U, Key::Tab, Modifiers::NONE));
    assert!(!has(&doc, a, ElementState::ACTIVE));
    assert_eq!(step(&mut doc, |doc| doc.key_up(U, Key::Space)), KeyOutcome::Ignored);
    step(&mut doc, |doc| doc.focus(U, Some(l), FocusFrom::Keyboard));
    assert_eq!(doc.key_down(U, Key::Enter, Modifiers::NONE), KeyOutcome::Activated(l));
    assert_eq!(doc.key_down(U, Key::Space, Modifiers::NONE), KeyOutcome::Ignored);
    step(&mut doc, |doc| doc.focus(U, Some(e), FocusFrom::Keyboard));
    assert_eq!(doc.key_down(U, Key::Enter, Modifiers::NONE), KeyOutcome::Ignored);
    // A link's rect is what its text covers, inside its paragraph's.
    let r = doc.element_rect(l).unwrap();
    assert!(r.w > 10.0 && r.w < 100.0 && r.h > 10.0 && r.h < 30.0, "{r:?}");
}

/// The arrow keys move the focus to the nearest element that way, in line first.
#[test]
fn arrows_move_by_direction() {
    let mut html = String::from(
        r#"<html><head><style>
        body { margin: 0 }
        .g { display: grid; grid-template-columns: 50px 50px 50px; gap: 10px }
        button { width: 50px; height: 20px; padding: 0; border: 0 }
        </style></head><body><div class="g">"#,
    );
    for i in 0..9 {
        html += &format!(r#"<button id="b{i}">{i}</button>"#);
    }
    html += "</div></body></html>";
    let mut doc = Document::from_html("grid.html", &html);
    doc.update(viewport());
    let b = |doc: &Document, i: usize| id(doc, &format!("b{i}"));
    // Nothing focused: the keys are the host's.
    assert_eq!(doc.key_down(U, Key::Down, Modifiers::NONE), KeyOutcome::Ignored);
    for (from, key, to) in [
        (4, Key::Up, Some(1)),
        (4, Key::Down, Some(7)),
        (4, Key::Left, Some(3)),
        (4, Key::Right, Some(5)),
        (2, Key::Down, Some(5)),
        (6, Key::Right, Some(7)),
        (0, Key::Left, None),
        (0, Key::Up, None),
        (8, Key::Down, None),
    ] {
        let f = b(&doc, from);
        step(&mut doc, |doc| doc.focus(U, Some(f), FocusFrom::Keyboard));
        let got = step(&mut doc, |doc| doc.key_down(U, key, Modifiers::NONE));
        // Nothing that way on the whole page: blocked at its edge, which the host may scroll.
        let want = to.map_or(
            KeyOutcome::Blocked {
                node: f,
                toward: key,
                wall: false,
            },
            |t| KeyOutcome::Focused(b(&doc, t)),
        );
        assert_eq!(got, want, "{from} {key:?}");
    }
    // With the one beside it disabled, the nearest that way is diagonal.
    let (b4, b5) = (b(&doc, 4), b(&doc, 5));
    step(&mut doc, |doc| doc.set_attr(b5, "disabled", Some("")));
    step(&mut doc, |doc| doc.focus(U, Some(b4), FocusFrom::Keyboard));
    let got = step(&mut doc, |doc| doc.key_down(U, Key::Right, Modifiers::NONE));
    assert!(
        got == KeyOutcome::Focused(b(&doc, 2)) || got == KeyOutcome::Focused(b(&doc, 8)),
        "{got:?}"
    );
}

/// Users hover, press and focus apart: an element stays `:hover` until every pointer over it has left, and
/// each user's keys move their own focus. `:hover-by(n)` and the others style one user's.
#[test]
fn users_act_apart() {
    let html = r#"<html><head><style>
        body { margin: 0 }
        button { display: block; width: 80px; height: 30px; padding: 0; border: 0 }
        button:hover-by(1) { color: red }
        button:hover-by(2) { background: blue }
        button:active-by(2) { background: navy }
        button:focus-by(2) { outline: 2px solid green }
        .p:focus-within-by(1) { background: #eee }
    </style></head><body><div class="p" id="p"><button id="a">A</button><button id="b">B</button></div>
    <button id="c">C</button></body></html>"#;
    let mut doc = Document::from_html("users.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    let (p1, p2) = (User::FIRST, User::new(2).unwrap());
    assert_eq!(
        (User::new(0), User::new(9), User::new(8).map(User::number)),
        (None, None, Some(8))
    );
    let (p, a, b, c) = (id(&doc, "p"), id(&doc, "a"), id(&doc, "b"), id(&doc, "c"));
    let users = |doc: &Document, n: NodeId, s: ElementState| doc.tree().node(n).users.get(s);

    // Both pointers on one button; it's hovered until both have left it.
    step(&mut doc, |d| d.set_hovered(p1, Some(a)));
    step(&mut doc, |d| d.set_hovered(p2, Some(a)));
    assert_eq!(users(&doc, a, ElementState::HOVER), 0b11);
    step(&mut doc, |d| d.set_hovered(p1, Some(b)));
    assert!(has(&doc, a, ElementState::HOVER) && has(&doc, b, ElementState::HOVER));
    assert_eq!(
        (users(&doc, a, ElementState::HOVER), users(&doc, p, ElementState::HOVER)),
        (0b10, 0b11)
    );
    step(&mut doc, |d| d.set_hovered(p2, None));
    assert!(!has(&doc, a, ElementState::HOVER) && has(&doc, p, ElementState::HOVER));
    assert_eq!((doc.hovered(p1), doc.hovered(p2)), (Some(b), None));

    // Presses: active until every user lets go.
    step(&mut doc, |d| d.set_pressed(p1, Some(b)));
    step(&mut doc, |d| d.set_pressed(p2, Some(b)));
    step(&mut doc, |d| d.set_pressed(p1, None));
    assert_eq!(users(&doc, b, ElementState::ACTIVE), 0b10);
    assert!(has(&doc, b, ElementState::ACTIVE));
    step(&mut doc, |d| d.set_pressed(p2, None));
    assert!(!has(&doc, b, ElementState::ACTIVE));

    // Each user's Tab moves their own focus; two can focus one button.
    assert_eq!(
        step(&mut doc, |d| d.key_down(p1, Key::Tab, Modifiers::NONE)),
        KeyOutcome::Focused(a)
    );
    assert_eq!(
        step(&mut doc, |d| d.key_down(p2, Key::Tab, Modifiers::NONE)),
        KeyOutcome::Focused(a)
    );
    assert_eq!(users(&doc, a, ElementState::FOCUS), 0b11);
    assert_eq!(
        step(&mut doc, |d| d.key_down(p2, Key::Down, Modifiers::NONE)),
        KeyOutcome::Focused(b)
    );
    assert_eq!(
        step(&mut doc, |d| d.key_down(p2, Key::Tab, Modifiers::NONE)),
        KeyOutcome::Focused(c)
    );
    assert_eq!((doc.focused(p1), doc.focused(p2)), (Some(a), Some(c)));
    assert!(has(&doc, a, ElementState::FOCUS) && has(&doc, c, ElementState::FOCUS));
    assert_eq!(users(&doc, p, ElementState::FOCUS_WITHIN), 0b01);

    // Keys act on their user's focus alone.
    assert_eq!(doc.key_down(p1, Key::Enter, Modifiers::NONE), KeyOutcome::Activated(a));
    assert_eq!(
        step(&mut doc, |d| d.key_down(p2, Key::Space, Modifiers::NONE)),
        KeyOutcome::Pressed
    );
    assert_eq!(users(&doc, c, ElementState::ACTIVE), 0b10);
    assert_eq!(step(&mut doc, |d| d.key_up(p1, Key::Space)), KeyOutcome::Ignored);
    assert_eq!(step(&mut doc, |d| d.key_up(p2, Key::Space)), KeyOutcome::Activated(c));
    assert!(!has(&doc, c, ElementState::ACTIVE));

    // A button disabled under both users' focus loses both.
    step(&mut doc, |d| d.focus(p2, Some(a), FocusFrom::Script));
    step(&mut doc, |d| d.set_attr(a, "disabled", Some("")));
    assert_eq!((doc.focused(p1), doc.focused(p2)), (None, None));
    assert!(!has(&doc, a, ElementState::FOCUS) && !has(&doc, p, ElementState::FOCUS_WITHIN));
}

/// Any key shows where the focus is, though the mouse put it there and the key moves nothing (WPT's focus-visible-007);
/// a shortcut's doesn't. Pressing what has the focus leaves it shown, and moving it with the mouse doesn't show it.
#[test]
fn a_key_shows_the_focus_where_it_is() {
    let html = r#"<style>button { display: block; width: 90px; height: 20px } :focus-visible { color: #00f }</style>
        <button id="a">A</button><button id="b">B</button>"#;
    let typed = |key, mods| Input::Key(KeyEvent::down(key, "").with_mods(mods));
    let nav = Input::Nav {
        key: Key::Escape,
        down: true,
        shift: false,
    };
    let pad = Input::Pad {
        button: PadButton::East,
        down: true,
    };
    for (input, shown) in [
        (typed("y", Modifiers::NONE), true),
        (typed("Shift", Modifiers::SHIFT), true),
        (nav, true),
        (pad, true),
        (typed("Control", Modifiers::CTRL), false),
        (typed("c", Modifiers::CTRL), false),
        (typed("f", Modifiers::ALT), false),
    ] {
        let mut doc = Document::from_html("key.html", html);
        doc.update(viewport());
        let (a, b) = (id(&doc, "a"), id(&doc, "b"));
        let press = |doc: &mut Document, n| {
            let r = doc.element_rect(n).unwrap();
            step(doc, |doc| doc.focus_at(U, r.x + 5.0, r.y + 5.0))
        };
        let shows = |doc: &Document, n| has(doc, n, ElementState::FOCUS_VISIBLE);
        press(&mut doc, a);
        assert!(!shows(&doc, a));
        step(&mut doc, |doc| _ = doc.input(U, input));
        assert_eq!(shows(&doc, a), shown, "{input:?}");
        press(&mut doc, a);
        assert_eq!(shows(&doc, a), shown, "pressed where it is, after {input:?}");
        press(&mut doc, b);
        assert!(
            !shows(&doc, a) && !shows(&doc, b),
            "moved by the mouse, after {input:?}"
        );
    }
}

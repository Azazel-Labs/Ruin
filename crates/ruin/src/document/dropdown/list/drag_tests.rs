use super::*;
use crate::{Change, Modifiers};

fn pointer(doc: &Document, option: &str) -> Pointer {
    let r = doc.drawn_rect(mirror(doc, id(doc, option))).unwrap();
    Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn down(doc: &mut Document, user: User, p: Pointer) {
    step(doc, |d| {
        d.input(
            user,
            Input::PointerDown {
                pointer: p,
                button: Button::Primary,
            },
        )
    });
}

fn moved(doc: &mut Document, user: User, p: Pointer) -> KeyOutcome {
    step(doc, |d| d.input(user, Input::PointerMove(p))).outcome
}

fn up(doc: &mut Document, user: User, p: Pointer) -> KeyOutcome {
    step(doc, |d| {
        d.input(
            user,
            Input::PointerUp {
                pointer: p,
                button: Button::Primary,
            },
        )
    })
    .outcome
}

fn page() -> Document {
    let mut doc = Document::from_html("drag-list.html", PAGE);
    step(&mut doc, |_| ());
    doc
}

#[test]
fn drag_replaces_extends_and_shrinks_without_a_release_click() {
    let mut d = page();
    let m = id(&d, "m");
    let (a, b, e) = (pointer(&d, "a"), pointer(&d, "b"), pointer(&d, "e"));
    down(&mut d, U, b);
    // Existing click-on-release semantics remain until movement crosses the drag threshold.
    assert_eq!(picked(&d, m), ["A", "D"]);
    assert_eq!(moved(&mut d, U, e), KeyOutcome::Edited(m));
    assert_eq!(picked(&d, m), ["B", "D", "E"]);
    assert!(!d.is_animating());
    moved(&mut d, U, a);
    assert_eq!(picked(&d, m), ["A", "B"]);
    assert_eq!(up(&mut d, U, a), KeyOutcome::Pressed);
    assert_eq!(picked(&d, m), ["A", "B"]);
    moved(&mut d, U, e);
    assert_eq!(picked(&d, m), ["A", "B"]);
}

#[test]
fn control_drag_adds_or_removes_against_the_starting_selection() {
    let mut d = page();
    let m = id(&d, "m");
    let (b, e, f) = (pointer(&d, "b"), pointer(&d, "e"), pointer(&d, "f"));
    hold(&mut d, "Control", true);
    down(&mut d, U, b);
    moved(&mut d, U, e);
    assert_eq!(picked(&d, m), ["A", "B", "D", "E"]);
    moved(&mut d, U, f);
    assert_eq!(picked(&d, m), ["A", "B", "D", "E", "F"]);
    moved(&mut d, U, b);
    assert_eq!(picked(&d, m), ["A", "B", "D"]);
    up(&mut d, U, b);
    down(&mut d, U, b);
    moved(&mut d, U, e);
    assert_eq!(picked(&d, m), ["A"]);
    // Moving back restores D from the original set rather than repeatedly toggling options.
    moved(&mut d, U, b);
    assert_eq!(picked(&d, m), ["A", "D"]);
    up(&mut d, U, b);
    assert_eq!(picked(&d, m), ["A", "D"]);
}

#[test]
fn each_user_keeps_their_own_shift_anchor() {
    let mut d = page();
    let m = id(&d, "m");
    let b = mirror(&d, id(&d, "b"));
    step(&mut d, |d| click(d, b));
    let u2 = User::new(2).unwrap();
    let f = pointer(&d, "f");
    down(&mut d, u2, f);
    up(&mut d, u2, f);
    assert_eq!(picked(&d, m), ["F"]);
    hold(&mut d, "Shift", true);
    let (p, e) = (pointer(&d, "d"), pointer(&d, "e"));
    down(&mut d, U, p);
    moved(&mut d, U, e);
    assert_eq!(picked(&d, m), ["B", "D", "E"]);
    up(&mut d, U, e);
    step(&mut d, |d| d.key_down(u2, Key::Home, Modifiers::SHIFT));
    assert_eq!(picked(&d, m), ["A", "B", "D", "E", "F"]);
}

#[test]
fn cancellation_keeps_the_last_selection_and_cannot_click() {
    for mode in [0, 1, 2] {
        let mut d = page();
        let m = id(&d, "m");
        let (b, e) = (pointer(&d, "b"), pointer(&d, "e"));
        down(&mut d, U, b);
        moved(&mut d, U, e);
        step(&mut d, |d| {
            d.input(
                U,
                match mode {
                    0 => Input::PointerCancel(e),
                    1 => Input::Blur,
                    _ => Input::Key(KeyEvent::down("Escape", "Escape")),
                },
            )
        });
        up(&mut d, U, b);
        assert_eq!(picked(&d, m), ["B", "D", "E"]);
        assert!(!d.is_animating());
    }
}

#[test]
fn live_edits_cancel_invalid_drags_and_keep_valid_refills() {
    for change in ["disabled", "hidden", "removed", "shape", "refill"] {
        let mut d = page();
        let m = id(&d, "m");
        let (b, e) = (pointer(&d, "b"), pointer(&d, "e"));
        down(&mut d, U, b);
        moved(&mut d, U, e);
        let anchor = id(&d, "b");
        step(&mut d, |d| match change {
            "disabled" => d.set_attr(m, "disabled", Some("")),
            "hidden" => d.set_attr(m, "style", Some("display:none")),
            "removed" => {
                d.remove(anchor).unwrap();
                Change::Changed
            }
            "shape" => d.set_attr(m, "multiple", None),
            _ => d.set_attr(id(d, "e"), "label", Some("Renamed")),
        });
        let before = picked(&d, m);
        moved(&mut d, U, b);
        if change == "refill" {
            assert_eq!(picked(&d, m), ["B"]);
        } else {
            assert_eq!(picked(&d, m), before);
        }
        up(&mut d, U, b);
        assert!(!d.is_animating());
    }
}

#[test]
fn autoscroll_uses_clock_emits_edits_and_sleeps_at_the_edge() {
    let mut html = String::from("<style>body{margin:0}select{width:120px}</style><select id=m multiple size=4>");
    for i in 0..40 {
        let disabled = if (8..=20).contains(&i) { "disabled" } else { "" };
        html.push_str(&format!("<option id=o{i} {disabled}>{i}</option>"));
    }
    html.push_str("</select>");
    let mut d = Document::from_html("scroll-list.html", &html);
    step(&mut d, |_| ());
    let m = id(&d, "m");
    let list = list_of(&d, m);
    let start = pointer(&d, "o0");
    let rect = d.drawn_rect(list).unwrap();
    let below = Pointer::mouse(start.x, rect.bottom() + 50.0);
    d.set_event_log(true);
    down(&mut d, U, start);
    moved(&mut d, U, below);
    assert!(d.is_animating());
    assert_eq!(d.scroll_offset(list).1, 0.0);
    let initial = d.selected_options(m).len();
    let mut edited = false;
    for tick in 1..=80 {
        d.set_time(f64::from(tick) * 0.05);
        edited |= d
            .events()
            .iter()
            .any(|e| e.node == m && e.kind == crate::document::EventKind::Edited);
        step(&mut d, |_| ());
        if !d.is_animating() {
            break;
        }
    }
    assert!(edited);
    assert!(d.selected_options(m).len() > initial);
    assert_eq!(d.selected_options(m).len(), 27);
    assert_eq!(d.scroll_offset(list).1, d.scroll_range(list).unwrap().1);
    assert!(!d.is_animating());
    up(&mut d, U, below);
    assert_eq!(d.selected_options(m).len(), 27);
}

#[test]
fn pen_drags_single_selects_but_touch_keeps_its_scroll_gesture() {
    let mut d = page();
    let z = id(&d, "z");
    let y = id(&d, "y");
    let next = d.tree().node(y).next_sibling().unwrap();
    let r = d.drawn_rect(mirror(&d, next)).unwrap();
    let a = pointer(&d, "y");
    let start = Pointer::pen(a.x, a.y, 0.5);
    let end = Pointer::pen(r.x + r.w / 2.0, r.y + r.h / 2.0, 0.5);
    down(&mut d, U, start);
    // The up event may be the first event with a changed position.
    assert_eq!(up(&mut d, U, end), KeyOutcome::Edited(z));
    assert_eq!(picked(&d, z), ["X"]);
    let m = id(&d, "m");
    let (b, e) = (pointer(&d, "b"), pointer(&d, "e"));
    down(&mut d, U, Pointer::touch(1, b.x, b.y));
    moved(&mut d, U, Pointer::touch(1, e.x, e.y));
    up(&mut d, U, Pointer::touch(1, e.x, e.y));
    assert_eq!(picked(&d, m), ["A", "D"]);
}

#[test]
fn transformed_lists_skip_hidden_options_and_disabled_groups() {
    let mut d = page();
    let m = id(&d, "m");
    let a = id(&d, "a");
    let group = d.tree().node(id(&d, "d")).parent().unwrap();
    step(&mut d, |d| {
        d.set_attr(
            m,
            "style",
            Some("transform:translate(40px,10px) scale(1.1);transform-origin:0 0"),
        );
        d.set_attr(group, "disabled", Some(""));
    });
    let a_mirror = mirror(&d, a);
    step(&mut d, |d| {
        d.set_attr(a_mirror, "style", Some("visibility:hidden"));
    });
    let (b, f) = (pointer(&d, "b"), pointer(&d, "f"));
    down(&mut d, U, b);
    moved(&mut d, U, f);
    assert_eq!(picked(&d, m), ["B", "F"]);
    let a_point = pointer(&d, "a");
    moved(&mut d, U, a_point);
    assert_eq!(picked(&d, m), ["B"]);
    up(&mut d, U, a_point);
}

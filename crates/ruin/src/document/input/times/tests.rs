use super::*;
use crate::document::{EventKind, KeyEvent, Pointer, Viewport};

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};
const P1: User = User::FIRST;

fn page(body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0 }} button {{ display: block }}</style></head><body>{body}</body></html>"
    );
    let mut doc = Document::from_html("times.html", &html);
    doc.update(VIEW);
    doc.set_time(1.0);
    doc
}

fn tick(doc: &mut Document, time: f64) {
    doc.set_time(time);
    doc.update(VIEW);
}

fn pad(button: PadButton, down: bool) -> Input<'static> {
    Input::Pad { button, down }
}

fn clicks(doc: &mut Document) -> usize {
    let n = doc
        .events()
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Activated))
        .count();
    doc.update(VIEW);
    n
}

fn focused(doc: &Document) -> &str {
    doc.focused(P1).and_then(|n| doc.attr(n, "id")).unwrap_or("")
}

fn with(f: impl FnOnce(&mut InputTimes)) -> InputTimes {
    let mut t = InputTimes::default();
    f(&mut t);
    t
}

#[test]
fn a_time_that_is_none_is_the_usual_one() {
    let mut doc = page("");
    let odd = with(|t| (t.hold, t.repeat, t.rest) = (-1.0, f64::NAN, f64::INFINITY));
    assert_eq!(doc.set_input_times(P1, odd), Change::Unchanged);
    assert_eq!(doc.input_times(P1), InputTimes::default());
    for time in InputTime::ALL {
        assert_eq!(InputTime::from_name(time.name()), Some(time));
        assert_eq!(InputTimes::default().with(time, 9.0).get(time), 9.0);
    }
}

#[test]
fn a_held_direction_repeats_as_the_player_says() {
    let mut doc = page("<button id=a>A</button><button id=b>B</button><button id=c>C</button>");
    let slow = with(|t| (t.first_repeat, t.repeat) = (1.0, 0.5));
    assert!(doc.set_input_times(P1, slow).changed());
    doc.input(
        P1,
        Input::Nav {
            key: Key::Tab,
            down: true,
            shift: false,
        },
    );
    assert_eq!(focused(&doc), "a");
    doc.input(P1, pad(PadButton::Down, true));
    assert_eq!(focused(&doc), "b");
    tick(&mut doc, 1.9);
    assert_eq!(focused(&doc), "b");
    tick(&mut doc, 2.1);
    assert_eq!(focused(&doc), "c");
    // Off, what's held stops, and nothing repeats any more.
    let off = with(|t| t.repeat = 0.0);
    doc.set_input_times(P1, off);
    doc.input(P1, pad(PadButton::Down, false));
    doc.input(P1, pad(PadButton::Up, true));
    assert_eq!(focused(&doc), "b");
    tick(&mut doc, 9.0);
    assert_eq!(focused(&doc), "b");
    // Another player's is their own.
    assert_eq!(doc.input_times(User::new(2).unwrap()), InputTimes::default());
}

#[test]
fn double_clicks_may_be_slow_or_none() {
    let mut doc = page("<button id=a>A</button>");
    let double = |doc: &mut Document, from: f64, gap: f64| {
        for time in [from, from + gap] {
            let pointer = Pointer {
                time,
                ..Pointer::mouse(5.0, 5.0)
            };
            let button = Button::Primary;
            doc.input(P1, Input::PointerDown { pointer, button });
            doc.input(P1, Input::PointerUp { pointer, button });
        }
        doc.input.pointers.clicked_twice(P1)
    };
    assert!(double(&mut doc, 1.0, 0.4));
    assert!(!double(&mut doc, 10.0, 0.9));
    doc.set_input_times(P1, with(|t| t.multi_click = 1.0));
    assert!(double(&mut doc, 20.0, 0.9));
    doc.set_input_times(P1, with(|t| t.multi_click = 0.0));
    assert!(!double(&mut doc, 30.0, 0.0));
}

#[test]
fn a_shaking_hand_presses_once() {
    let mut doc = page("<button id=a>A</button>");
    let press = |doc: &mut Document, time: f64| {
        let pointer = Pointer {
            time,
            ..Pointer::mouse(5.0, 5.0)
        };
        let button = Button::Primary;
        let down = doc.input(P1, Input::PointerDown { pointer, button });
        let up = doc.input(P1, Input::PointerUp { pointer, button });
        (down.taken, up.taken)
    };
    press(&mut doc, 1.0);
    press(&mut doc, 1.1);
    assert_eq!(clicks(&mut doc), 2, "both count until the player asks");
    doc.set_input_times(P1, with(|t| t.again = 0.3));
    assert_eq!(press(&mut doc, 2.0), (true, true));
    // The page still takes the ones that are ignored, and the wait is from the last that counted.
    assert_eq!(press(&mut doc, 2.1), (true, true));
    assert_eq!(press(&mut doc, 2.25), (true, true));
    assert_eq!(clicks(&mut doc), 1);
    press(&mut doc, 2.35);
    assert_eq!(clicks(&mut doc), 1);
    // The gamepad's and the keyboard's too, but not two different buttons.
    let a = doc.element_by_id("a").unwrap();
    doc.focus(P1, Some(a), crate::document::FocusFrom::Keyboard);
    doc.update(VIEW);
    for _ in 0..3 {
        doc.input(P1, pad(PadButton::South, true));
        doc.input(P1, pad(PadButton::South, false));
    }
    doc.input(
        P1,
        Input::Nav {
            key: Key::Space,
            down: true,
            shift: false,
        },
    );
    doc.input(
        P1,
        Input::Nav {
            key: Key::Space,
            down: false,
            shift: false,
        },
    );
    assert_eq!(clicks(&mut doc), 2);
}

#[test]
fn an_ignored_press_ends_with_its_own_release() {
    let mut doc = page("<button id=a>A</button>");
    doc.set_input_times(P1, with(|t| t.again = 0.3));
    let a = doc.element_by_id("a").unwrap();
    doc.focus(P1, Some(a), crate::document::FocusFrom::Keyboard);
    let nav = |down| Input::Nav {
        key: Key::Space,
        down,
        shift: false,
    };
    for down in [true, false, true] {
        doc.input(P1, nav(down));
    }
    assert_eq!(clicks(&mut doc), 1);
    // Its release got lost: the next press, late enough, is a press like any other.
    tick(&mut doc, 5.0);
    doc.input(P1, nav(true));
    doc.input(P1, nav(false));
    assert_eq!(clicks(&mut doc), 1);
}

#[test]
fn typing_the_same_letter_twice_is_no_shaking_hand() {
    let mut doc = page("<input id=a>");
    doc.set_input_times(P1, with(|t| t.again = 0.5));
    let a = doc.element_by_id("a").unwrap();
    doc.focus(P1, Some(a), crate::document::FocusFrom::Keyboard);
    doc.input(P1, Input::Text("hello"));
    for _ in 0..2 {
        doc.input(P1, Input::Key(KeyEvent::down("Backspace", "Backspace")));
    }
    assert_eq!(doc.value(a), Some("hel"));
}

#[test]
fn a_pads_buttons_change_places() {
    let mut doc = page("<button id=a>A</button><img id=i src='pad:south'>");
    let a = doc.element_by_id("a").unwrap();
    doc.focus(P1, Some(a), crate::document::FocusFrom::Keyboard);
    doc.update(VIEW);
    assert!(doc.set_pad_button(P1, PadButton::North, PadButton::South).changed());
    assert!(!doc.set_pad_button(P1, PadButton::North, PadButton::South).changed());
    assert!(doc.set_pad_button(P1, PadButton::South, PadButton::North).changed());
    let press = |doc: &mut Document, button| {
        doc.input(P1, pad(button, true));
        doc.input(P1, pad(button, false));
        clicks(doc)
    };
    assert_eq!(press(&mut doc, PadButton::South), 0);
    assert_eq!(press(&mut doc, PadButton::North), 1);
    let i = doc.element_by_id("i").unwrap();
    // The picture is of the button that confirms now.
    doc.set_pad(P1, Some(crate::document::PadKind::Xbox));
    assert_eq!(doc.pad_label(i).as_deref(), Some("Y button"));
    // One reloaded page later it's all still so.
    let mut new = page("<button id=a>A</button>");
    let times = with(|t| t.hold = 2.0);
    doc.set_input_times(P1, times);
    new.keep_state_from(&doc);
    assert_eq!(new.input_times(P1), times);
    assert_eq!(new.pad_button_does(P1, PadButton::North), PadButton::South);
    for button in PadButton::ALL {
        assert_eq!(PadButton::from_name(button.name()), Some(button));
    }
}

#[test]
fn distances_and_the_screen_outlive_a_reload() {
    let mut old = page("");
    let far = crate::document::InputDistances {
        drag: 0.5,
        ..Default::default()
    };
    old.set_input_distances(far);
    old.set_screen_density(crate::document::ScreenDensity::guessed(150.0));
    let mut new = page("");
    new.keep_state_from(&old);
    assert_eq!(new.input_distances(), far);
    assert_eq!(new.screen_density(), old.screen_density());
}

use super::*;
use crate::document::{EventKind, InputTime, InputTimes, KeyboardMode, Viewport};

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};
const P1: User = User::FIRST;

/// A page that scans, a step a second.
fn page(body: &str) -> Document {
    let html = format!("<html><head><style>body {{ margin: 0 }}</style></head><body>{body}</body></html>");
    let mut doc = Document::from_html("scan.html", &html);
    doc.update(VIEW);
    doc.set_input_times(P1, InputTimes::default().with(InputTime::Scan, 1.0));
    tick(&mut doc, 0.0);
    doc
}

fn tick(doc: &mut Document, time: f64) {
    doc.set_time(time);
    doc.update(VIEW);
}

/// `n` steps, as a host that sleeps until the page changes draws them.
fn steps(doc: &mut Document, n: usize) {
    for _ in 0..n {
        let next = doc.next_frame_at().expect("it goes on");
        tick(doc, next);
    }
}

fn focused(doc: &Document) -> &str {
    doc.focused(P1).and_then(|n| doc.attr(n, "id")).unwrap_or("")
}

fn press(doc: &mut Document) -> Response {
    let south = |down| Input::Pad {
        button: PadButton::South,
        down,
    };
    let r = doc.input(P1, south(true));
    doc.input(P1, south(false));
    // The clock's next step, from which the wait is counted.
    let now = doc.next_frame_at().unwrap_or(0.0);
    tick(doc, now);
    r
}

fn value<'a>(doc: &'a Document, id: &str) -> &'a str {
    doc.value(doc.element_by_id(id).unwrap()).unwrap()
}

#[test]
fn the_focus_goes_around_by_itself_and_one_button_presses() {
    let mut doc = page(
        "<button id=a>A</button><h2 id=h tabindex=-1>Title</h2><button id=b>B</button>
         <button id=c disabled>C</button><button id=d tabindex=-1>D</button>",
    );
    assert_eq!(doc.next_frame_at(), Some(1.0));
    tick(&mut doc, 0.9);
    assert_eq!(focused(&doc), "");
    let mut seen = Vec::new();
    doc.update(VIEW);
    for _ in 0..4 {
        steps(&mut doc, 1);
        seen.push(focused(&doc).to_owned());
    }
    assert_eq!(seen, ["a", "b", "d", "a"]);
    let moves = doc
        .events()
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Focused))
        .count();
    assert!(moves > 0, "the app hears of it");
    let r = press(&mut doc);
    assert_eq!(r.outcome, KeyOutcome::Activated(doc.element_by_id("a").unwrap()));
    // It waits a whole step again after a press.
    let pressed = doc.next_frame_at().unwrap();
    tick(&mut doc, pressed - 0.1);
    assert_eq!(focused(&doc), "a");
    steps(&mut doc, 1);
    assert_eq!(focused(&doc), "b");
}

#[test]
fn it_stops_after_three_times_around_until_a_press() {
    let mut doc = page("<button id=a>A</button><button id=b>B</button>");
    let mut n = 0;
    while let Some(next) = doc.next_frame_at() {
        tick(&mut doc, next);
        n += 1;
        assert!(n < 20);
    }
    assert_eq!(n, 7);
    doc.update(VIEW);
    // The press that wakes it does nothing else.
    assert_eq!(press(&mut doc).outcome, KeyOutcome::Pressed);
    assert!(!doc.events().iter().any(|e| matches!(e.kind, EventKind::Activated)));
    steps(&mut doc, 1);
    assert_eq!(focused(&doc), "b");
}

#[test]
fn a_held_switch_presses_once_and_holds_the_scan() {
    let mut doc = page("<button id=a>A</button><button id=b>B</button>");
    steps(&mut doc, 1);
    let space = |down| Input::Nav {
        key: Key::Space,
        down,
        shift: false,
    };
    doc.update(VIEW);
    for _ in 0..5 {
        assert!(doc.input(P1, space(true)).taken);
    }
    tick(&mut doc, 60.0);
    assert_eq!(focused(&doc), "a");
    assert!(doc.input(P1, space(false)).taken);
    steps(&mut doc, 2);
    assert_eq!(focused(&doc), "b");
}

#[test]
fn a_slider_steps_until_the_next_press() {
    let mut doc = page("<input id=r type=range min=0 max=100 value=80><button id=b>B</button>");
    steps(&mut doc, 1);
    press(&mut doc);
    steps(&mut doc, 1);
    assert_eq!(value(&doc, "r"), "90");
    steps(&mut doc, 2);
    assert_eq!(value(&doc, "r"), "0", "from the end it starts again");
    steps(&mut doc, 3);
    assert_eq!(value(&doc, "r"), "30");
    press(&mut doc);
    steps(&mut doc, 1);
    assert_eq!((value(&doc, "r"), focused(&doc)), ("30", "b"));
}

#[test]
fn a_select_opens_steps_and_takes_the_option() {
    let mut doc = page("<select id=s><option>One<option>Two<option>Three</select><button id=b>B</button>");
    let s = doc.element_by_id("s").unwrap();
    steps(&mut doc, 1);
    press(&mut doc);
    assert_eq!(doc.is_open(s), Some(true));
    steps(&mut doc, 1);
    let r = press(&mut doc);
    assert_eq!((doc.is_open(s), r.outcome), (Some(false), KeyOutcome::Edited(s)));
    assert_eq!(value(&doc, "s"), "Two");
    // Left open, it closes by itself.
    press(&mut doc);
    while let Some(next) = doc.next_frame_at() {
        tick(&mut doc, next);
    }
    assert_eq!((doc.is_open(s), value(&doc, "s")), (Some(false), "Two"));
}

#[test]
fn each_radio_button_is_a_stop_and_a_check_box_toggles() {
    let mut doc =
        page("<input id=x type=radio name=n checked><input id=y type=radio name=n><input id=z type=checkbox>");
    steps(&mut doc, 2);
    assert_eq!(focused(&doc), "y");
    press(&mut doc);
    assert_eq!(doc.checked(doc.element_by_id("y").unwrap()), Some(true));
    steps(&mut doc, 1);
    press(&mut doc);
    assert_eq!(doc.checked(doc.element_by_id("z").unwrap()), Some(true));
}

#[test]
fn it_types_on_the_keyboard_on_screen() {
    let mut doc = page("<input id=f><button id=b>B</button>");
    doc.set_keyboard_mode(P1, KeyboardMode::OnScreen);
    steps(&mut doc, 1);
    press(&mut doc);
    doc.update(VIEW);
    // The first keys of the keyboard, not the page behind it.
    steps(&mut doc, 2);
    let key = doc.focused(P1).unwrap();
    assert!(focused(&doc) != "b" && focused(&doc) != "f", "{:?}", doc.tag_name(key));
    press(&mut doc);
    assert_eq!(value(&doc, "f").chars().count(), 1);
}

#[test]
fn nothing_to_go_to_leaves_the_press_to_the_game() {
    let mut doc = page("<p>Playing</p><div id=menu></div>");
    steps(&mut doc, 1);
    assert_eq!(doc.next_frame_at(), None, "it doesn't keep the host drawing");
    assert!(!press(&mut doc).taken);
    let menu = doc.element_by_id("menu").unwrap();
    doc.insert_html(menu, None, "<button id=m>Menu</button>").unwrap();
    doc.update(VIEW);
    steps(&mut doc, 2);
    assert_eq!(focused(&doc), "m");
}

#[test]
fn off_it_leaves_the_focus_alone() {
    let mut doc = page("<button id=a>A</button>");
    doc.set_input_times(P1, InputTimes::default());
    tick(&mut doc, 50.0);
    assert_eq!((focused(&doc), doc.next_frame_at()), ("", None));
}

//! Fingers on a touch surface that isn't the screen.

use super::*;
use crate::document::{CueKind, EventKind, Viewport};

const U: User = User::FIRST;

/// Two rows of six on a page of 960 by 540, as a TV's is, and what else a page has.
const ROWS: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    .row { display: flex; height: 135px }
    .row button { width: 160px; height: 135px; flex-shrink: 0 }
</style></head><body>
    <div class="row"><button id="a0">a</button><button id="a1">a</button><button id="a2">a</button><button
        id="a3">a</button><button id="a4">a</button><button id="a5">a</button></div>
    <div class="row"><button id="b0">b</button><button id="b1">b</button><button id="b2">b</button><button
        id="b3">b</button><button id="b4">b</button><button id="b5">b</button></div>
</body></html>"#;

fn open(html: &str) -> Document {
    let mut doc = Document::from_html("tv.html", html);
    doc.set_time(0.0);
    update(&mut doc);
    doc
}

fn update(doc: &mut Document) {
    doc.update(Viewport {
        width: 960.0,
        height: 540.0,
        auto_height: false,
    });
}

fn page(body: &str) -> Document {
    open(&format!(
        "<html><head><style>body {{ margin: 0; font-size: 14px }}</style></head><body>{body}</body></html>"
    ))
}

fn focus(doc: &mut Document, name: &str) {
    let node = doc.element_by_id(name).unwrap();
    doc.focus(U, Some(node), FocusFrom::Keyboard);
}

fn focused(doc: &Document) -> &str {
    doc.focused(U).and_then(|n| doc.attr(n, "id")).unwrap_or("")
}

fn value(doc: &Document, name: &str) -> f64 {
    doc.value(doc.element_by_id(name).unwrap()).unwrap().parse().unwrap()
}

/// A finger that goes along `path` in `seconds`, in small moves, and stays where it ends.
fn draw(doc: &mut Document, from: f64, seconds: f64, path: &[(f32, f32)]) -> Vec<Response> {
    const MOVES: usize = 12;
    let mut out = vec![doc.input(U, Input::Swipe(Swipe::at(path[0].0, path[0].1).with_time(from)))];
    let all = (path.len() - 1) * MOVES;
    for k in 1..=all {
        let (i, part) = ((k - 1) / MOVES, ((k - 1) % MOVES + 1) as f32 / MOVES as f32);
        let (a, b) = (path[i], path[i + 1]);
        let at = Swipe::at(a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part);
        let time = from + seconds * k as f64 / all as f64;
        out.push(doc.input(U, Input::Swipe(at.with_time(time))));
    }
    out
}

/// The finger lifts at `time`.
fn lift(doc: &mut Document, time: f64) -> Response {
    doc.input(U, Input::Swipe(Swipe::lifted().with_time(time)))
}

/// A slow swipe, which stops before it lifts.
fn slowly(doc: &mut Document, path: &[(f32, f32)]) -> Vec<Response> {
    let mut out = draw(doc, 0.0, 1.0, path);
    out.push(lift(doc, 1.5));
    out
}

/// The clock goes on by `seconds`, a frame at a time.
fn wait(doc: &mut Document, seconds: f64) {
    let start = doc.time();
    for k in 1..=(seconds * 60.0) as usize {
        doc.set_time(start + k as f64 / 60.0);
        update(doc);
    }
}

/// Points `degrees` round the edge from its right, clockwise.
fn round(from: f32, degrees: f32) -> Vec<(f32, f32)> {
    let steps = (degrees.abs() / 10.0).ceil();
    (0..=steps as usize)
        .map(|k| {
            let a = (from + degrees * k as f32 / steps).to_radians();
            (0.9 * a.cos(), 0.9 * a.sin())
        })
        .collect()
}

#[test]
fn a_short_swipe_is_one_step_each_way() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a1");
    slowly(&mut doc, &[(0.0, 0.0), (0.4, 0.0)]);
    assert_eq!(focused(&doc), "a2");
    slowly(&mut doc, &[(0.0, 0.0), (0.0, 0.4)]);
    assert_eq!(focused(&doc), "b2");
    slowly(&mut doc, &[(0.0, 0.0), (-0.4, 0.0)]);
    assert_eq!(focused(&doc), "b1");
    slowly(&mut doc, &[(0.0, 0.0), (0.0, -0.4)]);
    assert_eq!(focused(&doc), "a1");
    assert!(!doc.is_animating());
}

#[test]
fn a_finger_that_rests_or_shakes_moves_nothing() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a1");
    slowly(&mut doc, &[(0.5, 0.5), (0.6, 0.4), (0.4, 0.55), (0.5, 0.5)]);
    assert_eq!(focused(&doc), "a1");
    // Nor do several that each go only part of the way.
    for _ in 0..4 {
        slowly(&mut doc, &[(0.0, 0.0), (0.2, 0.0)]);
    }
    assert_eq!(focused(&doc), "a1");
}

/// What a swipe that isn't quite straight does on every TV: it stays in its row.
#[test]
fn a_crooked_swipe_stays_in_its_row() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a0");
    slowly(&mut doc, &[(-0.9, -0.2), (0.9, 0.3)]);
    assert_eq!(focused(&doc), "a4");
}

#[test]
fn a_step_is_further_from_a_large_element() {
    let across = |width: u32| {
        let buttons: String = (0..20)
            .map(|i| format!("<button id=b{i} style='width: {width}px; height: 40px; flex-shrink: 0'>b</button>"))
            .collect();
        let mut doc = page(&format!("<div style='display: flex; width: 9000px'>{buttons}</div>"));
        focus(&mut doc, "b0");
        slowly(&mut doc, &[(-0.9, 0.0), (0.9, 0.0)]);
        focused(&doc)[1..].parse::<u32>().unwrap()
    };
    assert_eq!((across(40), across(400)), (8, 3));
}

#[test]
fn a_flick_goes_on_and_slows() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a0");
    draw(&mut doc, 0.0, 0.1, &[(-0.4, 0.0), (0.4, 0.0)]);
    let at_lift = focused(&doc).to_owned();
    assert_eq!(at_lift, "a2");
    lift(&mut doc, 0.1);
    assert!(doc.is_animating());
    wait(&mut doc, 2.0);
    assert_eq!(focused(&doc), "a5");
    assert!(!doc.is_animating());
}

#[test]
fn a_finger_that_stops_before_it_lifts_goes_no_further() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a0");
    draw(&mut doc, 0.0, 0.1, &[(-0.4, 0.0), (0.4, 0.0)]);
    lift(&mut doc, 0.3);
    assert!(!doc.is_animating());
    wait(&mut doc, 1.0);
    assert_eq!(focused(&doc), "a2");
}

#[test]
fn a_flick_stops_at_a_touch_a_key_and_a_blur() {
    let stops: [fn(&mut Document); 4] = [
        |d| _ = d.input(U, Input::Swipe(Swipe::at(0.0, 0.0))),
        |d| _ = d.input(U, Input::Key(KeyEvent::down("MediaPlayPause", ""))),
        |d| {
            let button = PadButton::Start;
            d.input(U, Input::Pad { button, down: true });
        },
        |d| _ = d.input(U, Input::Blur),
    ];
    for stop in stops {
        let mut doc = open(ROWS);
        focus(&mut doc, "a0");
        draw(&mut doc, 0.0, 0.1, &[(-0.4, 0.0), (0.4, 0.0)]);
        lift(&mut doc, 0.1);
        assert!(doc.is_animating());
        stop(&mut doc);
        assert!(!doc.is_animating());
        wait(&mut doc, 1.0);
        assert_eq!(focused(&doc), "a2");
    }
}

/// Clicking the surface moves the finger a little: it isn't added to what the finger went before.
#[test]
fn a_click_takes_back_what_the_finger_leaned() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a1");
    draw(&mut doc, 0.0, 1.0, &[(0.0, 0.0), (0.25, 0.0)]);
    let enter = doc.input(U, Input::Key(KeyEvent::down("Enter", "Enter")));
    assert!(enter.taken);
    draw(&mut doc, 1.0, 0.5, &[(0.25, 0.0), (0.4, 0.05)]);
    assert_eq!(focused(&doc), "a1");
}

#[test]
fn the_lean_says_where_the_finger_goes_next() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a1");
    assert_eq!(doc.swipe_lean(U), (0.0, 0.0));
    draw(&mut doc, 0.0, 1.0, &[(0.0, 0.0), (0.15, -0.06)]);
    let (x, y) = doc.swipe_lean(U);
    assert!((x - 0.5).abs() < 0.01 && (y + 0.2).abs() < 0.01, "{x} {y}");
    lift(&mut doc, 2.0);
    assert_eq!(doc.swipe_lean(U), (0.0, 0.0));
}

/// Every step is told: a page that keeps a sound or a count of its own hears each, also several in one input and those
/// after the finger lifted.
#[test]
fn each_step_is_logged_and_cued_once() {
    let mut doc = open(ROWS);
    _ = doc.set_cues(true);
    focus(&mut doc, "a0");
    update(&mut doc);
    let told = |doc: &mut Document| {
        let focused = |e: &&crate::document::Event| matches!(e.kind, EventKind::Focused);
        let events = doc.events().iter().filter(focused).count();
        let cues = doc.take_cues().filter(|c| c.kind == CueKind::Move).count();
        (events, cues)
    };
    told(&mut doc);
    // In one input: as a surface that sends few does.
    doc.input(U, Input::Swipe(Swipe::at(-0.6, 0.0).with_time(0.0)));
    let r = doc.input(U, Input::Swipe(Swipe::at(0.6, 0.0).with_time(1.0)));
    let third = doc.element_by_id("a3").unwrap();
    assert_eq!(r.outcome, KeyOutcome::Focused(third));
    assert_eq!(told(&mut doc), (3, 3));
}

#[test]
fn a_wall_is_hit_once_however_far_the_finger_goes() {
    let mut doc = open(ROWS);
    _ = doc.set_cues(true);
    focus(&mut doc, "a4");
    doc.take_cues().for_each(drop);
    slowly(&mut doc, &[(-0.9, 0.0), (0.9, 0.0)]);
    let kinds: Vec<_> = doc.take_cues().map(|c| c.kind).collect();
    assert_eq!(kinds, [CueKind::Move, CueKind::Blocked { toward: Key::Right }]);
    // The next swipe hits it again.
    slowly(&mut doc, &[(0.0, 0.0), (0.4, 0.0)]);
    let kinds: Vec<_> = doc.take_cues().map(|c| c.kind).collect();
    assert_eq!(kinds, [CueKind::Blocked { toward: Key::Right }]);
}

const TEXT: &str = "<div id=s tabindex=0 style='height: 200px; width: 400px; overflow-y: scroll'>\
    <div style='height: 5000px'></div></div>";

#[test]
fn text_scrolls_with_the_finger_and_flings() {
    let mut doc = page(TEXT);
    focus(&mut doc, "s");
    let s = doc.element_by_id("s").unwrap();
    slowly(&mut doc, &[(0.0, -0.5), (0.0, 0.5)]);
    let y = doc.scroll_offset(s).1;
    // The first step is an arrow's, and the rest goes with the finger.
    assert!((y - (40.0 + 0.7 * 400.0)).abs() < 2.0, "{y}");
    assert!(!doc.is_animating());
    draw(&mut doc, 2.0, 0.1, &[(0.0, -0.4), (0.0, 0.4)]);
    let before = doc.scroll_offset(s).1;
    lift(&mut doc, 2.1);
    assert!(doc.is_animating());
    wait(&mut doc, 0.5);
    let after = doc.scroll_offset(s).1;
    assert!(after > before + 500.0, "{before} {after}");
    // A finger that comes down stops it.
    doc.input(U, Input::Swipe(Swipe::at(0.0, 0.0)));
    assert!(!doc.is_animating());
}

/// A page with nothing to focus goes to the host's view of it, as a wheel's scroll does.
#[test]
fn with_nothing_focused_the_page_scrolls() {
    let mut doc = page("<p>Text</p>");
    let all = slowly(&mut doc, &[(0.0, -0.5), (0.0, 0.5)]);
    let y: f32 = all.iter().map(|r| r.unscrolled.1).sum();
    assert!((y - 400.0).abs() < 1.0, "{y}");
}

fn slider(attrs: &str) -> Document {
    let mut doc = page(&format!(
        "<div navkeys=dpad><button id=over>o</button><br><input id=s type=range {attrs}><br><button id=under>u</button></div>"
    ));
    focus(&mut doc, "s");
    doc
}

/// Whatever its step: a film of two hours by the second is moved as far as a volume of ten.
#[test]
fn a_slider_moves_in_proportion() {
    for (attrs, start, end) in [
        ("max=7200 value=0", 0.0, 1800.0),
        ("max=100 value=50", 50.0, 75.0),
        ("max=1 step=any value=0.5", 0.5, 0.75),
        ("min=-20 max=20 value=0", 0.0, 10.0),
    ] {
        let mut doc = slider(attrs);
        assert_eq!(value(&doc, "s"), start);
        slowly(&mut doc, &[(-0.5, 0.0), (0.5, 0.02)]);
        let got = value(&doc, "s");
        assert!((got - end).abs() <= end.abs() * 0.05, "{attrs}: {got}");
        slowly(&mut doc, &[(0.5, 0.0), (-0.5, 0.02)]);
        let got = value(&doc, "s");
        assert!((got - start).abs() <= end.abs() * 0.05, "{attrs}: {got}");
        assert_eq!(focused(&doc), "s");
    }
    // One with few steps takes a step's way for each.
    let mut doc = slider("max=4 value=0");
    slowly(&mut doc, &[(-0.35, 0.0), (0.35, 0.0)]);
    assert_eq!(value(&doc, "s"), 2.0);
}

#[test]
fn a_slider_stops_at_its_ends_and_turns_round_at_once() {
    let mut doc = slider("max=100 value=90");
    draw(&mut doc, 0.0, 1.0, &[(-0.9, 0.0), (0.8, 0.0)]);
    assert_eq!(value(&doc, "s"), 100.0);
    draw(&mut doc, 1.0, 1.0, &[(0.8, 0.0), (0.6, 0.0)]);
    let v = value(&doc, "s");
    assert!((94.0..=96.0).contains(&v), "{v}");
}

#[test]
fn a_swipe_up_or_down_leaves_a_slider() {
    let mut doc = slider("max=100 value=50");
    slowly(&mut doc, &[(0.0, -0.2), (0.02, 0.2)]);
    assert_eq!(focused(&doc), "under");
    focus(&mut doc, "s");
    slowly(&mut doc, &[(0.0, 0.2), (0.02, -0.2)]);
    assert_eq!(focused(&doc), "over");
    assert_eq!(value(&doc, "s"), 50.0);
}

#[test]
fn circling_turns_a_slider_a_step_at_a_time() {
    let mut doc = slider("max=7200 value=600");
    // The first sixth of a turn tells that it's circling; the rest is 25 steps.
    slowly(&mut doc, &round(-90.0, 360.0));
    let v = value(&doc, "s");
    assert!((624.0..=625.0).contains(&v), "{v}");
    slowly(&mut doc, &round(0.0, -180.0));
    let back = value(&doc, "s");
    assert!((v - 10.0 - back).abs() <= 1.0, "{back}");
    assert_eq!(focused(&doc), "s");
    // A swipe that starts at the edge and crosses is a swipe.
    slowly(&mut doc, &[(-0.9, 0.0), (0.1, 0.0)]);
    let v = value(&doc, "s");
    assert!((v - back - 1800.0).abs() <= 80.0, "{v}");
}

#[test]
fn circling_moves_no_focus() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a1");
    let ways = draw(&mut doc, 0.0, 1.0, &round(-90.0, 90.0));
    // Off a slider the edge is as the middle: right, and then down.
    assert!(ways.iter().any(|r| matches!(r.outcome, KeyOutcome::Focused(_))));
}

/// A component's slider, which hears only keys, follows the finger too.
#[test]
fn a_slider_of_keys_follows_the_finger() {
    let mut doc = page("<div id=s role=slider tabindex=0 navkeys=app aria-valuenow=5>s</div>");
    focus(&mut doc, "s");
    slowly(&mut doc, &[(-0.5, 0.0), (0.5, 0.05)]);
    let right = |e: &&crate::document::Event| matches!(e.kind, EventKind::Key { key: Key::Right, .. });
    let keys = doc.events().iter().filter(right).count();
    assert!((24..=25).contains(&keys), "{keys}");
}

#[test]
fn each_player_has_a_surface() {
    let mut doc = open(ROWS);
    let two = User::new(2).unwrap();
    focus(&mut doc, "a0");
    let b0 = doc.element_by_id("b0");
    doc.focus(two, b0, FocusFrom::Keyboard);
    doc.input(two, Input::Swipe(Swipe::at(0.0, 0.0)));
    doc.input(U, Input::Swipe(Swipe::at(-0.3, 0.0)));
    doc.input(two, Input::Swipe(Swipe::at(0.35, 0.0)));
    assert_eq!(focused(&doc), "a0");
    assert_eq!(doc.focused(two), doc.element_by_id("b1"));
}

#[test]
fn places_that_are_no_numbers_lift_the_finger() {
    let mut doc = open(ROWS);
    focus(&mut doc, "a1");
    doc.input(U, Input::Swipe(Swipe::at(0.0, 0.0)));
    doc.input(U, Input::Swipe(Swipe::at(f32::NAN, f32::INFINITY)));
    doc.input(U, Input::Swipe(Swipe::at(1e30, 0.0)));
    doc.input(U, Input::Swipe(Swipe::at(-1e30, f32::MAX)));
    assert!(doc.focused(U).is_some());
}

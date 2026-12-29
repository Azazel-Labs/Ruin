//! Scrolling by touch as fingers do it: never quite straight, let go while still moving, and caught again.

use super::*;
use crate::document::input::{Button, Pointer};

const U: User = User::FIRST;

fn fixed() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

/// A list 200 pixels tall of `n` rows 100 tall, a row of tiles that scrolls sideways first in it, and beside it a
/// board that scrolls both ways.
fn page(n: usize) -> Document {
    let rows: String = (0..n).map(|_| "<p></p>").collect();
    let html = format!(
        r#"<style>
        body {{ margin: 0 }}
        .both {{ display: flex }}
        .box {{ width: 200px; height: 200px; overflow: auto }}
        #list p {{ margin: 0; height: 100px }}
        #tiles {{ overflow-x: auto; height: 100px }}
        #tiles div {{ width: 5000px; height: 90px }}
        #board div {{ width: 5000px; height: 5000px }}
    </style>
    <div class="both"><div class="box" id="list"><div id="tiles"><div></div></div>{rows}</div>
    <div class="box" id="board"><div></div></div></div>"#
    );
    let mut doc = Document::from_html("touch.html", &html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(fixed());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn at(doc: &Document, name: &str) -> (f32, f32) {
    doc.scroll_offset(id(doc, name))
}

fn down(doc: &mut Document, (x, y): (f32, f32), time: f64) {
    let pointer = Pointer::touch(1, x, y).at_time(time);
    doc.input(
        U,
        Input::PointerDown {
            pointer,
            button: Button::Primary,
        },
    );
}

fn up(doc: &mut Document, (x, y): (f32, f32), time: f64) -> Response {
    let pointer = Pointer::touch(1, x, y).at_time(time);
    doc.input(
        U,
        Input::PointerUp {
            pointer,
            button: Button::Primary,
        },
    )
}

/// A swipe from `from` at `time`, moving by `by` over ten moves in `secs`, let go where the last one was, `lift`
/// seconds after it. Returns when it was let go.
fn swipe(doc: &mut Document, from: (f32, f32), by: (f32, f32), time: f64, secs: f64, lift: f64) -> f64 {
    // The host brings the clock up to an input's time first.
    doc.set_time(time);
    down(doc, from, time);
    let place = |k: f32| (from.0 + by.0 * k, from.1 + by.1 * k);
    for k in 1..=10 {
        let (x, y) = place(k as f32 / 10.0);
        let pointer = Pointer::touch(1, x, y).at_time(time + secs * k as f64 / 10.0);
        doc.input(U, Input::PointerMove(pointer));
    }
    let end = time + secs + lift;
    doc.set_time(end);
    up(doc, place(1.0), end);
    end
}

/// The bug a phone showed: a finger drifts sideways as it swipes, and a list that can't go sideways still flings on.
#[test]
fn a_swipe_that_drifts_flings_on() {
    for drift in [0.0, 6.0, -25.0, 60.0] {
        let mut doc = page(100);
        let end = swipe(&mut doc, (100.0, 180.0), (drift, -100.0), 0.0, 0.1, 0.008);
        let released = at(&doc, "list").1;
        assert!(
            (released - 100.0).abs() < 1.0,
            "{drift}: follows the finger: {released}"
        );
        assert!(doc.is_animating(), "{drift}");
        let mut last = released;
        doc.set_time(end);
        for k in 1..=10 {
            doc.set_time(end + k as f64 / 60.0);
            let y = at(&doc, "list").1;
            assert!(y > last, "{drift}: still going at frame {k}");
            last = y;
        }
        doc.set_time(end + 5.0);
        // 1000 pixels a second, for half a second's worth.
        let flung = at(&doc, "list").1 - released;
        assert!((440.0..=510.0).contains(&flung), "{drift}: {flung}");
        assert!(!doc.is_animating());
        assert_eq!(
            at(&doc, "tiles"),
            (0.0, 0.0),
            "{drift}: the tiles under the finger stay put"
        );
        assert_eq!(doc.take_unscrolled(), (0.0, 0.0), "{drift}: and so does the page");
    }
}

#[test]
fn a_swipe_goes_to_the_box_that_scrolls_its_way() {
    // Down the page from the sideways tiles: the list. Along them: the tiles.
    let mut doc = page(100);
    swipe(&mut doc, (100.0, 90.0), (-30.0, -80.0), 0.0, 0.1, 0.0);
    assert_eq!(at(&doc, "tiles"), (0.0, 0.0));
    assert!(at(&doc, "list").1 > 70.0);
    let mut doc = page(100);
    swipe(&mut doc, (150.0, 50.0), (-100.0, -20.0), 0.0, 0.1, 0.0);
    doc.set_time(1.0);
    assert!(at(&doc, "tiles").0 > 200.0);
    assert_eq!(at(&doc, "list"), (0.0, 0.0));
    // A board that scrolls both ways follows a slanted drag, and keeps a nearly straight one straight.
    let mut doc = page(1);
    swipe(&mut doc, (390.0, 190.0), (-100.0, -90.0), 0.0, 0.1, 0.0);
    doc.set_time(1.0);
    let (x, y) = at(&doc, "board");
    assert!(x > 200.0 && y > 180.0, "{x} {y}");
    let mut doc = page(1);
    swipe(&mut doc, (300.0, 190.0), (20.0, -100.0), 0.0, 0.1, 0.0);
    doc.set_time(1.0);
    let (x, y) = at(&doc, "board");
    assert!(x == 0.0 && y > 200.0, "{x} {y}");
}

#[test]
fn a_finger_that_stops_before_it_lifts_flings_nothing() {
    let mut doc = page(100);
    swipe(&mut doc, (100.0, 180.0), (3.0, -100.0), 0.0, 0.1, 0.2);
    assert!(!doc.is_animating());
    assert_eq!(at(&doc, "list").1, 100.0);
}

#[test]
fn a_touch_catches_a_fling_and_a_second_flick_adds_to_it() {
    let mut doc = page(1000);
    let flick = |doc: &mut Document, t: f64| swipe(doc, (100.0, 180.0), (5.0, -100.0), t, 0.1, 0.0);
    let end = flick(&mut doc, 0.0);
    doc.set_time(end);
    doc.set_time(end + 0.1);
    down(&mut doc, (100.0, 180.0), end + 0.1);
    assert!(!doc.is_animating(), "caught");
    let held = at(&doc, "list").1;
    doc.set_time(end + 0.5);
    assert_eq!(at(&doc, "list").1, held);
    assert_eq!(up(&mut doc, (100.0, 180.0), end + 0.5).outcome, KeyOutcome::Ignored);
    assert!(!doc.is_animating(), "and let go still, it stays");
    // How far a flick goes alone, and right after another.
    let flung = |doc: &mut Document, end: f64| {
        let from = at(doc, "list").1;
        doc.set_time(end);
        doc.set_time(end + 10.0);
        at(doc, "list").1 - from
    };
    let end = flick(&mut doc, 1.0);
    let alone = flung(&mut doc, end);
    let end = flick(&mut doc, 20.0);
    doc.set_time(end);
    doc.set_time(end + 0.05);
    let end = flick(&mut doc, end + 0.05);
    let both = flung(&mut doc, end);
    assert!(both > 1.6 * alone, "{both} after {alone}");
}

/// A fling stops at the list's end, without moving the page; a drag that went on past the end to the page flings the
/// page.
#[test]
fn a_fling_stops_at_the_end_and_a_drag_past_it_flings_the_page() {
    let mut doc = page(2);
    // It scrolls 100 pixels.
    let end = swipe(&mut doc, (100.0, 180.0), (4.0, -60.0), 0.0, 0.06, 0.0);
    doc.set_time(end);
    doc.set_time(end + 3.0);
    assert_eq!(at(&doc, "list").1, 100.0);
    assert!(!doc.is_animating());
    assert_eq!(doc.take_unscrolled(), (0.0, 0.0));
    let mut doc = page(2);
    let end = swipe(&mut doc, (100.0, 180.0), (4.0, -140.0), 0.0, 0.14, 0.0);
    assert_eq!(at(&doc, "list").1, 100.0);
    doc.set_time(end);
    doc.set_time(end + 0.1);
    let (x, y) = doc.take_unscrolled();
    assert!(x == 0.0 && y > 50.0, "{x} {y}");
}

/// A list that scrolls 100 pixels, over a button.
fn list_over_a_button() -> Document {
    let html = r#"<html><head><style>
        body { margin: 0 }
        #list { width: 200px; height: 200px; overflow-y: auto }
        #list p { margin: 0; height: 100px }
        button { display: block; width: 200px; height: 60px }
    </style></head><body><div id="list"><p></p><p></p><p></p></div><button id="b">Go</button></body></html>"#;
    let mut doc = Document::from_html("tap.html", html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(fixed());
    doc
}

/// A tap on the button at `time`: what it did.
fn tap(doc: &mut Document, time: f64) -> KeyOutcome {
    doc.set_time(time);
    down(doc, (100.0, 230.0), time);
    doc.set_time(time + 0.05);
    up(doc, (100.0, 230.0), time + 0.05).outcome
}

/// A list swiped to its end leaves the rest of the fling to the page. In a host that scrolls no page (a game's HUD), it
/// ends by itself, and a tap half a second later is a tap.
#[test]
fn a_fling_of_a_page_nobody_scrolls_eats_no_tap() {
    let mut doc = list_over_a_button();
    let end = swipe(&mut doc, (100.0, 190.0), (3.0, -160.0), 0.0, 0.1, 0.0);
    assert_eq!(at(&doc, "list").1, 100.0);
    assert!(doc.is_animating(), "the host may scroll the page by it");
    for k in 1..=30 {
        doc.set_time(end + k as f64 / 60.0);
    }
    assert!(!doc.is_animating());
    let b = id(&doc, "b");
    assert_eq!(tap(&mut doc, end + 0.5), KeyOutcome::Activated(b));
}

/// A host that scrolls the page by the fling keeps it going, and a touch catches it; one that says the page is at its
/// end that way stops it, and the touch is a tap.
#[test]
fn a_fling_of_the_page_ends_where_the_host_says_the_page_does() {
    for ends in [false, true] {
        let mut doc = list_over_a_button();
        let end = swipe(&mut doc, (100.0, 190.0), (3.0, -160.0), 0.0, 0.1, 0.0);
        for k in 1..=30 {
            doc.set_time(end + k as f64 / 60.0);
            let (x, y) = doc.take_unscrolled();
            assert_eq!(x, 0.0);
            if k < 20 || !ends {
                assert!(y > 0.0, "still going at frame {k}");
                // The other way, and across, the page having ended is nothing to it.
                doc.page_stopped((y, -y));
                assert!(doc.is_animating());
            } else {
                doc.page_stopped((0.0, y));
                assert!(!doc.is_animating(), "{k}");
            }
        }
        let b = id(&doc, "b");
        let did = if ends {
            KeyOutcome::Activated(b)
        } else {
            KeyOutcome::Ignored
        };
        assert_eq!(tap(&mut doc, end + 0.5), did, "{ends}");
    }
}

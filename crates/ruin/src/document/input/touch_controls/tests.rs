use super::*;
use crate::document::{EventKind, FocusFrom, TouchPadChange, Viewport};
use crate::layout::Rect;

const P1: User = User::FIRST;

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 400.0,
        auto_height: false,
    }
}

/// A page of controls, each where its test needs it: sticks and pads 100 across, buttons 60, round.
fn game(body: &str) -> Document {
    let html = format!(
        r#"<html><head><style>
            body {{ margin: 0 }}
            [touch-control], #ui {{ position: absolute; box-sizing: border-box }}
            .stick {{ left: 50px; top: 250px; width: 100px; height: 100px }}
            .field {{ left: 0; top: 0; width: 400px; height: 400px; --touch-size: 100px }}
            .area {{ left: 400px; top: 0; width: 400px; height: 400px }}
            .round {{ width: 60px; height: 60px; border-radius: 50% }}
        </style></head><body>{body}</body></html>"#
    );
    let mut doc = Document::from_html("game.html", &html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.set_event_log(true);
    doc.update(viewport());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn down(doc: &mut Document, finger: u64, x: f32, y: f32) -> Response {
    doc.input(
        P1,
        Input::PointerDown {
            pointer: Pointer::touch(finger, x, y),
            button: Button::Primary,
        },
    )
}

fn to(doc: &mut Document, finger: u64, x: f32, y: f32) -> Response {
    doc.input(P1, Input::PointerMove(Pointer::touch(finger, x, y)))
}

fn up(doc: &mut Document, finger: u64, x: f32, y: f32) -> Response {
    doc.input(
        P1,
        Input::PointerUp {
            pointer: Pointer::touch(finger, x, y),
            button: Button::Primary,
        },
    )
}

fn left(doc: &Document) -> (f32, f32) {
    let pad = doc.touch_pad(P1);
    (pad.axis(PadAxis::LeftX), pad.axis(PadAxis::LeftY))
}

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01
}

fn kinds(doc: &mut Document) -> Vec<TouchEventKind> {
    std::iter::from_fn(|| doc.take_touch_event()).map(|e| e.kind).collect()
}

fn active(doc: &Document, name: &str) -> bool {
    doc.tree()
        .get(id(doc, name))
        .unwrap()
        .state
        .contains(ElementState::ACTIVE)
}

#[test]
fn a_stick_goes_from_its_dead_zone_to_its_edge() {
    let mut doc = game(r#"<div id="s" class="stick" touch-control="left-stick" touch-dead-zone="0.2"></div>"#);
    assert!(down(&mut doc, 1, 100.0, 300.0).taken);
    assert_eq!(left(&doc), (0.0, 0.0));
    to(&mut doc, 1, 109.0, 300.0);
    assert_eq!(left(&doc), (0.0, 0.0), "in the dead zone");
    to(&mut doc, 1, 130.0, 300.0);
    assert!(
        near(left(&doc), (0.5, 0.0)),
        "halfway from the zone's edge: {:?}",
        left(&doc)
    );
    assert!(!doc.has_custom_state(id(&doc, "s"), "full"));
    to(&mut doc, 1, 700.0, 300.0);
    assert!(near(left(&doc), (1.0, 0.0)), "held at its edge, wherever the finger is");
    assert!(doc.has_custom_state(id(&doc, "s"), "full"));
    to(&mut doc, 1, 200.0, 400.0);
    let (x, y) = left(&doc);
    assert!(
        (x.hypot(y) - 1.0).abs() < 0.01 && (x - y).abs() < 0.01,
        "round, not square"
    );
    up(&mut doc, 1, 200.0, 400.0);
    assert_eq!(left(&doc), (0.0, 0.0));
    assert!(!doc.has_custom_state(id(&doc, "s"), "full"));
}

#[test]
fn two_thumbs_on_two_sticks_are_no_pinch() {
    let mut doc = game(
        r#"<div class="stick" touch-control="left-stick"></div>
        <div class="stick" style="left: 650px" touch-control="right-stick"></div>
        <button id="ui" style="left: 380px; top: 0; width: 40px; height: 40px">II</button>"#,
    );
    down(&mut doc, 1, 100.0, 300.0);
    down(&mut doc, 2, 700.0, 300.0);
    let r = to(&mut doc, 1, 150.0, 300.0);
    assert!(r.taken && r.gesture.is_none() && r.unscrolled == (0.0, 0.0));
    to(&mut doc, 2, 700.0, 250.0);
    let pad = doc.touch_pad(P1);
    assert!(near(left(&doc), (1.0, 0.0)));
    assert!(near(
        (pad.axis(PadAxis::RightX), pad.axis(PadAxis::RightY)),
        (0.0, -1.0)
    ));
    // A third finger is the page's: it taps the pause button, though both thumbs hold on.
    down(&mut doc, 3, 400.0, 20.0);
    let r = up(&mut doc, 3, 400.0, 20.0);
    assert_eq!(r.outcome, crate::document::KeyOutcome::Activated(id(&doc, "ui")));
    assert!(near(left(&doc), (1.0, 0.0)));
    let gestures = doc.events().iter().filter(|e| matches!(e.kind, EventKind::Gesture(_)));
    assert_eq!(gestures.count(), 0);
    // Each lets go of its own.
    up(&mut doc, 1, 150.0, 300.0);
    assert_eq!(left(&doc), (0.0, 0.0));
    assert!(near((0.0, doc.touch_pad(P1).axis(PadAxis::RightY)), (0.0, -1.0)));
}

#[test]
fn a_floating_stick_starts_where_the_thumb_lands_and_one_that_follows_is_pulled_along() {
    let page = |origin: &str| {
        game(&format!(
            r#"<div id="s" class="field" touch-control="left-stick" touch-dead-zone="0" touch-origin="{origin}"></div>"#
        ))
    };
    let mut doc = page("floating");
    down(&mut doc, 1, 120.0, 320.0);
    assert_eq!(left(&doc), (0.0, 0.0));
    to(&mut doc, 1, 145.0, 320.0);
    assert!(near(left(&doc), (0.5, 0.0)), "{:?}", left(&doc));
    to(&mut doc, 1, 320.0, 320.0);
    to(&mut doc, 1, 295.0, 320.0);
    assert!(near(left(&doc), (1.0, 0.0)), "still past the edge of where it started");

    let mut doc = page("follow");
    down(&mut doc, 1, 120.0, 320.0);
    to(&mut doc, 1, 320.0, 320.0);
    assert!(near(left(&doc), (1.0, 0.0)));
    to(&mut doc, 1, 295.0, 320.0);
    assert!(near(left(&doc), (0.5, 0.0)), "its middle came along: {:?}", left(&doc));

    let mut doc = page("fixed");
    down(&mut doc, 1, 225.0, 200.0);
    assert!(near(left(&doc), (0.5, 0.0)), "from the box's middle at once");
}

#[test]
fn a_stick_along_one_axis_stays_on_it() {
    let mut doc = game(r#"<div class="stick" touch-control="left-stick" touch-dead-zone="0" touch-axis="x"></div>"#);
    down(&mut doc, 1, 100.0, 300.0);
    to(&mut doc, 1, 125.0, 400.0);
    assert!(near(left(&doc), (0.5, 0.0)), "{:?}", left(&doc));
}

#[test]
fn a_dpad_holds_two_directions_on_a_diagonal_and_one_with_four_ways() {
    let held = |doc: &Document| {
        let pad = doc.touch_pad(P1);
        DIRECTIONS.map(|(.., b)| pad.is_down(b))
    };
    let mut doc = game(r#"<div id="d" class="stick" touch-control="dpad"></div>"#);
    down(&mut doc, 1, 102.0, 300.0);
    assert_eq!(held(&doc), [false; 4], "its middle is no direction");
    to(&mut doc, 1, 140.0, 305.0);
    assert_eq!(held(&doc), [false, false, false, true]);
    assert!(doc.has_custom_state(id(&doc, "d"), "right"));
    // Slid without lifting, past the edge.
    to(&mut doc, 1, 190.0, 210.0);
    assert_eq!(held(&doc), [true, false, false, true]);
    to(&mut doc, 1, 100.0, 210.0);
    assert_eq!(held(&doc), [true, false, false, false]);
    assert!(!doc.has_custom_state(id(&doc, "d"), "right"));
    up(&mut doc, 1, 100.0, 210.0);
    assert_eq!(held(&doc), [false; 4]);

    let mut doc = game(r#"<div class="stick" touch-control="dpad" touch-ways="4"></div>"#);
    down(&mut doc, 1, 140.0, 270.0);
    assert_eq!(held(&doc), [false, false, false, true]);
}

#[test]
fn buttons_are_held_each_by_its_own_finger() {
    let mut doc = game(
        r#"<button id="a" class="round" style="left: 600px; top: 300px" touch-control="south"></button>
        <button id="b" class="round" style="left: 700px; top: 200px" touch-control="left-bumper right-bumper"></button>
        <button id="own" class="round" style="left: 500px; top: 200px" touch-control="button"></button>"#,
    );
    down(&mut doc, 1, 630.0, 330.0);
    down(&mut doc, 2, 730.0, 230.0);
    let pad = doc.touch_pad(P1);
    assert!([PadButton::South, PadButton::LeftBumper, PadButton::RightBumper].map(|b| pad.is_down(b)) == [true; 3]);
    assert!(active(&doc, "a") && active(&doc, "b") && !active(&doc, "own"));
    // A thumb that drifts off still holds it.
    to(&mut doc, 1, 560.0, 380.0);
    assert!(doc.touch_pad(P1).is_down(PadButton::South));
    up(&mut doc, 2, 730.0, 230.0);
    let pad = doc.touch_pad(P1);
    assert!(pad.is_down(PadButton::South) && !pad.is_down(PadButton::LeftBumper));
    assert!(active(&doc, "a") && !active(&doc, "b"));
    // A button of the game's own is told by its element, and is no click.
    kinds(&mut doc);
    down(&mut doc, 3, 530.0, 230.0);
    assert!(doc.touch_held(id(&doc, "own")));
    assert_eq!(doc.touch_pad(P1), pad);
    let r = up(&mut doc, 3, 530.0, 230.0);
    assert_eq!(r.outcome, crate::document::KeyOutcome::Ignored);
    assert_eq!(kinds(&mut doc), [TouchEventKind::Down, TouchEventKind::Up]);
    assert_eq!(doc.focused(P1), None);
}

#[test]
fn a_button_two_controls_hold_goes_up_with_the_last() {
    let mut doc = game(
        r#"<button class="round" style="left: 600px; top: 300px" touch-control="south"></button>
        <button class="round" style="left: 0; top: 0" touch-control="south"></button>"#,
    );
    down(&mut doc, 1, 630.0, 330.0);
    down(&mut doc, 2, 30.0, 30.0);
    up(&mut doc, 1, 630.0, 330.0);
    assert!(doc.touch_pad(P1).is_down(PadButton::South));
    up(&mut doc, 2, 30.0, 30.0);
    let pads: Vec<_> = kinds(&mut doc)
        .into_iter()
        .filter(|k| matches!(k, TouchEventKind::Pad { .. }))
        .collect();
    let button = PadButton::South;
    let pressed_once = [true, false].map(|down| TouchEventKind::Pad { button, down });
    assert_eq!(pads, pressed_once);
}

#[test]
fn a_thumb_beside_a_button_presses_it_and_one_further_off_looks() {
    let mut doc = game(
        r#"<div class="area" touch-control="look"></div>
        <button class="round" style="left: 600px; top: 300px" touch-control="south"></button>"#,
    );
    // Eight pixels past the circle's edge.
    down(&mut doc, 1, 592.0, 330.0);
    assert!(doc.touch_pad(P1).is_down(PadButton::South));
    up(&mut doc, 1, 592.0, 330.0);
    // In the corner of its box, which its circle leaves far off.
    down(&mut doc, 1, 588.0, 288.0);
    assert!(!doc.touch_pad(P1).is_down(PadButton::South));
    up(&mut doc, 1, 588.0, 288.0);
    doc.set_touch_adjustment(false);
    down(&mut doc, 1, 592.0, 330.0);
    assert!(!doc.touch_pad(P1).is_down(PadButton::South));
}

#[test]
fn a_look_area_turns_by_how_far_the_finger_went() {
    let mut doc = game(r#"<div class="area" touch-control="look"></div>"#);
    down(&mut doc, 1, 500.0, 200.0);
    to(&mut doc, 1, 503.0, 199.0);
    to(&mut doc, 1, 510.0, 190.0);
    assert_eq!(doc.take_look(P1), (10.0, -10.0));
    assert_eq!(doc.take_look(P1), (0.0, 0.0));

    // Fired and aimed by one thumb.
    let mut doc =
        game(r#"<button class="round" style="left: 600px; top: 300px" touch-control="right-trigger look"></button>"#);
    down(&mut doc, 1, 630.0, 330.0);
    to(&mut doc, 1, 590.0, 320.0);
    assert!(doc.touch_pad(P1).is_down(PadButton::RightTrigger));
    assert_eq!(doc.take_look(P1), (-40.0, -10.0));
}

#[test]
fn an_area_tells_taps_long_presses_swipes_and_pinches() {
    let mut doc = game(r#"<div class="area" touch-control="gestures"></div>"#);
    let gestures = |doc: &mut Document| -> Vec<TouchEventKind> {
        let all = kinds(doc);
        all.into_iter()
            .filter(|k| !matches!(k, TouchEventKind::Down | TouchEventKind::Up))
            .collect()
    };
    let tap = |doc: &mut Document, at: f64| {
        doc.set_time(at);
        down(doc, 1, 500.0, 200.0);
        doc.set_time(at + 0.05);
        up(doc, 1, 500.0, 200.0);
    };
    let tapped = |count| TouchEventKind::Tap {
        x: 500.0,
        y: 200.0,
        count,
    };
    tap(&mut doc, 1.0);
    tap(&mut doc, 1.2);
    tap(&mut doc, 3.0);
    assert_eq!(gestures(&mut doc), [tapped(1), tapped(2), tapped(1)]);

    doc.set_time(5.0);
    down(&mut doc, 1, 500.0, 200.0);
    assert!(doc.is_animating(), "the clock has to go on for it");
    doc.set_time(5.4);
    assert_eq!(gestures(&mut doc), []);
    doc.set_time(5.6);
    assert_eq!(gestures(&mut doc), [TouchEventKind::LongPress { x: 500.0, y: 200.0 }]);
    assert!(!doc.is_animating());
    up(&mut doc, 1, 500.0, 200.0);
    assert_eq!(gestures(&mut doc), [], "it was no tap");

    down(&mut doc, 1, 500.0, 200.0);
    for k in 1..=5 {
        doc.set_time(5.6 + 0.01 * f64::from(k));
        to(&mut doc, 1, 500.0 - 20.0 * k as f32, 200.0);
    }
    up(&mut doc, 1, 400.0, 200.0);
    let swiped = gestures(&mut doc);
    assert!(
        matches!(swiped[..], [TouchEventKind::Swipe { toward: Key::Left, vx, vy: 0.0 }] if (vx + 2000.0).abs() < 1.0),
        "{swiped:?}"
    );

    down(&mut doc, 1, 500.0, 200.0);
    down(&mut doc, 2, 600.0, 200.0);
    to(&mut doc, 2, 700.0, 200.0);
    up(&mut doc, 2, 700.0, 200.0);
    up(&mut doc, 1, 500.0, 200.0);
    let pinched = gestures(&mut doc);
    assert!(
        matches!(pinched[..], [TouchEventKind::Gesture(g)] if g.scale == 2.0 && g.pan == (50.0, 0.0) && g.x == 600.0),
        "a pinch and no taps: {pinched:?}"
    );
}

#[test]
fn a_camera_that_takes_taps_turns_only_once_its_a_drag() {
    let mut doc = game(r#"<div class="area" touch-control="look gestures"></div>"#);
    down(&mut doc, 1, 500.0, 200.0);
    to(&mut doc, 1, 504.0, 200.0);
    assert_eq!(doc.take_look(P1), (0.0, 0.0));
    to(&mut doc, 1, 520.0, 200.0);
    assert_eq!(doc.take_look(P1), (20.0, 0.0), "nothing of the way is lost");
}

#[test]
fn a_finger_slides_between_buttons_and_holds_two_from_between_them() {
    let mut doc = game(
        r#"<div touch-slide>
            <button id="b" class="round" style="left: 500px; top: 300px" touch-control="east"></button>
            <button id="a" class="round" style="left: 570px; top: 300px" touch-control="south"></button>
        </div>
        <button class="round" style="left: 640px; top: 300px" touch-control="north"></button>"#,
    );
    let held = |doc: &Document| {
        let pad = doc.touch_pad(P1);
        [PadButton::East, PadButton::South, PadButton::North].map(|b| pad.is_down(b))
    };
    down(&mut doc, 1, 520.0, 330.0);
    assert_eq!(held(&doc), [true, false, false]);
    to(&mut doc, 1, 565.0, 330.0);
    assert_eq!(held(&doc), [true, true, false], "between the two");
    assert!(active(&doc, "a") && active(&doc, "b"));
    to(&mut doc, 1, 600.0, 330.0);
    assert_eq!(held(&doc), [false, true, false]);
    to(&mut doc, 1, 670.0, 330.0);
    assert_eq!(held(&doc), [false, false, false], "one outside the group isn't slid to");
    to(&mut doc, 1, 600.0, 330.0);
    assert_eq!(held(&doc), [false, true, false]);
    up(&mut doc, 1, 600.0, 330.0);
    assert_eq!(held(&doc), [false; 3]);
}

#[test]
fn a_toggle_stays_down_until_its_tapped_again() {
    let mut doc = game(
        r#"<button id="c" class="round" style="left: 600px; top: 300px" touch-control="east" touch-toggle></button>"#,
    );
    let tap = |doc: &mut Document| {
        down(doc, 1, 630.0, 330.0);
        up(doc, 1, 630.0, 330.0);
        doc.touch_pad(P1).is_down(PadButton::East)
    };
    assert!(tap(&mut doc) && active(&doc, "c"));
    assert!(!tap(&mut doc) && !active(&doc, "c"));
    assert!(tap(&mut doc));
    let c = id(&doc, "c");
    doc.remove(c).unwrap();
    doc.update(viewport());
    assert!(!doc.touch_pad(P1).is_down(PadButton::East), "gone with its button");
}

#[test]
fn a_control_that_goes_away_lets_go() {
    let page = r#"<div id="hud"><div id="s" class="stick" touch-control="left-stick"></div></div>"#;
    type Change = fn(&mut Document);
    let ways: [(&str, Change); 5] = [
        ("hidden", |d| _ = d.set_attr(id(d, "hud"), "hidden", Some(""))),
        ("disabled", |d| _ = d.set_attr(id(d, "s"), "disabled", Some(""))),
        ("removed", |d| d.remove(id(d, "hud")).unwrap()),
        ("no longer a control", |d| {
            _ = d.set_attr(id(d, "s"), "touch-control", None)
        }),
        ("the window lost its input", |d| _ = d.input(P1, Input::Blur)),
    ];
    for (why, change) in ways {
        let mut doc = game(page);
        down(&mut doc, 1, 100.0, 300.0);
        to(&mut doc, 1, 150.0, 300.0);
        assert!(near(left(&doc), (1.0, 0.0)));
        change(&mut doc);
        doc.update(viewport());
        assert_eq!(left(&doc), (0.0, 0.0), "{why}");
        // The finger that's still down is no control's, and nothing comes of it.
        to(&mut doc, 1, 60.0, 300.0);
        up(&mut doc, 1, 60.0, 300.0);
        assert_eq!(left(&doc), (0.0, 0.0), "{why}");
    }
}

#[test]
fn controls_in_a_players_ui_are_that_players() {
    let mut doc = game(
        r#"<div player="1"><button class="round" style="left: 0; top: 0" touch-control="south"></button></div>
        <div player="2"><button class="round" style="left: 700px; top: 0" touch-control="south"></button></div>"#,
    );
    let p2 = User::new(2).unwrap();
    down(&mut doc, 1, 30.0, 30.0);
    down(&mut doc, 2, 730.0, 30.0);
    up(&mut doc, 1, 30.0, 30.0);
    assert!(!doc.touch_pad(P1).is_down(PadButton::South));
    assert!(doc.touch_pad(p2).is_down(PadButton::South));
}

#[test]
fn a_page_button_in_a_look_area_is_still_the_pages() {
    let mut doc = game(
        r#"<div class="area" touch-control="look"><button id="ui" style="left: 0; top: 0; width: 80px; height: 40px">Pause</button></div>"#,
    );
    down(&mut doc, 1, 440.0, 20.0);
    let r = up(&mut doc, 1, 440.0, 20.0);
    assert_eq!(r.outcome, crate::document::KeyOutcome::Activated(id(&doc, "ui")));
}

#[test]
fn the_mouse_works_a_control_too() {
    let mut doc = game(r#"<div class="stick" touch-control="left-stick"></div>"#);
    let pointer = Pointer::mouse(100.0, 300.0);
    let button = Button::Primary;
    doc.input(P1, Input::PointerDown { pointer, button });
    doc.input(P1, Input::PointerMove(Pointer::mouse(150.0, 300.0)));
    assert!(near(left(&doc), (1.0, 0.0)));
    doc.input(P1, Input::PointerUp { pointer, button });
    assert_eq!(left(&doc), (0.0, 0.0));
}

#[test]
fn a_stick_turned_and_scaled_by_css_still_goes_where_the_finger_does() {
    let mut doc = game(r#"<div class="stick" style="scale: 2" touch-control="left-stick" touch-dead-zone="0"></div>"#);
    down(&mut doc, 1, 100.0, 300.0);
    to(&mut doc, 1, 150.0, 300.0);
    assert!(
        near(left(&doc), (0.5, 0.0)),
        "its edge is twice as far: {:?}",
        left(&doc)
    );
}

/// What a control shows is drawn in place, as a fresh frame has it; and moving a thumb lays nothing out.
#[test]
fn the_thumb_moves_in_place_and_glides_back() {
    let mut doc = game(
        r#"<div id="s" class="field" touch-control="left-stick" touch-origin="floating" touch-dead-zone="0"><i id="t"
            style="position: absolute; left: 0; top: 0; width: 20px; height: 20px; background: red;
            translate: calc(var(--touch-origin-x) + var(--touch-x) * 50px) calc(var(--touch-origin-y) + var(--touch-y) * 50px)"></i></div>
        <div id="d" class="stick" style="left: 600px" touch-control="dpad"></div>"#,
    );
    let builds = doc.layouter.builds();
    let thumb = |doc: &Document| -> Rect { doc.drawn_rect(id(doc, "t")).unwrap() };
    let same = |doc: &mut Document, step: &str| {
        doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list, "{step}");
    };
    assert_eq!((thumb(&doc).x, thumb(&doc).y), (0.0, 0.0));
    down(&mut doc, 1, 250.0, 220.0);
    same(&mut doc, "down");
    assert_eq!((thumb(&doc).x, thumb(&doc).y), (50.0, 20.0));
    to(&mut doc, 1, 275.0, 220.0);
    same(&mut doc, "moved");
    assert_eq!((thumb(&doc).x, thumb(&doc).y), (75.0, 20.0));
    down(&mut doc, 2, 690.0, 300.0);
    same(&mut doc, "a second control");
    doc.set_time(2.0);
    up(&mut doc, 1, 275.0, 220.0);
    assert_eq!(left(&doc), (0.0, 0.0), "the game hears at once");
    doc.set_time(2.05);
    same(&mut doc, "gliding");
    let x = thumb(&doc).x;
    assert!(x > 0.0 && x < 75.0, "{x}");
    assert!(doc.is_animating());
    doc.set_time(2.2);
    same(&mut doc, "back");
    assert_eq!((thumb(&doc).x, thumb(&doc).y), (0.0, 0.0));
    assert!(!doc.is_animating());
    assert_eq!(doc.layouter.builds(), builds, "nothing was laid out again");
}

#[test]
fn what_changed_reads_as_a_gamepads_events() {
    let pad = |buttons: &[PadButton], x: f32| TouchPad {
        buttons: buttons.iter().fold(0, |b, &p| b | bit(p)),
        axes: [x, 0.0, 0.0, 0.0],
    };
    let (a, b) = (pad(&[PadButton::South], 0.0), pad(&[PadButton::Home], 0.5));
    let changes: Vec<_> = b.since(&a).collect();
    let button = |button, down| TouchPadChange::Button { button, down };
    let axis = TouchPadChange::Axis {
        axis: PadAxis::LeftX,
        value: 0.5,
    };
    assert_eq!(
        changes,
        [button(PadButton::South, false), button(PadButton::Home, true), axis]
    );
    assert_eq!(b.since(&b).count(), 0);
}

#[test]
fn a_wrong_control_says_what_it_should_be() {
    let problem = |attrs: &str| {
        let doc = Document::from_html("bad.html", &format!("<div {attrs}></div>"));
        let d = doc.diagnostics();
        assert_eq!(d.len(), 1, "{attrs}: {d:?}");
        (d[0].code, d[0].help.clone().unwrap_or_default())
    };
    for (attrs, code, help) in [
        (r#"touch-control="sout""#, "unknown-touch-control", "`south`"),
        (r#"touch-control="A""#, "unknown-touch-control", "`south`"),
        (r#"touch-control="joystick""#, "unknown-touch-control", "`left-stick`"),
        (r#"touch-control="""#, "unknown-touch-control", "`left-stick`"),
        (r#"touch-control="dpad look""#, "touch-control-conflict", "of its own"),
        (
            r#"touch-control="look" touch-axis="z""#,
            "touch-control-value",
            "`x`, `y`",
        ),
        (
            r#"touch-control="left-stick" touch-dead-zone="2""#,
            "touch-control-value",
            "0.9",
        ),
    ] {
        let (got, said) = problem(attrs);
        assert_eq!(got, code, "{attrs}");
        assert!(said.contains(help), "{attrs}: {said}");
    }
}

#[test]
fn the_look_is_a_link_away_and_checks_clean() {
    let html = r#"<html><head><link rel="stylesheet" href="ruin:touch"></head><body>
        <div id="s" touch-control="left-stick"></div><div touch-control="dpad"></div>
        <button id="a" touch-control="south">A</button><div id="l" touch-control="look" style="height: 40px"></div></body></html>"#;
    let mut doc = Document::from_html("page.html", html);
    doc.load_links_with(|href| Err(format!("asked for {href}")));
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let frame = doc.current().unwrap();
    assert!(frame.diagnostics.is_empty(), "{:?}", frame.diagnostics);
    let size = |name| doc.element_rect(id(&doc, name)).map(|r| (r.w, r.h)).unwrap();
    assert_eq!(size("s"), (132.0, 132.0));
    assert_eq!(size("a"), (64.0, 64.0));
    assert_eq!(size("l").1, 40.0, "an area is as big as the page says");
}

#[test]
fn a_player_moves_and_resizes_a_control_and_the_game_keeps_it() {
    let page = r#"<button id="jump" class="round" style="left: 600px; top: 300px" touch-control="south"></button>
        <button class="round" style="left: 500px; top: 300px" touch-control="east"></button>
        <button id="ui" style="left: 0; top: 0; width: 80px; height: 40px">Done</button>"#;
    let mut doc = game(page);
    let drawn = |doc: &Document| doc.drawn_rect(id(doc, "jump")).unwrap();
    doc.set_touch_editing(true);
    assert!(doc.has_custom_state(id(&doc, "jump"), "editing"));
    down(&mut doc, 1, 630.0, 330.0);
    to(&mut doc, 1, 530.0, 230.0);
    doc.update(viewport());
    assert_eq!(drawn(&doc), Rect::new(500.0, 200.0, 60.0, 60.0));
    assert_eq!(doc.touch_pad(P1), TouchPad::default(), "it doesn't play");
    // A second finger, beside it, resizes it.
    down(&mut doc, 2, 430.0, 230.0);
    to(&mut doc, 2, 330.0, 230.0);
    up(&mut doc, 2, 330.0, 230.0);
    up(&mut doc, 1, 530.0, 230.0);
    let places = doc.touch_places();
    assert_eq!(
        places,
        [TouchPlace {
            id: "jump".into(),
            x: -150.0,
            y: -100.0,
            scale: 2.0
        }]
    );
    // It can't be lost off the screen, and one with no id stays.
    doc.update(viewport());
    down(&mut doc, 1, 480.0, 230.0);
    to(&mut doc, 1, 9000.0, -9000.0);
    up(&mut doc, 1, 9000.0, -9000.0);
    doc.update(viewport());
    let r = drawn(&doc);
    assert_eq!((r.x + r.w / 2.0, r.y + r.h / 2.0), (800.0, 0.0));
    down(&mut doc, 1, 530.0, 330.0);
    to(&mut doc, 1, 300.0, 330.0);
    up(&mut doc, 1, 300.0, 330.0);
    assert_eq!(doc.touch_places().len(), 1);
    // The page's own button still works.
    down(&mut doc, 1, 20.0, 20.0);
    let r = up(&mut doc, 1, 20.0, 20.0);
    assert_eq!(r.outcome, crate::document::KeyOutcome::Activated(id(&doc, "ui")));
    doc.set_touch_editing(false);

    // Saved, and put back in another run, where it plays from its new place.
    let mut doc = game(page);
    doc.set_touch_places(&places);
    doc.update(viewport());
    assert_eq!(drawn(&doc), Rect::new(420.0, 170.0, 120.0, 120.0));
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(viewport()).display_list);
    down(&mut doc, 1, 425.0, 230.0);
    assert!(doc.touch_pad(P1).is_down(PadButton::South));
    up(&mut doc, 1, 425.0, 230.0);
    doc.set_touch_places(&[]);
    doc.update(viewport());
    assert_eq!(drawn(&doc), Rect::new(600.0, 300.0, 60.0, 60.0));
}

#[test]
fn the_look_marks_what_can_be_moved() {
    let mut doc = game(r#"<button id="jump" style="left: 600px; top: 300px" touch-control="south"></button>"#);
    doc.use_touch_style();
    doc.update(viewport());
    let before = doc.current().unwrap().display_list.clone();
    doc.set_touch_editing(true);
    doc.update(viewport());
    let marked = doc.current().unwrap().display_list.clone();
    assert_ne!(marked, before);
    assert_eq!(marked, doc.frame(viewport()).display_list);
    doc.set_touch_editing(false);
    doc.update(viewport());
    assert_eq!(doc.current().unwrap().display_list, before);
}

const RUN: &str = r#"<div id="s" class="field" touch-control="left-stick" touch-origin="floating" touch-lock></div>"#;

#[test]
fn a_curve_makes_a_stick_finer_near_its_middle() {
    let mut doc =
        game(r#"<div id="s" class="stick" touch-control="left-stick" touch-dead-zone="0" touch-curve="2"></div>"#);
    down(&mut doc, 1, 100.0, 300.0);
    to(&mut doc, 1, 125.0, 300.0);
    assert!(near(left(&doc), (0.25, 0.0)), "{:?}", left(&doc));
    to(&mut doc, 1, 150.0, 300.0);
    assert!(near(left(&doc), (1.0, 0.0)), "it still goes all the way");
}

#[test]
fn a_run_locks_past_the_top_and_a_thumb_takes_it_back() {
    let mut doc = game(RUN);
    let s = id(&doc, "s");
    down(&mut doc, 1, 200.0, 300.0);
    to(&mut doc, 1, 205.0, 240.0);
    assert!(doc.has_custom_state(s, "full") && !doc.has_custom_state(s, "lock"));
    to(&mut doc, 1, 210.0, 210.0);
    assert!(doc.has_custom_state(s, "lock"));
    up(&mut doc, 1, 210.0, 210.0);
    assert_eq!(left(&doc), (0.0, -1.0), "straight on, though the thumb is gone");
    assert!(doc.has_custom_state(s, "locked") && !doc.has_custom_state(s, "lock"));
    assert!(active(&doc, "s"));
    doc.set_time(1.0);
    doc.update(viewport());
    assert_eq!(left(&doc), (0.0, -1.0));
    // Another finger is no news to it, and one on the stick is.
    down(&mut doc, 2, 600.0, 100.0);
    assert_eq!(left(&doc), (0.0, -1.0));
    down(&mut doc, 1, 200.0, 300.0);
    assert_eq!(left(&doc), (0.0, 0.0));
    assert!(!doc.has_custom_state(s, "locked"));
    up(&mut doc, 1, 200.0, 300.0);
    assert!(!active(&doc, "s"));

    // Sideways, or not far enough, it lets go as ever.
    for (x, y) in [(300.0, 300.0), (200.0, 230.0)] {
        down(&mut doc, 1, 200.0, 300.0);
        to(&mut doc, 1, x, y);
        up(&mut doc, 1, x, y);
        assert_eq!(left(&doc), (0.0, 0.0), "{x} {y}");
    }
}

#[test]
fn a_locked_run_ends_when_its_stick_is_hidden_or_the_window_loses_its_input() {
    let mut doc = game(RUN);
    let lock = |doc: &mut Document| {
        down(doc, 1, 200.0, 300.0);
        to(doc, 1, 200.0, 200.0);
        up(doc, 1, 200.0, 200.0);
        assert_eq!(left(doc), (0.0, -1.0));
    };
    lock(&mut doc);
    let s = id(&doc, "s");
    doc.set_attr(s, "style", Some("visibility: hidden"));
    doc.update(viewport());
    assert_eq!(left(&doc), (0.0, 0.0));
    doc.set_attr(s, "style", Some("visibility: visible"));
    doc.update(viewport());
    lock(&mut doc);
    doc.input(P1, Input::Blur);
    assert_eq!(left(&doc), (0.0, 0.0));
}

fn away(doc: &Document) -> bool {
    let root = doc.tree().children(doc.tree().root()).next().unwrap();
    assert_eq!(doc.touch_away(), doc.has_custom_state(root, "touch-away"));
    doc.touch_away()
}

fn pad(doc: &mut Document, by: User, button: PadButton) {
    for down in [true, false] {
        doc.input(by, Input::Pad { button, down });
    }
}

#[test]
fn the_controls_are_put_away_for_a_gamepad_or_keys_and_a_finger_brings_them_back() {
    let mut doc = game(r#"<div id="s" class="stick" touch-control="left-stick"></div><input id="ui">"#);
    let key = |doc: &mut Document, key: &str| {
        doc.input(P1, Input::Key(crate::document::KeyEvent::down(key, "")));
    };
    assert!(!away(&doc), "nobody did anything yet");
    pad(&mut doc, P1, PadButton::South);
    assert!(away(&doc));
    // Unseen, it still works.
    down(&mut doc, 1, 100.0, 300.0);
    to(&mut doc, 1, 150.0, 300.0);
    assert!(!away(&doc));
    assert!(near(left(&doc), (1.0, 0.0)));
    pad(&mut doc, P1, PadButton::East);
    assert!(!away(&doc), "a thumb is on them");
    up(&mut doc, 1, 150.0, 300.0);

    for k in ["AudioVolumeUp", "BrowserBack"] {
        key(&mut doc, k);
        assert!(!away(&doc), "{k} is the phone's own");
    }
    doc.input(P1, Input::PointerMove(Pointer::mouse(10.0, 10.0)));
    doc.input(P1, Input::PointerMove(Pointer::mouse(90.0, 10.0)));
    assert!(!away(&doc), "a mouse works them");
    let ui = id(&doc, "ui");
    doc.focus(P1, Some(ui), FocusFrom::Pointer);
    key(&mut doc, "a");
    assert!(!away(&doc), "typed on the phone's keyboard");
    doc.focus(P1, None, FocusFrom::Pointer);
    key(&mut doc, "w");
    assert!(away(&doc));

    // Two on a tablet: one of them plays by touch.
    down(&mut doc, 1, 700.0, 10.0);
    up(&mut doc, 1, 700.0, 10.0);
    pad(&mut doc, User::new(2).unwrap(), PadButton::South);
    assert!(!away(&doc));
}

#[test]
fn a_gamepad_with_the_touch_controls_in_it_puts_nothing_away() {
    let mut doc = game(&format!(
        r#"{RUN}<div id="b" class="round" style="left: 600px" touch-control="south" touch-toggle></div>"#
    ));
    down(&mut doc, 1, 200.0, 300.0);
    to(&mut doc, 1, 200.0, 200.0);
    up(&mut doc, 1, 200.0, 200.0);
    down(&mut doc, 1, 630.0, 30.0);
    up(&mut doc, 1, 630.0, 30.0);
    let (axis, value) = (PadAxis::LeftY, -1.0);
    doc.input(P1, Input::Axis { axis, value });
    let (button, down) = (PadButton::South, true);
    doc.input(P1, Input::Pad { button, down });
    assert!(!away(&doc));
    assert_eq!(doc.playing_with(P1), None, "nor shows a gamepad's buttons");
    // A real one does, and what nobody sees lets go.
    pad(&mut doc, P1, PadButton::East);
    assert!(away(&doc));
    assert_eq!(doc.touch_pad(P1), TouchPad::default());
}

#[test]
fn controls_that_come_while_a_gamepad_is_played_are_put_away() {
    let mut doc = game("");
    pad(&mut doc, P1, PadButton::South);
    let body = doc.body().unwrap();
    let html = r#"<div id="s" class="stick" touch-control="left-stick"></div>"#;
    doc.insert_html(body, None, html).unwrap();
    doc.use_touch_style();
    doc.set_time(1.0);
    doc.update(viewport());
    assert!(away(&doc));
    let opacity = |doc: &Document| {
        let (frame, _) = doc.current.as_ref().unwrap();
        frame.styles.get(id(doc, "s")).unwrap().opacity
    };
    assert_eq!(opacity(&doc), 0.0);
    down(&mut doc, 1, 100.0, 300.0);
    doc.update(viewport());
    assert_eq!(opacity(&doc), 1.0, "at once");
}

#[test]
fn each_press_is_one_tick_of_the_motor() {
    let mut doc = game(&format!(
        r#"{RUN}<div id="b" class="round" style="left: 600px" touch-control="south east"></div>
        <div id="own" class="round" style="left: 700px" touch-control="button"></div>
        <div id="d" class="stick" style="left: 600px" touch-control="dpad"></div>"#
    ));
    let ticks = |doc: &mut Document, x: f32, y: f32, way: &[(f32, f32)]| {
        let mut n = Vec::new();
        down(doc, 1, x, y);
        n.push(doc.take_touch_tick());
        for &(x, y) in way {
            to(doc, 1, x, y);
            n.push(doc.take_touch_tick());
        }
        up(doc, 1, x, y);
        assert!(!doc.take_touch_tick(), "letting go is none");
        n
    };
    assert_eq!(ticks(&mut doc, 630.0, 30.0, &[(640.0, 30.0)]), [true, false]);
    assert_eq!(ticks(&mut doc, 730.0, 30.0, &[]), [true]);
    // Right, still right, and down with it.
    let way = [(690.0, 300.0), (695.0, 300.0), (685.0, 335.0)];
    assert_eq!(ticks(&mut doc, 650.0, 300.0, &way), [false, true, false, true]);
    let way = [(200.0, 250.0), (200.0, 200.0), (200.0, 190.0)];
    assert_eq!(ticks(&mut doc, 200.0, 300.0, &way), [false, false, true, false]);
}

#[test]
fn a_page_without_an_html_element_puts_its_controls_away_too() {
    let mut doc = Document::from_html("hud.html", r#"<p>0</p><div id="s" touch-control="left-stick"></div>"#);
    doc.use_touch_style();
    doc.update(viewport());
    pad(&mut doc, P1, PadButton::South);
    doc.set_time(1.0);
    doc.update(viewport());
    doc.set_time(2.0);
    doc.update(viewport());
    let (frame, _) = doc.current.as_ref().unwrap();
    assert_eq!(frame.styles.get(id(&doc, "s")).unwrap().opacity, 0.0);
}

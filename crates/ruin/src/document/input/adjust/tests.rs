use crate::dom::ElementState;

use crate::document::focus::{KeyOutcome, User};
use crate::document::input::{Button, Input, Pointer};
use crate::document::{Document, EventKind, NodeId, ScreenDensity, Viewport};
use crate::layout::Rect;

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

const STYLE: &str = "body { margin: 0 } \
    button, .t { position: absolute; padding: 0; border: 0; margin: 0; box-sizing: border-box; \
    width: 8px; height: 8px; background: #888 } \
    button:active { background: #f00 }";

/// A page of `body`, laid out.
fn page(body: &str) -> Document {
    let html = format!("<html><head><style>{STYLE}</style></head><body>{body}</body></html>");
    let mut doc = Document::from_html("adjust.html", &html);
    doc.update(viewport());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn active(doc: &Document, node: NodeId) -> bool {
    doc.tree.node(node).state.contains(ElementState::ACTIVE)
}

fn down(p: Pointer) -> Input<'static> {
    Input::PointerDown {
        pointer: p,
        button: Button::Primary,
    }
}

fn up(p: Pointer) -> Input<'static> {
    Input::PointerUp {
        pointer: p,
        button: Button::Primary,
    }
}

/// A tap of `p`, stepped: what its lifting did.
fn tap(doc: &mut Document, p: Pointer) -> KeyOutcome {
    step(doc, |d| d.input(U, down(p)));
    step(doc, |d| d.input(U, up(p))).outcome
}

/// Two small buttons in a row, 12 pixels apart: `a` from 100 to 108 across, `b` from 120 to 128, both from 100
/// to 108 down.
const PAIR: &str = "<button id=a style='left: 100px; top: 100px'></button>\
    <button id=b style='left: 120px; top: 100px'></button>";

/// A touch just beside a small button, on nothing, taps it: pressed (`:active`), focused and clicked.
#[test]
fn a_tap_beside_a_small_button_takes_it() {
    let mut doc = page(PAIR);
    let a = id(&doc, "a");
    let p = Pointer::touch(1, 104.0, 112.0);
    let r = step(&mut doc, |d| d.input(U, down(p)));
    assert!(r.taken);
    assert!(active(&doc, a));
    assert_eq!(doc.hovered(U), Some(a));
    // The point reported stays where the host put it.
    assert_eq!(doc.pointer(U).map(|p| (p.x, p.y)), Some((104.0, 112.0)));
    assert_eq!(step(&mut doc, |d| d.input(U, up(p))).outcome, KeyOutcome::Activated(a));
    assert_eq!(doc.focused(U), Some(a));
    assert!(!active(&doc, a));
    // A contact the host says is small reaches only so far: 3 pixels around isn't 4.
    let small = Pointer::touch(2, 104.0, 112.0).with_size(6.0, 6.0);
    assert_eq!(tap(&mut doc, small), KeyOutcome::Ignored);
    // One wide enough does.
    let wide = Pointer::touch(3, 104.0, 112.0).with_size(10.0, 10.0);
    assert_eq!(tap(&mut doc, wide), KeyOutcome::Activated(a));
}

/// Of two small buttons in reach, the nearer takes the tap.
#[test]
fn the_nearer_of_two_takes_it() {
    let mut doc = page(PAIR);
    let (a, b) = (id(&doc, "a"), id(&doc, "b"));
    assert_eq!(tap(&mut doc, Pointer::touch(1, 116.0, 104.0)), KeyOutcome::Activated(b));
    assert_eq!(tap(&mut doc, Pointer::touch(2, 111.0, 104.0)), KeyOutcome::Activated(a));
    // Halfway, the first in the document.
    assert_eq!(tap(&mut doc, Pointer::touch(3, 114.0, 104.0)), KeyOutcome::Activated(a));
}

/// A touch that lands on something that takes taps keeps it, however near another's edge it is.
#[test]
fn an_exact_hit_is_never_stolen() {
    let mut doc = page(
        "<button id=big style='left: 200px; top: 100px; width: 40px; height: 40px'></button>\
         <button id=edge style='left: 241px; top: 100px'></button>\
         <div id=card tabindex=0 style='position: absolute; left: 0; top: 200px; width: 90px; height: 40px'></div>\
         <button id=near style='left: 92px; top: 200px'></button>",
    );
    let (big, card) = (id(&doc, "big"), id(&doc, "card"));
    assert_eq!(
        tap(&mut doc, Pointer::touch(1, 239.5, 104.0)),
        KeyOutcome::Activated(big)
    );
    // Something focusable that isn't a button keeps the tap too.
    let r = tap(&mut doc, Pointer::touch(2, 89.0, 204.0));
    assert_eq!(r, KeyOutcome::Focused(card));
    assert_eq!(doc.focused(U), Some(card));
}

/// What can't be hit there isn't taken: a button something covers, one its scroll container clips, one with
/// `pointer-events: none`, a hidden one, a disabled one.
#[test]
fn what_cannot_be_hit_is_passed_over() {
    let mut doc = page(
        "<button id=covered style='left: 100px; top: 20px'></button>\
         <div style='position: absolute; left: 96px; top: 16px; width: 16px; height: 16px'></div>\
         <div style='position: absolute; left: 0; top: 60px; width: 100px; height: 40px; overflow: hidden'>\
           <button id=clipped style='left: 102px; top: 0'></button></div>\
         <button id=none style='left: 100px; top: 140px; pointer-events: none'></button>\
         <button id=hidden style='left: 100px; top: 180px; visibility: hidden'></button>\
         <button id=off disabled style='left: 100px; top: 220px'></button>\
         <button id=shown style='left: 100px; top: 260px'></button>",
    );
    for (name, y) in [
        ("covered", 24.0),
        ("clipped", 64.0),
        ("none", 144.0),
        ("hidden", 184.0),
        ("off", 224.0),
    ] {
        let n = id(&doc, name);
        let p = Pointer::touch(1, 116.0, y);
        step(&mut doc, |d| d.input(U, down(p)));
        assert!(!active(&doc, n), "{name}");
        assert_eq!(
            step(&mut doc, |d| d.input(U, up(p))).outcome,
            KeyOutcome::Ignored,
            "{name}"
        );
    }
    // As a button that can be is.
    let shown = id(&doc, "shown");
    assert_eq!(
        tap(&mut doc, Pointer::touch(2, 116.0, 264.0)),
        KeyOutcome::Activated(shown)
    );
}

/// A button its scroll container clips is taken only where it shows, scrolled where it's scrolled to.
#[test]
fn a_scrolled_button_is_taken_where_it_shows() {
    let mut doc = page(
        "<div id=list style='position: absolute; left: 0; top: 0; width: 100px; height: 60px; overflow-y: scroll'>\
           <div style='height: 64px'></div>\
           <button id=row style='position: static; display: block'></button>\
           <div style='height: 100px'></div></div>",
    );
    let (list, row) = (id(&doc, "list"), id(&doc, "row"));
    // In reach at 64 down, but below the list's bottom at 60: nothing to take.
    assert_eq!(tap(&mut doc, Pointer::touch(1, 12.0, 54.0)), KeyOutcome::Ignored);
    step(&mut doc, |d| d.scroll_to(list, (0.0, 10.0)));
    // Now at 54 to 62 down.
    assert_eq!(tap(&mut doc, Pointer::touch(2, 12.0, 54.0)), KeyOutcome::Activated(row));
}

/// A mouse and a pen are never adjusted.
#[test]
fn mouse_and_pen_are_not_adjusted() {
    let mut doc = page(PAIR);
    let a = id(&doc, "a");
    for p in [Pointer::mouse(104.0, 112.0), Pointer::pen(104.0, 112.0, 0.5)] {
        step(&mut doc, |d| d.input(U, Input::PointerMove(p)));
        step(&mut doc, |d| d.input(U, down(p)));
        assert!(!active(&doc, a), "{:?}", p.kind);
        assert_eq!(step(&mut doc, |d| d.input(U, up(p))).outcome, KeyOutcome::Ignored);
    }
}

/// A host turns adjustment off, and touches hit only where they land again.
#[test]
fn adjustment_can_be_turned_off() {
    let mut doc = page(PAIR);
    let a = id(&doc, "a");
    assert!(doc.touch_adjustment());
    doc.set_touch_adjustment(false);
    assert!(!doc.touch_adjustment());
    assert_eq!(tap(&mut doc, Pointer::touch(1, 104.0, 112.0)), KeyOutcome::Ignored);
    assert_eq!(doc.focused(U), None);
    // A reloaded page keeps the host's choice.
    let html = format!("<html><head><style>{STYLE}</style></head><body>{PAIR}</body></html>");
    let mut next = Document::from_html("adjust.html", &html);
    next.keep_state_from(&doc);
    assert!(!next.touch_adjustment());
    doc.set_touch_adjustment(true);
    assert_eq!(tap(&mut doc, Pointer::touch(2, 104.0, 112.0)), KeyOutcome::Activated(a));
}

/// A touch with no size from the host reaches about 4 mm on a screen whose density is known, and 12 CSS pixels
/// on one whose isn't; a size from the host reaches no more than twice that.
#[test]
fn a_touch_with_no_size_reaches_a_default() {
    let mut doc = page(PAIR);
    let a = id(&doc, "a");
    // From the bottom edge at 108: 11 pixels is in reach, 14 isn't.
    assert_eq!(tap(&mut doc, Pointer::touch(1, 104.0, 119.0)), KeyOutcome::Activated(a));
    assert_eq!(tap(&mut doc, Pointer::touch(2, 104.0, 122.0)), KeyOutcome::Ignored);
    // A palm-sized contact reaches 24 pixels, not 50.
    let palm = |id, y| Pointer::touch(id, 104.0, y).with_size(100.0, 100.0);
    assert_eq!(tap(&mut doc, palm(3, 130.0)), KeyOutcome::Activated(a));
    assert_eq!(tap(&mut doc, palm(4, 134.0)), KeyOutcome::Ignored);
    // 192 CSS pixels an inch: 4 mm is 30 pixels.
    doc.set_screen_density(ScreenDensity::measured(192.0, 1.0).unwrap());
    assert_eq!(tap(&mut doc, Pointer::touch(5, 104.0, 122.0)), KeyOutcome::Activated(a));
    assert_eq!(tap(&mut doc, Pointer::touch(6, 104.0, 137.0)), KeyOutcome::Activated(a));
    assert_eq!(tap(&mut doc, Pointer::touch(7, 104.0, 140.0)), KeyOutcome::Ignored);
}

/// A slider pressed by a touch beside it follows the touch along it, as one pressed on it does.
#[test]
fn a_drag_follows_what_was_pressed() {
    let mut doc = page(
        "<input type=range id=r min=0 max=100 value=0 \
         style='position: absolute; left: 100px; top: 100px; width: 100px; height: 6px; margin: 0'>",
    );
    let r = id(&doc, "r");
    doc.set_event_log(true);
    step(&mut doc, |d| d.input(U, down(Pointer::touch(1, 110.0, 112.0))));
    assert!(active(&doc, r));
    let moved = step(&mut doc, |d| {
        d.input(U, Input::PointerMove(Pointer::touch(1, 150.0, 113.0)))
    });
    assert_eq!(moved.outcome, KeyOutcome::Edited(r));
    let value: f64 = doc.value(r).unwrap().parse().unwrap();
    assert!(value > 30.0 && value < 70.0, "{value}");
    step(&mut doc, |d| d.input(U, up(Pointer::touch(1, 150.0, 113.0))));
}

/// The event log, and so the event trace, says a press was adjusted, from where, onto what; the press itself has
/// the point it was moved to.
#[test]
fn an_adjusted_press_is_logged() {
    let mut doc = page(PAIR);
    let a = id(&doc, "a");
    doc.set_event_log(true);
    doc.input(U, down(Pointer::touch(1, 104.0, 112.0)));
    let events: Vec<(NodeId, EventKind)> = doc.events().iter().map(|e| (e.node, e.kind.clone())).collect();
    assert_eq!(events[0], (a, EventKind::TouchAdjusted { x: 104.0, y: 112.0 }));
    let (n, EventKind::Press { x, y }) = events[1].clone() else {
        panic!("{events:?}");
    };
    assert_eq!(n, a);
    assert!(x == 104.0 && y > 107.0 && y < 108.0, "{x}, {y}");
    // A press that isn't adjusted logs only itself.
    doc.input(U, up(Pointer::touch(1, 104.0, 112.0)));
    doc.update(viewport());
    doc.input(U, down(Pointer::touch(2, 104.0, 104.0)));
    assert_eq!(
        doc.events().iter().map(|e| e.kind.clone()).collect::<Vec<_>>(),
        vec![EventKind::Press { x: 104.0, y: 104.0 }]
    );
}

/// Scrolling and `touch-action` go by where the touch really is: a touch adjusted onto a button in a list still
/// scrolls the list when it drags, and one adjusted from a `touch-action: none` pad still drags for the page.
#[test]
fn scrolling_and_touch_action_go_by_the_touch() {
    let mut doc = page(
        "<div id=list style='position: absolute; left: 0; top: 0; width: 100px; height: 60px; overflow-y: scroll'>\
           <button id=row style='left: 4px; top: 4px'></button><div style='height: 200px'></div></div>\
         <div id=pad style='position: absolute; left: 0; top: 100px; width: 100px; height: 60px; \
           touch-action: none'></div>\
         <button id=out style='left: 102px; top: 104px'></button>",
    );
    let (list, row, out) = (id(&doc, "list"), id(&doc, "row"), id(&doc, "out"));
    doc.set_event_log(true);
    step(&mut doc, |d| d.input(U, down(Pointer::touch(1, 16.0, 20.0))));
    assert!(active(&doc, row), "adjusted onto the row");
    step(&mut doc, |d| {
        d.input(U, Input::PointerMove(Pointer::touch(1, 16.0, 0.0)))
    });
    assert_eq!(doc.scroll_offset(list), (0.0, 20.0));
    assert!(!active(&doc, row), "a scroll, not a tap");
    assert_eq!(
        step(&mut doc, |d| d.input(U, up(Pointer::touch(1, 16.0, 0.0)))).outcome,
        KeyOutcome::Ignored
    );
    // From the pad: pressed onto the button outside it, a drag is the page's, with the drag on the button.
    step(&mut doc, |d| d.input(U, down(Pointer::touch(2, 96.0, 108.0))));
    assert!(active(&doc, out));
    let r = doc.input(U, Input::PointerMove(Pointer::touch(2, 96.0, 140.0)));
    assert!(r.taken);
    assert_eq!(r.unscrolled, (0.0, 0.0));
    let drags: Vec<NodeId> = doc
        .events()
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Drag { .. }))
        .map(|e| e.node)
        .collect();
    assert_eq!(drags, vec![out]);
}

/// A host with a cursor of its own asks what a press would act on: the control around what's hovered, or nothing.
#[test]
fn the_hovered_control_is_what_a_press_acts_on() {
    let mut doc = page(
        "<button id=a style='left: 10px; top: 10px; width: 80px; height: 40px'><b id=in>Go</b></button>\
         <button id=off disabled style='left: 110px; top: 10px; width: 80px; height: 40px'></button>",
    );
    let at = |doc: &mut Document, x, y| {
        step(doc, |d| d.input(U, Input::PointerMove(Pointer::mouse(x, y))));
        doc.hovered_control(U)
    };
    assert_eq!(at(&mut doc, 50.0, 30.0), Some(id(&doc, "a")));
    assert_eq!(at(&mut doc, 150.0, 30.0), None);
    assert_eq!(at(&mut doc, 50.0, 150.0), None);
}

/// What a page's controls look like to a system that lights up the one looked at.
#[test]
fn tap_areas_are_the_controls_that_show() {
    let doc = page(
        "<button id=a style='left: 10px; top: 10px; width: 80px; height: 40px; border-radius: 12px'>Play</button>\
         <button id=off disabled style='left: 10px; top: 60px'></button>\
         <label id=wifi class=t style='left: 100px; top: 10px; width: 100px; height: 40px'>\
         <input id=box type=checkbox>Wi-Fi</label>\
         <button id=under style='left: 10px; top: 100px'></button>\
         <div class=t style='left: 0; top: 90px; width: 50px; height: 50px'></div>\
         <div style='position: absolute; left: 200px; top: 100px; width: 100px; height: 50px; overflow: hidden'>\
         <button id=cut style='left: 10px; top: 30px; width: 40px; height: 40px'></button>\
         <button id=gone style='left: 10px; top: 80px; width: 40px; height: 40px'></button></div>\
         <button id=below style='left: 10px; top: 290px; width: 40px; height: 40px'></button>\
         <button id=oval style='left: 300px; top: 10px; width: 80px; height: 40px; border-radius: 50%'></button>",
    );
    let areas = doc.tap_areas(U, Rect::new(0.0, 0.0, 400.0, 300.0));
    // A button is a little round without being told.
    let expected = [
        ("a", Rect::new(10.0, 10.0, 80.0, 40.0), [12.0, 12.0]),
        ("wifi", Rect::new(100.0, 10.0, 100.0, 40.0), [0.0, 0.0]),
        ("cut", Rect::new(210.0, 130.0, 40.0, 20.0), [3.0, 3.0]),
        ("below", Rect::new(10.0, 290.0, 40.0, 10.0), [3.0, 3.0]),
        ("oval", Rect::new(300.0, 10.0, 80.0, 40.0), [40.0, 20.0]),
    ];
    let found: Vec<_> = areas.iter().map(|a| (a.node, a.rect, a.radii)).collect();
    let expected: Vec<_> = expected.iter().map(|&(n, r, c)| (id(&doc, n), r, [c; 4])).collect();
    assert_eq!(found, expected);
}

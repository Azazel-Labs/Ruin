//! `overscroll-behavior`: a scroll container at its edge passes a scroll on to what's around it (`auto`), or keeps
//! it (`contain`, `none`), along each axis, for every way of scrolling.

use super::*;
use crate::style::computed::OverscrollBehavior;

fn fixed() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

/// A list inside a scroll container, with `inner` on the list and `outer` on the container around it. The list
/// scrolls 60 pixels down, the container 300; neither scrolls sideways.
fn page(inner: &str, outer: &str) -> Document {
    let html = format!(
        r#"<html><head><style>
        body {{ margin: 0 }}
        #outer {{ height: 200px; overflow-y: auto; {outer} }}
        #list {{ height: 60px; overflow-y: auto; {inner} }}
        #list p {{ margin: 0; height: 30px }}
        #rest {{ height: 440px }}
    </style></head><body><div id="outer"><div id="list"><p>1</p><p>2</p><p>3</p><p>4</p></div>
        <div id="rest"></div></div></body></html>"#
    );
    let mut doc = Document::from_html("overscroll.html", &html);
    doc.update(fixed());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn wheel(doc: &mut Document, dx: f32, dy: f32) -> Response {
    let r = doc.input(User::FIRST, Input::Wheel { dx, dy });
    doc.update(fixed());
    r
}

fn touch(kind: &str, id: u64, x: f32, y: f32, time: f64) -> Input<'static> {
    let pointer = Pointer::touch(id, x, y).at_time(time);
    match kind {
        "down" => Input::PointerDown {
            pointer,
            button: Button::Primary,
        },
        "up" => Input::PointerUp {
            pointer,
            button: Button::Primary,
        },
        _ => Input::PointerMove(pointer),
    }
}

#[test]
fn the_properties_parse_into_both_axes() {
    let cases = [
        ("", [OverscrollBehavior::Auto; 2]),
        (
            "overscroll-behavior: contain",
            [OverscrollBehavior::Contain, OverscrollBehavior::Contain],
        ),
        (
            "overscroll-behavior: none auto",
            [OverscrollBehavior::None, OverscrollBehavior::Auto],
        ),
        (
            "overscroll-behavior-y: none",
            [OverscrollBehavior::Auto, OverscrollBehavior::None],
        ),
        (
            "overscroll-behavior-x: contain",
            [OverscrollBehavior::Contain, OverscrollBehavior::Auto],
        ),
        // Lines run sideways in Ruin, so inline is x and block is y, right to left too.
        (
            "overscroll-behavior-inline: none; direction: rtl",
            [OverscrollBehavior::None, OverscrollBehavior::Auto],
        ),
        (
            "overscroll-behavior-block: contain",
            [OverscrollBehavior::Auto, OverscrollBehavior::Contain],
        ),
        // Not inherited, but taken from the parent when asked.
        ("overscroll-behavior: inherit", [OverscrollBehavior::None; 2]),
        (
            "overscroll-behavior: contain; overscroll-behavior-x: initial",
            [OverscrollBehavior::Auto, OverscrollBehavior::Contain],
        ),
    ];
    for (css, want) in cases {
        let doc = page(css, "overscroll-behavior: none");
        let list = id(&doc, "list");
        assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
        let styles = &doc.current().unwrap().styles;
        assert_eq!(styles.get(list).unwrap().overscroll, want, "{css}");
    }
    let doc = page("overscroll-behavior: contain none auto", "");
    assert!(!doc.diagnostics().is_empty(), "three values are too many");
}

/// The wheel: a list at its end passes the rest on (to the container around it, or the host), unless it keeps
/// it.
#[test]
fn a_list_that_keeps_its_scrolls_moves_nothing_behind_it() {
    // By default, the list at its end chains to the container around it.
    let mut doc = page("", "");
    let (list, outer) = (id(&doc, "list"), id(&doc, "outer"));
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(20.0, 30.0)));
    assert_eq!(wheel(&mut doc, 0.0, 100.0).unscrolled, (0.0, 40.0));
    assert_eq!(doc.scroll_offset(list), (0.0, 60.0));
    wheel(&mut doc, 0.0, 50.0);
    assert_eq!(doc.scroll_offset(outer), (0.0, 50.0));

    for keeps in [
        "overscroll-behavior: contain",
        "overscroll-behavior: none",
        "overscroll-behavior-y: contain",
    ] {
        let mut doc = page(keeps, "");
        let (list, outer) = (id(&doc, "list"), id(&doc, "outer"));
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(20.0, 30.0)));
        // What the list can't take of a scroll goes nowhere.
        let r = wheel(&mut doc, 0.0, 100.0);
        assert_eq!((r.taken, r.unscrolled), (true, (0.0, 0.0)), "{keeps}");
        assert_eq!(doc.scroll_offset(list), (0.0, 60.0));
        // Nor does a scroll at its end: the container around it stays put.
        let r = wheel(&mut doc, 0.0, 50.0);
        assert_eq!((r.taken, r.unscrolled), (true, (0.0, 0.0)), "{keeps}");
        assert_eq!(doc.scroll_offset(outer), (0.0, 0.0), "{keeps}");
        assert_eq!(doc.scroller_at(20.0, 30.0, (0.0, 50.0)), None);
        // It still scrolls back.
        wheel(&mut doc, 0.0, -20.0);
        assert_eq!(doc.scroll_offset(list), (0.0, 40.0));
    }

    // Along an axis it doesn't keep, a scroll still goes on: the list keeps only up and down here.
    let mut doc = page("overscroll-behavior-y: none", "");
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(20.0, 30.0)));
    assert_eq!(wheel(&mut doc, 10.0, 0.0).unscrolled, (10.0, 0.0));
    let r = wheel(&mut doc, 10.0, 100.0);
    assert_eq!(r.unscrolled, (10.0, 0.0));
    assert_eq!(doc.scroll_offset(id(&doc, "list")), (0.0, 60.0));
}

/// A container that keeps its scrolls keeps them from the host too, whatever inside it scrolled first.
#[test]
fn an_outer_container_keeps_what_the_list_inside_it_passes_on() {
    let mut doc = page("", "overscroll-behavior: contain");
    let (list, outer) = (id(&doc, "list"), id(&doc, "outer"));
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(20.0, 30.0)));
    // The list scrolls to its end, and what's left goes no further than the container.
    assert_eq!(wheel(&mut doc, 0.0, 100.0).unscrolled, (0.0, 0.0));
    assert_eq!(doc.scroll_offset(list), (0.0, 60.0));
    // The container scrolls to its end, then the host gets nothing.
    let r = wheel(&mut doc, 0.0, 1000.0);
    assert_eq!(r.unscrolled, (0.0, 0.0));
    assert_eq!(doc.scroll_offset(outer), (0.0, 300.0));
    assert_eq!(wheel(&mut doc, 0.0, 10.0).unscrolled, (0.0, 0.0));
    // Sideways, where neither can move, it's kept too.
    assert_eq!(wheel(&mut doc, 10.0, 0.0).unscrolled, (0.0, 0.0));
}

/// A touch's drag and its fling: past the end of a list that keeps its scrolls, neither reaches the host.
#[test]
fn touch_drags_and_flings_stop_at_a_list_that_keeps_them() {
    let u = User::FIRST;
    for (keeps, chains) in [("", true), ("overscroll-behavior: contain", false)] {
        let mut doc = page(keeps, "");
        let (list, outer) = (id(&doc, "list"), id(&doc, "outer"));
        doc.scroll_to(list, (0.0, 60.0));
        doc.update(fixed());
        // Dragged up from the list at its end: the container around it scrolls, or nothing does.
        doc.input(u, touch("down", 1, 20.0, 50.0, 0.0));
        let r = doc.input(u, touch("move", 1, 20.0, 10.0, 0.1));
        assert_eq!((r.taken, r.unscrolled), (true, (0.0, 0.0)), "{keeps}");
        assert_eq!(doc.scroll_offset(outer).1 > 0.0, chains, "{keeps}");
        doc.input(u, touch("up", 1, 20.0, 10.0, 0.2));
        doc.set_time(1.0);
        assert_eq!(doc.take_unscrolled(), (0.0, 0.0), "{keeps}");
        if !chains {
            assert_eq!(doc.scroll_offset(outer), (0.0, 0.0));
        }
    }

    // With nothing in the way, a touch past the list's end chains to the host, and so does its fling; with
    // the list keeping it, neither does.
    for (keeps, reaches) in [("", true), ("overscroll-behavior: none", false)] {
        // Nothing around the list scrolls here: the host scrolls the page.
        let mut doc = page(keeps, "overflow-y: visible; height: auto");
        let list = id(&doc, "list");
        doc.scroll_to(list, (0.0, 60.0));
        doc.update(fixed());
        doc.input(u, touch("down", 1, 20.0, 58.0, 0.0));
        let r = doc.input(u, touch("move", 1, 20.0, 38.0, 0.01));
        assert_eq!(r.unscrolled != (0.0, 0.0), reaches, "{keeps}: {r:?}");
        doc.input(u, touch("move", 1, 20.0, 18.0, 0.02));
        doc.input(u, touch("up", 1, 20.0, 18.0, 0.03));
        doc.set_time(0.05);
        let flung = doc.take_unscrolled();
        assert_eq!(flung != (0.0, 0.0), reaches, "{keeps}: {flung:?}");
    }
}

/// Scroll keys walk out from the focus to the first container that moves, but not past one that keeps its
/// scrolls.
#[test]
fn keys_stop_at_a_list_that_keeps_its_scrolls() {
    let u = User::FIRST;
    for (keeps, outcome) in [("", "outer"), ("overscroll-behavior: contain", "kept")] {
        let mut doc = page(keeps, "");
        let (list, outer) = (id(&doc, "list"), id(&doc, "outer"));
        doc.scroll_to(list, (0.0, 60.0));
        doc.update(fixed());
        doc.input(u, Input::PointerMove(Pointer::mouse(20.0, 30.0)));
        let r = doc.input(
            u,
            Input::Nav {
                key: Key::PageDown,
                down: true,
                shift: false,
            },
        );
        match outcome {
            "outer" => {
                assert_eq!(r.outcome, KeyOutcome::Scrolled(outer));
                assert!(doc.scroll_offset(outer).1 > 0.0);
            }
            _ => {
                assert_eq!(
                    r.outcome,
                    KeyOutcome::Pressed,
                    "taken, so the host doesn't scroll the page"
                );
                assert_eq!(doc.scroll_offset(outer), (0.0, 0.0));
            }
        }
    }
}

/// The right stick scrolls what's focused or hovered, and stops at a list that keeps its scrolls.
#[test]
fn the_right_stick_stops_at_a_list_that_keeps_its_scrolls() {
    let u = User::FIRST;
    for (keeps, moves) in [("", true), ("overscroll-behavior: contain", false)] {
        let mut doc = page(keeps, "");
        let (list, outer) = (id(&doc, "list"), id(&doc, "outer"));
        doc.scroll_to(list, (0.0, 60.0));
        doc.update(fixed());
        doc.input(u, Input::PointerMove(Pointer::mouse(20.0, 30.0)));
        doc.set_time(0.0);
        doc.input(
            u,
            Input::Axis {
                axis: PadAxis::RightY,
                value: 1.0,
            },
        );
        doc.set_time(0.5);
        doc.update(fixed());
        assert_eq!(doc.scroll_offset(outer).1 > 0.0, moves, "{keeps}");
        if !moves {
            assert_eq!(doc.take_unscrolled(), (0.0, 0.0), "the host gets none of it");
        }
    }
}

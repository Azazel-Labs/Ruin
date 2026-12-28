//! CSS Scroll Snap: a scroll container with `scroll-snap-type` comes to rest where its items line up.

use super::*;
use crate::document::input::{Button, Pointer};

/// A list 100 pixels tall of ten items 80 tall, each snapping by `align`, with `css` after.
fn page(css: &str) -> Document {
    let items: String = (0..10)
        .map(|i| format!(r#"<div class="item" id="i{i}">{i}</div>"#))
        .collect();
    let html = format!(
        r#"<html><head><style>body {{ margin: 0 }}
        .list {{ height: 100px; width: 200px; overflow-y: scroll; scroll-snap-type: y mandatory }}
        .item {{ height: 80px; scroll-snap-align: start }} {css}</style></head>
        <body><div class="list" id="list">{items}</div></body></html>"#
    );
    let mut doc = Document::from_html("snap.html", &html);
    assert_eq!(doc.diagnostics(), &[], "{css}");
    doc.update(viewport());
    doc
}

fn list(doc: &Document) -> NodeId {
    doc.element_by_id("list").unwrap()
}

fn y(doc: &Document) -> f32 {
    doc.scroll_offset(list(doc)).1
}

fn touch(kind: u8, x: f32, y: f32, time: f64) -> Input<'static> {
    let pointer = Pointer::touch(1, x, y).at_time(time);
    match kind {
        0 => Input::PointerDown {
            pointer,
            button: Button::Primary,
        },
        1 => Input::PointerMove(pointer),
        _ => Input::PointerUp {
            pointer,
            button: Button::Primary,
        },
    }
}

#[test]
fn a_scroll_by_goes_on_to_the_next_item_and_a_scroll_to_the_nearest() {
    let mut doc = page("");
    let l = list(&doc);
    step(&mut doc, |d| assert!(d.scroll_by(l, (0.0, 10.0))));
    assert_eq!(y(&doc), 80.0);
    step(&mut doc, |d| assert!(d.scroll_by(l, (0.0, 100.0))));
    assert_eq!(y(&doc), 160.0, "past one, to the nearest of those ahead");
    step(&mut doc, |d| assert!(d.scroll_by(l, (0.0, -5.0))));
    assert_eq!(y(&doc), 80.0);
    step(&mut doc, |d| assert!(d.scroll_to(l, (0.0, 130.0)).changed()));
    assert_eq!(y(&doc), 160.0);
    // The last item can't come to the top: it snaps to the end.
    step(&mut doc, |d| assert!(d.scroll_to(l, (0.0, 10_000.0)).changed()));
    assert_eq!(y(&doc), 700.0);
    assert!(!doc.is_animating(), "jumps land at once");
}

#[test]
fn keys_scroll_an_item_at_a_time() {
    let mut doc = page("");
    let item = doc.element_by_id("i0").unwrap();
    doc.set_hovered(User::FIRST, Some(item));
    let outcome = doc.key_down(User::FIRST, Key::Down, Modifiers::NONE);
    assert_eq!(outcome, KeyOutcome::Scrolled(list(&doc)));
    assert_eq!(y(&doc), 80.0);
    doc.key_down(User::FIRST, Key::PageDown, Modifiers::NONE);
    assert_eq!(y(&doc), 160.0);
    doc.key_down(User::FIRST, Key::End, Modifiers::NONE);
    assert_eq!(y(&doc), 700.0);
    doc.key_down(User::FIRST, Key::Up, Modifiers::NONE);
    assert_eq!(y(&doc), 640.0);
}

#[test]
fn a_wheel_notch_snaps_on_once_its_still() {
    let mut doc = page("");
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(50.0, 50.0)));
    doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 40.0 });
    assert_eq!(y(&doc), 40.0, "the wheel moves it as it turns");
    assert!(doc.is_animating());
    doc.set_time(0.05);
    assert_eq!(y(&doc), 40.0, "not yet still");
    doc.set_time(0.15);
    let mid = y(&doc);
    assert!(mid > 40.0 && mid < 80.0, "{mid}");
    doc.set_time(2.0);
    assert_eq!(y(&doc), 80.0);
    assert!(!doc.is_animating());
    step(&mut doc, |_| {});
    // Turned back a little, it goes back an item.
    doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: -20.0 });
    doc.set_time(4.0);
    doc.set_time(6.0);
    assert_eq!(y(&doc), 0.0);
}

#[test]
fn a_fling_lands_on_an_item_and_a_slow_release_on_the_nearest() {
    let mut doc = page("");
    let u = User::FIRST;
    doc.input(u, touch(0, 50.0, 90.0, 0.0));
    doc.input(u, touch(1, 50.0, 70.0, 0.01));
    doc.input(u, touch(1, 50.0, 50.0, 0.02));
    doc.input(u, touch(2, 50.0, 50.0, 0.03));
    assert!(doc.is_animating(), "it glides");
    doc.set_time(3.0);
    let landed = y(&doc);
    assert!(landed > 80.0 && landed % 80.0 == 0.0 || landed == 700.0, "{landed}");
    assert!(!doc.is_animating());
    // Dragged a little and held still, it goes back.
    step(&mut doc, |d| assert!(d.scroll_to(list(d), (0.0, 0.0)).changed()));
    doc.input(u, touch(0, 50.0, 90.0, 4.0));
    doc.input(u, touch(1, 50.0, 60.0, 4.1));
    assert_eq!(y(&doc), 30.0, "held where the touch is");
    doc.set_time(4.6);
    assert_eq!(y(&doc), 30.0, "a held touch doesn't snap");
    doc.input(u, touch(2, 50.0, 60.0, 5.0));
    doc.set_time(8.0);
    assert_eq!(y(&doc), 0.0);
}

/// A touch that lands on a list gliding to an item holds it there, and it goes on to the nearest when it's let go,
/// or taken away; and the glide starts at the speed the touch had.
#[test]
fn a_touch_holds_a_glide_and_lets_it_go_on() {
    let u = User::FIRST;
    for end in ["up", "cancel"] {
        let mut doc = page("");
        doc.input(u, touch(0, 50.0, 90.0, 0.0));
        doc.input(u, touch(1, 50.0, 70.0, 0.02));
        doc.input(u, touch(1, 50.0, 50.0, 0.04));
        doc.input(u, touch(2, 50.0, 50.0, 0.04));
        doc.set_time(0.01);
        let moved = y(&doc) - 40.0;
        assert!(
            (8.0..=10.5).contains(&moved),
            "at the touch's 1000 pixels a second: {moved}"
        );
        doc.set_time(0.1);
        let held = y(&doc);
        doc.input(u, touch(0, 50.0, 50.0, 0.1));
        assert!(!doc.is_animating());
        doc.set_time(1.0);
        assert_eq!(y(&doc), held, "held where it was caught");
        if end == "up" {
            let r = doc.input(u, touch(2, 50.0, 50.0, 1.0));
            assert_eq!(r.outcome, KeyOutcome::Ignored, "a catch isn't a tap");
        } else {
            doc.input(u, Input::PointerCancel(Pointer::touch(1, 50.0, 50.0).at_time(1.0)));
        }
        doc.set_time(3.0);
        assert_eq!(y(&doc), (held / 80.0).round() * 80.0, "{end}");
        assert!(!doc.is_animating());
    }
}

/// `scroll-behavior: smooth`: a key and the app's scrolls glide, one after another adding up, and a wheel or the
/// box going away stops them.
#[test]
fn smooth_lists_glide_where_theyre_sent() {
    let mut doc = page(".list { scroll-behavior: smooth }");
    let l = list(&doc);
    step(&mut doc, |d| assert!(d.scroll_by(l, (0.0, 10.0))));
    assert_eq!(y(&doc), 0.0, "not there yet");
    assert!(doc.is_animating());
    step(&mut doc, |d| d.set_time(0.05));
    let mid = y(&doc);
    assert!(mid > 0.0 && mid < 80.0, "{mid}");
    // The next goes on from where it was going.
    step(&mut doc, |d| assert!(d.scroll_by(l, (0.0, 10.0))));
    let mut last = mid;
    for k in 2..60 {
        step(&mut doc, |d| d.set_time(0.05 * k as f64));
        assert!(y(&doc) >= last && y(&doc) <= 160.0, "never past it: {}", y(&doc));
        last = y(&doc);
    }
    assert_eq!(last, 160.0);
    assert!(!doc.is_animating());
    // Shown an element, it glides to it, and asking again on the way asks for no more.
    let item = doc.element_by_id("i5").unwrap();
    let there = doc.scroll_into_view(item).unwrap();
    doc.set_time(3.1);
    let again = doc.scroll_into_view(item).unwrap();
    assert!((there.y - again.y).abs() < 0.01, "{there:?} {again:?}");
    doc.set_time(6.0);
    doc.update(viewport());
    assert!((doc.element_rect(item).unwrap().y - there.y).abs() < 0.01);
    // Without snapping too, and a wheel takes over from the glide.
    let mut doc = page(".list { scroll-behavior: smooth; scroll-snap-type: none }");
    let l = list(&doc);
    assert!(doc.scroll_to(l, (0.0, 200.0)).changed());
    doc.set_time(0.05);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(50.0, 50.0)));
    doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 5.0 });
    assert!(!doc.is_animating());
    // One whose list goes away ends.
    assert!(doc.scroll_to(l, (0.0, 200.0)).changed());
    step(&mut doc, |d| {
        assert!(d.set_attr(l, "style", Some("display: none")).changed())
    });
    doc.set_time(0.1);
    assert!(!doc.is_animating());
    // Not smooth, it jumps.
    let mut doc = page(".list { scroll-behavior: auto; scroll-snap-type: none }");
    let l = list(&doc);
    doc.scroll_to(l, (0.0, 200.0));
    assert_eq!(y(&doc), 200.0);
}

/// Scrolled before anything is laid out, a list opens there, kept within its range.
#[test]
fn a_list_opens_where_it_was_put_before_the_first_frame() {
    for (to, at) in [(240.0, 240.0), (10_000.0, 700.0)] {
        let mut doc = Document::from_html(
            "open.html",
            r#"<style>body { margin: 0 } #list { height: 100px; overflow-y: scroll } #in { height: 800px }</style>
            <div id="list"><div id="in"></div></div>"#,
        );
        let l = list(&doc);
        assert!(doc.scroll_to(l, (0.0, to)).changed());
        doc.update(viewport());
        assert_eq!(y(&doc), at);
        step(&mut doc, |_| {});
    }
}

#[test]
fn a_dragged_thumb_moves_freely_and_snaps_when_dropped() {
    let mut doc = page("");
    let u = User::FIRST;
    let mouse = |kind: u8, y: f32| {
        let pointer = Pointer::mouse(194.0, y);
        match kind {
            0 => Input::PointerDown {
                pointer,
                button: Button::Primary,
            },
            1 => Input::PointerMove(pointer),
            _ => Input::PointerUp {
                pointer,
                button: Button::Primary,
            },
        }
    };
    doc.input(u, mouse(1, 10.0));
    assert!(doc.input(u, mouse(0, 10.0)).taken);
    doc.input(u, mouse(1, 20.0));
    let held = y(&doc);
    assert!(held > 80.0 && held < 120.0, "{held}");
    doc.input(u, mouse(2, 20.0));
    assert_eq!(y(&doc), 80.0);
}

#[test]
fn an_always_stop_cant_be_passed() {
    let mut doc = page("#i2 { scroll-snap-stop: always }");
    let l = list(&doc);
    doc.scroll_by(l, (0.0, 300.0));
    assert_eq!(y(&doc), 160.0);
    doc.scroll_by(l, (0.0, 300.0));
    assert_eq!(y(&doc), 480.0, "once on it, it goes on");
    doc.scroll_by(l, (0.0, -10_000.0));
    assert_eq!(y(&doc), 160.0, "nor back over it");
}

#[test]
fn proximity_snaps_only_near_an_item() {
    let mut doc = page(".list { scroll-snap-type: block proximity }");
    let l = list(&doc);
    doc.scroll_to(l, (0.0, 40.0));
    assert_eq!(y(&doc), 40.0, "40 from both");
    doc.scroll_to(l, (0.0, 65.0));
    assert_eq!(y(&doc), 80.0);
}

#[test]
fn padding_margin_and_alignment_move_where_it_lands() {
    for (css, at) in [
        (".list { scroll-padding-top: 10px }", 70.0),
        (
            ".list { scroll-padding: 10px 0 0 } .item { scroll-margin-block-start: 5px }",
            65.0,
        ),
        (".item { scroll-snap-align: center }", 70.0),
        (".item { scroll-snap-align: end }", 60.0),
        (
            ".list { scroll-padding-block: 0 20px } .item { scroll-snap-align: end none }",
            80.0,
        ),
    ] {
        let mut doc = page(css);
        let l = list(&doc);
        doc.scroll_to(l, (0.0, 70.0));
        assert_eq!(y(&doc), at, "{css}");
    }
}

#[test]
fn items_that_dont_align_and_lists_that_dont_snap_rest_anywhere() {
    for css in [
        ".item { scroll-snap-align: none }",
        ".list { scroll-snap-type: none }",
        ".list { scroll-snap-type: x }",
    ] {
        let mut doc = page(css);
        let l = list(&doc);
        doc.scroll_to(l, (0.0, 33.0));
        assert_eq!(y(&doc), 33.0, "{css}");
    }
    // Turned on by a rule, it snaps from then on, its frames as fresh ones.
    let mut doc = page(".list.off { scroll-snap-type: none }");
    let l = list(&doc);
    step(&mut doc, |d| {
        assert!(d.set_attr(l, "class", Some("list off")).changed())
    });
    step(&mut doc, |d| assert!(d.scroll_to(l, (0.0, 33.0)).changed()));
    assert_eq!(y(&doc), 33.0);
    step(&mut doc, |d| assert!(d.set_attr(l, "class", Some("list")).changed()));
    step(&mut doc, |d| assert!(d.scroll_by(l, (0.0, 1.0))));
    assert_eq!(y(&doc), 80.0);
}

#[test]
fn bad_values_are_errors() {
    for decl in [
        "scroll-snap-type: diagonal",
        "scroll-snap-type: y sometimes",
        "scroll-snap-align: middle",
        "scroll-snap-align: start end center",
        "scroll-snap-stop: never",
        "scroll-behavior: slow",
        "scroll-padding: -4px",
        "scroll-margin: 10%",
    ] {
        let doc = Document::from_html(
            "a.html",
            &format!("<html><head><style>div{{{decl}}}</style></head><body></body></html>"),
        );
        assert!(
            doc.diagnostics().iter().any(|d| d.severity == Severity::Error),
            "`{decl}` is an error"
        );
    }
}

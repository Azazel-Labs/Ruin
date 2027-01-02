//! Scrollbars that come and go: a native page's, as its system has them, and the page's own.

use super::*;
use crate::paint::Paint;

const PAGE: &str = r#"<html><head><link rel="stylesheet" href="ruin:native"><style>
    body { margin: 0; padding: 0 }
    #list { width: 200px; height: 100px; overflow-y: auto; scrollbar-color: #ff0000 #0000ff }
    .row { height: 100px }
</style></head><body><div id="list"><div class="row"></div><div class="row"></div></div>
    <div id="tall" style="height: 3000px"></div></body></html>"#;

/// What's drawn in `color`, however faint: its rectangle and how much of it shows.
fn drawn(doc: &Document, color: u32) -> Vec<([f32; 4], f32)> {
    let color = crate::style::values::Color::from_hex(color);
    let cmds = &doc.current().unwrap().display_list.cmds;
    let of = |c: &Cmd| match c {
        Cmd::Fill {
            shape,
            paint: Paint::Solid(c),
            ..
        } if (c.r, c.g, c.b) == (color.r, color.g, color.b) => {
            Some(([shape.rect.x, shape.rect.y, shape.rect.w, shape.rect.h], c.a))
        }
        _ => None,
    };
    cmds.iter().filter_map(of).collect()
}

fn native(platform: Platform) -> (Document, NodeId) {
    let mut doc = Document::from_html("bars.html", PAGE);
    doc.load_links_with(|href| panic!("asked for {href}"));
    doc.set_platform(Some(platform));
    step(&mut doc, |_| {});
    let list = doc.element_by_id("list").unwrap();
    (doc, list)
}

/// The mouse at `(x, y)`, at `time`.
fn mouse(doc: &mut Document, x: f32, y: f32, time: f64) {
    doc.set_time(time);
    step(doc, |d| {
        _ = d.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, y).at_time(time)))
    });
}

/// Windows' scrollbar: a thin line while the mouse is about, wide with a track once it's over it, and gone after.
#[test]
fn a_native_scrollbar_comes_widens_and_goes_on_windows() {
    let (mut doc, _) = native(Platform::Windows);
    assert_eq!(drawn(&doc, 0xff0000)[0].1, 0.0, "nothing moved yet");
    assert!(!doc.is_animating());

    mouse(&mut doc, 50.0, 50.0, 1.0);
    let thin = [195.0, 2.0, 2.0, 48.0];
    assert_eq!(drawn(&doc, 0xff0000), [(thin, 1.0)]);
    assert_eq!(drawn(&doc, 0x0000ff)[0].1, 0.0, "a thin one has no track");
    assert!(doc.is_animating());

    // Over its lane for less than it waits, then for longer.
    mouse(&mut doc, 195.0, 50.0, 1.1);
    mouse(&mut doc, 195.0, 50.0, 1.4);
    assert_eq!(drawn(&doc, 0xff0000), [(thin, 1.0)]);
    mouse(&mut doc, 195.0, 50.0, 1.6);
    mouse(&mut doc, 195.0, 50.0, 2.0);
    assert_eq!(drawn(&doc, 0xff0000), [([191.0, 2.0, 6.0, 48.0], 1.0)]);
    assert_eq!(drawn(&doc, 0x0000ff), [([188.0, 0.0, 12.0, 100.0], 1.0)]);

    // It stays while the mouse is on it, and goes once that has been away.
    for time in [10.0, 20.0] {
        doc.set_time(time);
        step(&mut doc, |_| {});
        assert_eq!(drawn(&doc, 0xff0000)[0].1, 1.0);
    }
    step(&mut doc, |d| {
        _ = d.input(User::FIRST, Input::PointerLeave(Pointer::mouse(0.0, 0.0)))
    });
    for time in [20.1, 20.7, 21.0] {
        doc.set_time(time);
        step(&mut doc, |_| {});
    }
    assert_eq!(drawn(&doc, 0xff0000), [(thin, 1.0)]);
    for time in [23.0, 24.0] {
        doc.set_time(time);
        step(&mut doc, |_| {});
    }
    assert_eq!(drawn(&doc, 0xff0000)[0].1, 0.0);
    assert!(!doc.is_animating(), "and nothing's left to draw");
}

/// A phone's shows while it scrolls, whatever the mouse does; a page without the native style has them always.
#[test]
fn scrollbars_come_and_go_as_the_page_s_system_has_them() {
    let (mut doc, list) = native(Platform::Android);
    mouse(&mut doc, 50.0, 50.0, 1.0);
    assert_eq!(drawn(&doc, 0xff0000)[0].1, 0.0);
    step(&mut doc, |d| assert!(d.scroll_by(list, (0.0, 50.0))));
    assert_eq!(drawn(&doc, 0xff0000), [([196.0, 26.0, 4.0, 48.0], 1.0)]);
    doc.set_time(1.2);
    step(&mut doc, |_| {});
    doc.set_time(1.4);
    step(&mut doc, |_| {});
    let faint = drawn(&doc, 0xff0000)[0].1;
    assert!(faint > 0.0 && faint < 1.0, "{faint} on its way out");

    // Another look while it's on its way, and none.
    step(&mut doc, |d| d.set_platform(Some(Platform::Windows)));
    assert_eq!(drawn(&doc, 0xff0000)[0].0[2], 2.0);
    step(&mut doc, |d| d.set_platform(None));
    assert_eq!(drawn(&doc, 0xff0000), [([190.0, 26.0, 8.0, 48.0], 1.0)]);
}

/// The page's own, for a host that scrolls its view: where the view is, over the page, and dragged through the host.
#[test]
fn the_page_has_a_scrollbar_of_its_own_where_the_host_scrolls_it() {
    let html = r#"<html><head><style>
        html { scrollbar-color: #ff0000 #0000ff }
        body { margin: 0 }
    </style></head><body><p id="p">text</p><div style="height: 3000px"></div></body></html>"#;
    let mut doc = Document::from_html("bars.html", html);
    step(&mut doc, |_| {});
    assert!(drawn(&doc, 0xff0000).is_empty(), "the host hasn't asked for one");
    step(&mut doc, |d| d.set_page_scrollbar(true));
    let (view, page) = {
        let frame = doc.current().unwrap();
        (frame.viewport, frame.layout.size.1)
    };
    let along = view.height - 4.0;
    let len = along * view.height / page;
    let range = page - view.height;
    let thumb = |scroll: f32| {
        [
            view.width - 10.0,
            scroll + 2.0 + (along - len) * scroll / range,
            8.0,
            len,
        ]
    };
    let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);

    step(&mut doc, |d| d.set_page_scroll(0.0, 500.0));
    let [(at, shows)] = drawn(&doc, 0xff0000)[..] else {
        panic!()
    };
    assert!(close(at, thumb(500.0)), "{at:?}");
    assert_eq!(shows, 1.0);
    // It's over everything, as the page under it changes too.
    let p = doc.element_by_id("p").unwrap();
    step(&mut doc, |d| {
        assert!(d.set_attr(p, "style", Some("color: blue; height: 40px")).changed())
    });
    let last = doc.current().unwrap().display_list.cmds.last().cloned();
    assert!(matches!(last, Some(Cmd::Fill { .. })), "{last:?}");

    // Held in the middle of the thumb and moved 10 px: the page goes as far as that is of the way.
    let (x, y) = (view.width - 5.0, at[1] + len / 2.0);
    let down = Pointer::mouse(x, y);
    let r = doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer: down,
            button: Button::Primary,
        },
    );
    assert!(r.taken);
    let r = doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, y + 10.0)));
    let by = 10.0 * (page_range(&doc)) / (along - len_now(&doc, along));
    assert!((r.unscrolled.1 - by).abs() < 0.5, "{} for {by}", r.unscrolled.1);
    step(&mut doc, |d| d.set_page_scroll(0.0, 500.0 + by));
    let r = doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, y + 10.0 + by)));
    assert!(
        r.unscrolled.1.abs() < 0.5,
        "it's where the mouse has it: {}",
        r.unscrolled.1
    );
    let up = Pointer::mouse(x, y + 10.0 + by);
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer: up,
            button: Button::Primary,
        },
    );

    // Beside the thumb, a page at a time.
    let y = 500.0 + by + view.height - 5.0;
    let r = doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer: Pointer::mouse(x, y),
            button: Button::Primary,
        },
    );
    assert!(r.unscrolled.1 > 0.5 * view.height && r.unscrolled.1 <= view.height);
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer: Pointer::mouse(x, y),
            button: Button::Primary,
        },
    );
    doc.input(User::FIRST, Input::PointerLeave(Pointer::mouse(x, y)));

    // Idle, it goes.
    for time in [5.0, 6.0, 8.0, 9.0] {
        doc.set_time(time);
        step(&mut doc, |_| {});
    }
    assert_eq!(drawn(&doc, 0xff0000)[0].1, 0.0);
    assert!(!doc.is_animating());
}

/// How far the page scrolls in its view.
fn page_range(doc: &Document) -> f32 {
    let frame = doc.current().unwrap();
    frame.layout.size.1 - frame.viewport.height
}

/// How long the thumb of the page's own scrollbar is, in a lane `along` long.
fn len_now(doc: &Document, along: f32) -> f32 {
    let frame = doc.current().unwrap();
    along * frame.viewport.height / frame.layout.size.1
}

/// A press on what covers a scrollbar is that's: on a child the scroller doesn't draw, as it's placed against the page or
/// a box around it. One placed in it is under its bar.
#[test]
fn a_press_on_what_covers_a_scrollbar_is_not_the_bars() {
    let cover = |place: &str| {
        format!(r#"<div style="position: {place}; left: 0; top: 0; width: 300px; height: 100px"><b>B</b></div>"#)
    };
    for (scroller, around, inside, scrolls) in [
        ("", "", String::new(), true),
        ("", "", cover("fixed"), false),
        ("", "", cover("absolute"), false),
        ("position: relative", "", cover("absolute"), true),
        ("position: relative", "", cover("fixed"), false),
        ("", "", cover("sticky"), true),
        ("", "opacity: 0.5", cover("absolute"), false),
        ("transform: translateX(0px)", "", cover("fixed"), true),
    ] {
        let html = format!(
            r#"<style>body {{ margin: 0 }}</style><div id="a" style="width: 200px; height: 100px; overflow-y: scroll; {scroller}">
            <div style="{around}">{inside}</div><div style="height: 900px"></div></div>"#
        );
        let mut doc = Document::from_html("cover.html", &html);
        step(&mut doc, |_| {});
        let a = doc.element_by_id("a").unwrap();
        let pointer = Pointer::mouse(197.0, 80.0);
        let button = Button::Primary;
        step(&mut doc, |d| {
            _ = d.input(User::FIRST, Input::PointerMove(pointer));
            _ = d.input(User::FIRST, Input::PointerDown { pointer, button });
        });
        doc.set_time(1.0);
        step(&mut doc, |_| {});
        assert_eq!(doc.scroll_offset(a).1 > 0.0, scrolls, "{html}");
    }
}

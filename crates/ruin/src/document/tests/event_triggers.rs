//! Animations that input starts (`event-trigger`), and that a page its host scrolls does, every step drawing as a fresh
//! frame does. What Chrome measured of `timeline-trigger` is in `triggers.rs`.

use super::*;
use crate::document::{Button, Input, KeyEvent, PadButton, Pointer};
use crate::style::transition::AnimatedValue;

/// A list 100 pixels tall of 500 pixels of content (it scrolls 400), with `body` in it after the content's first 300
/// pixels and some of its own after, and `css`.
fn page(css: &str, body: &str) -> Document {
    let html = format!(
        r#"<html><head><style>body {{ margin: 0 }}
        @keyframes show {{ from {{ opacity: 0 }} to {{ opacity: 1 }} }}
        .list {{ height: 100px; width: 200px; overflow-y: scroll }}
        .pad {{ height: 300px }} .tail {{ height: 150px }}
        .subject {{ height: 50px; background: #f00 }} {css}</style></head>
        <body><div class="list" id="list"><div class="pad"></div>{body}<div class="tail"></div></div>
        <button id="b" class="subject"><span id="in">Go</span></button>
        <div id="out" class="subject"></div><input id="f"></body></html>"#
    );
    let mut doc = Document::from_html("triggers.html", &html);
    assert_eq!(doc.diagnostics(), &[], "{css}");
    doc.update(viewport());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// `of`'s animated opacity now, to a thousandth, if an animation has a track of it with an effect.
fn opacity(doc: &Document, of: &str) -> Option<f32> {
    let node = id(doc, of);
    let t = doc.transitions().iter().find(|t| t.node == node)?;
    let a = t.animation.as_ref()?;
    let elapsed = a.held.map_or(doc.time() - t.start, f64::from);
    a.progress(elapsed, t.duration)?;
    match t.at(doc.time()) {
        AnimatedValue::Opacity(v) => Some((v * 1000.0).round() / 1000.0),
        v => panic!("{v:?}"),
    }
}

fn scroll(doc: &mut Document, y: f32) {
    let l = id(doc, "list");
    step(doc, |d| _ = d.scroll_to(l, (0.0, y)));
}

fn at(doc: &mut Document, time: f64) {
    step(doc, |d| d.set_time(time));
}

/// The middle of element `of`, where a mouse is over it.
fn middle(doc: &Document, of: &str) -> Pointer {
    let r = doc.drawn_rect(id(doc, of)).unwrap();
    Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn press(doc: &mut Document, p: Pointer) {
    let button = Button::Primary;
    step(doc, |d| {
        d.input(User::FIRST, Input::PointerMove(p));
        d.input(User::FIRST, Input::PointerDown { pointer: p, button });
    });
}

fn release(doc: &mut Document, p: Pointer) {
    let button = Button::Primary;
    step(doc, |d| {
        _ = d.input(User::FIRST, Input::PointerUp { pointer: p, button })
    });
}

fn click(doc: &mut Document, of: &str) {
    let p = middle(doc, of);
    press(doc, p);
    release(doc, p);
}

const REVEAL: &str = "#s { animation: show 1s linear both; animation-trigger: --t play-forwards play-backwards;
    timeline-trigger: --t view() }";

#[test]
fn an_animation_plays_as_its_element_scrolls_into_view_and_back_as_it_leaves() {
    let mut doc = page(REVEAL, r#"<div id="s" class="subject"></div>"#);
    assert_eq!(opacity(&doc, "s"), Some(0.0), "it waits, filling backwards");
    assert!(!doc.is_animating(), "waiting moves nothing");
    at(&mut doc, 5.0);
    assert_eq!(opacity(&doc, "s"), Some(0.0));
    // It's 300 to 350 down, so it comes in at a scroll of 200.
    scroll(&mut doc, 190.0);
    assert!(!doc.is_animating());
    scroll(&mut doc, 250.0);
    assert!(doc.is_animating());
    at(&mut doc, 5.75);
    assert_eq!(opacity(&doc, "s"), Some(0.75));
    // Out again before it's done, it goes back from there.
    scroll(&mut doc, 100.0);
    at(&mut doc, 6.0);
    assert_eq!(opacity(&doc, "s"), Some(0.5));
    at(&mut doc, 9.0);
    assert_eq!(opacity(&doc, "s"), Some(0.0));
    assert!(!doc.is_animating());
    // And in again.
    scroll(&mut doc, 300.0);
    at(&mut doc, 9.5);
    assert_eq!(opacity(&doc, "s"), Some(0.5));
    at(&mut doc, 12.0);
    assert_eq!(opacity(&doc, "s"), Some(1.0));
    assert!(!doc.is_animating());
}

#[test]
fn in_view_from_the_start_it_plays_from_the_start() {
    let css = "#s, #out { animation: show 1s linear both; animation-trigger: --t play; trigger-scope: --t }
        #s { timeline-trigger: --t view() } #out { timeline-trigger: --t auto }";
    let html = r#"<div id="s" class="subject"></div>"#;
    let mut doc = page(&format!("{css} .pad {{ display: none }}"), html);
    at(&mut doc, 0.5);
    assert_eq!((opacity(&doc, "s"), opacity(&doc, "out")), (Some(0.5), Some(0.5)));
}

#[test]
fn it_activates_in_one_range_and_stays_active_in_another() {
    // Wholly in view from 250 to 300; touching it from 200 to 350.
    let css = "#s { animation: show 1s linear both; animation-trigger: --t play reset;
        timeline-trigger: --t view() contain / cover }";
    let mut doc = page(css, r#"<div id="s" class="subject"></div>"#);
    scroll(&mut doc, 225.0);
    assert!(!doc.is_animating());
    scroll(&mut doc, 275.0);
    at(&mut doc, 0.5);
    scroll(&mut doc, 225.0);
    at(&mut doc, 0.75);
    assert_eq!(opacity(&doc, "s"), Some(0.75), "still in its active range");
    scroll(&mut doc, 150.0);
    assert_eq!(opacity(&doc, "s"), Some(0.0), "reset");
    assert!(!doc.is_animating());
}

#[test]
fn names_are_the_pages_unless_an_element_scopes_them() {
    let css = ".row { trigger-scope: --t } .subject { timeline-trigger: --t view() }
        #b, #out { timeline-trigger: none }
        .subject i, #out { display: block; height: 10px; animation: show 1s linear both; animation-trigger: --t play }";
    let body = r#"<div class="row"><div class="subject"><i id="one"></i></div></div>
        <div class="row"><div class="subject"><i id="two"></i></div></div>"#;
    let mut doc = page(css, body);
    scroll(&mut doc, 210.0);
    at(&mut doc, 0.5);
    assert_eq!((opacity(&doc, "one"), opacity(&doc, "two")), (Some(0.5), Some(0.0)));
    assert_eq!(opacity(&doc, "out"), Some(0.0), "it can't see into the rows");
    // Without the scope, either's trigger is the same one, wherever it's used.
    let mut doc = page(&css.replace(".row {", ".none {"), body);
    scroll(&mut doc, 210.0);
    at(&mut doc, 0.5);
    for of in ["one", "two", "out"] {
        assert_eq!(opacity(&doc, of), Some(0.5), "{of}");
    }
}

#[test]
fn what_the_host_scrolls_triggers_too() {
    // The page is taller than the window, which scrolls it.
    let css = "body { height: 2000px } .list { height: auto; overflow: visible } .pad { height: 1000px }";
    let mut doc = page(&format!("{REVEAL} {css}"), r#"<div id="s" class="subject"></div>"#);
    assert!(!doc.is_animating());
    step(&mut doc, |d| d.set_page_scroll(0.0, 1040.0 - viewport().height));
    at(&mut doc, 0.25);
    assert_eq!(opacity(&doc, "s"), Some(0.25));
    step(&mut doc, |d| d.set_page_scroll(0.0, 0.0));
    at(&mut doc, 0.5);
    assert_eq!(opacity(&doc, "s"), Some(0.0));
}

#[test]
fn a_click_plays_one_and_the_next_click_takes_it_back() {
    let css = "#b { event-trigger: --t click() / click() }
        #out { animation: show 1s linear both; animation-trigger: --t play-forwards play-backwards }";
    let mut doc = page(css, "");
    let p = middle(&doc, "in");
    press(&mut doc, p);
    assert!(!doc.is_animating(), "a press isn't a click");
    release(&mut doc, p);
    at(&mut doc, 0.5);
    assert_eq!(opacity(&doc, "out"), Some(0.5), "what's in a button clicks it");
    click(&mut doc, "in");
    at(&mut doc, 0.75);
    assert_eq!(opacity(&doc, "out"), Some(0.25));
    // A key clicks it as well.
    let b = id(&doc, "b");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(b), FocusFrom::Keyboard));
    let key = Key::Enter;
    step(&mut doc, |d| {
        for down in [true, false] {
            d.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down,
                    shift: false,
                },
            );
        }
    });
    at(&mut doc, 1.0);
    assert_eq!(opacity(&doc, "out"), Some(0.5));
}

#[test]
fn each_press_replays() {
    let css = "#out { animation: show 1s linear; animation-trigger: --t replay; event-trigger: --t pointerdown() }";
    let mut doc = page(css, "");
    assert_eq!(opacity(&doc, "out"), None, "waiting, it fills nothing");
    let p = middle(&doc, "out");
    press(&mut doc, p);
    release(&mut doc, p);
    at(&mut doc, 0.6);
    assert_eq!(opacity(&doc, "out"), Some(0.6));
    press(&mut doc, p);
    assert_eq!(opacity(&doc, "out"), Some(0.0));
    at(&mut doc, 0.8);
    assert_eq!(opacity(&doc, "out"), Some(0.2));
    at(&mut doc, 3.0);
    assert_eq!(opacity(&doc, "out"), None);
}

#[test]
fn hover_focus_and_typing_trigger() {
    let css = "#out { event-trigger: --hover pointerenter() / pointerleave() }
        #f { event-trigger: --focus focusin() / focusout(), --type input(), --took change(), --key keypress('x') }
        #s, #t, #u, #v, #w { animation: show 1s linear both }
        #s { animation-trigger: --hover play pause } #t { animation-trigger: --focus play reset }
        #u { animation-trigger: --type play } #v { animation-trigger: --took play }
        #w { animation-trigger: --key play }";
    let body = r#"<i id="s">1</i><i id="t">2</i><i id="u">3</i><i id="v">4</i><i id="w">5</i>"#;
    let mut doc = page(css, body);
    let all = |doc: &Document| ["s", "t", "u", "v", "w"].map(|of| opacity(doc, of).unwrap());
    let (over, off) = (middle(&doc, "out"), Pointer::mouse(1.0, 1.0));
    step(&mut doc, |d| _ = d.input(User::FIRST, Input::PointerMove(over)));
    at(&mut doc, 0.25);
    assert_eq!(all(&doc), [0.25, 0.0, 0.0, 0.0, 0.0]);
    step(&mut doc, |d| _ = d.input(User::FIRST, Input::PointerMove(off)));
    at(&mut doc, 0.5);
    assert_eq!(all(&doc), [0.25, 0.0, 0.0, 0.0, 0.0]);
    // The app moving the focus moves it as well.
    let f = id(&doc, "f");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(f), FocusFrom::Keyboard));
    at(&mut doc, 0.75);
    assert_eq!(all(&doc), [0.25, 0.25, 0.0, 0.0, 0.0]);
    step(&mut doc, |d| _ = d.input(User::FIRST, Input::Text("a")));
    at(&mut doc, 1.0);
    assert_eq!(all(&doc), [0.25, 0.5, 0.25, 0.0, 0.0]);
    // Leaving a field that was typed in is its change.
    step(&mut doc, |d| _ = d.focus(User::FIRST, None, FocusFrom::Keyboard));
    at(&mut doc, 1.25);
    assert_eq!(all(&doc), [0.25, 0.0, 0.5, 0.25, 0.0]);
}

/// What a console's keyboard hands over is typed, and its Enter is the change.
#[test]
fn text_from_a_system_keyboard_triggers() {
    let css = "#f { event-trigger: --type input(), --took change() }
        #u, #v { animation: show 1s linear both }
        #u { animation-trigger: --type play } #v { animation-trigger: --took play }";
    let mut doc = page(css, r#"<i id="u">1</i><i id="v">2</i>"#);
    let both = |doc: &Document| ["u", "v"].map(|of| opacity(doc, of).unwrap());
    let f = id(&doc, "f");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(f), FocusFrom::Keyboard));
    step(&mut doc, |d| _ = d.commit_text(User::FIRST, "a", Submit::No));
    at(&mut doc, 0.25);
    assert_eq!(both(&doc), [0.25, 0.0]);
    step(&mut doc, |d| _ = d.commit_text(User::FIRST, "a", Submit::Yes));
    at(&mut doc, 0.5);
    assert_eq!(both(&doc), [0.5, 0.25]);
}

#[test]
fn a_tap_clicks_and_a_touch_that_scrolls_doesnt() {
    let css = "#s, #out { event-trigger: --t click() }
        #b { animation: show 1s linear both; animation-trigger: --t play }";
    let mut doc = page(
        &format!("{css} .pad {{ height: 0 }} .tail {{ height: 450px }}"),
        r#"<p id="s" class="subject"></p>"#,
    );
    let touch = |p: Pointer, dy: f32| Pointer::touch(1, p.x, p.y + dy);
    let (s, out) = (middle(&doc, "s"), middle(&doc, "out"));
    let button = Button::Primary;
    step(&mut doc, |d| {
        let (down, up) = (touch(s, 0.0), touch(s, -30.0));
        d.input(User::FIRST, Input::PointerDown { pointer: down, button });
        d.input(User::FIRST, Input::PointerMove(up));
        d.input(User::FIRST, Input::PointerUp { pointer: up, button });
    });
    assert_eq!(opacity(&doc, "b"), Some(0.0));
    let start = doc.time() + 10.0;
    at(&mut doc, start);
    step(&mut doc, |d| {
        let pointer = touch(out, 0.0);
        d.input(User::FIRST, Input::PointerDown { pointer, button });
        d.input(User::FIRST, Input::PointerUp { pointer, button });
    });
    at(&mut doc, start + 0.5);
    assert_eq!(opacity(&doc, "b"), Some(0.5));
}

#[test]
fn several_triggers_play_an_animation_each_through_its_own() {
    // As MDN has it: the animation once for each trigger, both of one name.
    let css = "#b { event-trigger: --one click() } #f { event-trigger: --two focusin() }
        #out { animation: show 1s linear forwards, show 1s linear forwards;
            animation-trigger: --one play, --two play }";
    let mut doc = page(css, "");
    let f = id(&doc, "f");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(f), FocusFrom::Keyboard));
    at(&mut doc, 0.25);
    assert_eq!(opacity(&doc, "out"), Some(0.25));
    click(&mut doc, "b");
    at(&mut doc, 0.5);
    assert_eq!(opacity(&doc, "out"), Some(0.5), "the last of them is drawn");
    // Or one animation that answers to both.
    let css = css.replace(
        "show 1s linear forwards, show 1s linear forwards",
        "show 1s linear both",
    );
    let css = css.replace("--one play, --two play", "--one play --two pause");
    let mut doc = page(&css, "");
    let f = id(&doc, "f");
    click(&mut doc, "b");
    at(&mut doc, 0.5);
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(f), FocusFrom::Keyboard));
    at(&mut doc, 1.0);
    assert_eq!(opacity(&doc, "out"), Some(0.5));
}

#[test]
fn what_joins_a_trigger_thats_active_does_what_it_did() {
    let mut doc = page(
        "#s { timeline-trigger: --t view() } .late { animation: show 1s linear both; animation-trigger: --t play }",
        r#"<div id="s" class="subject"></div>"#,
    );
    scroll(&mut doc, 250.0);
    at(&mut doc, 3.0);
    let out = id(&doc, "out");
    step(&mut doc, |d| _ = d.set_class(out, "late", true));
    at(&mut doc, 3.5);
    assert_eq!(opacity(&doc, "out"), Some(0.5));
    // With the element that declares it gone and back, the trigger starts over.
    let s = id(&doc, "s");
    step(&mut doc, |d| _ = d.set_attr(s, "style", Some("timeline-trigger: none")));
    step(&mut doc, |d| _ = d.set_class(out, "late", false));
    step(&mut doc, |d| _ = d.set_class(out, "late", true));
    assert_eq!(opacity(&doc, "out"), Some(0.0));
    step(&mut doc, |d| _ = d.set_attr(s, "style", Some("")));
    at(&mut doc, 4.0);
    assert_eq!(opacity(&doc, "out"), Some(0.5));
}

#[test]
fn a_change_of_layout_brings_one_into_view() {
    let mut doc = page(REVEAL, r#"<div id="s" class="subject"></div>"#);
    let pad = doc
        .tree()
        .children(id(&doc, "list"))
        .find(|&n| doc.tree().element(n).is_some())
        .unwrap();
    // Scrolled and laid out at once, it's looked at where it ends up: out of view, wherever it was before.
    let list = id(&doc, "list");
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 250.0));
        d.set_attr(pad, "style", Some("height: 900px"));
    });
    assert!(!doc.is_animating());
    step(&mut doc, |d| _ = d.set_attr(pad, "style", Some("height: 200px")));
    at(&mut doc, 0.5);
    assert_eq!(opacity(&doc, "s"), Some(0.5));
}

#[test]
fn a_triggered_animation_reports_its_events() {
    use crate::document::AnimationEventKind::{End, Start};
    let mut doc = page(REVEAL, r#"<div id="s" class="subject"></div>"#);
    doc.set_event_log(true);
    let events = |doc: &Document| -> Vec<_> {
        let all = doc.animation_events().iter();
        all.map(|e| (e.kind, (e.elapsed * 10.0).round() / 10.0)).collect()
    };
    at(&mut doc, 1.0);
    assert_eq!(events(&doc), []);
    scroll(&mut doc, 250.0);
    assert_eq!(events(&doc), [(Start, 0.0)]);
    at(&mut doc, 3.0);
    assert_eq!(events(&doc), [(End, 1.0)]);
    scroll(&mut doc, 0.0);
    assert_eq!(events(&doc), [(Start, 1.0)]);
    at(&mut doc, 5.0);
    assert_eq!(events(&doc), [(End, 0.0)]);
}

/// A key is what's focused's, and with nothing focused the body's, as in a browser.
#[test]
fn a_key_with_nothing_focused_is_the_bodys() {
    let css = "body { event-trigger: --q keypress('q') } #f { event-trigger: --x keypress('x') }
        #s, #t { animation: show 1s linear both }
        #s { animation-trigger: --q play } #t { animation-trigger: --x play }";
    let mut doc = page(css, r#"<i id="s">1</i><i id="t">2</i>"#);
    let both = |doc: &Document| ["s", "t"].map(|of| opacity(doc, of).unwrap());
    let key = |doc: &mut Document, key: &str| {
        step(doc, |d| _ = d.input(User::FIRST, Input::Key(KeyEvent::down(key, ""))));
    };
    key(&mut doc, "x");
    at(&mut doc, 0.25);
    assert_eq!(both(&doc), [0.0, 0.0]);
    key(&mut doc, "q");
    at(&mut doc, 0.5);
    assert_eq!(both(&doc), [0.25, 0.0]);
    let f = id(&doc, "f");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(f), FocusFrom::Keyboard));
    key(&mut doc, "x");
    at(&mut doc, 0.75);
    assert_eq!(both(&doc), [0.5, 0.25]);
}

/// Enter and a gamepad's button click what's focused, once each.
#[test]
fn keys_and_a_gamepad_click() {
    let css = "#b { event-trigger: --t click() / click() }
        #s { animation: show 1s linear both; animation-trigger: --t play pause }";
    let mut doc = page(css, r#"<i id="s">1</i>"#);
    let b = id(&doc, "b");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(b), FocusFrom::Keyboard));
    let pad = |down| Input::Pad {
        button: PadButton::South,
        down,
    };
    let enter = |down| {
        Input::Key(KeyEvent {
            down,
            ..KeyEvent::down("Enter", "Enter")
        })
    };
    let mut both = |down: Input<'_>, up: Input<'_>, time, want| {
        step(&mut doc, |d| _ = d.input(User::FIRST, down));
        step(&mut doc, |d| _ = d.input(User::FIRST, up));
        at(&mut doc, time);
        assert_eq!(opacity(&doc, "s"), Some(want));
    };
    both(pad(true), pad(false), 0.25, 0.25);
    both(pad(true), pad(false), 0.5, 0.25);
    both(enter(true), enter(false), 0.75, 0.5);
    both(enter(true), enter(false), 1.0, 0.5);
}

/// A direction held on a slider is an input each time it steps, not only the first.
#[test]
fn each_step_of_a_held_direction_triggers() {
    let css = "#r { event-trigger: --t input(), --u change() } #s, #t { animation: show 1s linear }
        #s { animation-trigger: --t replay } #t { animation-trigger: --u replay }";
    let body = r#"<input id="r" type="range" min="0" max="10" value="2"><i id="s">1</i><i id="t">2</i>"#;
    let mut doc = page(css, body);
    let r = id(&doc, "r");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(r), FocusFrom::Script));
    let right = |down| Input::Pad {
        button: PadButton::Right,
        down,
    };
    let both = |doc: &Document| ["s", "t"].map(|of| opacity(doc, of));
    step(&mut doc, |d| _ = d.input(User::FIRST, right(true)));
    at(&mut doc, 0.25);
    assert_eq!((doc.value(r), both(&doc)), (Some("3"), [Some(0.25); 2]));
    at(&mut doc, 0.5);
    assert_eq!((doc.value(r), both(&doc)), (Some("4"), [Some(0.0); 2]));
    step(&mut doc, |d| _ = d.input(User::FIRST, right(false)));
    at(&mut doc, 1.0);
    assert_eq!((doc.value(r), both(&doc)), (Some("4"), [Some(0.5); 2]));
}

/// A page opened with triggers and not one animation knows them when an animation that answers to one comes later:
/// opening it looks for animations only where a style asks for one, or names a trigger.
#[test]
fn a_trigger_is_known_before_any_animation_is() {
    let later = "#out.on { animation: show 1s linear both; animation-trigger: --t play }";
    let mut doc = page(&format!("#b {{ event-trigger: --t click() }} {later}"), "");
    assert_eq!(opacity(&doc, "out"), None);
    let out = id(&doc, "out");
    step(&mut doc, |d| _ = d.set_class(out, "on", true));
    assert_eq!(opacity(&doc, "out"), Some(0.0), "it waits");
    click(&mut doc, "b");
    at(&mut doc, 0.5);
    assert_eq!(
        opacity(&doc, "out"),
        Some(0.5),
        "a click on what named the trigger plays it"
    );

    let mut doc = page(
        &format!("#s {{ timeline-trigger: --t view() }} {later}"),
        r#"<div id="s" class="subject"></div>"#,
    );
    let out = id(&doc, "out");
    step(&mut doc, |d| _ = d.set_class(out, "on", true));
    assert_eq!(opacity(&doc, "out"), Some(0.0), "it waits");
    scroll(&mut doc, 250.0);
    at(&mut doc, 0.5);
    assert_eq!(
        opacity(&doc, "out"),
        Some(0.5),
        "what named it scrolling into view plays it"
    );
}

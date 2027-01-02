//! Several animations of one property on an element: the last named of those with an effect is drawn, whichever way
//! the property is played (by the renderer, by layout, or sampled into the styles).

use super::*;
use crate::style::transition::AnimatedValue;

/// Each element's animations, and its value in Chrome at each of [`TIMES`] (`low` runs from 0.2 to 0.6, `high` from
/// 0.8 to 1, and the element's own is 0.1).
const CASES: [(&str, [f32; 6]); 7] = [
    (
        "low 1s linear 2s both, high 1s linear 8s",
        [0.2, 0.2, 0.4, 0.6, 0.9, 0.6],
    ),
    (
        "high 1s linear 8s, low 1s linear 2s both",
        [0.2, 0.2, 0.4, 0.6, 0.6, 0.6],
    ),
    (
        "low 1s linear -9s both, high 1s linear 3s",
        [0.6, 0.6, 0.6, 0.9, 0.6, 0.6],
    ),
    (
        "low 1s linear infinite, high 1s linear 3s",
        [0.2, 0.4, 0.4, 0.9, 0.4, 0.4],
    ),
    (
        "low 1s linear 2s both, high 1s linear 8s backwards",
        [0.8, 0.8, 0.8, 0.8, 0.9, 0.6],
    ),
    ("low 1s linear 2s, high 1s linear 8s", [0.1, 0.1, 0.4, 0.1, 0.9, 0.1]),
    (
        "low 1s linear 2s both, high 1s linear 3s forwards",
        [0.2, 0.2, 0.4, 0.9, 1.0, 1.0],
    ),
];
const TIMES: [f64; 6] = [0.0, 0.5, 2.5, 3.5, 8.5, 9.5];

/// A page of [`CASES`], `value` giving the declaration of a number and `css` what it needs besides.
fn page(value: impl Fn(f32) -> String, css: &str) -> Document {
    let [own, a, b, c, d] = [0.1, 0.2, 0.6, 0.8, 1.0].map(value);
    let boxes: String = CASES
        .iter()
        .enumerate()
        .map(|(i, (animation, _))| format!(r#"<div id="c{i}" style="animation: {animation}"></div>"#))
        .collect();
    let html = format!(
        "<html><head><style>{css} body {{ margin: 0 }} div {{ height: 10px; background: #f00; {own} }}
        @keyframes low {{ from {{ {a} }} to {{ {b} }} }} @keyframes high {{ from {{ {c} }} to {{ {d} }} }}
        </style></head><body>{boxes}</body></html>"
    );
    let mut doc = Document::from_html("overlap.html", &html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    doc
}

/// Steps through [`TIMES`], every frame as a fresh one, checking what `read` finds of each element.
fn check(mut doc: Document, name: &str, read: impl Fn(&Document, NodeId) -> f32) {
    for (k, time) in TIMES.into_iter().enumerate() {
        step(&mut doc, |d| d.set_time(time));
        for (i, (animation, want)) in CASES.iter().enumerate() {
            let got = read(&doc, doc.element_by_id(&format!("c{i}")).unwrap());
            assert!(
                (got - want[k]).abs() < 1e-3,
                "{name}, `{animation}` at {time}s: {got}, not {}",
                want[k]
            );
        }
    }
}

#[test]
fn a_later_animation_with_no_effect_yet_leaves_an_earlier_ones() {
    check(page(|v| format!("opacity: {v}"), ""), "opacity", |doc, n| {
        let track = doc.transitions().iter().find(|t| t.node == n);
        match track.map(|t| t.at(doc.time())) {
            Some(AnimatedValue::Opacity(v)) => v,
            None => 0.1,
            v => panic!("{v:?}"),
        }
    });
    let width = |doc: &Document, n| doc.current().unwrap().layout.box_of(n).unwrap().rect.w / 100.0;
    check(page(|v| format!("width: {}px", v * 100.0), ""), "width", width);
    let em = page(|v| format!("font-size: {}px", v * 100.0), "div { width: 1em }");
    check(em, "font-size", width);
    let custom = page(
        |v| format!("--w: {}px", v * 100.0),
        "@property --w { syntax: '<length>'; inherits: false; initial-value: 0px } div { width: var(--w) }",
    );
    check(custom, "a custom property", width);
}

/// Held at an earlier animation's end, the page still has the later one to play, so a host keeps drawing until it's
/// over; and set back, the clock finds the earlier one again.
#[test]
fn a_page_waiting_for_a_later_animation_is_still_animating() {
    let html = "<style>@keyframes low { from { opacity: 0.2 } to { opacity: 0.6 } }
        @keyframes high { from { opacity: 0.8 } to { opacity: 1 } }
        div { height: 10px; animation: low 1s linear both, high 1s linear 3s forwards }</style><div id=a></div>";
    let mut doc = Document::from_html("waiting.html", html);
    let a = doc.element_by_id("a").unwrap();
    doc.update(viewport());
    let opacity = |doc: &Document| match doc.transitions().iter().find(|t| t.node == a).unwrap().at(doc.time()) {
        AnimatedValue::Opacity(v) => v,
        v => panic!("{v:?}"),
    };
    for (time, animating, want) in [
        (2.0, true, 0.6),
        (3.5, true, 0.9),
        (5.0, false, 1.0),
        (2.0, true, 0.6),
        (0.5, true, 0.4),
    ] {
        step(&mut doc, |d| d.set_time(time));
        assert_eq!(doc.is_animating(), animating, "at {time}s");
        assert!((opacity(&doc) - want).abs() < 1e-3, "at {time}s: {}", opacity(&doc));
    }
    // A fresh frame at a time no update has come to is the one the update makes, and leaves the update its work.
    for (time, switches) in [(2.0, false), (3.5, true), (2.0, true)] {
        doc.set_time(time);
        let fresh = doc.frame(viewport()).display_list;
        assert_eq!(doc.update(viewport()) != Damage::None, switches, "at {time}s");
        assert_eq!(doc.current().unwrap().display_list, fresh, "at {time}s");
    }
    step(&mut doc, |d| d.set_time(0.5));
    // Neither its restyle nor a removal while it waits leaves anything behind.
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("color: red")));
    assert!((opacity(&doc) - 0.4).abs() < 1e-3);
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("animation: none")));
    step(&mut doc, |d| d.set_time(3.5));
    assert!(doc.transitions().is_empty() && !doc.is_animating());
}

/// One that follows scrolling takes the property only while its timeline is in its range.
#[test]
fn a_scroll_driven_animation_over_another_gives_way_outside_its_range() {
    let html = r#"<html><head><style>@keyframes low { from { opacity: 0.2 } to { opacity: 0.6 } }
        @keyframes high { from { opacity: 0.8 } to { opacity: 1 } }
        #list { height: 100px; overflow-y: scroll; scroll-timeline: --list } #pad { height: 500px }
        #a { height: 10px; animation: low 1s linear both, high linear; animation-timeline: auto, --list;
            animation-range: normal, 25% 75% }</style></head>
        <body><div id="list"><div id="pad"></div></div><div id="a"></div></body></html>"#;
    let mut doc = Document::from_html("scrolled.html", html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    step(&mut doc, |d| d.set_time(2.0));
    let (list, a) = (doc.element_by_id("list").unwrap(), doc.element_by_id("a").unwrap());
    for (y, want) in [(0.0, 0.6), (200.0, 0.9), (390.0, 0.6), (200.0, 0.9)] {
        step(&mut doc, |d| _ = d.scroll_to(list, (0.0, y)));
        let got = doc.transitions().iter().find(|t| t.node == a).unwrap().at(doc.time());
        let AnimatedValue::Opacity(v) = got else {
            panic!("{got:?}")
        };
        assert!((v - want).abs() < 1e-3, "scrolled {y}: {v}, not {want}");
    }
}

/// How opaque an element with these animations is at each of `times`, gone to in that order, as a fresh frame has it.
fn opacities(animation: &str, times: &[f64]) -> Vec<f32> {
    let html = format!(
        "<html><head><style>div {{ height: 10px; background: #f00; opacity: 0.1; animation: {animation} }}
        @keyframes low {{ from {{ opacity: 0.2 }} to {{ opacity: 0.6 }} }}
        @keyframes high {{ from {{ opacity: 0.8 }} to {{ opacity: 1 }} }}
        </style></head><body><div id=\"a\"></div></body></html>"
    );
    let mut doc = Document::from_html("overlap.html", &html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    let at = |&time: &f64| {
        step(&mut doc, |d| d.set_time(time));
        let node = doc.element_by_id("a").unwrap();
        match doc.transitions().iter().find(|t| t.node == node).map(|t| t.at(time)) {
            Some(AnimatedValue::Opacity(v)) => (v * 1000.0).round() / 1000.0,
            None => 0.1,
            v => panic!("{v:?}"),
        }
    };
    times.iter().map(at).collect()
}

/// The clock can be set back, as a player's seek bar does: an animation that ended without a fill plays again.
#[test]
fn an_animation_that_ended_is_back_when_the_clock_is_set_back() {
    let times = [0.0, 2.5, 4.0, 2.5, 1.0, 2.25, 9.0, 2.5];
    assert_eq!(
        opacities("low 1s linear 2s", &times),
        [0.1, 0.4, 0.1, 0.4, 0.1, 0.3, 0.1, 0.4]
    );
    let times = [9.0, 5.5, 2.5, 5.5];
    assert_eq!(
        opacities("low 1s linear 2s, high 1s linear 5s", &times),
        [0.1, 0.9, 0.4, 0.9]
    );
}

/// One name listed twice is two animations, as in CSS.
#[test]
fn an_animation_listed_twice_plays_twice() {
    let times = [0.0, 1.5, 2.5, 3.5, 4.5, 1.5];
    let twice = "low 1s linear 1s, low 1s linear 3s";
    assert_eq!(opacities(twice, &times), [0.1, 0.4, 0.1, 0.4, 0.1, 0.4]);
}

/// Each of them reports its own start and end, once.
#[test]
fn an_animation_listed_twice_reports_each_once() {
    let html = "<style>div { animation: low 1s linear 1s, low 1s linear 3s }
        @keyframes low { from { opacity: 0.2 } }</style><div id=\"a\"></div>";
    let mut doc = Document::from_html("overlap.html", html);
    doc.set_event_log(true);
    doc.update(viewport());
    let mut seen = Vec::new();
    for i in 0..60 {
        let time = f64::from(i) / 10.0 + 0.05;
        doc.set_time(time);
        // A restyle matches them up with the ones they were.
        let a = doc.element_by_id("a").unwrap();
        doc.set_attr(a, "class", Some(if i % 2 == 0 { "x" } else { "y" }));
        doc.update(viewport());
        seen.extend(doc.animation_events().iter().map(|e| (e.kind, time.floor())));
    }
    use crate::document::AnimationEventKind::{End, Start};
    assert_eq!(seen, [(Start, 1.0), (End, 2.0), (Start, 3.0), (End, 4.0)]);
}

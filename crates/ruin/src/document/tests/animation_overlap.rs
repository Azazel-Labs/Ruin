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

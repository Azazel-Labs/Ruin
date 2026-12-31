//! Scroll-driven animations follow their scroll container's offset, not the clock: scrolling moves their tracks'
//! holds without a restyle, every step drawing as a fresh frame does; and `animation-composition`.

use super::*;
use crate::style::transition::{AnimatedValue, Prim};

/// A list 100 pixels tall and 200 wide of 500 pixels of content (it scrolls 400), with `body` in it after the
/// content's first 300 pixels, and `css` after.
fn page(css: &str, body: &str) -> Document {
    let html = format!(
        r#"<html><head><style>body {{ margin: 0 }}
        @keyframes show {{ from {{ opacity: 0 }} to {{ opacity: 1 }} }}
        .list {{ height: 100px; width: 200px; overflow-y: scroll }}
        .pad {{ height: 300px }} .tail {{ height: 150px }}
        .subject {{ height: 50px; background: #f00 }} {css}</style></head>
        <body><div class="list" id="list"><div class="pad"></div>{body}<div class="tail"></div></div>
        <div id="out" class="subject"></div></body></html>"#
    );
    let mut doc = Document::from_html("scroll-anim.html", &html);
    assert_eq!(doc.diagnostics(), &[], "{css}");
    doc.update(viewport());
    doc
}

fn list(doc: &Document) -> NodeId {
    doc.element_by_id("list").unwrap()
}

/// `id`'s animated opacity now, if an animation has a track of it.
fn opacity(doc: &Document, id: &str) -> Option<f32> {
    let node = doc.element_by_id(id).unwrap();
    let t = doc.transitions().iter().find(|t| t.node == node)?;
    match t.at(doc.time()) {
        AnimatedValue::Opacity(v) => Some(v),
        v => panic!("{v:?}"),
    }
}

fn near(got: Option<f32>, want: f32) -> bool {
    got.is_some_and(|v| (v - want).abs() < 1e-4)
}

fn scroll(doc: &mut Document, y: f32) -> Damage {
    let l = list(doc);
    step(doc, |d| _ = d.scroll_to(l, (0.0, y)))
}

#[test]
fn a_scroll_timeline_follows_its_scroll_container() {
    let mut doc = page(
        ".subject { animation: show linear; animation-timeline: scroll() }",
        r#"<div id="s" class="subject"></div>"#,
    );
    assert!(near(opacity(&doc, "s"), 0.0));
    assert!(!doc.is_animating(), "the clock moves nothing");
    let damage = scroll(&mut doc, 100.0);
    assert!(near(opacity(&doc, "s"), 0.25), "{:?}", opacity(&doc, "s"));
    assert!(
        !matches!(damage, Damage::Full),
        "scrolling patches the list: {damage:?}"
    );
    scroll(&mut doc, 200.0);
    assert!(near(opacity(&doc, "s"), 0.5));
    // The clock doesn't move it.
    step(&mut doc, |d| d.set_time(5.0));
    assert!(near(opacity(&doc, "s"), 0.5));
    // At the very end it shows its end, though it doesn't fill forwards.
    scroll(&mut doc, 400.0);
    assert!(near(opacity(&doc, "s"), 1.0));
    scroll(&mut doc, 0.0);
    assert!(near(opacity(&doc, "s"), 0.0));
    // Outside the list, `scroll()`'s nearest is the root, which the host scrolls: inactive, no effect.
    assert_eq!(opacity(&doc, "out"), None);
}

#[test]
fn durations_and_delays_are_proportions_of_the_range() {
    // 1s of delay and 1s of animation: the first half of the scroll is its delay.
    let mut doc = page(
        "#s { animation: show 1s linear 1s; animation-timeline: scroll() }",
        r#"<div id="s" class="subject"></div>"#,
    );
    scroll(&mut doc, 100.0);
    assert_eq!(opacity(&doc, "s"), Some(1.0), "in its delay, filling nothing: its own");
    scroll(&mut doc, 300.0);
    assert!(near(opacity(&doc, "s"), 0.5));
    // A range of the timeline: from 25% to 75%, filling both ways.
    let mut doc = page(
        "#s { animation: show linear both; animation-timeline: scroll(); animation-range: 25% 75% }",
        r#"<div id="s" class="subject"></div>"#,
    );
    assert!(near(opacity(&doc, "s"), 0.0));
    scroll(&mut doc, 200.0);
    assert!(near(opacity(&doc, "s"), 0.5));
    scroll(&mut doc, 350.0);
    assert!(near(opacity(&doc, "s"), 1.0));
}

#[test]
fn a_view_timeline_follows_its_subject_through_the_scrollport() {
    // The subject is 300 to 350 down the content of a scrollport 100 tall: it comes in at a scroll of 200 and
    // is gone at 350.
    let mut doc = page(
        "#s { animation: show linear both; animation-timeline: view() }
         #c { animation: show linear both; animation-timeline: view(); animation-range: contain }",
        r#"<div id="s" class="subject"></div><div id="c" class="subject"></div>"#,
    );
    assert!(near(opacity(&doc, "s"), 0.0));
    scroll(&mut doc, 275.0);
    assert!(near(opacity(&doc, "s"), 0.5), "{:?}", opacity(&doc, "s"));
    // #c is 350 to 400: wholly in view from 300 to 350.
    scroll(&mut doc, 325.0);
    assert!(near(opacity(&doc, "c"), 0.5), "{:?}", opacity(&doc, "c"));
    scroll(&mut doc, 360.0);
    assert!(near(opacity(&doc, "c"), 1.0));
    let mut doc = page(
        "#i { animation: show linear both; animation-timeline: view(block 10px 20px) }",
        r#"<div id="i" class="subject"></div>"#,
    );
    // Inset: in from 300 - 100 + 20 = 220 to 350 - 10 = 340.
    scroll(&mut doc, 280.0);
    assert!(near(opacity(&doc, "i"), 0.5), "{:?}", opacity(&doc, "i"));
}

#[test]
fn named_timelines_are_found_around_and_through_scopes() {
    // The list names its timeline; an element outside it finds it through the root, which takes in every
    // name, and one in a scope that doesn't take it in finds nothing.
    let mut doc = page(
        ".list { scroll-timeline: --list }
         #out { animation: show linear; animation-timeline: --list }
         #s { animation: show linear; animation-timeline: --view }
         #v { view-timeline: --view }",
        r#"<div id="v" class="subject"><div id="s"></div></div>"#,
    );
    scroll(&mut doc, 200.0);
    assert!(near(opacity(&doc, "out"), 0.5), "{:?}", opacity(&doc, "out"));
    // #s is in #v, whose view timeline it follows: #v is 300 to 350.
    scroll(&mut doc, 275.0);
    assert!(near(opacity(&doc, "s"), 0.5), "{:?}", opacity(&doc, "s"));
    let mut doc = page(
        "#v { scroll-timeline: --list } #wrap { timeline-scope: --list }
         #out { animation: show linear; animation-timeline: --list }",
        r#"<div id="wrap"><div id="v" class="subject"></div></div>"#,
    );
    assert_eq!(
        opacity(&doc, "out"),
        None,
        "the scope keeps it in, and #v doesn't scroll"
    );
    scroll(&mut doc, 200.0);
    assert_eq!(opacity(&doc, "out"), None);
}

#[test]
fn a_timeline_comes_and_goes_with_its_overflow() {
    let mut doc = page(
        "#s { animation: show linear; animation-timeline: scroll() } .short .pad, .short .tail { height: 0 }",
        r#"<div id="s" class="subject"></div>"#,
    );
    let l = list(&doc);
    scroll(&mut doc, 200.0);
    assert!(near(opacity(&doc, "s"), 0.5));
    // Content that fits doesn't scroll: the timeline is inactive.
    step(&mut doc, |d| _ = d.set_class(l, "short", true));
    assert_eq!(opacity(&doc, "s"), None);
    step(&mut doc, |d| _ = d.set_class(l, "short", false));
    assert!(near(opacity(&doc, "s"), 0.0), "{:?}", opacity(&doc, "s"));
    // `none` has no effect, and the clock drives `auto`.
    let s = doc.element_by_id("s").unwrap();
    step(&mut doc, |d| {
        _ = d.set_attr(s, "style", Some("animation-timeline: none"))
    });
    assert_eq!(opacity(&doc, "s"), None);
    step(&mut doc, |d| {
        _ = d.set_attr(s, "style", Some("animation-duration: 2s; animation-timeline: auto"))
    });
    step(&mut doc, |d| d.set_time(1.0));
    assert!(near(opacity(&doc, "s"), 0.5));
    assert!(doc.is_animating());
}

#[test]
fn block_and_inline_follow_the_scroll_containers_writing_mode() {
    let html = r#"<html><head><style>body { margin: 0 }
        @keyframes show { from { opacity: 0 } to { opacity: 1 } }
        #list { width: 100px; height: 100px; overflow: scroll; writing-mode: vertical-lr }
        #wide { width: 300px; height: 300px }
        #b { animation: show linear; animation-timeline: scroll(block) }
        #i { animation: show linear; animation-timeline: scroll(inline) }</style></head>
        <body><div id="list"><div id="b"></div><div id="i"></div><div id="wide"></div></div></body></html>"#;
    let mut doc = Document::from_html("modes.html", html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    let l = list(&doc);
    step(&mut doc, |d| _ = d.scroll_to(l, (100.0, 0.0)));
    assert!(near(opacity(&doc, "b"), 0.5), "block is x: {:?}", opacity(&doc, "b"));
    assert!(near(opacity(&doc, "i"), 0.0));
    step(&mut doc, |d| _ = d.scroll_to(l, (100.0, 200.0)));
    assert!(near(opacity(&doc, "i"), 1.0));
}

#[test]
fn composition_adds_to_the_elements_own_value() {
    let html = r#"<html><head><style>body { margin: 0 }
        @keyframes fade { to { opacity: .25 } }
        @keyframes move { to { transform: translateX(10px) } }
        #a { opacity: .5; animation: fade 1s linear forwards; animation-composition: add }
        #t { transform: translateX(5px); animation: move 1s linear forwards; animation-composition: accumulate }
        </style></head><body><div id="a">a</div><div id="t">t</div></body></html>"#;
    let mut doc = Document::from_html("compose.html", html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    step(&mut doc, |d| d.set_time(2.0));
    assert!(near(opacity(&doc, "a"), 0.75));
    let t = doc.element_by_id("t").unwrap();
    let track = doc.transitions().iter().find(|k| k.node == t).unwrap();
    match track.at(doc.time()) {
        AnimatedValue::Transform(v) => assert_eq!(v.prims(), [Prim::Translate(15.0, 0.0)]),
        v => panic!("{v:?}"),
    }
}

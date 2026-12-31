//! Animation triggers: what `timeline-trigger` and `animation-trigger` do as a page scrolls, each step drawn as a fresh
//! frame draws it. What an animation shows when is what Chrome 159 shows.

use super::*;
use crate::document::AnimationEventKind;
use crate::style::transition::AnimatedValue;

/// A list 100 pixels tall with `#t`, 50 tall, after 300 pixels of it: wholly in view from 250 to 300.
fn page(css: &str) -> Document {
    let html = format!(
        r#"<html><head><style>body {{ margin: 0 }} #s {{ height: 100px; overflow-y: auto; scrollbar-width: none }}
        .pad {{ height: 300px }}
        @keyframes k {{ from {{ opacity: 0.2 }} to {{ opacity: 0.8 }} }}
        #t {{ height: 50px; background: #f00; timeline-trigger: --t view() entry 100% exit 0%;
            animation: k 1s linear both; animation-trigger: --t play }} {css}</style></head>
        <body><div id="s"><div class="pad"></div><div id="t"></div><div class="pad"></div></div></body></html>"#
    );
    let mut doc = Document::from_html("triggers.html", &html);
    assert_eq!(doc.diagnostics(), &[], "{css}");
    doc.update(viewport());
    doc
}

fn node(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// `#t`'s opacity now: its own, 1, when no animation has an effect on it.
fn shown(doc: &Document) -> f32 {
    let n = node(doc, "t");
    let t = doc.transitions().iter().find(|t| t.node == n);
    let v = t.map_or(1.0, |t| match t.at(doc.time()) {
        AnimatedValue::Opacity(v) => v,
        v => panic!("{v:?}"),
    });
    (v * 100.0).round() / 100.0
}

/// Scrolls to `y`, then lets `seconds` pass: what's shown then.
fn after(doc: &mut Document, y: f32, seconds: f64) -> f32 {
    let s = node(doc, "s");
    step(doc, |d| _ = d.scroll_to(s, (0.0, y)));
    let time = doc.time() + seconds;
    step(doc, |d| d.set_time(time));
    shown(doc)
}

#[test]
fn an_animation_waits_for_its_trigger() {
    let mut doc = page("");
    assert_eq!(shown(&doc), 0.2, "it fills backwards");
    assert!(!doc.is_animating());
    assert_eq!(after(&mut doc, 100.0, 3.0), 0.2);
    assert_eq!(after(&mut doc, 275.0, 0.3), 0.38);
    // Out of range does nothing with one action, and it isn't started twice.
    assert_eq!(after(&mut doc, 600.0, 0.2), 0.5);
    assert_eq!(after(&mut doc, 275.0, 5.0), 0.8);
    assert!(!doc.is_animating());
    assert_eq!(after(&mut doc, 0.0, 1.0), 0.8);
    // Done, it plays again the next time.
    assert_eq!(after(&mut doc, 260.0, 0.5), 0.5);
    // With no fill it has no effect until it starts, nor once it's done.
    let mut doc = page("#t { animation-fill-mode: none }");
    assert_eq!(shown(&doc), 1.0);
    assert_eq!(after(&mut doc, 275.0, 0.5), 0.5);
    assert_eq!(after(&mut doc, 275.0, 1.0), 1.0);
}

#[test]
fn leaving_can_reverse_pause_reset_or_replay() {
    let mut doc = page("#t { animation-trigger: --t play-forwards play-backwards }");
    assert_eq!(after(&mut doc, 275.0, 0.5), 0.5);
    assert_eq!(after(&mut doc, 0.0, 0.25), 0.35, "back from where it got to");
    assert_eq!(after(&mut doc, 275.0, 0.25), 0.5);
    assert_eq!(after(&mut doc, 0.0, 2.0), 0.2);
    assert_eq!(after(&mut doc, 275.0, 2.0), 0.8);
    assert_eq!(after(&mut doc, 600.0, 0.5), 0.5);

    let mut doc = page("#t { animation-trigger: --t play pause }");
    assert_eq!(after(&mut doc, 275.0, 0.5), 0.5);
    assert_eq!(after(&mut doc, 0.0, 4.0), 0.5);
    assert!(!doc.is_animating());
    assert_eq!(after(&mut doc, 275.0, 0.25), 0.65);

    let mut doc = page("#t { animation-trigger: --t play reset; animation-fill-mode: none }");
    assert_eq!(after(&mut doc, 275.0, 0.5), 0.5);
    assert_eq!(after(&mut doc, 0.0, 0.1), 1.0);
    assert_eq!(after(&mut doc, 275.0, 0.25), 0.35);

    let mut doc = page("#t { animation-trigger: --t play-once replay }");
    assert_eq!(after(&mut doc, 275.0, 0.75), 0.65);
    assert_eq!(after(&mut doc, 0.0, 0.25), 0.35);

    // Two laps there and back turn round where they are.
    let mut doc =
        page("#t { animation: k 1s linear 2 alternate both; animation-trigger: --t play-forwards play-backwards }");
    assert_eq!(after(&mut doc, 275.0, 1.25), 0.65);
    assert_eq!(after(&mut doc, 0.0, 0.5), 0.65);
    assert_eq!(after(&mut doc, 0.0, 0.25), 0.5);
}

#[test]
fn an_active_range_outlasts_the_activation_range() {
    let mut doc = page("#t { timeline-trigger: --t view() contain / cover; animation-trigger: --t play pause }");
    assert_eq!(after(&mut doc, 245.0, 0.1), 0.2, "partly in view");
    assert_eq!(after(&mut doc, 260.0, 0.25), 0.35);
    assert_eq!(after(&mut doc, 205.0, 0.25), 0.5, "still partly in view");
    assert_eq!(after(&mut doc, 195.0, 1.0), 0.5);
    assert_eq!(after(&mut doc, 225.0, 1.0), 0.5);
}

#[test]
fn one_elements_trigger_plays_anothers_animation_in_its_scope() {
    let html = r#"<html><head><style>body { margin: 0 } #s { height: 100px; overflow-y: auto }
        @keyframes k { from { opacity: 0.2 } to { opacity: 0.8 } }
        .row { height: 200px; trigger-scope: --row } .cue { height: 10px; timeline-trigger: --row view() }
        .box { height: 20px; background: #f00; animation: k 1s linear both; animation-trigger: --row play }
        #t { animation-trigger: --none play }</style></head><body><div id="s">
        <div class="row"><div class="cue"></div><div class="box" id="a"></div></div>
        <div class="row"><div class="cue"></div><div class="box" id="b"></div></div></div>
        <div class="box" id="t"></div></body></html>"#;
    let mut doc = Document::from_html("scope.html", html);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    let at = |doc: &Document, id| {
        let n = node(doc, id);
        match doc.transitions().iter().find(|t| t.node == n).unwrap().at(doc.time()) {
            AnimatedValue::Opacity(v) => (v * 100.0).round() / 100.0,
            _ => unreachable!(),
        }
    };
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!((at(&doc, "a"), at(&doc, "b")), (0.5, 0.2));
    let s = node(&doc, "s");
    step(&mut doc, |d| _ = d.scroll_to(s, (0.0, 150.0)));
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!((at(&doc, "a"), at(&doc, "b"), at(&doc, "t")), (0.8, 0.5, 0.2));
    // A box put in a row whose trigger is active plays at once.
    let row = doc.tree().node(node(&doc, "b")).parent().unwrap();
    step(&mut doc, |d| {
        d.insert_html(row, None, r#"<div class="box" id="c"></div>"#).unwrap();
    });
    step(&mut doc, |d| d.set_time(1.25));
    assert_eq!(at(&doc, "c"), 0.35);
}

#[test]
fn triggers_and_their_animations_come_and_go() {
    let mut doc = page(".off { timeline-trigger: none !important } .free { animation-trigger: none !important }");
    let t = node(&doc, "t");
    assert_eq!(after(&mut doc, 275.0, 0.5), 0.5);
    // A trigger taken away leaves the animation as it was.
    step(&mut doc, |d| _ = d.set_class(t, "off", true));
    assert_eq!(after(&mut doc, 0.0, 0.25), 0.65);
    step(&mut doc, |d| _ = d.set_class(t, "off", false));
    assert_eq!(after(&mut doc, 0.0, 1.0), 0.8);
    // With no trigger named, it plays as any other: from when that was so.
    step(&mut doc, |d| _ = d.set_class(t, "free", true));
    assert_eq!(after(&mut doc, 0.0, 0.5), 0.5);
    step(&mut doc, |d| _ = d.remove(t));
}

#[test]
fn a_view_trigger_on_the_page_itself_is_active() {
    // The host scrolls the page: what waits to come into view shows.
    let html = r#"<html><head><style>@keyframes k { from { opacity: 0 } }
        #t { height: 20px; background: #f00; animation: k 1s linear both; animation-trigger: --t play;
            timeline-trigger: --t view() }</style></head><body><div id="t"></div></body></html>"#;
    let mut doc = Document::from_html("page.html", html);
    doc.update(viewport());
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(shown(&doc), 0.5);
}

#[test]
fn moves_and_events_go_with_it() {
    let mut doc = page(
        "@keyframes up { from { transform: translateY(20px) } to { transform: translateY(0) } }
         #t { animation: up 1s linear both; animation-trigger: --t play-forwards play-backwards }",
    );
    let (s, t) = (node(&doc, "s"), node(&doc, "t"));
    doc.set_event_log(true);
    step(&mut doc, |d| _ = d.scroll_to(s, (0.0, 275.0)));
    let kinds = |doc: &Document| doc.animation_events().iter().map(|e| e.kind).collect::<Vec<_>>();
    assert_eq!(kinds(&doc), [AnimationEventKind::Start]);
    step(&mut doc, |d| d.set_time(0.5));
    let track = doc.transitions().iter().find(|k| k.node == t).unwrap();
    assert!(matches!(track.at(0.5), AnimatedValue::Transform(_)), "{track:?}");
    step(&mut doc, |d| d.set_time(2.0));
    assert_eq!(kinds(&doc), [AnimationEventKind::End]);
}

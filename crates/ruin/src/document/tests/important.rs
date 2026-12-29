use super::*;
use crate::document::AnimationEventKind::{Cancel, End, Iteration, Start};
use crate::style::transition::AnimatedValue;

#[test]
fn overridden_animations_keep_clocks_events_and_pause_without_gpu_tracks() {
    let mut doc = Document::from_html(
        "important.html",
        r#"<style>
        @keyframes fade {from {opacity:0} to {opacity:1}}
        #c {width:20px;height:20px;background:red;animation:fade 2s linear 2}
        #c.blocked {opacity:0.7 !important} #c.paused {animation-play-state:paused}
        </style><div id='c' class='blocked'></div>"#,
    );
    let c = doc.element_by_id("c").unwrap();
    doc.set_event_log(true);
    doc.update(viewport());
    let drain = |d: &mut Document| {
        d.animation_events()
            .iter()
            .map(|e| (e.kind, e.elapsed))
            .collect::<Vec<_>>()
    };
    assert_eq!(drain(&mut doc), [(Start, 0.0)]);
    assert!(doc.transitions().is_empty(), "no dummy rendering tracks");
    assert!(doc.is_animating(), "the host must advance animation events");
    step(&mut doc, |d| d.set_time(1.0));
    step(&mut doc, |d| {
        d.set_class(c, "blocked", false);
    });
    assert_eq!(doc.transitions()[0].start, 0.0);
    assert_eq!(doc.transitions()[0].at(1.0), AnimatedValue::Opacity(0.5));
    assert!(drain(&mut doc).is_empty(), "no restart or cancellation");
    step(&mut doc, |d| {
        d.set_class(c, "blocked", true);
        d.set_class(c, "paused", true);
    });
    step(&mut doc, |d| d.set_time(10.0));
    assert!(drain(&mut doc).is_empty());
    step(&mut doc, |d| {
        d.set_class(c, "paused", false);
    });
    step(&mut doc, |d| d.set_time(11.25));
    assert_eq!(drain(&mut doc), [(Iteration, 2.0)]);
    assert!(doc.transitions().is_empty());
    step(&mut doc, |d| {
        d.set_class(c, "blocked", false);
    });
    assert_eq!(doc.transitions()[0].start, 9.0);
    assert_eq!(doc.transitions()[0].at(11.25), AnimatedValue::Opacity(0.125));
    step(&mut doc, |d| {
        d.set_class(c, "blocked", true);
    });
    step(&mut doc, |d| d.set_time(13.5));
    assert_eq!(drain(&mut doc), [(End, 4.0)]);
    step(&mut doc, |d| {
        d.set_class(c, "blocked", false);
    });
    assert!(doc.transitions().is_empty(), "an ended animation does not restart");
    assert!(drain(&mut doc).is_empty());
}

#[test]
fn user_overrides_restyle_and_transitions_outrank_importance() {
    let mut doc = Document::from_html(
        "user.html",
        "<style>#c {width:20px;height:20px;opacity:0;transition:opacity 2s linear} #c.on {opacity:1 !important}</style><div id='c'></div>",
    );
    let c = doc.element_by_id("c").unwrap();
    doc.update(viewport());
    step(&mut doc, |d| {
        d.set_class(c, "on", true);
    });
    assert_eq!(doc.transitions()[0].at(1.0), AnimatedValue::Opacity(0.5));
    step(&mut doc, |d| d.set_time(2.1));
    step(&mut doc, |d| {
        d.set_stylesheet_with_origin("preferences", "#c {width:40px !important}", Origin::User)
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 40.0);
    step(&mut doc, |d| {
        d.set_stylesheet_with_origin("preferences", "#c {width:40px}", Origin::User)
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 20.0);
}

#[test]
fn fully_overridden_animation_cancels_when_its_name_is_removed() {
    let mut doc = Document::from_html(
        "cancel.html",
        "<style>@keyframes a {to {opacity:0}} #c {animation:a 10s;opacity:1 !important}</style><div id='c'></div>",
    );
    let c = doc.element_by_id("c").unwrap();
    doc.set_event_log(true);
    doc.update(viewport());
    doc.animation_events();
    step(&mut doc, |d| {
        d.set_time(2.0);
        d.set_attr(c, "style", Some("animation:none"));
    });
    let events = doc.animation_events();
    assert_eq!(events.len(), 1);
    assert_eq!((events[0].kind, events[0].elapsed), (Cancel, 2.0));
}

#[test]
fn important_revert_and_generated_content_render_as_the_lower_origin() {
    let page = |animated| {
        format!(
            "<style>body {{margin:0;color:blue}} #c {{width:40px;height:30px;color:red;opacity:0.4;color:revert !important;opacity:revert !important;{}}} #c::before {{content:'author';color:red}} @keyframes a {{from {{color:green;opacity:0}} to {{color:white;opacity:1}}}}</style><div id='c'></div>",
            if animated { "animation:a 2s linear infinite" } else { "" }
        )
    };
    let mut live = Document::from_html("important.html", &page(true));
    let mut reference = Document::from_html("reference.html", &page(false));
    let preference = "#c::before {content:'User' !important;color:blue !important}";
    for doc in [&mut live, &mut reference] {
        doc.set_stylesheet_with_origin("preferences", preference, Origin::User);
        doc.update(viewport());
    }
    for time in [0.0, 0.5, 1.5] {
        step(&mut live, |d| d.set_time(time));
        let a = live.current().unwrap().clone();
        let b = reference.current().unwrap().clone();
        assert_eq!(live.render(&a, 1.0).pixels, reference.render(&b, 1.0).pixels);
        assert!(live.transitions().is_empty());
    }
    step(&mut live, |d| {
        d.set_stylesheet_with_origin("preferences", "#c::before {content:'Other' !important}", Origin::User)
    });
}

#[test]
fn event_subscription_can_begin_while_an_animation_is_overridden() {
    let mut doc = Document::from_html(
        "late.html",
        "<style>@keyframes a {to {opacity:0}} #c {opacity:1 !important;animation:a 2s linear infinite}</style><div id='c'></div>",
    );
    doc.set_event_log(false);
    doc.update(viewport());
    step(&mut doc, |d| d.set_time(0.5));
    doc.set_event_log(true);
    assert!(doc.animation_events().is_empty(), "no retroactive start");
    assert!(doc.is_animating());
    step(&mut doc, |d| d.set_time(2.5));
    let events = doc.animation_events();
    assert_eq!(events.len(), 1);
    assert_eq!((events[0].kind, events[0].elapsed), (Iteration, 2.0));
    doc.set_event_log(false);
    assert!(!doc.is_animating(), "no paint or event work remains");
}

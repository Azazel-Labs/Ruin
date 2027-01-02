use crate::document::*;
use TransitionEventKind::*;

fn viewport() -> Viewport {
    Viewport {
        width: 500.0,
        height: 300.0,
        auto_height: false,
    }
}
fn page(timing: &str) -> (Document, NodeId) {
    let mut page = Document::from_html(
        "transitions.html",
        &format!(
            "<style>#a{{width:30px;height:20px;opacity:0;transition:opacity {timing}}}#a.on{{opacity:1}}</style><div id=parent><div id=a></div></div>"
        ),
    );
    page.set_event_log(true);
    page.update(viewport());
    let node = page.element_by_id("a").unwrap();
    assert!(page.transition_events().is_empty());
    (page, node)
}
fn events(page: &Document) -> Vec<(TransitionEventKind, f32)> {
    page.transition_events().iter().map(|e| (e.kind, e.elapsed)).collect()
}
fn tick(page: &mut Document, time: f64) {
    page.set_time(time);
    page.update(viewport());
}

#[test]
fn idle_updates_between_transitions_report_each_end_once() {
    let (mut doc, node) = page("1s linear");
    for (time, on) in [(2.0, true), (6.0, false)] {
        tick(&mut doc, time);
        assert!(events(&doc).is_empty());
        doc.set_class(node, "on", on);
        doc.update(viewport());
        assert_eq!(events(&doc), [(Run, 0.0), (Start, 0.0)]);
        tick(&mut doc, time + 1.0);
        assert_eq!(events(&doc), [(End, 1.0)]);
        assert_eq!(doc.update(viewport()), Damage::None);
        assert!(events(&doc).is_empty());
        let fresh = doc.frame(viewport());
        assert_eq!(doc.current().unwrap().display_list, fresh.display_list);
    }
}

#[test]
fn lifecycle_delays_negative_offsets_and_zero_duration() {
    for (timing, first, times) in [
        (
            "2s linear 1s",
            vec![(Run, 0.0)],
            vec![(0.5, vec![]), (1.0, vec![(Start, 0.0)]), (3.0, vec![(End, 2.0)])],
        ),
        (
            "2s linear -.5s",
            vec![(Run, 0.5), (Start, 0.5)],
            vec![(1.5, vec![(End, 2.0)])],
        ),
        (
            "0s linear 1s",
            vec![(Run, 0.0)],
            vec![(1.0, vec![(Start, 0.0), (End, 0.0)])],
        ),
        ("0s", vec![], vec![(1.0, vec![])]),
        ("1s linear -2s", vec![], vec![(1.0, vec![])]),
    ] {
        let (mut page, node) = page(timing);
        page.set_attr(node, "class", Some("on"));
        page.update(viewport());
        assert_eq!(events(&page), first, "{timing}");
        for (time, expected) in times {
            tick(&mut page, time);
            assert_eq!(events(&page), expected, "{timing} @ {time}");
        }
        page.update(viewport());
        assert!(events(&page).is_empty());
        assert!(!page.is_animating());
    }
}

#[test]
fn skipped_delay_and_interrupted_reverse_have_exact_lifecycle() {
    let (mut p, n) = page("2s linear 1s");
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    tick(&mut p, 4.0);
    assert_eq!(events(&p), vec![(Start, 0.0), (End, 2.0)]);
    let (mut p, n) = page("2s linear");
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    p.set_time(0.5);
    p.set_attr(n, "class", None);
    p.update(viewport());
    assert_eq!(events(&p), vec![(Cancel, 0.5), (Run, 0.0), (Start, 0.0)]);
    tick(&mut p, 1.0);
    assert_eq!(events(&p), vec![(End, 0.5)]);
}

#[test]
fn cancellation_during_delay_hidden_ancestors_and_removed_targets() {
    let (mut p, n) = page("2s linear 1s");
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    p.set_time(0.25);
    p.set_attr(n, "style", Some("transition:none"));
    p.update(viewport());
    assert_eq!(events(&p), vec![(Cancel, 0.0)]);
    let (mut p, n) = page("2s linear");
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    let parent = p.element_by_id("parent").unwrap();
    p.set_time(0.5);
    p.set_attr(parent, "style", Some("display:none"));
    p.update(viewport());
    assert_eq!(events(&p), vec![(Cancel, 0.5)]);
    assert!(p.media.tracks.is_empty());
    let (mut p, n) = page("2s linear");
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    p.remove(n).unwrap();
    tick(&mut p, 0.5);
    assert_eq!(events(&p), vec![(Cancel, 0.5)]);
    assert_eq!(p.transition_events()[0].node, n);
}

#[test]
fn full_stylesheet_replacement_uses_before_change_values_and_finishes_tracks() {
    let (mut p, n) = page("2s linear");
    p.set_stylesheet("override.css", "#a{opacity:1}");
    p.update(viewport());
    assert_eq!(events(&p), vec![(Run, 0.0), (Start, 0.0)]);
    p.set_time(0.5);
    p.set_stylesheet("override.css", "#a{opacity:0}");
    p.update(viewport());
    assert_eq!(events(&p), vec![(Cancel, 0.5), (Run, 0.0), (Start, 0.0)]);
    assert_eq!(p.media.tracks[0].node, n);
    assert_eq!(p.media.tracks[0].from, AnimatedValue::Opacity(0.25));
    let before = p.current().unwrap().display_list.clone();
    assert_eq!(before, p.frame(viewport()).display_list);
    p.set_time(1.0);
    p.set_stylesheet("override.css", "#a{opacity:0}");
    p.update(viewport());
    assert_eq!(events(&p), vec![(End, 0.5)]);
    assert!(p.media.tracks.is_empty());
}

#[test]
fn subscriptions_are_lazy_and_attaching_does_not_replay() {
    let (mut p, n) = page("2s linear 1s");
    p.set_event_log(false);
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    assert!(p.events.transitions.seen.is_empty());
    assert!(p.events.transitions.next.is_empty());
    p.set_event_log(true);
    tick(&mut p, 1.0);
    assert_eq!(events(&p), vec![(Start, 0.0)]);
    p.set_event_log(false);
    tick(&mut p, 1.5);
    p.set_event_log(true);
    tick(&mut p, 3.0);
    assert_eq!(events(&p), vec![(End, 2.0)]);
    p.set_event_log(false);
    assert!(events(&p).is_empty());
}

#[test]
fn revealing_hidden_elements_does_not_animate_from_the_hidden_style() {
    for full in [false, true] {
        let (mut p, n) = page("2s linear");
        p.set_attr(n, "style", Some("display:none"));
        p.update(viewport());
        p.set_attr(n, "class", Some("on"));
        p.set_attr(n, "style", None);
        if full {
            p.set_stylesheet("extra.css", "body{color:black}");
        }
        p.update(viewport());
        assert!(events(&p).is_empty());
        assert!(p.media.tracks.is_empty());
    }
}

#[test]
fn lifecycle_matches_captured_browser_payloads() {
    let mut actual = Vec::new();
    for (name, timing, steps) in [
        ("delay", "2s linear 1s", vec!["500", "1000", "3000"]),
        ("negative", "2s linear -.5s", vec!["1500"]),
        ("zero", "0s linear 1s", vec!["1000"]),
        ("skip", "2s linear 1s", vec!["4000"]),
        ("cancel-delay", "2s linear 1s", vec!["250", "cancel"]),
        ("cancel-active", "2s linear", vec!["500", "cancel"]),
        ("hide-parent", "2s linear", vec!["500", "hide"]),
        ("remove", "2s linear", vec!["500", "remove"]),
        ("reverse", "2s linear", vec!["500", "reverse"]),
    ] {
        let (mut p, n) = page(timing);
        let mut record = |p: &Document, stage: &str| {
            for e in p.transition_events() {
                let kind = match e.kind {
                    Run => "transitionrun",
                    Start => "transitionstart",
                    End => "transitionend",
                    Cancel => "transitioncancel",
                };
                actual.push(format!("{name}|{stage}|{kind}|{}|{:.6}|", e.property, e.elapsed));
            }
        };
        p.set_attr(n, "class", Some("on"));
        p.update(viewport());
        record(&p, "initial");
        for stage in steps {
            match stage {
                "cancel" => {
                    p.set_attr(n, "style", Some("transition:none"));
                }
                "hide" => {
                    let parent = p.element_by_id("parent").unwrap();
                    p.set_attr(parent, "style", Some("display:none"));
                }
                "remove" => {
                    p.remove(n).unwrap();
                }
                "reverse" => {
                    p.set_attr(n, "class", None);
                }
                time => {
                    p.set_time(time.parse::<f64>().unwrap() / 1000.0);
                }
            }
            p.update(viewport());
            record(&p, stage);
        }
    }
    let expected: Vec<_> = include_str!("../../../../../docs/fixtures/transition-events-oracle.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .collect();
    assert_eq!(actual, expected);
}

#[cfg(feature = "event-trace")]
#[test]
fn independent_observers_pause_without_changing_application_subscription() {
    let (mut p, n) = page("2s linear 1s");
    p.set_event_log(false);
    let early = p.trace_events();
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    let late = p.trace_events();
    assert!(events(&p).is_empty());
    early.set_paused(true);
    tick(&mut p, 1.0);
    early.set_paused(false);
    p.set_event_log(true);
    tick(&mut p, 3.0);
    let kinds = |trace: &EventTrace| {
        trace
            .snapshot_since(None)
            .unwrap()
            .records
            .into_iter()
            .filter_map(|r| match r.event {
                TraceEvent::Transition(e) => Some(e.kind),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&early), vec![Run, End]);
    assert_eq!(kinds(&late), vec![Start, End]);
    assert_eq!(events(&p), vec![(End, 2.0)]);
    early.clear();
    assert!(kinds(&early).is_empty());
    assert_eq!(kinds(&late), vec![Start, End]);
}

#[test]
fn nested_markers_and_effect_inputs_identify_their_real_targets() {
    use crate::fx::effect::{Effect, Frame as EffectFrame, Inputs, Param};
    struct Glow;
    impl Effect for Glow {
        fn params(&self) -> Vec<Param> {
            vec![Param::number("strength", 0.0)]
        }
        fn reach(&self, _: &Inputs<'_>) -> f32 {
            0.0
        }
        fn paint(&self, _: &mut crate::fx::Fx, _: &EffectFrame<'_>) {}
    }
    let mut p = Document::from_html(
        "pseudo.html",
        "<style>#a{effect:glow;--glow-strength:0;transition:--glow-strength 2s linear}#a::before{content:'x';display:list-item}#a::before::marker{content:'m';color:red;transition:color 2s linear}#a.on{--glow-strength:1}#a.on::before::marker{color:blue}</style><div id=a></div>",
    );
    p.register_effect("glow", Glow);
    p.set_event_log(true);
    p.update(viewport());
    let n = p.element_by_id("a").unwrap();
    p.set_attr(n, "class", Some("on"));
    p.update(viewport());
    let all = p.transition_events();
    assert_eq!(all.len(), 4);
    assert!(all.iter().all(|e| e.node == n));
    assert!(
        all.iter()
            .any(|e| e.property.as_ref() == "color" && e.pseudo == crate::style::selector::PseudoElement::BeforeMarker)
    );
    assert!(
        all.iter().any(
            |e| e.property.as_ref() == "--glow-strength" && e.pseudo == crate::style::selector::PseudoElement::None
        )
    );
    tick(&mut p, 2.0);
    assert_eq!(events(&p), vec![(End, 2.0), (End, 2.0)]);
}

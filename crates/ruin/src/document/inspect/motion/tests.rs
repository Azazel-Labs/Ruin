use super::*;
use crate::document::inspect::tests::viewport;

fn opacity(report: &MotionReport) -> f32 {
    match report
        .tracks
        .iter()
        .find(|t| t.track.property == Animatable::Opacity)
        .unwrap()
        .sampled
    {
        AnimatedValue::Opacity(value) => value,
        _ => panic!("opacity track"),
    }
}

#[test]
fn source_snapshots_survive_pending_replacement_and_reports_do_not_mutate_the_page() {
    let mut page = Document::from_html(
        "motion.html",
        "<div id=a style='width:30px;height:20px;animation:fade 2s linear both'></div>",
    );
    let node = page.element_by_id("a").unwrap();
    assert!(page.inspect_motion(node).is_none());
    page.set_stylesheet("motion.css", "@keyframes fade {from{opacity:0}to{opacity:1}}");
    page.set_event_log(true);
    page.update(viewport());
    page.set_time(0.5);
    let frame = page.current().unwrap().display_list.clone();
    let events = page.events().to_vec();
    let animation_events = page.animation_events().to_vec();
    let report = page.inspect_motion(node).unwrap();
    assert!((opacity(&report) - 0.25).abs() < 1e-5);
    assert_eq!(report.animations[0].phase, MotionPhase::Active { iteration: 0 });
    let original = report.animations[0].source.as_ref().unwrap();
    let src = page.sources().get(original.source);
    assert!(src.text[original.span.start as usize..original.span.end as usize].contains("@keyframes fade"));
    assert_eq!(original.frames.len(), 2);
    assert_eq!(page.current().unwrap().display_list, frame);
    assert_eq!(page.events(), events);
    assert_eq!(page.animation_events(), animation_events);
    page.set_stylesheet("motion.css", "@keyframes fade {from{opacity:0.5}to{opacity:1}}");
    let pending = page.inspect_motion(node).unwrap();
    assert_eq!(pending.animations[0].source.as_ref().unwrap().source, original.source);
    assert_eq!(opacity(&pending), opacity(&report));
    page.update(viewport());
    let applied = page.inspect_motion(node).unwrap();
    assert_ne!(applied.animations[0].source.as_ref().unwrap().source, original.source);
    assert!((opacity(&applied) - 0.625).abs() < 1e-5);
    page.remove(node).unwrap();
    assert!(page.inspect_motion(node).is_none());
    // Owned reports remain readable after the live tracks and their original sheet are removed.
    assert_eq!(original.frames.len(), 2);
}

#[test]
fn source_follows_the_selected_layer_and_media_rule() {
    let mut page = Document::from_html(
        "layered.html",
        "<style>@layer base, theme;@layer base{@keyframes fade{from{opacity:.1}to{opacity:.1}}}@layer theme{@media(min-width:600px){@keyframes fade{from{opacity:.8}to{opacity:.8}}}}#a{animation:fade 2s linear both}</style><div id=a></div>",
    );
    let node = page.element_by_id("a").unwrap();
    for (width, expected, written) in [(800.0, 0.8, "opacity:.8"), (400.0, 0.1, "opacity:.1")] {
        page.update(Viewport { width, ..viewport() });
        let report = page.inspect_motion(node).unwrap();
        assert_eq!(opacity(&report), expected);
        let source = report.tracks[0].source.as_ref().unwrap();
        let text = &page.sources().get(source.source).text;
        let rule = &text[source.span.start as usize..source.span.end as usize];
        assert!(rule.starts_with("@keyframes fade"), "{rule}");
        assert!(rule.contains(written), "{rule}");
        assert!(rule.ends_with("}}"), "{rule}");
    }
}

#[test]
fn delays_pause_fill_and_overridden_clocks_are_visible() {
    let mut page = Document::from_html(
        "phases.html",
        "<style>@keyframes fade{from{opacity:0}to{opacity:1}}#a{animation:fade 2s linear 1s 2 alternate both}#b{animation:fade 1s linear;opacity:.7!important}</style><div id=a></div><div id=b></div>",
    );
    page.update(viewport());
    let a = page.element_by_id("a").unwrap();
    let b = page.element_by_id("b").unwrap();
    let report = page.inspect_motion(a).unwrap();
    assert_eq!(report.animations[0].phase, MotionPhase::Before);
    assert_eq!(report.animations[0].elapsed, -1.0);
    assert_eq!(opacity(&report), 0.0);
    let hidden = page.inspect_motion(b).unwrap();
    assert_eq!(hidden.animations.len(), 1);
    assert!(hidden.tracks.is_empty());
    page.set_time(2.0);
    page.set_attr(a, "style", Some("animation-play-state:paused"));
    page.update(viewport());
    let held = page.inspect_motion(a).unwrap();
    page.set_time(20.0);
    let later = page.inspect_motion(a).unwrap();
    assert!(later.animations[0].timing.paused);
    assert_eq!(later.animations[0].elapsed, held.animations[0].elapsed);
    assert_eq!(opacity(&later), opacity(&held));
    assert_eq!(page.inspect_motion(b).unwrap().animations[0].phase, MotionPhase::After);
}

#[test]
fn transitions_report_actual_interrupted_ends_and_generated_targets() {
    let mut page = Document::from_html(
        "transitions.html",
        "<style>#a{opacity:0;transition:opacity 2s linear}#a.on{opacity:1}#a::before{content:'x';display:list-item;animation:ink 1s linear infinite}#a::before::marker{content:'m';animation:ink 1s linear infinite}@keyframes ink{from{color:red}to{color:blue}}</style><div id=a></div>",
    );
    page.update(viewport());
    let a = page.element_by_id("a").unwrap();
    page.set_attr(a, "class", Some("on"));
    page.update(viewport());
    page.set_time(0.5);
    let report = page.inspect_motion(a).unwrap();
    assert!((opacity(&report) - 0.25).abs() < 1e-5);
    assert!(report.tracks[0].source.is_none());
    page.set_attr(a, "class", None);
    page.update(viewport());
    let reversed = page.inspect_motion(a).unwrap();
    assert_eq!(reversed.tracks[0].track.from, AnimatedValue::Opacity(0.25));
    assert_eq!(reversed.tracks[0].track.to, AnimatedValue::Opacity(0.0));
    assert_eq!(reversed.tracks[0].track.duration, 0.5);
    let before = page.tree.generated(a)[0].unwrap();
    let marker = page.tree.generated(before)[2].unwrap();
    for (node, pseudo) in [(before, PseudoElement::Before), (marker, PseudoElement::BeforeMarker)] {
        let report = page.inspect_motion(node).unwrap();
        assert_eq!((report.owner, report.pseudo), (a, pseudo));
        assert_eq!(report.animations.len(), 1);
        assert_eq!(report.tracks.len(), 1);
    }
}

#[test]
fn effect_ramps_report_the_same_sample_as_the_effect() {
    use crate::fx::effect::{Effect, Frame, Inputs, Param, Value};
    struct Glow;
    impl Effect for Glow {
        fn params(&self) -> Vec<Param> {
            vec![Param::number("strength", 0.0)]
        }
        fn reach(&self, _: &Inputs<'_>) -> f32 {
            0.0
        }
        fn paint(&self, _: &mut crate::fx::Fx, _: &Frame<'_>) {}
    }
    let mut page = Document::from_html(
        "effect.html",
        "<style>#a{width:20px;height:20px;effect:glow;--glow-strength:0;transition:--glow-strength 2s linear}#a.on{--glow-strength:1}</style><div id=a></div>",
    );
    page.register_effect("glow", Glow);
    page.update(viewport());
    let a = page.element_by_id("a").unwrap();
    page.set_attr(a, "class", Some("on"));
    page.update(viewport());
    page.set_time(1.0);
    let report = page.inspect_motion(a).unwrap();
    assert_eq!(report.effects.len(), 1);
    assert_eq!(report.effects[0].sampled, Value::Number(0.5));
    assert_eq!(&*report.effects[0].ramp.property, "--glow-strength");
}

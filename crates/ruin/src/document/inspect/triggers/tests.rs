use super::*;
use crate::document::{DeclarationSite, inspect::tests::viewport};
use crate::dom::tree::numbered_alike;
use crate::style::transition::AnimatedValue;

fn page() -> (Document, NodeId) {
    let mut page = Document::from_html("trigger.html", "<div id=a></div>");
    page.set_stylesheet(
        "trigger.css",
        "#a{width:20px;height:20px;opacity:0;transition:opacity 2s linear}#a.on{opacity:1}",
    );
    page.update(viewport());
    let node = page.element_by_id("a").unwrap();
    (page, node)
}

fn declaration<'a>(report: &'a CascadeReport, property: &str) -> &'a crate::document::CascadeDeclaration {
    let path = report.property(property).unwrap();
    &report.declarations[path.steps.iter().rev().find_map(|step| step.declaration).unwrap()]
}

fn written(page: &Document, report: &CascadeReport, property: &str) -> String {
    let DeclarationSite::Sheet { source, span, .. } = declaration(report, property).site else {
        panic!("stylesheet declaration");
    };
    page.sources().get(source).text[span.start as usize..span.end as usize].to_owned()
}

#[test]
fn applied_sources_and_interrupted_endpoints_survive_pending_edits_and_removal() {
    let (mut page, node) = page();
    let capture = page.capture_motion(node).unwrap();
    page.update(viewport());
    page.set_event_log(true);
    page.set_class(node, "on", true);
    page.update(viewport());
    let events = page.events().to_vec();
    let first = capture.snapshot().records[0].clone();
    assert!(written(&page, first.before.as_ref().unwrap(), "opacity").contains("opacity:0"));
    assert!(written(&page, &first.after, "opacity").contains("opacity:1"));
    assert_eq!(page.events(), events);
    page.set_time(0.5);
    page.set_class(node, "on", false);
    page.update(viewport());
    let reversed = capture.snapshot().records[1].clone();
    let TransitionSource::Paint(track) = &reversed.transition else {
        panic!("paint track")
    };
    assert_eq!(track.from, AnimatedValue::Opacity(0.25));
    assert_eq!(track.to, AnimatedValue::Opacity(0.0));
    assert!(written(&page, reversed.before.as_ref().unwrap(), "opacity").contains("opacity:1"));
    page.set_stylesheet("trigger.css", "#a{opacity:.7;transition:opacity 2s linear}");
    assert_eq!(capture.snapshot().records.len(), 2);
    page.update(viewport());
    let third = capture.snapshot().records[2].clone();
    assert!(written(&page, third.before.as_ref().unwrap(), "opacity").contains("opacity:0"));
    assert!(written(&page, &third.after, "opacity").contains("opacity:.7"));
    page.remove(node).unwrap();
    page.update(viewport());
    assert!(!capture.snapshot().baseline_ready);
    assert_eq!(capture.snapshot().records.len(), 3);
    assert!(written(&page, &first.after, "opacity").contains("opacity:1"));
}

#[test]
fn clock_only_updates_share_the_baseline_and_never_backfill_running_tracks() {
    let (mut page, node) = page();
    page.set_class(node, "on", true);
    page.update(viewport());
    let capture = page.capture_motion(node).unwrap();
    page.update(viewport());
    let baseline = lock(&capture.0).before.clone().unwrap();
    let revision = capture.revision();
    for time in [0.2, 0.6, 1.0, 3.0] {
        page.set_time(time);
        page.update(viewport());
        assert!(Arc::ptr_eq(lock(&capture.0).before.as_ref().unwrap(), &baseline));
        assert_eq!(capture.revision(), revision);
        assert!(capture.snapshot().records.is_empty());
    }
    // Capture must not replay a pending edit and misrepresent it as an applied before-style.
    page.set_class(node, "on", false);
    let late = page.capture_motion(node).unwrap();
    page.update(viewport());
    assert!(late.snapshot().records[0].before.is_none());
    assert!(capture.snapshot().records[0].before.is_some());
}

#[test]
fn observing_does_not_change_rendering_damage_or_application_events() {
    let [(mut observed, node), (mut plain, plain_node)] = numbered_alike(|| [page(), page()]);
    let capture = observed.capture_motion(node).unwrap();
    observed.set_event_log(true);
    plain.set_event_log(true);
    observed.update(viewport());
    plain.update(viewport());
    for (time, on) in [(0.0, true), (0.5, false), (1.0, true), (4.0, true)] {
        observed.set_time(time);
        plain.set_time(time);
        observed.set_class(node, "on", on);
        plain.set_class(plain_node, "on", on);
        assert_eq!(observed.update(viewport()), plain.update(viewport()));
        assert_eq!(
            observed.current().unwrap().display_list,
            plain.current().unwrap().display_list
        );
        assert_eq!(observed.events(), plain.events());
        assert_eq!(observed.transition_events(), plain.transition_events());
    }
    assert_eq!(capture.snapshot().records.len(), 3);
}

#[test]
fn histories_are_independent_bounded_thread_safe_and_released_on_drop() {
    fn send_sync<T: Send + Sync>() {}
    fn send<T: Send>() {}
    send::<Document>();
    send_sync::<MotionCapture>();
    send_sync::<MotionTriggerSnapshot>();
    let (mut page, node) = page();
    let capture = page.capture_motion(node).unwrap();
    page.update(viewport());
    for index in 0..40 {
        page.set_time(f64::from(index) * 3.0);
        page.set_class(node, "on", index % 2 == 0);
        page.update(viewport());
    }
    let snapshot = capture.snapshot();
    assert_eq!(snapshot.records.len(), MOTION_TRIGGER_CAPACITY);
    assert_eq!(snapshot.discarded, 8);
    let second = page.capture_motion(node).unwrap();
    page.update(viewport());
    assert!(second.snapshot().records.is_empty());
    assert_eq!(capture.snapshot().records.len(), MOTION_TRIGGER_CAPACITY);
    assert!(capture.is_for(&page, node));
    let other = Document::from_html("other.html", "<div id=a></div>");
    assert!(!capture.is_for(&other, node));
    let weak = Arc::downgrade(&capture.0);
    drop(capture);
    assert!(weak.upgrade().is_none());
    page.update(viewport());
    assert_eq!(lock(&page.motion_captures.observers).len(), 1);
    drop(second);
    page.update(viewport());
    assert!(lock(&page.motion_captures.observers).is_empty());
    assert_eq!(snapshot.records.len(), MOTION_TRIGGER_CAPACITY);
}

#[test]
fn generated_inherited_and_inline_sources_are_captured_without_live_replay() {
    let mut page = Document::from_html(
        "generated.html",
        "<style>#a{color:red}#a::before{content:'x';color:inherit;transition:color 2s linear}</style><div id=a></div>",
    );
    page.update(viewport());
    let owner = page.element_by_id("a").unwrap();
    let node = page.tree.generated(owner)[0].unwrap();
    let capture = page.capture_motion(node).unwrap();
    page.update(viewport());
    page.set_attr(owner, "style", Some("color:blue"));
    page.update(viewport());
    let snapshot = capture.snapshot();
    assert_eq!(snapshot.records.len(), 1);
    let record = &snapshot.records[0];
    assert_eq!(record.after.owner, owner);
    assert!(written(&page, record.before.as_ref().unwrap(), "color").contains("color:red"));
    let after = declaration(&record.after, "color");
    assert_eq!(after.site, DeclarationSite::Inline);
    assert_eq!(after.node, owner);
    let captured = after.resolved.clone();
    page.set_attr(owner, "style", Some("color:green"));
    assert_eq!(declaration(&record.after, "color").resolved, captured);
}

#[test]
fn effect_parameter_ramps_capture_custom_property_and_timing_sources() {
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
    let node = page.element_by_id("a").unwrap();
    let capture = page.capture_motion(node).unwrap();
    page.update(viewport());
    page.set_class(node, "on", true);
    page.update(viewport());
    let snapshot = capture.snapshot();
    assert_eq!(snapshot.records.len(), 1);
    let record = &snapshot.records[0];
    let TransitionSource::Effect(ramp) = &record.transition else {
        panic!("effect ramp")
    };
    assert_eq!(ramp.ramp.from, Value::Number(0.0));
    assert_eq!(ramp.to, Value::Number(1.0));
    assert!(written(&page, record.before.as_ref().unwrap(), "--glow-strength").contains("--glow-strength:0"));
    assert!(written(&page, &record.after, "--glow-strength").contains("--glow-strength:1"));
    assert!(written(&page, &record.after, "transition-duration").contains("2s linear"));
}

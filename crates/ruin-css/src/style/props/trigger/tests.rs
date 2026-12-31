
use super::*;
use crate::style::animation::{RangeName, TimelineTrigger};
use crate::style::token::tokenize;
use crate::style::values::Root;

fn styled(css: &[&str]) -> ComputedStyle {
    let mut s = ComputedStyle::default();
    for c in css {
        let (name, value) = c.split_once(": ").unwrap();
        for d in crate::style::props::parse(name, &tokenize(value)).unwrap() {
            apply(&mut s, &d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
        }
    }
    s
}

#[test]
fn a_timeline_trigger_has_its_ranges() {
    let at = |name, p| RangeEdge::At(Some(name), Length::Percent(p));
    let one = |css: &str| -> Vec<TimelineTrigger> { styled(&[css]).timelines().triggers.each().collect() };
    let t = &one("timeline-trigger: --a view() contain / cover")[0];
    assert_eq!(&*t.name, "--a");
    assert_eq!(
        t.activation,
        (at(RangeName::Contain, 0.0), at(RangeName::Contain, 100.0))
    );
    assert_eq!(t.active, (at(RangeName::Cover, 0.0), at(RangeName::Cover, 100.0)));
    // With no active range, it's the activation range.
    let t = &one("timeline-trigger: --a --scroller 20% 60%, --b scroll()");
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].active, t[0].activation);
    assert_eq!(t[1].activation, (RangeEdge::Normal, RangeEdge::Normal));
    assert!(one("timeline-trigger: none").is_empty());
    // The last of one name.
    let t = one("timeline-trigger: --a view(), --a scroll()");
    assert!(t.len() == 1 && matches!(t[0].source, AnimationTimeline::Scroll(..)));
    for bad in [
        "--a",
        "view() --a",
        "--a view() / cover",
        "--a view() entry exit cover",
        "a view()",
    ] {
        assert!(
            crate::style::props::parse("timeline-trigger", &tokenize(bad)).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn an_animation_names_its_triggers_and_what_they_do() {
    let s = styled(&[
        "animation: a 1s, b 1s, c 1s",
        "animation-trigger: --t play-forwards play-backwards, none, --t play --u pause none reset",
    ]);
    let each: Vec<_> = s.animations.as_ref().unwrap().each().map(|(_, t)| t.trigger).collect();
    assert_eq!(each[0][0].action(true), TriggerAction::PlayForwards);
    assert_eq!(each[0][0].action(false), TriggerAction::PlayBackwards);
    assert!(each[1].is_empty() && each[2].len() == 2);
    assert_eq!(each[2][0].action(false), TriggerAction::None);
    assert_eq!(
        each[2][1].action(true),
        TriggerAction::None,
        "too many actions do nothing"
    );
    // The shorthand resets it.
    let s = styled(&["animation-trigger: --t play", "animation: a 1s"]);
    assert!(
        s.animations
            .as_ref()
            .unwrap()
            .each()
            .next()
            .unwrap()
            .1
            .trigger
            .is_empty()
    );
    assert!(crate::style::props::parse("animation-trigger", &tokenize("--t")).is_err());
    assert!(crate::style::props::parse("animation-trigger", &tokenize("play")).is_err());
}

#[test]
fn an_event_trigger_has_what_activates_it() {
    use TriggerEvent::{Click, KeyPress, PointerLeave};
    let s = styled(&["event-trigger: --a click() keypress(\"a Enter\") / pointerleave(), --b keypress(\" \")"]);
    let t: Vec<_> = s.timelines().events.each().collect();
    assert_eq!(*t[0].1.enter, [Click, KeyPress(["a", "Enter"].map(Arc::from).into())]);
    assert_eq!(t[0].1.exit.as_deref(), Some(&[PointerLeave][..]));
    let key = |k: &str| KeyPress(Arc::from([Arc::from(k)]));
    assert!(t[0].1.enter[1].is(&key("Enter")) && !t[0].1.enter[1].is(&key("b")));
    assert!(t[1].1.enter[0].is(&key(" ")) && KeyPress(Arc::from([])).is(&key("b")));
    assert_eq!(t[1].1.exit, None);
    assert!(
        styled(&["event-trigger-name: --a"])
            .timelines()
            .events
            .each()
            .next()
            .is_none()
    );
    assert!(
        styled(&["event-trigger: --a click()", "event-trigger: none"])
            .timelines
            .is_none()
    );
    for bad in [
        "click()",
        "--a click",
        "--a",
        "--a click() /",
        "--a click(1)",
        "--a keypress(a)",
        "none, --a click()",
    ] {
        assert!(
            crate::style::props::parse("event-trigger", &tokenize(bad)).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_triggers_ranges_have_a_shorthand() {
    let one = |css: &[&str]| styled(css).timelines().triggers.each().next().unwrap();
    let long = one(&["timeline-trigger: --a view() contain / entry 5% exit"]);
    let short = one(&[
        "timeline-trigger: --a view()",
        "timeline-trigger-range: contain / entry 5% exit",
    ]);
    assert_eq!(long, short);
    assert!(crate::style::props::parse("timeline-trigger-range", &tokenize("contain /")).is_err());
}

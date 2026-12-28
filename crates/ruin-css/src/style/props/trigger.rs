//! Parsing CSS Animation Triggers' properties: `animation-trigger`, `timeline-trigger` and its longhands, and
//! `trigger-scope`.

use super::timeline::{dashed, edge, scope, timeline, timeline_name};
use super::*;
use crate::style::animation::{AnimationTimeline, AnimationTrigger, RangeEdge, TriggerAction};

/// Parses `name` into `out` if it's one of this module's properties: `Ok(false)` when it isn't.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    match name {
        "animation-trigger" => out.push(Decl::AnimationTrigger(comma_list(i, triggers)?)),
        "trigger-scope" => out.push(Decl::TriggerScope(scope(i)?)),
        "timeline-trigger-name" => out.push(Decl::TimelineTriggerName(comma_list(i, timeline_name)?)),
        "timeline-trigger-source" => out.push(Decl::TimelineTriggerSource(comma_list(i, timeline)?)),
        "timeline-trigger-activation-range-start" => {
            out.push(Decl::TimelineTriggerActivationStart(comma_list(i, |i| edge(i, false))?));
        }
        "timeline-trigger-activation-range-end" => {
            out.push(Decl::TimelineTriggerActivationEnd(comma_list(i, |i| edge(i, true))?));
        }
        "timeline-trigger-active-range-start" => {
            out.push(Decl::TimelineTriggerActiveStart(comma_list(i, |i| {
                auto_edge(i, false)
            })?));
        }
        "timeline-trigger-active-range-end" => {
            out.push(Decl::TimelineTriggerActiveEnd(comma_list(i, |i| auto_edge(i, true))?));
        }
        "timeline-trigger-activation-range" => {
            let ranges = comma_list(i, activation)?;
            push_activation(out, ranges.iter().copied());
        }
        "timeline-trigger-active-range" => {
            let ranges = comma_list(i, active)?;
            push_active(out, ranges.iter().copied());
        }
        "timeline-trigger" => {
            let list = comma_list(i, trigger)?;
            // `none` alone is `none none normal`.
            out.push(Decl::TimelineTriggerName(list.iter().map(|t| t.0.clone()).collect()));
            out.push(Decl::TimelineTriggerSource(list.iter().map(|t| t.1.clone()).collect()));
            push_activation(out, list.iter().map(|t| t.2));
            push_active(out, list.iter().map(|t| t.3));
        }
        _ => return Ok(false),
    }
    Ok(true)
}

type Activation = (RangeEdge, RangeEdge);
type Active = (Option<RangeEdge>, Option<RangeEdge>);

fn push_activation(out: &mut Vec<Decl>, ranges: impl Iterator<Item = Activation> + Clone) {
    out.push(Decl::TimelineTriggerActivationStart(
        ranges.clone().map(|r| r.0).collect(),
    ));
    out.push(Decl::TimelineTriggerActivationEnd(ranges.map(|r| r.1).collect()));
}

fn push_active(out: &mut Vec<Decl>, ranges: impl Iterator<Item = Active> + Clone) {
    out.push(Decl::TimelineTriggerActiveStart(ranges.clone().map(|r| r.0).collect()));
    out.push(Decl::TimelineTriggerActiveEnd(ranges.map(|r| r.1).collect()));
}

/// The end of a range given only its start, as `animation-range` has it.
fn implied(start: RangeEdge) -> RangeEdge {
    match start {
        RangeEdge::At(Some(name), _) => RangeEdge::At(Some(name), Length::Percent(100.0)),
        _ => RangeEdge::Normal,
    }
}

fn at_slash(i: &mut Input<'_, '_>) -> bool {
    matches!(i.peek(), Some(Tok::Delim('/')))
}

fn activation(i: &mut Input<'_, '_>) -> Option<Activation> {
    let start = edge(i, false)?;
    let end = if i.at_end() || at_slash(i) {
        implied(start)
    } else {
        edge(i, true)?
    };
    Some((start, end))
}

fn auto_edge(i: &mut Input<'_, '_>, end: bool) -> Option<Option<RangeEdge>> {
    if i.eat_ident("auto") {
        return Some(None);
    }
    edge(i, end).map(Some)
}

fn active(i: &mut Input<'_, '_>) -> Option<Active> {
    let start = auto_edge(i, false)?;
    let end = if i.at_end() {
        start.map(implied)
    } else {
        auto_edge(i, true)?
    };
    Some((start, end))
}

/// One `timeline-trigger`: a name, a timeline, and perhaps the ranges it's active in.
#[allow(clippy::type_complexity)]
fn trigger(i: &mut Input<'_, '_>) -> Option<(Option<Arc<str>>, AnimationTimeline, Activation, Active)> {
    let normal = ((RangeEdge::Normal, RangeEdge::Normal), (None, None));
    if i.eat_ident("none") && i.at_end() {
        return Some((None, AnimationTimeline::None, normal.0, normal.1));
    }
    let name = dashed(i)?;
    let source = timeline(i)?;
    if i.at_end() {
        return Some((Some(name), source, normal.0, normal.1));
    }
    let range = activation(i)?;
    if i.at_end() {
        return Some((Some(name), source, range, normal.1));
    }
    if !at_slash(i) {
        return None;
    }
    i.next();
    Some((Some(name), source, range, active(i)?))
}

/// One `animation-trigger` entry: `none`, or names each with what they do.
fn triggers(i: &mut Input<'_, '_>) -> Option<Arc<[AnimationTrigger]>> {
    if i.eat_ident("none") {
        return Some(Arc::from([]));
    }
    let mut out: Vec<AnimationTrigger> = Vec::new();
    while !i.at_end() {
        let name = dashed(i)?;
        let mut actions = Vec::new();
        while !i.at_end() {
            let save = i.pos;
            let Some(a) = i.ident().and_then(|a| TriggerAction::named(&lowercase(a))) else {
                i.pos = save;
                break;
            };
            actions.push(a);
        }
        if actions.is_empty() {
            return None;
        }
        // Of several of one name, the last.
        out.retain(|t| t.name != name);
        out.push(AnimationTrigger {
            name,
            actions: actions.into(),
        });
    }
    (!out.is_empty()).then(|| out.into())
}

#[cfg(test)]
mod tests {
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
}

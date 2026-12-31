//! Parsing CSS Scroll-driven Animations' properties, `animation-composition`, and the `animation` shorthand
//! (which resets `animation-timeline` and `animation-range` but can't set them).

use super::*;
use crate::style::animation::{
    AnimationTimeline, Composite, Inset, RangeEdge, RangeName, Scroller, TimelineAxis, TimelineScope,
};

/// Parses `name` into `out` if it's one of this module's properties: `Ok(false)` when it isn't.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    match name {
        "animation" => {
            let a = animation_shorthand(i)?;
            out.extend([
                Decl::AnimationName(a.name),
                Decl::AnimationDuration(a.duration),
                Decl::AnimationTimingFunction(a.easing),
                Decl::AnimationDelay(a.delay),
                Decl::AnimationIterationCount(a.iterations),
                Decl::AnimationDirection(a.direction),
                Decl::AnimationFillMode(a.fill),
                Decl::AnimationPlayState(a.paused),
                // Reset-only: the shorthand can't set them.
                Decl::AnimationTimeline(Arc::from([AnimationTimeline::Auto])),
                Decl::AnimationRangeStart(Arc::from([RangeEdge::Normal])),
                Decl::AnimationRangeEnd(Arc::from([RangeEdge::Normal])),
                Decl::AnimationTrigger(Arc::from([Arc::from([])])),
            ]);
        }
        "animation-timeline" => out.push(Decl::AnimationTimeline(comma_list(i, timeline)?)),
        "animation-range-start" => out.push(Decl::AnimationRangeStart(comma_list(i, |i| edge(i, false))?)),
        "animation-range-end" => out.push(Decl::AnimationRangeEnd(comma_list(i, |i| edge(i, true))?)),
        "animation-range" => {
            let ranges = comma_list(i, |i| {
                let start = edge(i, false)?;
                let end = match start {
                    _ if !i.at_end() => edge(i, true)?,
                    RangeEdge::At(Some(name), _) => RangeEdge::At(Some(name), Length::Percent(100.0)),
                    _ => RangeEdge::Normal,
                };
                Some((start, end))
            })?;
            out.push(Decl::AnimationRangeStart(ranges.iter().map(|r| r.0).collect()));
            out.push(Decl::AnimationRangeEnd(ranges.iter().map(|r| r.1).collect()));
        }
        "animation-composition" => out.push(Decl::AnimationComposition(comma_list(i, |i| {
            Composite::named(&lowercase(i.ident()?))
        })?)),
        "scroll-timeline-name" => out.push(Decl::ScrollTimelineName(comma_list(i, timeline_name)?)),
        "view-timeline-name" => out.push(Decl::ViewTimelineName(comma_list(i, timeline_name)?)),
        "scroll-timeline-axis" => out.push(Decl::ScrollTimelineAxis(comma_list(i, axis)?)),
        "view-timeline-axis" => out.push(Decl::ViewTimelineAxis(comma_list(i, axis)?)),
        "view-timeline-inset" => out.push(Decl::ViewTimelineInset(comma_list(i, inset)?)),
        "scroll-timeline" => {
            let list = comma_list(i, |i| {
                let name = timeline_name(i)?;
                let axis = if i.at_end() { TimelineAxis::Block } else { axis(i)? };
                Some((name, axis))
            })?;
            out.push(Decl::ScrollTimelineName(list.iter().map(|t| t.0.clone()).collect()));
            out.push(Decl::ScrollTimelineAxis(list.iter().map(|t| t.1).collect()));
        }
        "view-timeline" => {
            let list = comma_list(i, |i| {
                let name = timeline_name(i)?;
                let (mut a, mut n) = (None, None);
                while !i.at_end() {
                    if a.is_none()
                        && let Some(x) = axis(i)
                    {
                        a = Some(x);
                    } else if n.is_none() {
                        n = Some(inset(i)?);
                    } else {
                        return None;
                    }
                }
                Some((name, a.unwrap_or_default(), n.unwrap_or([None, None])))
            })?;
            out.push(Decl::ViewTimelineName(list.iter().map(|t| t.0.clone()).collect()));
            out.push(Decl::ViewTimelineAxis(list.iter().map(|t| t.1).collect()));
            out.push(Decl::ViewTimelineInset(list.iter().map(|t| t.2).collect()));
        }
        "timeline-scope" => {
            out.push(Decl::TimelineScope(scope(i)?));
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// `none`, `all` or the names an element scopes.
pub(super) fn scope(i: &mut Input<'_, '_>) -> Result<TimelineScope, Option<DeclError>> {
    Ok(if i.eat_ident("none") {
        TimelineScope::None
    } else if i.eat_ident("all") {
        TimelineScope::All
    } else {
        TimelineScope::Names(comma_list(i, dashed)?)
    })
}

/// A `<dashed-ident>`, `--` and all.
pub(super) fn dashed(i: &mut Input<'_, '_>) -> Option<Arc<str>> {
    let s = i.ident()?;
    let name = crate::style::token::name_value(s);
    (name.starts_with("--") && name.len() > 2).then(|| Arc::from(name.as_ref()))
}

/// `none` or a `<dashed-ident>`.
pub(super) fn timeline_name(i: &mut Input<'_, '_>) -> Option<Option<Arc<str>>> {
    if i.eat_ident("none") {
        return Some(None);
    }
    dashed(i).map(Some)
}

fn axis(i: &mut Input<'_, '_>) -> Option<TimelineAxis> {
    let save = i.pos;
    let a = i.ident().and_then(|s| TimelineAxis::named(&lowercase(s)));
    if a.is_none() {
        i.pos = save;
    }
    a
}

/// One or two of `auto` and `<length-percentage>`: a view timeline's start and end insets.
fn inset(i: &mut Input<'_, '_>) -> Option<Inset> {
    let side = |i: &mut Input<'_, '_>| -> Option<Option<Length>> {
        if i.eat_ident("auto") {
            Some(None)
        } else {
            i.length().map(Some)
        }
    };
    let start = side(i)?;
    let save = i.pos;
    let end = match side(i) {
        Some(end) => end,
        None => {
            i.pos = save;
            start
        }
    };
    Some([start, end])
}

/// An `animation-timeline` entry.
pub(super) fn timeline(i: &mut Input<'_, '_>) -> Option<AnimationTimeline> {
    match i.peek()? {
        Tok::Function(f) => {
            let f = lowercase(f);
            i.next();
            let mut args = i.args()?;
            let t = match f.as_ref() {
                "scroll" => {
                    let (mut scroller, mut a) = (None, None);
                    while !args.at_end() {
                        let word = lowercase(args.ident()?);
                        match word.as_ref() {
                            "nearest" if scroller.is_none() => scroller = Some(Scroller::Nearest),
                            "root" if scroller.is_none() => scroller = Some(Scroller::Root),
                            "self" if scroller.is_none() => scroller = Some(Scroller::Own),
                            w if a.is_none() => a = Some(TimelineAxis::named(w)?),
                            _ => return None,
                        }
                    }
                    AnimationTimeline::Scroll(scroller.unwrap_or_default(), a.unwrap_or_default())
                }
                "view" => {
                    let (mut a, mut n) = (None, None);
                    while !args.at_end() {
                        if a.is_none()
                            && let Some(x) = axis(&mut args)
                        {
                            a = Some(x);
                        } else if n.is_none() {
                            n = Some(inset(&mut args)?);
                        } else {
                            return None;
                        }
                    }
                    AnimationTimeline::View(a.unwrap_or_default(), n.unwrap_or([None, None]))
                }
                _ => return None,
            };
            Some(t)
        }
        Tok::Ident(s) => match lowercase(s).as_ref() {
            "auto" => {
                i.next();
                Some(AnimationTimeline::Auto)
            }
            "none" => {
                i.next();
                Some(AnimationTimeline::None)
            }
            _ => dashed(i).map(AnimationTimeline::Named),
        },
        _ => None,
    }
}

/// An `animation-range-start` (or, with `end`, `-end`) entry: `normal`, a length-percentage into the timeline, or
/// a named range with an offset into it (0% for a start without one, 100% for an end).
pub(super) fn edge(i: &mut Input<'_, '_>, end: bool) -> Option<RangeEdge> {
    if i.eat_ident("normal") {
        return Some(RangeEdge::Normal);
    }
    if let Some(l) = i.length() {
        return Some(RangeEdge::At(None, l));
    }
    let name = RangeName::named(&lowercase(i.ident()?))?;
    let offset = i.length().unwrap_or(Length::Percent(if end { 100.0 } else { 0.0 }));
    Some(RangeEdge::At(Some(name), offset))
}

//! Keyframe animations of custom properties: a registered one's keyframes interpolate by its syntax, an
//! unregistered one's flip halfway. They aren't drawn by the renderers: their values at the clock's time restyle
//! their elements (see `crate::document::property`), so whatever reads them with `var()` follows. Keyframes of the
//! font's properties run the same way.

use std::sync::Arc;

use crate::dom::NodeId;
use crate::style::animation::{Animation, Keyframes, Timing};
use crate::style::property::{Item, Registry, Value, keyframe_told, keyframe_value};
use crate::style::props::{Decl, FontSizeValue};
use crate::style::sheet::Declaration;
use crate::style::transition::{AnimatedFont, Easing, FontAxes};
use crate::style::values::LengthCtx;

use super::timeline::Timeline;

/// One element's keyframe animation of one custom property.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CustomTrack {
    pub node: NodeId,
    /// The custom property's name, `--` and all.
    pub name: Arc<str>,
    /// Its `@keyframes` rule's name.
    animation: Arc<str>,
    /// Which one of that name it is (see [`Timeline::nth`]).
    nth: u32,
    /// The animation's timing (its delay, iterations, direction, fill and where it's held); its stops are
    /// `stops`.
    timing: Animation,
    start: f64,
    duration: f32,
    /// Offset, value and easing, in order of offset: `None` where the element has no value of its own (an
    /// unregistered property it doesn't set), which leaves it unset.
    stops: Arc<[(f32, Option<Value>, Easing)]>,
    /// The attribute that told one of them, if one did, so that what it comes to on the way gives no URL.
    pub told: Option<Arc<str>>,
}

impl CustomTrack {
    /// The tracks `keyframes` (named `name`, played with `timing` on `timeline`) gives `node`, one per custom
    /// property they set, appended to `out`, after those
    /// earlier animations gave: the last with a value is the one sampled.
    /// `custom` is the element's custom properties without samples, `ctx` its lengths.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn of(
        node: NodeId,
        name: &Arc<str>,
        keyframes: &Keyframes,
        timing: &Timing,
        timeline: &Timeline,
        registry: &Registry,
        custom: &[(Arc<str>, Arc<str>)],
        ctx: &LengthCtx,
        out: &mut Vec<CustomTrack>,
    ) {
        let mut names: Vec<&Arc<str>> = Vec::new();
        for frame in &keyframes.frames {
            for d in frame.declarations.iter().filter(|d| !d.important) {
                if let Decl::Custom(n, _) = &d.decl
                    && !names.contains(&n)
                {
                    names.push(n);
                }
            }
        }
        for property in names {
            let registration = registry.get(property).map(|r| &**r);
            let mut stops: Vec<(f32, Option<Value>, Easing)> = Vec::new();
            let mut told = None;
            for frame in &keyframes.frames {
                let set = frame.declarations.iter().rev().find_map(|d| match &d.decl {
                    Decl::Custom(n, v) if !d.important && n == property => Some(v),
                    _ => None,
                });
                let Some(value) = set.and_then(|text| keyframe_value(registration, text, custom, ctx)) else {
                    continue;
                };
                told = told.or_else(|| keyframe_told(set?, custom));
                stops.push((
                    frame.offset,
                    Some(value),
                    frame.easing.clone().unwrap_or_else(|| timing.easing.clone()),
                ));
            }
            if stops.is_empty() {
                continue;
            }
            let own = custom.iter().rev().find(|(n, _)| n == property).map(|(_, text)| text);
            told = told.or_else(|| keyframe_told(own?, &[]));
            let own = own.and_then(|text| keyframe_value(registration, text, &[], ctx));
            Self::push(node, property.clone(), name, timing, timeline, stops, own, told, out);
        }
    }

    /// The track of `font-size` `keyframes` gives `node`, if they set it, as [`CustomTrack::of`]: its sizes in
    /// pixels, `size` computing a keyframe's on the element, and `own` the element's own.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn font_size(
        node: NodeId,
        name: &Arc<str>,
        keyframes: &Keyframes,
        timing: &Timing,
        timeline: &Timeline,
        own: f32,
        size: impl Fn(&FontSizeValue) -> f32,
        out: &mut Vec<CustomTrack>,
    ) {
        let px = |v: f32| Value::One(Item::Length(v.max(0.0)));
        let stops: Vec<_> = keyframes
            .frames
            .iter()
            .filter_map(|frame| {
                let v = frame.declarations.iter().rev().find_map(|d| match &d.decl {
                    Decl::FontSize(v) if !d.important => Some(v),
                    _ => None,
                })?;
                Some((
                    frame.offset,
                    Some(px(size(v))),
                    frame.easing.clone().unwrap_or_else(|| timing.easing.clone()),
                ))
            })
            .collect();
        if !stops.is_empty() {
            let property = Arc::from(AnimatedFont::Size.name());
            Self::push(node, property, name, timing, timeline, stops, Some(px(own)), None, out);
        }
    }

    /// The tracks of the font's other properties `keyframes` gives `node`, as [`CustomTrack::font_size`]: `value` is what
    /// a keyframe's declaration computes to on the element, and `own` the element's.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn font_axes(
        node: NodeId,
        name: &Arc<str>,
        keyframes: &Keyframes,
        timing: &Timing,
        timeline: &Timeline,
        own: impl Fn() -> FontAxes,
        value: impl Fn(&Decl) -> FontAxes,
        out: &mut Vec<CustomTrack>,
    ) {
        for &f in AnimatedFont::ALL.iter().filter(|&&f| f != AnimatedFont::Size) {
            let set = |d: &&Declaration| !d.important && AnimatedFont::of_decl(&d.decl) == Some(f);
            let stops: Vec<_> = keyframes
                .frames
                .iter()
                .filter_map(|frame| {
                    let d = frame.declarations.iter().rev().find(set)?;
                    let easing = frame.easing.clone().unwrap_or_else(|| timing.easing.clone());
                    Some((frame.offset, Some(value(&d.decl).value(f)), easing))
                })
                .collect();
            if !stops.is_empty() {
                let own = Some(own().value(f));
                Self::push(node, f.name().into(), name, timing, timeline, stops, own, None, out);
            }
        }
    }

    /// Puts `stops` (`own` at the ends they leave out) in order and the track in `out`.
    #[allow(clippy::too_many_arguments)]
    fn push(
        node: NodeId,
        property: Arc<str>,
        name: &Arc<str>,
        timing: &Timing,
        timeline: &Timeline,
        mut stops: Vec<(f32, Option<Value>, Easing)>,
        own: Option<Value>,
        told: Option<Arc<str>>,
        out: &mut Vec<CustomTrack>,
    ) {
        // In order, a later keyframe at the same offset winning; missing ends are the element's own value.
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        stops.reverse();
        stops.dedup_by(|later, earlier| later.0 == earlier.0);
        stops.reverse();
        if stops[0].0 > 0.0 {
            stops.insert(0, (0.0, own.clone(), timing.easing.clone()));
        }
        if stops[stops.len() - 1].0 < 1.0 {
            stops.push((1.0, own, timing.easing.clone()));
        }
        out.push(CustomTrack {
            node,
            name: property,
            animation: name.clone(),
            nth: timeline.nth,
            timing: Animation {
                name: name.clone(),
                delay: timing.delay,
                stops: Arc::from([]),
                iterations: timing.iterations,
                direction: timing.direction,
                fill: timing.fill,
                held: timeline.held,
                size: None,
            },
            start: timeline.start,
            duration: timing.duration,
            stops: stops.into(),
            told,
        });
    }

    /// Its value at `time`: `None` when it has no effect then (before its start without a backwards fill, after
    /// its end without a forwards one), or where the element has no value of its own.
    pub fn at(&self, time: f64) -> Option<Value> {
        let elapsed = self.timing.held.map_or(time - self.start, f64::from);
        let (p, before) = self.timing.position(elapsed, self.duration)?;
        let stops = &self.stops;
        let k = stops
            .iter()
            .rposition(|s| s.0 <= p)
            .unwrap_or(0)
            .min(stops.len().saturating_sub(2));
        let (a, b) = (&stops[k], &stops[(k + 1).min(stops.len() - 1)]);
        let span = b.0 - a.0;
        let t = if span > 0.0 { (p - a.0) / span } else { 1.0 };
        let t = AnimatedFont::stepped(&self.name, a.2.at_with_before(t, before));
        match (&a.1, &b.1) {
            (Some(x), Some(y)) => Some(x.mix_or_flip(y, t)),
            // A side the element has no value for flips halfway too.
            (x, y) => {
                if t < 0.5 {
                    x.clone()
                } else {
                    y.clone()
                }
            }
        }
    }

    /// Whether its value can still change with the clock: it isn't paused, and hasn't ended.
    pub fn moving(&self, time: f64) -> bool {
        self.timing.held.is_none() && time - self.start < self.timing.length(self.duration)
    }

    /// Takes the start and hold of its animation's timeline again, after a restart.
    pub(super) fn follow(&mut self, timeline: &Timeline) {
        if timeline.node == self.node && timeline.is(&self.animation, self.nth) {
            self.start = timeline.start;
            self.timing.held = timeline.held;
        }
    }
}

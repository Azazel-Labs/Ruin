//! Keyframe animations: `@keyframes` rules and the `animation-*` properties that play them. Like a transition, a
//! running animation is a [`crate::style::transition::Track`] the renderers evaluate at the frame's time, so it plays
//! without style, layout or paint running again.

mod important;
mod parts;
mod timeline;
mod trigger;
pub use important::Important;
pub(crate) use timeline::cycled;
pub use timeline::{
    AnimationTimeline, Composite, Inset, RangeEdge, RangeName, Scroller, TimelineAxis, TimelineScope, Timelines,
};
pub use trigger::{
    AnimationTrigger, EventSource, EventTriggers, TimelineTrigger, TimelineTriggers, TriggerAction, TriggerEvent,
};

use std::borrow::Cow;
use std::sync::Arc;

use crate::style::computed::ComputedStyle;
use crate::style::props::{self, Decl};
use crate::style::sheet::Declaration;
use crate::style::token::tokenize;
use crate::style::transition::{Animatable, AnimatedValue, AnimatedValues, Easing, Ops, compose, transform_stops};
use crate::style::values::{Root, TransformFn};

/// `animation-direction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Direction {
    #[default]
    Normal,
    Reverse,
    /// Forward, then backward, and so on.
    Alternate,
    AlternateReverse,
}

impl Direction {
    pub fn named(name: &str) -> Option<Direction> {
        Some(match name {
            "normal" => Direction::Normal,
            "reverse" => Direction::Reverse,
            "alternate" => Direction::Alternate,
            "alternate-reverse" => Direction::AlternateReverse,
            _ => return None,
        })
    }

    /// Its number, as paint.wgsl reads it.
    pub fn index(self) -> u32 {
        self as u32
    }
}

/// `animation-fill-mode`: whether the animation's values hold before it starts (backwards) and after it ends
/// (forwards).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fill {
    #[default]
    None,
    Forwards,
    Backwards,
    Both,
}

impl Fill {
    pub fn named(name: &str) -> Option<Fill> {
        Some(match name {
            "none" => Fill::None,
            "forwards" => Fill::Forwards,
            "backwards" => Fill::Backwards,
            "both" => Fill::Both,
            _ => return None,
        })
    }

    pub fn backwards(self) -> bool {
        matches!(self, Fill::Backwards | Fill::Both)
    }

    pub fn forwards(self) -> bool {
        matches!(self, Fill::Forwards | Fill::Both)
    }

    /// Its number, as paint.wgsl reads it: bit 0 backwards, bit 1 forwards.
    pub fn bits(self) -> u32 {
        u32::from(self.backwards()) | u32::from(self.forwards()) << 1
    }
}

/// The `animation-*` longhands: each a list, the others' repeated to as long as the names' (as CSS has it).
#[derive(Clone, Debug, PartialEq)]
pub struct Animations {
    /// `None` for a `none` entry (which plays nothing but still takes its place in the lists).
    pub name: Arc<[Option<Arc<str>>]>,
    /// Seconds, none negative.
    pub duration: Arc<[f32]>,
    pub easing: Arc<[Easing]>,
    /// Seconds; negative starts partway.
    pub delay: Arc<[f32]>,
    /// How many times it plays, perhaps a fraction; `f32::INFINITY` for `infinite`.
    pub iterations: Arc<[f32]>,
    pub direction: Arc<[Direction]>,
    pub fill: Arc<[Fill]>,
    /// `animation-play-state: paused`.
    pub paused: Arc<[bool]>,
    /// `animation-timeline`: the clock (`auto`) or a scroll-driven timeline.
    pub timeline: Arc<[AnimationTimeline]>,
    /// `animation-range-start` and `animation-range-end`.
    pub range_start: Arc<[RangeEdge]>,
    pub range_end: Arc<[RangeEdge]>,
    /// `animation-composition`.
    pub composition: Arc<[Composite]>,
    /// `animation-trigger`: an empty entry is `none`.
    pub trigger: Arc<[Arc<[AnimationTrigger]>]>,
}

/// How one animation plays.
#[derive(Clone, Debug, PartialEq)]
pub struct Timing {
    /// Seconds, one iteration.
    pub duration: f32,
    /// Seconds from when it's applied to its start; negative starts partway.
    pub delay: f32,
    /// The easing between keyframes that don't give their own.
    pub easing: Easing,
    pub iterations: f32,
    pub direction: Direction,
    pub fill: Fill,
    pub paused: bool,
    /// What it follows: the clock, or scrolling.
    pub timeline: AnimationTimeline,
    /// The part of a scroll-driven timeline it plays over, from start to end.
    pub range: (RangeEdge, RangeEdge),
    /// How its keyframes combine with the element's own value.
    pub composite: Composite,
    /// What starts and stops it, rather than its being applied, if there's anything.
    pub trigger: Arc<[AnimationTrigger]>,
}

impl Default for Timing {
    /// Nothing at all, for no time.
    fn default() -> Timing {
        Timing {
            duration: 0.0,
            delay: 0.0,
            easing: Easing::EASE,
            iterations: 1.0,
            direction: Direction::Normal,
            fill: Fill::None,
            paused: false,
            timeline: AnimationTimeline::Auto,
            range: (RangeEdge::Normal, RangeEdge::Normal),
            composite: Composite::Replace,
            trigger: Arc::from([]),
        }
    }
}

impl Animations {
    /// The initial value, `none`: nothing plays.
    pub fn initial() -> Animations {
        Animations {
            name: Arc::from([None]),
            duration: Arc::from([0.0]),
            easing: Arc::from([Easing::EASE]),
            delay: Arc::from([0.0]),
            iterations: Arc::from([1.0]),
            direction: Arc::from([Direction::Normal]),
            fill: Arc::from([Fill::None]),
            paused: Arc::from([false]),
            timeline: Arc::from([AnimationTimeline::Auto]),
            range_start: Arc::from([RangeEdge::Normal]),
            range_end: Arc::from([RangeEdge::Normal]),
            composition: Arc::from([Composite::Replace]),
            trigger: Arc::from([Arc::from([])]),
        }
    }

    /// Each animation that plays something: its name and timing, in the order of the names (a later one wins
    /// a property both animate).
    pub fn each(&self) -> impl Iterator<Item = (&Arc<str>, Timing)> + '_ {
        self.name.iter().enumerate().filter_map(|(i, name)| {
            let name = name.as_ref()?;
            Some((
                name,
                Timing {
                    duration: cycled(&self.duration, i, 0.0).max(0.0),
                    delay: cycled(&self.delay, i, 0.0),
                    easing: cycled(&self.easing, i, Easing::EASE),
                    iterations: cycled(&self.iterations, i, 1.0).max(0.0),
                    direction: cycled(&self.direction, i, Direction::Normal),
                    fill: cycled(&self.fill, i, Fill::None),
                    paused: cycled(&self.paused, i, false),
                    timeline: cycled(&self.timeline, i, AnimationTimeline::Auto),
                    range: (
                        cycled(&self.range_start, i, RangeEdge::Normal),
                        cycled(&self.range_end, i, RangeEdge::Normal),
                    ),
                    composite: cycled(&self.composition, i, Composite::Replace),
                    trigger: cycled(&self.trigger, i, Arc::from([])),
                },
            ))
        })
    }
}

/// A `@keyframes` rule: its keyframes as written, in order, each offset of a selector list on its own.
#[derive(Clone, Debug)]
pub struct Keyframes {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    pub name: Arc<str>,
    pub frames: Vec<Keyframe>,
    /// Where the rule is written.
    pub span: crate::dom::Span,
    /// Authored source retained only by development inspection builds.
    #[cfg(feature = "inspect")]
    pub source: KeyframeSource,
}

/// Immutable authored rule snapshot; pending stylesheet edits cannot relabel running tracks.
#[cfg(feature = "inspect")]
#[derive(Clone, Debug)]
pub struct KeyframeSource {
    pub source: crate::dom::SourceId,
    pub span: crate::dom::Span,
    pub frames: Arc<[Keyframe]>,
}

/// By hand, as only a build with the feature `inspect` has a `source`, which the rest says.
impl crate::style::compiled::wire::Wire for Keyframes {
    fn write(&self, w: &mut crate::style::compiled::wire::Writer<'_>) {
        self.span.write(w);
        self.media.write(w);
        self.layer.write(w);
        self.name.write(w);
        self.frames.write(w);
    }
    fn read(r: &mut crate::style::compiled::wire::Reader<'_>) -> Self {
        let span = <_>::read(r);
        let (media, layer, name) = <_>::read(r);
        let frames = Vec::<Keyframe>::read(r);
        Keyframes {
            media,
            layer,
            name,
            #[cfg(feature = "inspect")]
            source: KeyframeSource {
                source: <_>::read(r),
                span,
                frames: frames.clone().into(),
            },
            frames,
            span,
        }
    }
}

/// One keyframe of a `@keyframes` rule.
#[derive(Clone, Debug)]
pub struct Keyframe {
    /// 0 to 1: `from` is 0, `to` 1.
    pub offset: f32,
    /// What it sets: properties Ruin animates (the others were reported and left out), and an
    /// `animation-timing-function` that's each element's own to work out ([`Keyframes::eased`]).
    pub declarations: Arc<[Declaration]>,
    /// Its `animation-timing-function`: the easing from it to the next keyframe. `None` as well for one with a
    /// `var()` or a CSS-wide keyword, which is in `declarations`.
    pub easing: Option<Easing>,
}

/// Whether `d` is an `animation-timing-function` that can't be known without an element.
pub(crate) fn pending_easing(d: &Decl) -> bool {
    matches!(d, Decl::Pending { name, .. } | Decl::Wide(name, _) if *name == "animation-timing-function")
}

impl Keyframes {
    /// These keyframes with the easings that have a `var()` or a CSS-wide keyword worked out for an element
    /// whose style is `style` (its parent's `parent`). One that comes to no easing leaves the animation's own,
    /// as if the keyframe gave none. A custom property has the element's own value, not one an animation gives it.
    /// Borrowed when there are none to work out, as for most.
    pub fn eased(
        &self,
        style: &ComputedStyle,
        parent: &ComputedStyle,
        environment: &crate::style::media::Environment,
    ) -> Cow<'_, Keyframes> {
        let pending = |f: &Keyframe| f.declarations.iter().rposition(|d| pending_easing(&d.decl));
        if self.frames.iter().all(|f| pending(f).is_none()) {
            return Cow::Borrowed(self);
        }
        let own = style.custom_base.as_ref().map(|custom| ComputedStyle {
            custom: custom.clone(),
            ..style.clone()
        });
        let style = own.as_ref().unwrap_or(style);
        let mut keyframes = self.clone();
        for frame in &mut keyframes.frames {
            if let Some(d) = pending(frame) {
                frame.easing = frame_easing(&frame.declarations[d].decl, style, parent, environment);
            }
        }
        Cow::Owned(keyframes)
    }
}

/// The easing `d`, a [`pending_easing`], gives an element whose style is `style`.
fn frame_easing(
    d: &Decl,
    style: &ComputedStyle,
    parent: &ComputedStyle,
    environment: &crate::style::media::Environment,
) -> Option<Easing> {
    match d {
        Decl::AnimationTimingFunction(list) => list.first().cloned(),
        // Not an inherited property, so only `inherit` is the parent's.
        Decl::Wide(_, props::CssWide::Inherit) => match &parent.animations {
            Some(a) => a.easing.first().cloned(),
            None => Some(Easing::EASE),
        },
        Decl::Wide(..) => Some(Easing::EASE),
        Decl::Pending { name, value } => {
            let text = crate::style::cascade::functions::substitute_all(value, style, environment)?;
            let decls = props::parse(name, &tokenize(&text)).ok()?;
            frame_easing(decls.first()?, style, parent, environment)
        }
        _ => None,
    }
}

/// One keyframe of one property, its value worked out for an element: what a renderer mixes between.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    /// 0 to 1.
    pub offset: f32,
    pub value: AnimatedValue,
    /// The easing from it to the next stop.
    pub easing: Easing,
}

/// A property's keyframes as an element plays them, and how: what a [`crate::style::transition::Track`] of an
/// animation holds.
#[derive(Clone, Debug)]
pub struct Animation {
    /// Its `@keyframes` rule's name.
    pub name: Arc<str>,
    /// Seconds from when it's applied (or restarted) to its start.
    pub delay: f32,
    /// In order of offset, from 0 to 1 (missing ends are the element's own value).
    pub stops: Arc<[Stop]>,
    pub iterations: f32,
    pub direction: Direction,
    pub fill: Fill,
    /// While it's paused (`animation-play-state: paused`), how far from its start it's held, in seconds
    /// (negative in its delay).
    pub held: Option<f32>,
    /// For a transform whose keyframes have percentages, the size of the element's border box they're of.
    pub size: Option<(f32, f32)>,
}

/// Tracks are compared each frame (the renderer's with the display list's, a patch's with the last), and the
/// animations of most are shared with the last frame's: the same one, or the same keyframes, is equal at once.
impl PartialEq for Animation {
    fn eq(&self, other: &Self) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        let Animation {
            name,
            delay,
            stops,
            iterations,
            direction,
            fill,
            held,
            size,
        } = self;
        *name == other.name
            && *delay == other.delay
            && (Arc::ptr_eq(stops, &other.stops) || *stops == other.stops)
            && *iterations == other.iterations
            && *direction == other.direction
            && *fill == other.fill
            && *held == other.held
            && *size == other.size
    }
}

/// The most stops one animated property has: more than anyone writes. Past it, the ones before the last are dropped.
pub const MAX_STOPS: usize = 1 << 16;

impl Animation {
    /// How far through its keyframes it is (0 to 1, before easing), `elapsed` seconds after its start with
    /// iterations `duration` long: `None` when it has no effect then (before its start without a backwards fill,
    /// after its end without a forwards one). As paint.wgsl `animation_at`.
    pub fn progress(&self, elapsed: f64, duration: f32) -> Option<f32> {
        if elapsed < 0.0 {
            return self.fill.backwards().then(|| self.directed(0, 0.0));
        }
        let it = if duration > 0.0 {
            elapsed / f64::from(duration)
        } else {
            f64::INFINITY
        };
        let iterations = f64::from(self.iterations);
        if it >= iterations {
            if !self.fill.forwards() {
                return None;
            }
            // Forever, in no time: held at the end of its first.
            if iterations.is_infinite() {
                return Some(self.directed(0, 1.0));
            }
            // Where the last iteration ended: its end, or partway for a fraction.
            let (n, f) = if iterations.fract() == 0.0 && iterations > 0.0 {
                (iterations - 1.0, 1.0)
            } else {
                (iterations.floor(), iterations.fract())
            };
            return Some(self.directed(n as u64, f as f32));
        }
        Some(self.directed(it.floor() as u64, it.fract() as f32))
    }

    /// Iteration `n`'s progress `f` of the way through it, in its direction.
    fn directed(&self, n: u64, f: f32) -> f32 {
        let backward = match self.direction {
            Direction::Normal => false,
            Direction::Reverse => true,
            Direction::Alternate => n % 2 == 1,
            Direction::AlternateReverse => n.is_multiple_of(2),
        };
        if backward { 1.0 - f } else { f }
    }

    /// Its value `p` of the way through its keyframes: between the two stops around `p`, by the first's easing.
    pub fn value_at(&self, p: f32) -> AnimatedValue {
        let (a, b, e) = self.segment(p);
        a.mix(b, e)
    }

    /// The values surrounding progress `p`, and the eased position between them.
    pub fn segment(&self, p: f32) -> (&AnimatedValue, &AnimatedValue, f32) {
        self.segment_before(p, false)
    }

    /// Samples the clock, fill and direction as well as the easing's discontinuity side.
    pub fn segment_at(&self, elapsed: f64, duration: f32) -> Option<(&AnimatedValue, &AnimatedValue, f32)> {
        let (p, before) = self.position(elapsed, duration)?;
        Some(self.segment_before(p, before))
    }

    /// How far through its keyframes it is `elapsed` seconds after its start ([`Animation::progress`]), and
    /// whether an easing's jump there is taken before it (filling before a forward run, or after a reverse one).
    pub fn position(&self, elapsed: f64, duration: f32) -> Option<(f32, bool)> {
        let p = self.progress(elapsed, duration)?;
        let before = if elapsed < 0.0 {
            self.directed(0, 0.0) == 0.0
        } else if duration <= 0.0 || elapsed >= self.length(duration) {
            let last = if self.iterations.is_finite() {
                (self.iterations.ceil() - 1.0).max(0.0) as u64
            } else {
                0
            };
            self.directed(last, 0.0) == 1.0
        } else {
            false
        };
        Some((p, before))
    }

    fn segment_before(&self, p: f32, before: bool) -> (&AnimatedValue, &AnimatedValue, f32) {
        let stops = &self.stops;
        let k = stops
            .iter()
            .rposition(|s| s.offset <= p)
            .unwrap_or(0)
            .min(stops.len().saturating_sub(2));
        let (a, b) = (&stops[k], &stops[(k + 1).min(stops.len() - 1)]);
        let span = b.offset - a.offset;
        let t = if span > 0.0 { (p - a.offset) / span } else { 1.0 };
        (&a.value, &b.value, a.easing.at_with_before(t, before))
    }

    /// When it ends, `duration` seconds an iteration: infinity for one that doesn't.
    pub fn length(&self, duration: f32) -> f64 {
        f64::from(duration) * f64::from(self.iterations)
    }
}

/// The keyframes of `property` in `keyframes`, as an element whose style is `style` (its parent's `parent`) plays
/// them: each keyframe that sets the property, its value worked out as the element's style with the keyframe's
/// declarations on it (so `currentColor`, `em` and `var()` are the element's), in order. A missing `0%` or
/// `100%` is the element's own value. `easing` is the animation's, for the keyframes that don't give their own.
/// A transform's percentages are of `size`, the element's border box; with the stops comes whether any was (so
/// they're worked out again when the box changes size). `None` if no keyframe sets the property. `composite`,
/// the animation's `animation-composition`, combines each keyframe's value with the element's own (the missing
/// ends stay the element's own).
#[allow(clippy::too_many_arguments)]
pub fn stops(
    keyframes: &Keyframes,
    property: Animatable,
    easing: Easing,
    composite: Composite,
    style: &ComputedStyle,
    parent: &ComputedStyle,
    root: Root,
    viewport: (f32, f32),
    environment: &crate::style::media::Environment,
    size: (f32, f32),
) -> Option<(Arc<[Stop]>, bool)> {
    if property != Animatable::Transform {
        let mut relative = false;
        let (own, stops) = frames(
            keyframes,
            property,
            |_| true,
            easing,
            style,
            parent,
            (root, viewport),
            environment,
            |s| {
                relative |= property
                    .radius_corner()
                    .is_some_and(|c| s.corner(c).iter().any(|l| l.has_percent()));
                AnimatedValues::of(s).resolved(property, size, &s.length_ctx(root, viewport))
            },
        )?;
        return Some((
            stops
                .into_iter()
                .map(|(offset, value, easing, set)| Stop {
                    offset,
                    value: if set { compose(&own, &value, composite) } else { value },
                    easing,
                })
                .collect(),
            relative,
        ));
    }
    // `translate`, `rotate`, `scale` and `transform` each have keyframes of their own, and compose on their own.
    if composite != Composite::Replace || parts::several(keyframes) {
        return parts::stops(
            keyframes,
            easing,
            composite,
            style,
            parent,
            (root, viewport),
            environment,
            size,
        );
    }
    // A transform's are lined up with each other once they're all known, so each mixes with the next.
    let mut relative = false;
    let (_, lists) = frames(
        keyframes,
        property,
        |_| true,
        easing,
        style,
        parent,
        (root, viewport),
        environment,
        |s| {
            let all = s.transforms();
            relative |= percentages(&all);
            Some(Ops::of(&all, size, &s.length_ctx(root, viewport)))
        },
    )?;
    let values = transform_stops(&lists.iter().map(|(_, ops, ..)| *ops).collect::<Vec<_>>());
    let stops = lists
        .iter()
        .zip(values)
        .map(|(&(offset, _, ref easing, _), v)| Stop {
            offset,
            value: AnimatedValue::Transform(v),
            easing: easing.clone(),
        })
        .collect();
    Some((stops, relative))
}

/// Whether a transform has lengths that are percentages of its box.
fn percentages(list: &[TransformFn]) -> bool {
    list.iter()
        .any(|f| matches!(f, TransformFn::Translate(x, y) if x.has_percent() || y.has_percent()))
}

/// `ops`, a stop's transform, on the element's `own` as `composite` says, if a keyframe `set` it.
fn composed(own: &Ops, ops: &Ops, composite: Composite, set: bool) -> Ops {
    match composite {
        Composite::Add if set => own.added(ops),
        Composite::Accumulate if set => own.accumulated(ops),
        _ => *ops,
    }
}

/// The element's own value, and each stop's offset, value, easing and whether a keyframe sets it.
type Frames<V> = (V, Vec<(f32, V, Easing, bool)>);

/// [`stops`]' work, with each style's value of the property from `value`, of the declarations `sets` takes.
#[allow(clippy::too_many_arguments)]
fn frames<V: Clone>(
    keyframes: &Keyframes,
    property: Animatable,
    sets: impl Fn(&Decl) -> bool,
    easing: Easing,
    style: &ComputedStyle,
    parent: &ComputedStyle,
    (root, viewport): (Root, (f32, f32)),
    environment: &crate::style::media::Environment,
    mut value: impl FnMut(&ComputedStyle) -> Option<V>,
) -> Option<Frames<V>> {
    let own = value(style)?;
    let mut stops: Vec<(f32, V, Easing, bool)> = Vec::new();
    for frame in &keyframes.frames {
        let set = frame
            .declarations
            .iter()
            .filter(|d| !d.important && property.set_by(&d.decl) && sets(&d.decl));
        let mut s = style.clone();
        let mut applied = false;
        for d in set {
            match &d.decl {
                Decl::Pending { name, value } => {
                    let Some(text) = crate::style::cascade::functions::substitute_all(value, style, environment) else {
                        continue;
                    };
                    let Ok(decls) = props::parse(name, &tokenize(&text)) else {
                        continue;
                    };
                    for d in &decls {
                        if property.set_by(d) && !style.important.keeps(property, d) {
                            apply_frame_decl(&mut s, d, style, parent, root, viewport);
                            applied = true;
                        }
                    }
                }
                d if !style.important.keeps(property, d) => {
                    apply_frame_decl(&mut s, d, style, parent, root, viewport);
                    applied = true;
                }
                _ => {}
            }
        }
        if applied {
            stops.push((
                frame.offset,
                value(&s)?,
                frame.easing.as_ref().unwrap_or(&easing).clone(),
                true,
            ));
        }
    }
    if stops.is_empty() {
        return None;
    }
    // In order, a later keyframe at the same offset winning.
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    stops.reverse();
    stops.dedup_by(|later, earlier| later.0 == earlier.0);
    stops.reverse();
    if stops[0].0 > 0.0 {
        stops.insert(0, (0.0, own.clone(), easing.clone(), false));
    }
    if stops[stops.len() - 1].0 < 1.0 {
        stops.push((1.0, own.clone(), easing, false));
    }
    if stops.len() > MAX_STOPS {
        let last = stops[stops.len() - 1].clone();
        stops.truncate(MAX_STOPS - 1);
        stops.push(last);
    }
    Some((own, stops))
}

/// Keyframes share the author origin for rollback, so revert exposes the lower-origin
/// declaration, not the underlying author value or an earlier declaration in this keyframe.
fn apply_frame_decl(
    s: &mut ComputedStyle,
    d: &Decl,
    base: &ComputedStyle,
    parent: &ComputedStyle,
    root: Root,
    viewport: (f32, f32),
) {
    if let Decl::Wide(name, props::CssWide::RevertLayer) = d {
        // The animation origin is a separate layer, even for keyframes declared in @layer.
        props::apply(s, &Decl::Wide(name, props::CssWide::Inherit), base, root, viewport);
    } else if let Decl::Wide(name, props::CssWide::Revert) = d {
        props::apply(s, &Decl::Wide(name, props::CssWide::Unset), parent, root, viewport);
        for lower in base.animation_origin.iter().flat_map(|list| list.iter()) {
            if lower.longhand_name() == d.longhand_name() {
                props::apply(s, lower, parent, root, viewport);
            }
        }
    } else {
        props::apply(s, d, parent, root, viewport);
    }
}

/// The properties a `@keyframes` rule sets, each once.
pub fn properties(keyframes: &Keyframes) -> impl Iterator<Item = Animatable> + '_ {
    Animatable::ALL.into_iter().filter(|p| {
        keyframes
            .frames
            .iter()
            .any(|f| f.declarations.iter().any(|d| p.set_by(&d.decl)))
    })
}

/// The winning named keyframes by origin, layer and source order.
/// For repeated lookups use [`crate::style::RuleIndex::keyframes`], which keeps the index.
pub fn find<'a>(
    sheets: &'a [crate::style::StyleSheet],
    name: &str,
    environment: impl Into<crate::style::media::Environment>,
) -> Option<&'a Keyframes> {
    crate::style::layers::LayerOrder::new(sheets, &crate::style::media::Matches::new(sheets, environment.into()))
        .keyframes(sheets, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::{Atoms, Diagnostic, SourceId};
    use crate::style::sheet::{Origin, parse_sheet};
    use crate::style::transition::{Animatable, StepPosition};
    use crate::style::values::Color;

    fn sheet(css: &str) -> (crate::style::StyleSheet, Vec<Diagnostic>) {
        let mut diags = Vec::new();
        let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
        (s, diags)
    }

    fn decls(css: &str) -> Vec<Decl> {
        let (name, value) = css.split_once(':').unwrap();
        props::parse(name.trim(), &tokenize(value.trim())).unwrap()
    }

    #[test]
    fn keyframes_parse() {
        let (s, diags) = sheet(
            "@keyframes pulse { from { opacity: 0 } 50%, 75% { opacity: 1; animation-timing-function: step-end; \
             letter-spacing: 1px } to { opacity: .5 } } p { color: red }",
        );
        assert_eq!(s.rules.len(), 1);
        let k = &s.keyframes[0];
        assert_eq!(&*k.name, "pulse");
        let offsets: Vec<f32> = k.frames.iter().map(|f| f.offset).collect();
        assert_eq!(offsets, [0.0, 0.5, 0.75, 1.0]);
        assert_eq!(k.frames[1].easing, Some(Easing::Steps(1, StepPosition::End)));
        assert_eq!(k.frames[1].declarations.len(), 1, "letter-spacing is left out");
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert_eq!(diags[0].code, "not-animated");
        assert!(diags[0].message.contains("`letter-spacing`"), "{}", diags[0].message);
        let (_, diags) = sheet("@keyframes { to { opacity: 0 } } @keyframes x { 120% { opacity: 0 } }");
        let codes: Vec<&str> = diags.iter().map(|d| d.code).collect();
        assert_eq!(codes, ["expected-keyframes-name", "bad-keyframe-selector"]);
    }

    /// A shorthand keeps what animates of it, and says what doesn't.
    #[test]
    fn a_keyframe_keeps_the_animated_parts_of_a_shorthand() {
        for (css, kept, said) in [
            (
                "background: linear-gradient(red, blue) right 2px top / 10px",
                5,
                "of `background`, a keyframe sets only the color",
            ),
            (
                "mask: linear-gradient(red, blue) 0 0 / 10px",
                3,
                "of `mask`, a keyframe sets only the image",
            ),
            (
                "border-image: linear-gradient(red, blue) 1",
                1,
                "of `border-image`, a keyframe sets only the source",
            ),
        ] {
            let (s, diags) = sheet(&format!("@keyframes k {{ to {{ {css} }} }}"));
            let set = |p: &Animatable| s.keyframes[0].frames[0].declarations.iter().any(|d| p.set_by(&d.decl));
            assert_eq!(Animatable::ALL.iter().filter(|p| set(p)).count(), kept, "{css}");
            assert_eq!(diags.len(), 1, "{diags:?}");
            assert!(diags[0].message.starts_with(said), "{}", diags[0].message);
        }
    }

    #[test]
    fn animation_properties_parse() {
        let a = decls("animation: 2s ease-in 1s infinite alternate both spin, fade .5s");
        let mut s = ComputedStyle::default();
        for d in &a {
            props::apply(&mut s, d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
        }
        let anims = s.animations.unwrap();
        let each: Vec<_> = anims.each().map(|(n, t)| (n.to_string(), t)).collect();
        assert_eq!(each.len(), 2);
        assert_eq!(each[0].0, "spin");
        assert_eq!(
            each[0].1,
            Timing {
                duration: 2.0,
                delay: 1.0,
                easing: Easing::EASE_IN,
                iterations: f32::INFINITY,
                direction: Direction::Alternate,
                fill: Fill::Both,
                paused: false,
                timeline: AnimationTimeline::Auto,
                range: (RangeEdge::Normal, RangeEdge::Normal),
                composite: Composite::Replace,
                trigger: Arc::from([]),
            }
        );
        assert_eq!(
            (each[1].0.as_str(), each[1].1.duration, each[1].1.iterations),
            ("fade", 0.5, 1.0)
        );
        // A keyword names the animation once its place is taken.
        let d = decls("animation: 1s reverse reverse");
        assert!(matches!(&d[0], Decl::AnimationName(n) if n[0].as_deref() == Some("reverse")));
        assert!(matches!(&d[5], Decl::AnimationDirection(v) if v[0] == Direction::Reverse));
        assert!(props::parse("animation-iteration-count", &tokenize("-1")).is_err());
        assert!(
            matches!(&decls("animation-name: none, \"a b\"")[0], Decl::AnimationName(n) if n[0].is_none() && n[1].as_deref() == Some("a b"))
        );
    }

    fn opacity(v: f32, offset: f32) -> Stop {
        Stop {
            offset,
            value: AnimatedValue::Opacity(v),
            easing: Easing::LINEAR,
        }
    }

    #[test]
    fn stops_fill_in_the_ends_with_the_element() {
        let (s, _) = sheet(
            ":root { --dim: .25 } @keyframes a { 50% { opacity: var(--dim) } 50% { opacity: .5 } } \
             @keyframes b { to { background-color: currentColor } 30% { opacity: 0 } }",
        );
        let style = ComputedStyle {
            opacity: 0.75,
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
            ..ComputedStyle::default()
        };
        let parent = ComputedStyle::default();
        let at = |k: usize, p| {
            stops(
                &s.keyframes[k],
                p,
                Easing::LINEAR,
                Composite::Replace,
                &style,
                &parent,
                Root::default(),
                (800.0, 600.0),
                &Default::default(),
                (100.0, 50.0),
            )
            .map(|(s, _)| s)
        };
        // The later 50% wins; the ends are the element's.
        assert_eq!(
            *at(0, Animatable::Opacity).unwrap(),
            [opacity(0.75, 0.0), opacity(0.5, 0.5), opacity(0.75, 1.0)]
        );
        assert_eq!(at(0, Animatable::Color), None);
        let bg = at(1, Animatable::BackgroundColor).unwrap();
        assert_eq!(bg.len(), 2);
        assert_eq!(bg[1].value, AnimatedValue::Colors([style.color; 4]));
        assert_eq!(
            properties(&s.keyframes[1]).collect::<Vec<_>>(),
            [Animatable::BackgroundColor, Animatable::Opacity]
        );
    }

    #[test]
    fn progress_follows_iterations_direction_and_fill() {
        let anim = |iterations, direction, fill| Animation {
            name: Arc::from("a"),
            delay: 0.0,
            stops: Arc::from([opacity(0.0, 0.0), opacity(1.0, 1.0)]),
            iterations,
            direction,
            fill,
            held: None,
            size: None,
        };
        let a = anim(2.0, Direction::Normal, Fill::None);
        assert_eq!(a.progress(-0.5, 1.0), None);
        assert_eq!(a.progress(0.25, 1.0), Some(0.25));
        assert_eq!(a.progress(1.25, 1.0), Some(0.25));
        assert_eq!(a.progress(2.0, 1.0), None);
        let a = anim(2.0, Direction::Alternate, Fill::Both);
        assert_eq!(a.progress(-0.5, 1.0), Some(0.0));
        assert_eq!(a.progress(1.25, 1.0), Some(0.75));
        assert_eq!(a.progress(5.0, 1.0), Some(0.0), "it ends going back");
        let a = anim(1.5, Direction::Reverse, Fill::Forwards);
        assert_eq!(a.progress(0.25, 2.0), Some(0.875));
        assert_eq!(
            a.progress(9.0, 2.0),
            Some(0.5),
            "it holds where the half iteration ended"
        );
        let a = anim(f32::INFINITY, Direction::AlternateReverse, Fill::None);
        assert_eq!(a.progress(1000.25, 1.0), Some(0.75));
        assert_eq!(a.length(1.0), f64::INFINITY);
        assert_eq!(a.value_at(0.25), AnimatedValue::Opacity(0.25));
        // Steps hold each stop's value until the next.
        let blink = Animation {
            name: Arc::from("blink"),
            delay: 0.0,
            stops: Arc::from([
                Stop {
                    easing: Easing::Steps(1, StepPosition::End),
                    ..opacity(1.0, 0.0)
                },
                Stop {
                    easing: Easing::Steps(1, StepPosition::End),
                    ..opacity(0.0, 0.5)
                },
                opacity(1.0, 1.0),
            ]),
            iterations: f32::INFINITY,
            direction: Direction::Normal,
            fill: Fill::None,
            held: None,
            size: None,
        };
        let at = |t: f64| blink.value_at(blink.progress(t, 1.0).unwrap());
        assert_eq!(
            (at(0.1), at(0.49), at(0.5), at(0.99), at(1.0)),
            (
                AnimatedValue::Opacity(1.0),
                AnimatedValue::Opacity(1.0),
                AnimatedValue::Opacity(0.0),
                AnimatedValue::Opacity(0.0),
                AnimatedValue::Opacity(1.0),
            )
        );
    }
}

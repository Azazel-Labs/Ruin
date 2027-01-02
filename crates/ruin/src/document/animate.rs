//! Keyframe animations: a track for each property each animation an element's style names animates, started,
//! kept and stopped as styles change, restarted on request, and ended with the clock. The renderers play them
//! (see `ruin::style::animation`), so nothing runs again on the CPU while they do.

use crate::Change;
use std::sync::Arc;

use crate::dom::{LETTER, LINE, NodeId, Tree};
use crate::layout::LayoutResult;
use crate::paint::Media;
use crate::style::animation::{self, Animation};

mod custom;
#[cfg(feature = "inspect")]
pub(crate) mod inspect;
mod timeline;
use crate::style::selector::PseudoElement;
use crate::style::transition::{Animatable, AnimatedValue, AnimatedValues, Ops, Track};
use crate::style::{ComputedStyle, StyleSheet, Styles};
pub(crate) use custom::CustomTrack;
use overlap::{Overlap, Wanted};
use timeline::Timeline;

use crate::document::AnimationEvent;
#[cfg(feature = "cast")]
mod copied;
mod reporter;
pub(crate) use reporter::Reporter;
mod event_trigger;
mod overlap;
mod scroll;
#[cfg(feature = "event-trace")]
mod trace;
mod trigger;

/// What keeps animations going between updates.
#[derive(Clone, Debug, Default)]
pub(crate) struct Animating {
    /// Named animations keep their clocks even when importance hides every paint track.
    timelines: Vec<Timeline>,
    /// Keyframe animations of custom properties, in order of element: not drawn, but sampled into the styles.
    custom: Vec<CustomTrack>,
    /// The elements that have several animations of one property, in order: which of them is drawn changes as they
    /// start and end. And those with one that ended and has no effect since, which it has again when the clock is set
    /// back.
    overlaps: Vec<Overlap>,
    /// The elements whose keyframes are worked out with what's around them (`random()`, `sibling-index()`, a function
    /// that asks a container), in order, and whether that may have changed since the last sync.
    asking: Vec<NodeId>,
    due: bool,
    /// Elements whose animations start again from now at the next update (a caret that moved).
    pub restart: Vec<NodeId>,
    /// When animations that a copied page is yet to start had begun, on this document's clock.
    #[cfg(feature = "cast")]
    pub begun: Vec<super::copied::Begun>,
    reporter: Reporter,
    /// The elements that name triggers, in order, and those triggers as last measured.
    triggering: Vec<NodeId>,
    attached: Vec<trigger::Attached>,
    /// Whether an element names others now, or the host scrolled the page: they're to be measured again.
    triggers_stale: bool,
    /// Whether the update is about to lay boxes out again, and measures triggers after that.
    pub awaiting_layout: bool,
    /// How far the host scrolled its view of the page.
    page: (f32, f32),
    /// The triggers input fires.
    pub event_triggers: event_trigger::EventTriggers,
    #[cfg(feature = "event-trace")]
    pub observers: Vec<crate::document::event_trace::Observer>,
    pub events: Vec<AnimationEvent>,
}

pub(crate) fn event_target(tree: &Tree, node: NodeId) -> (NodeId, PseudoElement) {
    if let Some(part) = crate::style::cascade::scroll_part(tree, node) {
        return part;
    }
    tree.get(node)
        .and_then(|n| n.parent())
        .and_then(|parent| {
            tree.generated(parent).iter().position(|n| *n == Some(node)).map(|i| {
                if i == 2 && tree.is_generated(parent) {
                    let owner = tree.node(parent).parent().expect("generated parent");
                    let pseudo = if tree.generated(owner)[0] == Some(parent) {
                        PseudoElement::BeforeMarker
                    } else {
                        PseudoElement::AfterMarker
                    };
                    (owner, pseudo)
                } else {
                    (
                        parent,
                        match i {
                            0 => PseudoElement::Before,
                            1 => PseudoElement::After,
                            2 => PseudoElement::Marker,
                            LETTER => PseudoElement::FirstLetter,
                            LINE => PseudoElement::FirstLine,
                            _ => PseudoElement::Backdrop,
                        },
                    )
                }
            })
        })
        .unwrap_or((node, PseudoElement::None))
}

/// How many times `named` lists the animation `name`.
fn times(named: &animation::Animations, name: &Arc<str>) -> u32 {
    named.name.iter().flatten().filter(|n| *n == name).count() as u32
}

/// Where an animation is in its run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    /// In its delay.
    Waiting,
    /// In its iteration counted from 0.
    Playing(u64),
    Ended,
}

/// What the tracks are worked out from.
pub(crate) struct Ctx<'a> {
    pub styles: &'a Styles,
    pub sheets: &'a [StyleSheet],
    pub index: &'a crate::style::RuleIndex,
    pub tree: &'a Tree,
    pub atoms: &'a crate::dom::Atoms,
    #[cfg(feature = "event-trace")]
    pub frame: u64,
    pub viewport: (f32, f32),
    /// The boxes a transform's percentages are of.
    pub layout: &'a LayoutResult,
}

/// The [`Ctx`] of document `$doc` with `$styles` and `$layout`: a macro, as it borrows only the fields it reads, and the
/// animations and tracks beside them are changed by it.
macro_rules! animation_ctx {
    ($doc:ident, $viewport:expr, $styles:expr, $layout:expr) => {
        $crate::document::animate::Ctx {
            styles: $styles,
            sheets: &$doc.sheets,
            index: $doc.index.as_ref().expect("the rule index"),
            tree: &$doc.tree,
            atoms: &$doc.atoms,
            #[cfg(feature = "event-trace")]
            frame: $doc.events.frame,
            viewport: ($viewport.width, $viewport.height),
            layout: $layout,
        }
    };
}
pub(super) use animation_ctx;

impl Ctx<'_> {
    /// The size of `node`'s box its transform's percentages are of (its `transform-box`), or nothing for one not
    /// laid out yet.
    fn size(&self, node: NodeId) -> (f32, f32) {
        match (self.layout.box_of(node), self.styles.get(node)) {
            (Some(b), Some(s)) => {
                let r = crate::paint::transform_rect(s, b);
                (r.w, r.h)
            }
            (Some(b), None) => (b.rect.w, b.rect.h),
            _ => (0.0, 0.0),
        }
    }
}

impl Animating {
    /// Whether there's anything to do with no element restyled.
    pub fn idle(&self, media: &Media) -> bool {
        #[cfg(feature = "event-trace")]
        if self.trace_active() {
            return false;
        }
        self.restart.is_empty()
            && self.event_triggers.quiet()
            && !self.triggers_stale
            && self.overlaps.iter().all(|o| o.holds(media.time))
            && !self.due
            && !media
                .tracks
                .iter()
                .any(|t| t.animation.is_some() && !self.scroll_driven(t))
            && !self.reporter.active()
    }

    /// Whether `track` is of an animation that follows scrolling, which the clock doesn't move.
    pub fn scroll_driven(&self, track: &Track) -> bool {
        let Some(a) = &track.animation else {
            return false;
        };
        let lo = self.timelines.partition_point(|t| t.node < track.node);
        self.timelines[lo..]
            .iter()
            .take_while(|t| t.node == track.node)
            .any(|t| t.name == a.name && t.driven.is_some())
    }

    /// Takes in how far the host scrolled its view of the page, which triggers on the page itself follow.
    pub fn set_page(&mut self, page: (f32, f32)) -> Change {
        self.triggers_stale |= self.page != page && !self.triggering.is_empty();
        Change::set(&mut self.page, page)
    }

    /// Moves the scroll-driven animations of the scroll containers in `scrolled` (every one, its timeline found
    /// again, for `None`: after a layout) to where their timelines are now, pushing to `repaint` each element
    /// whose drawing that changes. Only the tracks' holds move; an animation whose timeline came or went, or
    /// whose timing changed (at its timeline's very end), is worked out again. Returns whether any did.
    pub fn follow(
        &mut self,
        media: &mut Media,
        cx: &Ctx<'_>,
        scrolled: Option<&[NodeId]>,
        repaint: &mut Vec<NodeId>,
    ) -> bool {
        profiling::scope!("ruin scroll animations");
        let before = repaint.len();
        let mut resync = Vec::new();
        for t in &mut self.timelines {
            let Some(d) = &t.driven else {
                continue;
            };
            let source = match scrolled {
                Some(s) => {
                    if !d
                        .source
                        .is_some_and(|src| src.scroller().is_some_and(|n| s.contains(&n)))
                    {
                        continue;
                    }
                    d.source
                }
                None => scroll::resolve(cx.tree, cx.styles, cx.layout, t.node, &d.raw.timeline, false),
            };
            let now = scroll::Driven {
                raw: d.raw.clone(),
                source,
            };
            let at = scroll::timing(media, cx.styles, cx.layout, cx.viewport, t.node, &now);
            if source.filter(|_| at.is_some()) != d.source {
                resync.push(t.node);
                continue;
            }
            let Some((timing, held)) = at else {
                continue;
            };
            if d.raw.paused || t.held == Some(held) && t.timing == timing {
                continue;
            }
            if t.timing != timing {
                resync.push(t.node);
                continue;
            }
            t.held = Some(held);
            // Moving it may start or end it, which changes the one that's drawn.
            if overlap::find(&self.overlaps, t.node).is_ok() {
                resync.push(t.node);
                continue;
            }
            let first = media.tracks.partition_point(|k| k.node < t.node);
            for k in media.tracks[first..].iter_mut().take_while(|k| k.node == t.node) {
                if let Some(a) = &mut k.animation
                    && a.name == t.name
                {
                    Arc::make_mut(a).held = Some(held);
                    if repaint.last() != Some(&t.node) {
                        repaint.push(t.node);
                    }
                }
            }
            let first = self.custom.partition_point(|c| c.node < t.node);
            for c in self.custom[first..].iter_mut().take_while(|c| c.node == t.node) {
                c.follow(t);
            }
        }
        resync.dedup();
        if self.measure_triggers(media, cx, scrolled) {
            resync.extend(self.fire(cx, media.time));
        }
        for node in resync {
            self.sync_node(media, cx, node, repaint);
        }
        let changed = repaint.len() > before;
        if changed {
            self.reporter
                .sync(&self.timelines, media.time, cx.tree, |e| self.events.push(e));
        }
        changed
    }

    /// Event subscribers still need clock ticks when importance hides all paint tracks.
    pub fn needs_clock(&self) -> bool {
        #[cfg(feature = "event-trace")]
        if self.trace_needs_clock() {
            return true;
        }
        self.reporter.needs_clock(&self.timelines)
    }

    /// Forgets elements no longer in the page.
    pub fn retain(
        &mut self,
        media: &Media,
        tree: &Tree,
        #[cfg(feature = "event-trace")] trace: (&crate::dom::Atoms, u64),
    ) {
        self.restart.retain(|n| tree.get(*n).is_some());
        self.reporter
            .retain(&self.timelines, media.time, tree, |e| self.events.push(e));
        #[cfg(feature = "event-trace")]
        self.trace_retain(media.time, tree, trace.0, trace.1);
        self.timelines.retain(|t| tree.get(t.node).is_some());
        #[cfg(feature = "cast")]
        self.begun.retain(|b| tree.get(b.age.node).is_some());
        self.custom.retain(|t| tree.get(t.node).is_some());
        self.overlaps.retain(|o| tree.get(o.node).is_some());
        self.retain_triggers(tree);
        self.asking.retain(|n| tree.get(*n).is_some());
    }

    /// Something was styled again or moved: keyframes worked out with what's around their elements are to be again.
    pub fn restyled(&mut self) {
        self.due = !self.asking.is_empty();
    }

    /// The keyframe animations of custom properties, in order of element.
    pub fn custom(&self) -> &[CustomTrack] {
        &self.custom
    }

    /// Whether a keyframe animation of a custom property still changes with the clock.
    pub fn custom_moving(&self, time: f64) -> bool {
        self.custom.iter().any(|t| t.moving(time))
    }

    /// Whether `node` has a keyframe animation of a custom property.
    pub fn has_custom(&self, node: NodeId) -> bool {
        self.custom.iter().any(|t| t.node == node)
    }

    /// Whether an animation the clock has yet to start or end will change which of several of a property is drawn.
    pub fn overlap_pending(&self, time: f64) -> bool {
        self.overlaps.iter().any(|o| o.pending(time))
    }

    /// Starts the application's animation events, independent of development observers.
    pub fn start_reports(&mut self, media: &Media, tree: &Tree) {
        self.reporter.start(&self.timelines, media.time, tree);
    }

    /// Stops the application's animation events, dropping those it has.
    pub fn stop_reports(&mut self) {
        self.reporter.stop();
        self.events.clear();
    }

    /// Brings the animation tracks in `media` up to date with the styles of `nodes` (restyled, or every element
    /// after a full restyle), the restarts asked for, and the clock, pushing to `repaint` each element whose
    /// drawing that changes. Returns whether any did.
    pub fn sync(
        &mut self,
        media: &mut Media,
        cx: &Ctx<'_>,
        nodes: impl Iterator<Item = NodeId>,
        repaint: &mut Vec<NodeId>,
    ) -> bool {
        profiling::scope!("ruin start animations");
        let time = media.time;
        #[cfg(feature = "event-trace")]
        self.trace_sample(time);
        let before = repaint.len();
        let restarted = std::mem::take(&mut self.restart);
        let mut replayed = Vec::new();
        for &node in &restarted {
            for t in media.tracks.iter_mut().filter(|t| t.node == node) {
                if self.scroll_driven(t) {
                    continue;
                }
                if let Some(a) = &mut t.animation {
                    t.start = time + f64::from(a.delay);
                    if let Some(held) = &mut Arc::make_mut(a).held {
                        *held = (time - t.start) as f32;
                    }
                    repaint.push(node);
                }
            }
            for t in self
                .timelines
                .iter_mut()
                .filter(|t| t.node == node && t.driven.is_none())
            {
                t.restart(time);
                if t.triggered.is_some() {
                    replayed.push(node);
                }
                for c in self.custom.iter_mut().filter(|c| c.node == node) {
                    c.follow(t);
                }
            }
        }
        // Expired paint data can go; the named timeline remains until the style removes it.
        media.tracks.retain(|t| {
            let over = t.animation.is_some() && time >= t.end();
            if over {
                overlap::ended(&mut self.overlaps, t.node, t.end());
                repaint.push(t.node);
            }
            !over
        });
        self.sync_overlaps(media, cx, &restarted, repaint);
        let nodes = nodes.chain(replayed);
        // A theme that restyles a page where nothing is animated or triggered: there's nothing to ask its elements.
        let still = nodes.size_hint().1.is_none_or(|n| n > 256)
            && media.tracks.iter().all(|t| t.animation.is_none())
            && self.still(cx.styles);
        for node in nodes.take(if still { 0 } else { usize::MAX }) {
            self.note_triggers(cx, node);
            self.sync_node(media, cx, node, repaint);
        }
        if self.triggers_stale && !self.awaiting_layout {
            self.measure_triggers(media, cx, None);
        }
        // An animation that's new answers to triggers active already.
        let mut fired = self.fire(cx, time);
        fired.extend(self.hear(cx, time));
        for node in fired {
            self.sync_node(media, cx, node, repaint);
        }
        if std::mem::take(&mut self.due) {
            for node in self.asking.clone() {
                self.sync_node(media, cx, node, repaint);
            }
        }
        self.reporter
            .sync(&self.timelines, time, cx.tree, |e| self.events.push(e));
        #[cfg(feature = "event-trace")]
        self.trace_sync(time, cx);
        repaint.len() > before
    }

    /// Whether no element has anything to bring up to date but those with a track in [`Media`], as on most pages: none
    /// of `styles` names an animation or a trigger, and none did when last synced.
    pub fn still(&self, styles: &Styles) -> bool {
        !styles.any(|s| s.animations.is_some() || s.timelines.is_some())
            && self.timelines.is_empty()
            && self.custom.is_empty()
            && self.overlaps.is_empty()
            && self.triggering.is_empty()
            && self.attached.is_empty()
            && !self.event_triggers.listens()
            && self.event_triggers.quiet()
    }

    /// Whether one of several animations of a property started or ended since the last sync, so that another is drawn.
    pub fn overlap_due(&self, time: f64) -> bool {
        self.overlaps.iter().any(|o| !o.holds(time))
    }

    /// Puts the right animations' tracks in place where [`Animating::overlap_due`], and for the elements in
    /// `restarted` that have several, pushing to `repaint` each element whose drawing that changes.
    pub fn sync_overlaps(&mut self, media: &mut Media, cx: &Ctx<'_>, restarted: &[NodeId], repaint: &mut Vec<NodeId>) {
        let time = media.time;
        let due: Vec<NodeId> = self
            .overlaps
            .iter()
            .filter(|o| !o.holds(time) || restarted.contains(&o.node))
            .map(|o| o.node)
            .collect();
        for node in due {
            self.sync_node(media, cx, node, repaint);
        }
    }

    /// Works out again the transform animations whose keyframes are of their element's size (percentages), for
    /// the boxes laid out since, pushing to `repaint` each element whose drawing that changes.
    pub fn resize(&mut self, media: &mut Media, cx: &Ctx<'_>, repaint: &mut Vec<NodeId>) {
        profiling::scope!("ruin resize animations");
        let mut stale = Vec::new();
        for t in &media.tracks {
            if let Some(size) = t.animation.as_ref().and_then(|a| a.size)
                && size != cx.size(t.node)
                && stale.last() != Some(&t.node)
            {
                stale.push(t.node);
            }
        }
        for node in stale {
            self.sync_node(media, cx, node, repaint);
        }
    }

    fn sync_node(&mut self, media: &mut Media, cx: &Ctx<'_>, node: NodeId, repaint: &mut Vec<NodeId>) {
        let time = media.time;
        if let Ok(k) = overlap::find(&self.overlaps, node) {
            self.overlaps.remove(k);
        }
        if let Ok(k) = self.asking.binary_search(&node) {
            self.asking.remove(k);
        }
        // Styles use slot indices; a removed generated box's slot may already belong to a new one.
        let style = cx.tree.get(node).and_then(|_| cx.styles.get(node));
        let named = style.and_then(|s| s.animations.as_ref());
        let first = media.tracks.partition_point(|t| t.node < node);
        let has_tracks = media.tracks[first..]
            .iter()
            .take_while(|t| t.node == node)
            .any(|t| t.animation.is_some());
        let lo = self.timelines.partition_point(|t| t.node < node);
        let hi = lo + self.timelines[lo..].partition_point(|t| t.node == node);
        let first_custom = self.custom.partition_point(|t| t.node < node);
        let custom_end = first_custom + self.custom[first_custom..].partition_point(|t| t.node == node);
        if named.is_none() && !has_tracks && lo == hi && first_custom == custom_end {
            return;
        }
        self.reporter.sample_node(node, &self.timelines[lo..hi], time);
        let mut timelines = Vec::new();
        if let Some(named) = named {
            for (name, timing) in named.each() {
                if cx.index.keyframes(cx.sheets, name).is_none() {
                    continue;
                }
                // One name listed twice is two animations, and each keeps its own clock.
                let nth = timelines.iter().filter(|t: &&Timeline| t.name == *name).count() as u32;
                let nth = times(named, name) - 1 - nth;
                let old = self.timelines[lo..hi].iter().find(|t| t.is(name, nth));
                let timeline = if timing.timeline.scroll_driven() {
                    let source = scroll::resolve(cx.tree, cx.styles, cx.layout, node, &timing.timeline, false);
                    let driven = scroll::Driven {
                        raw: timing.clone(),
                        source,
                    };
                    let at = scroll::timing(media, cx.styles, cx.layout, cx.viewport, node, &driven);
                    Timeline::driven(old, node, name.clone(), timing, source, at)
                } else if !timing.trigger.is_empty() {
                    Timeline::triggered(old, node, name.clone(), timing, time)
                } else {
                    Timeline::updated(old, node, name.clone(), timing, time)
                };
                let timeline = Timeline { nth, ..timeline };
                #[cfg(feature = "cast")]
                let timeline = self.started_before(cx.tree, old.is_none(), timeline, time);
                #[cfg(feature = "inspect")]
                let timeline = Timeline {
                    source: cx.index.keyframes(cx.sheets, name).map(|k| k.source.clone()),
                    ..timeline
                };
                timelines.push(timeline);
            }
        }
        let count = timelines.len();
        self.timelines.splice(lo..hi, timelines);
        // What the style asks for: each property's track from the last animation of it that has an effect now.
        let mut wanted = Wanted::new(node, time);
        let mut custom: Vec<CustomTrack> = Vec::new();
        if let (Some(style), Some(named)) = (style, named) {
            let parent = cx.tree.node(node).parent().and_then(|p| cx.styles.get(p));
            let initial;
            let parent = match parent {
                Some(p) => p,
                None => {
                    initial = ComputedStyle::default();
                    &initial
                }
            };
            let own = AnimatedValues::of(style);
            let size = cx.size(node);
            let environment = cx.index.environment();
            // In the order they're named, as the timelines above.
            let mut own_timelines = self.timelines[lo..lo + count].iter();
            for (name, _) in named.each() {
                let Some(keyframes) = cx.index.keyframes(cx.sheets, name) else {
                    continue;
                };
                if keyframes.asks_element()
                    && let Err(k) = self.asking.binary_search(&node)
                {
                    self.asking.insert(k, node);
                }
                let player = crate::style::Player {
                    tree: cx.tree,
                    atoms: cx.atoms,
                    node,
                    style,
                    parent,
                    root: cx.styles.root,
                    viewport: cx.viewport,
                };
                let keyframes = cx.index.played(keyframes, player);
                let keyframes = &*keyframes.eased(style, parent, &environment);
                let timeline = own_timelines.next().expect("a named animation has a timeline");
                // A scroll-driven one keeps its tracks wherever its timeline is, for scrolling to move them.
                let timing = timeline.timing.clone();
                if timeline.inactive()
                    || timeline.driven.is_none() && !timing.fill.forwards() && timeline.phase(time).0 == Phase::Ended
                {
                    if timeline.held.is_none() && !timeline.inactive() {
                        wanted.ended(timeline.span(time).1);
                    }
                    continue;
                }
                // Custom properties are sampled into the styles, so they're of the element's own values.
                let base = style.custom_base.as_ref().unwrap_or(&style.custom);
                CustomTrack::of(
                    node,
                    name,
                    keyframes,
                    &timing,
                    timeline,
                    cx.index.registry(),
                    base,
                    &style.length_ctx(cx.styles.root, cx.viewport),
                    &mut custom,
                );
                CustomTrack::font_size(
                    node,
                    name,
                    keyframes,
                    &timing,
                    timeline,
                    style.font_size_base().unwrap_or(style.font_size),
                    |v| crate::style::props::font_size(v, style, parent, cx.styles.root, cx.viewport),
                    &mut custom,
                );
                let span = timeline.span(time);
                for p in animation::properties(keyframes).filter(|p| p.applies_to(style)) {
                    if !wanted.takes(p, span) {
                        continue;
                    }
                    let ctx = style.length_ctx(cx.styles.root, cx.viewport);
                    let value = own
                        .resolved(p, size, &ctx)
                        .unwrap_or_else(|| AnimatedValue::Transform(Ops::of(&own.transform, size, &ctx).value()));
                    let root = cx.styles.root;
                    let Some((stops, relative)) = animation::stops(
                        keyframes,
                        p,
                        timing.easing.clone(),
                        timing.composite,
                        style,
                        parent,
                        root,
                        cx.viewport,
                        &environment,
                        size,
                    ) else {
                        continue;
                    };
                    let track = Track {
                        node,
                        property: p,
                        from: value.clone(),
                        to: value,
                        start: timeline.start,
                        duration: timing.duration,
                        easing: timing.easing.clone(),
                        pivot: [0.0; 4],
                        perspective: [0.0; 3],
                        radii_mask: 15,
                        scale: 1.0,
                        animation: Some(Arc::new(Animation {
                            name: name.clone(),
                            delay: timing.delay,
                            stops,
                            iterations: timing.iterations,
                            direction: timing.direction,
                            fill: timing.fill,
                            held: timeline.held,
                            size: relative.then_some(size),
                        })),
                    };
                    wanted.put(track, span);
                }
            }
        }
        self.custom.splice(first_custom..custom_end, custom);
        let (mut wanted, overlap) = wanted.done();
        if let Some(o) = overlap {
            let at = self.overlaps.partition_point(|o| o.node < node);
            self.overlaps.insert(at, o);
        }
        for p in Animatable::ALL {
            let k = media.track(node, p);
            let running = k.filter(|&k| media.tracks[k].animation.is_some());
            match (running, wanted.iter().position(|t| t.property == p)) {
                (Some(k), Some(w)) => {
                    let new = wanted.swap_remove(w);
                    if media.tracks[k] != new {
                        media.tracks[k] = new;
                        repaint.push(node);
                    }
                }
                (Some(k), None) => {
                    media.tracks.remove(k);
                    repaint.push(node);
                }
                (None, Some(w)) => {
                    let new = wanted.swap_remove(w);
                    // Over a transition of the property, if one runs.
                    match k {
                        Some(k) => media.tracks[k] = new,
                        None => {
                            let at = media.tracks.partition_point(|t| (t.node, t.property) < (node, p));
                            media.tracks.insert(at, new);
                        }
                    }
                    repaint.push(node);
                }
                (None, None) => {}
            }
        }
    }
}

//! Keyframe animations: a track for each property each animation an element's style names animates, started,
//! kept and stopped as styles change, restarted on request, and ended with the clock. The renderers play them
//! (see `sprig_style::animation`), so nothing runs again on the CPU while they do.

use std::sync::Arc;

use sprig_dom::{NodeId, Tree};
use sprig_layout::LayoutResult;
use sprig_paint::Media;
use sprig_style::animation::{self, Animation};

mod timeline;
use sprig_style::selector::PseudoElement;
use sprig_style::transition::{Animatable, AnimatedValue, AnimatedValues, Ops, Track};
use sprig_style::{ComputedStyle, StyleSheet, Styles};
use timeline::Timeline;

use crate::{AnimationEvent, AnimationEventKind};

/// What keeps animations going between updates.
#[derive(Clone, Debug, Default)]
pub(crate) struct Animating {
    /// Named animations keep their clocks even when importance hides every paint track.
    timelines: Vec<Timeline>,
    /// Elements whose animations start again from now at the next update (a caret that moved).
    pub restart: Vec<NodeId>,
    /// Whether to report where animations get to, in `events` (while the event log is on).
    reporting: bool,
    /// Where each animation reported was last, in order of element and name.
    reported: Vec<Reported>,
    pub events: Vec<AnimationEvent>,
}

/// How far an animation's events have been reported.
#[derive(Clone, Debug)]
struct Reported {
    node: NodeId,
    target: (NodeId, PseudoElement),
    name: Arc<str>,
    phase: Phase,
    /// Seconds of it played as of the last sync, for a cancel.
    elapsed: f64,
    /// Whether this sync found its track.
    found: bool,
}

fn event_target(tree: &Tree, node: NodeId) -> (NodeId, PseudoElement) {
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
                            _ => PseudoElement::Marker,
                        },
                    )
                }
            })
        })
        .unwrap_or((node, PseudoElement::None))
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
    pub index: &'a sprig_style::RuleIndex,
    pub tree: &'a Tree,
    pub viewport: (f32, f32),
    /// The boxes a transform's percentages are of.
    pub layout: &'a LayoutResult,
}

impl Ctx<'_> {
    /// `node`'s border box size, or nothing for one not laid out yet.
    fn size(&self, node: NodeId) -> (f32, f32) {
        self.layout.box_index(node).map_or((0.0, 0.0), |i| {
            (self.layout.boxes[i].rect.w, self.layout.boxes[i].rect.h)
        })
    }
}

impl Animating {
    /// Whether there's anything to do with no element restyled.
    pub fn idle(&self, media: &Media) -> bool {
        self.restart.is_empty()
            && !media.tracks.iter().any(|t| t.animation.is_some())
            && !(self.reporting && self.reported.iter().any(|r| r.phase != Phase::Ended))
    }

    /// Event subscribers still need clock ticks when importance hides all paint tracks.
    pub fn needs_clock(&self) -> bool {
        self.reporting
            && self.timelines.iter().any(|t| {
                t.held.is_none()
                    && self
                        .find(t.node, &t.name)
                        .is_ok_and(|i| self.reported[i].phase != Phase::Ended)
            })
    }

    /// Forgets elements no longer in the page.
    pub fn retain(&mut self, media: &Media, live: impl Fn(&NodeId) -> bool) {
        self.restart.retain(&live);
        for r in &self.reported {
            if !live(&r.node) && live(&r.target.0) && r.phase != Phase::Ended {
                let elapsed = self
                    .timelines
                    .iter()
                    .find(|t| t.node == r.node && t.name == r.name)
                    .map_or(r.elapsed, |t| t.phase(media.time).1);
                self.events.push(AnimationEvent {
                    node: r.target.0,
                    pseudo: r.target.1,
                    name: r.name.clone(),
                    kind: AnimationEventKind::Cancel,
                    elapsed: elapsed as f32,
                });
            }
        }
        self.reported.retain(|r| live(&r.node));
        self.timelines.retain(|t| live(&t.node));
    }

    /// Starts or stops reporting where animations get to, for the event log. Those playing in `media` as it
    /// starts are taken as they are, reporting nothing of where they got to before.
    pub fn report(&mut self, on: bool, media: &Media, tree: &Tree) {
        if on && !self.reporting {
            for t in self.timelines.iter().filter(|t| !t.user_agent()) {
                if let Err(at) = self.find(t.node, &t.name) {
                    let (phase, elapsed) = t.phase(media.time);
                    self.reported.insert(
                        at,
                        Reported {
                            node: t.node,
                            target: event_target(tree, t.node),
                            name: t.name.clone(),
                            phase,
                            elapsed,
                            found: true,
                        },
                    );
                }
            }
        }
        if !on {
            self.reported.clear();
            self.events.clear();
        }
        self.reporting = on;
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
        let time = media.time;
        let before = repaint.len();
        for node in self.restart.drain(..) {
            for t in media.tracks.iter_mut().filter(|t| t.node == node) {
                if let Some(a) = &mut t.animation {
                    t.start = time + f64::from(a.delay);
                    if let Some(held) = &mut Arc::make_mut(a).held {
                        *held = (time - t.start) as f32;
                    }
                    repaint.push(node);
                }
            }
            for t in self.timelines.iter_mut().filter(|t| t.node == node) {
                t.restart(time);
            }
        }
        // Expired paint data can go; the named timeline remains until the style removes it.
        media.tracks.retain(|t| {
            let over = t.animation.is_some() && time >= t.end();
            if over {
                repaint.push(t.node);
            }
            !over
        });
        for node in nodes {
            self.sync_node(media, cx, node, repaint);
        }
        if self.reporting {
            self.report_events(time, cx.tree);
        }
        repaint.len() > before
    }

    /// Works out again the transform animations whose keyframes are of their element's size (percentages), for
    /// the boxes laid out since, pushing to `repaint` each element whose drawing that changes.
    pub fn resize(&mut self, media: &mut Media, cx: &Ctx<'_>, repaint: &mut Vec<NodeId>) {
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

    /// Where animation `name` of `node` is in [`Animating::reported`], or where it would go.
    fn find(&self, node: NodeId, name: &str) -> Result<usize, usize> {
        self.reported
            .binary_search_by(|r| (r.node, &*r.name).cmp(&(node, name)))
    }

    /// [`Animating::find`] for a report at `lo` or after, where those of `node` start if it has any.
    fn find_from(&self, lo: usize, node: NodeId, name: &str) -> Result<usize, usize> {
        let mut i = lo;
        while let Some(r) = self.reported.get(i).filter(|r| r.node == node) {
            match (*r.name).cmp(name) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Equal => return Ok(i),
                std::cmp::Ordering::Greater => break,
            }
        }
        Err(i)
    }

    /// Events follow named timelines, independent of whether any property currently paints.
    fn report_events(&mut self, time: f64, tree: &Tree) {
        let push = |events: &mut Vec<AnimationEvent>, r: &Reported, kind, elapsed: f64| {
            events.push(AnimationEvent {
                node: r.target.0,
                pseudo: r.target.1,
                name: r.name.clone(),
                kind,
                elapsed: elapsed as f32,
            })
        };
        for r in &mut self.reported {
            r.found = false;
        }
        let mut lo = 0;
        for t in self.timelines.iter().filter(|t| !t.user_agent()) {
            let (now, elapsed) = t.phase(time);
            while self.reported.get(lo).is_some_and(|r| r.node < t.node) {
                lo += 1;
            }
            let found = self.find_from(lo, t.node, &t.name);
            let at = match found {
                Ok(i) => i,
                Err(at) => {
                    // New this sync: started already if its delay was none, or negative.
                    let r = Reported {
                        node: t.node,
                        target: event_target(tree, t.node),
                        name: t.name.clone(),
                        phase: now,
                        elapsed,
                        found: true,
                    };
                    if now != Phase::Waiting {
                        let start = f64::from(-t.timing.delay).clamp(0.0, elapsed);
                        push(&mut self.events, &r, AnimationEventKind::Start, start);
                    }
                    if now == Phase::Ended {
                        push(&mut self.events, &r, AnimationEventKind::End, elapsed);
                    }
                    self.reported.insert(at, r);
                    continue;
                }
            };
            let r = &mut self.reported[at];
            r.found = true;
            r.elapsed = elapsed;
            let was = std::mem::replace(&mut r.phase, now);
            let r = &self.reported[at];
            match (was, now) {
                // Restarted, or nothing passed.
                _ if now <= was => {}
                (Phase::Waiting, _) => {
                    push(&mut self.events, r, AnimationEventKind::Start, 0.0);
                    if now == Phase::Ended {
                        push(&mut self.events, r, AnimationEventKind::End, elapsed);
                    }
                }
                (Phase::Playing(_), Phase::Playing(n)) => {
                    push(
                        &mut self.events,
                        r,
                        AnimationEventKind::Iteration,
                        n as f64 * f64::from(t.timing.duration),
                    );
                }
                (Phase::Playing(_), _) => push(&mut self.events, r, AnimationEventKind::End, elapsed),
                (Phase::Ended, _) => {}
            }
        }
        // Gone before their end.
        let events = &mut self.events;
        self.reported.retain(|r| {
            if !r.found && r.phase != Phase::Ended {
                push(events, r, AnimationEventKind::Cancel, r.elapsed);
            }
            r.found
        });
    }

    fn sync_node(&mut self, media: &mut Media, cx: &Ctx<'_>, node: NodeId, repaint: &mut Vec<NodeId>) {
        let time = media.time;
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
        if named.is_none() && !has_tracks && lo == hi {
            return;
        }
        // A removal at this update reports its current elapsed time even without an earlier clock-only update.
        let first_report = self.reported.partition_point(|r| r.node < node);
        for report in self.reported[first_report..].iter_mut().take_while(|r| r.node == node) {
            if let Some(t) = self.timelines[lo..hi].iter().find(|t| t.name == report.name) {
                report.elapsed = t.phase(time).1;
            }
        }
        let mut timelines = Vec::new();
        if let Some(named) = named {
            for (name, timing) in named.each() {
                if cx.index.keyframes(cx.sheets, name).is_none() {
                    continue;
                }
                let old = self.timelines[lo..hi].iter().find(|t| t.name == *name);
                timelines.push(Timeline::updated(old, node, name.clone(), timing, time));
            }
        }
        let count = timelines.len();
        self.timelines.splice(lo..hi, timelines);
        // What the style asks for: each property's track from the last animation that animates it.
        let mut wanted: Vec<Track> = Vec::new();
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
            for (name, timing) in named.each() {
                let Some(keyframes) = cx.index.keyframes(cx.sheets, name) else {
                    continue;
                };
                let timeline = self.timelines[lo..lo + count]
                    .iter()
                    .find(|t| t.name == *name)
                    .expect("a named animation has a timeline");
                if !timing.fill.forwards() && timeline.phase(time).0 == Phase::Ended {
                    continue;
                }
                for p in animation::properties(keyframes).filter(|p| p.applies_to(style)) {
                    let ctx = style.length_ctx(cx.styles.root, cx.viewport);
                    let value = own
                        .resolved(p, size, &ctx)
                        .unwrap_or_else(|| AnimatedValue::Transform(Ops::of(&own.transform, size, &ctx).value()));
                    let root = cx.styles.root;
                    let Some((stops, relative)) =
                        animation::stops(keyframes, p, timing.easing, style, parent, root, cx.viewport, size)
                    else {
                        continue;
                    };
                    let track = Track {
                        node,
                        property: p,
                        from: value.clone(),
                        to: value,
                        start: timeline.start,
                        duration: timing.duration,
                        easing: timing.easing,
                        pivot: [0.0; 4],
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
                    match wanted.iter_mut().find(|t| t.property == p) {
                        Some(t) => *t = track,
                        None => wanted.push(track),
                    }
                }
            }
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

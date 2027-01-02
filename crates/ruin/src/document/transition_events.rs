//! Optional readers of retained transition clocks. No snapshots are built without a subscriber.
use crate::document::{Document, NodeId, TransitionEvent, TransitionEventKind};
use crate::dom::Tree;
use crate::paint::{Media, ParamRamp};
use crate::style::{
    selector::PseudoElement,
    transition::{Animatable, Track},
};
use ruin_css::sort::Sort as _;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Property {
    Paint(Animatable),
    Effect(Arc<str>),
}
impl Property {
    fn name(&self) -> Arc<str> {
        match self {
            Self::Paint(p) => Arc::from(p.name()),
            Self::Effect(p) => p.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Source {
    Paint(Track),
    Effect(ParamRamp),
    /// A registered custom property's transition, named as an effect's input is.
    Registered(crate::style::property::Track),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Before,
    Active,
    After,
}

#[derive(Clone, Debug)]
struct Seen {
    node: NodeId,
    property: Property,
    target: (NodeId, PseudoElement),
    source: Source,
    start: f64,
    duration: f32,
    interval_start: f32,
    phase: Phase,
}
impl Seen {
    fn phase(&self, time: f64) -> Phase {
        if time < self.start {
            Phase::Before
        } else if time < self.start + f64::from(self.duration) {
            Phase::Active
        } else {
            Phase::After
        }
    }
    fn emit(&self, kind: TransitionEventKind, elapsed: f32, emit: &mut impl FnMut(TransitionEvent)) {
        emit(TransitionEvent {
            node: self.target.0,
            pseudo: self.target.1,
            property: self.property.name(),
            kind,
            elapsed,
        });
    }
    fn advance(&mut self, now: Phase, emit: &mut impl FnMut(TransitionEvent)) {
        use Phase::*;
        use TransitionEventKind::{End, Start};
        match (self.phase, now) {
            (Before, Active) => self.emit(Start, self.interval_start, emit),
            (Before, After) => {
                self.emit(Start, self.interval_start, emit);
                self.emit(End, self.duration, emit);
            }
            (Active, After) => self.emit(End, self.duration, emit),
            (Active, Before) => self.emit(End, self.interval_start, emit),
            (After, Active) => self.emit(Start, self.duration, emit),
            (After, Before) => {
                self.emit(Start, self.duration, emit);
                self.emit(End, self.interval_start, emit);
            }
            _ => {}
        }
        self.phase = now;
    }
    fn finish(&mut self, time: f64, emit: &mut impl FnMut(TransitionEvent)) {
        if time >= self.start + f64::from(self.duration) {
            self.advance(Phase::After, emit);
        } else if self.phase != Phase::After {
            self.emit(
                TransitionEventKind::Cancel,
                ((time - self.start) as f32).clamp(0.0, self.duration),
                emit,
            );
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Reporter {
    seen: Vec<Seen>,
    next: Vec<Seen>,
}
impl Reporter {
    fn collect(&mut self, media: &Media, tree: &Tree) {
        self.next.clear();
        let mut add = |node, property, source, start, duration| {
            // The picture of an element that has left isn't in the page: the app has no such node.
            if tree.is_leaving(node) {
                return;
            }
            let mut seen = Seen {
                node,
                property,
                target: crate::document::animate::event_target(tree, node),
                source,
                start,
                duration,
                interval_start: ((media.time - start) as f32).clamp(0.0, duration),
                phase: Phase::Before,
            };
            seen.phase = seen.phase(media.time);
            self.next.push(seen);
        };
        // Both retained stores are sorted. Merge once instead of sorting every clock-only update.
        let mut tracks = media.tracks.iter().filter(|t| t.animation.is_none()).peekable();
        let mut ramps = media.ramps.iter().peekable();
        while tracks.peek().is_some() || ramps.peek().is_some() {
            if tracks
                .peek()
                .is_some_and(|t| ramps.peek().is_none_or(|r| t.node <= r.node))
            {
                let t = tracks.next().unwrap();
                add(
                    t.node,
                    Property::Paint(t.property),
                    Source::Paint(t.clone()),
                    t.start,
                    t.duration,
                );
            } else {
                let r = ramps.next().unwrap();
                add(
                    r.node,
                    Property::Effect(r.property.clone()),
                    Source::Effect(r.clone()),
                    r.ramp.start,
                    r.ramp.duration,
                );
            }
        }
        // A registered property has no effect-input ramp (it transitions by restyling), so no name comes twice.
        if !media.properties.is_empty() {
            for t in &media.properties {
                add(
                    t.node,
                    Property::Effect(t.name.clone()),
                    Source::Registered(t.clone()),
                    t.start,
                    t.duration,
                );
            }
            self.next
                .order_by(|a, b| (a.node, &a.property).cmp(&(b.node, &b.property)));
        }
    }
    /// Start from current state, without replaying run/start for transitions already in progress.
    pub(crate) fn reset(&mut self, media: &Media, tree: &Tree) {
        self.collect(media, tree);
        std::mem::swap(&mut self.seen, &mut self.next);
        self.next.clear();
    }
    pub(crate) fn clear(&mut self) {
        self.seen.clear();
        self.next.clear();
    }

    pub(crate) fn sync(&mut self, media: &Media, tree: &Tree, mut emit: impl FnMut(TransitionEvent)) {
        if self.seen.is_empty() && media.tracks.is_empty() && media.ramps.is_empty() && media.properties.is_empty() {
            return;
        }
        self.collect(media, tree);
        let mut old = self.seen.iter_mut().peekable();
        for now in &mut self.next {
            while old
                .peek()
                .is_some_and(|o| (o.node, &o.property) < (now.node, &now.property))
            {
                old.next().unwrap().finish(media.time, &mut emit);
            }
            if old
                .peek()
                .is_some_and(|o| (o.node, &o.property) == (now.node, &now.property))
            {
                let was = old.next().unwrap();
                if was.source == now.source {
                    now.interval_start = was.interval_start;
                    was.advance(now.phase, &mut emit);
                    continue;
                }
                was.finish(media.time, &mut emit);
            }
            now.emit(TransitionEventKind::Run, now.interval_start, &mut emit);
            let phase = now.phase;
            now.phase = Phase::Before;
            now.advance(phase, &mut emit);
        }
        for was in old {
            was.finish(media.time, &mut emit);
        }
        std::mem::swap(&mut self.seen, &mut self.next);
        self.next.clear();
    }
}

impl Document {
    pub(crate) fn sync_transition_events(&mut self) {
        self.settle_places();
        if self.events.on {
            self.events
                .transitions
                .sync(&self.media, &self.tree, |e| self.events.transition_events.push(e));
        }
        #[cfg(feature = "event-trace")]
        for observer in self.events.traces.iter().filter_map(|o| o.upgrade()) {
            let mut state = crate::document::event_trace::lock(&observer);
            let mut cursor = std::mem::take(&mut state.transitions);
            cursor.sync(&self.media, &self.tree, |e| {
                state.push(crate::document::event_trace::record(
                    &self.tree,
                    &self.atoms,
                    self.events.frame,
                    self.time(),
                    crate::document::TraceEvent::Transition(e),
                ));
            });
            state.transitions = cursor;
        }
    }
}

#[cfg(test)]
mod tests;

//! Opt-in history of applied transition declarations, never reconstructed from later edits.
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard, Weak},
};

use crate::document::{CascadeReport, Document, NodeId, Viewport};
use crate::paint::ParamRamp;
use crate::style::transition::Track;

pub const MOTION_TRIGGER_CAPACITY: usize = 32;

/// The retained transition at its creation or interruption, before subsequent clock changes.
#[derive(Clone, Debug, PartialEq)]
pub enum TransitionSource {
    Paint(Track),
    Effect(ParamRamp),
}
impl TransitionSource {
    pub fn property(&self) -> &str {
        match self {
            Self::Paint(t) => t.property.name(),
            Self::Effect(r) => &r.property,
        }
    }
}

/// Applied base declarations on either side of a newly retained transition.
/// The actual interrupted endpoints are in `transition`, not in the base cascade reports.
#[derive(Clone, Debug)]
pub struct MotionTrigger {
    pub time: f64,
    pub transition: TransitionSource,
    /// Missing until the observer has seen an applied update. Never guessed from pending styles.
    pub before: Option<Arc<CascadeReport>>,
    pub after: Arc<CascadeReport>,
}

#[derive(Clone, Debug)]
pub struct MotionTriggerSnapshot {
    pub revision: u64,
    pub discarded: u64,
    pub baseline_ready: bool,
    pub records: Vec<Arc<MotionTrigger>>,
}

#[derive(Debug)]
struct State {
    node: NodeId,
    scope: u64,
    before: Option<Arc<CascadeReport>>,
    seen: Vec<TransitionSource>,
    records: VecDeque<Arc<MotionTrigger>>,
    revision: u64,
    discarded: u64,
}

/// Independent observer of one selected element's transitions. Drop it to stop capturing.
/// Sources are captured after applied updates; clock-only updates reuse the established baseline.
/// No history is backfilled for existing tracks.
/// Clones share a history; snapshots are owned and can be read on another thread.
#[derive(Clone, Debug)]
pub struct MotionCapture(Arc<Mutex<State>>);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl MotionCapture {
    /// Cheap change check before allocating an owned snapshot.
    pub fn revision(&self) -> u64 {
        lock(&self.0).revision
    }

    pub fn snapshot(&self) -> MotionTriggerSnapshot {
        let state = lock(&self.0);
        MotionTriggerSnapshot {
            revision: state.revision,
            discarded: state.discarded,
            baseline_ready: state.before.is_some(),
            records: state.records.iter().cloned().collect(),
        }
    }
    pub fn is_for(&self, page: &Document, node: NodeId) -> bool {
        let state = lock(&self.0);
        state.scope == page.handle_scope && state.node == node
    }
}

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct Captures {
    observers: Mutex<Vec<Weak<Mutex<State>>>>,
    pub restyled: bool,
}

fn transitions(page: &Document, node: NodeId) -> Vec<TransitionSource> {
    page.media
        .tracks
        .iter()
        .filter(|t| t.node == node && t.animation.is_none())
        .map(|t| TransitionSource::Paint(t.clone()))
        .chain(
            page.media
                .ramps
                .iter()
                .filter(|r| r.node == node)
                .map(|r| TransitionSource::Effect(r.clone())),
        )
        .collect()
}

impl Document {
    /// Observe future transition declaration changes for `node`, without changing the event log.
    /// The first subsequent update establishes the base-cascade baseline. A transition created in that
    /// update has no `before` source snapshot; transitions already running are not claimed as captured.
    /// Enable this only while a development view needs history. Requires the `inspect` feature.
    pub fn capture_motion(&self, node: NodeId) -> Option<MotionCapture> {
        self.tree.element(node)?;
        let state = Arc::new(Mutex::new(State {
            node,
            scope: self.handle_scope,
            before: None,
            seen: transitions(self, node),
            records: VecDeque::new(),
            revision: 0,
            discarded: 0,
        }));
        let mut observers = lock(&self.motion_captures.observers);
        observers.retain(|entry| entry.strong_count() != 0);
        observers.push(Arc::downgrade(&state));
        Some(MotionCapture(state))
    }

    pub(crate) fn sync_motion_captures(&self, viewport: Viewport) {
        let mut observers = lock(&self.motion_captures.observers);
        observers.retain(|entry| entry.strong_count() != 0);
        for observer in observers.iter().filter_map(Weak::upgrade) {
            let mut state = lock(&observer);
            let current = transitions(self, state.node);
            if self.tree.element(state.node).is_none() {
                if state.before.take().is_some() {
                    state.revision = state.revision.wrapping_add(1);
                }
                state.seen.clear();
                continue;
            }
            let added: Vec<_> = current
                .iter()
                .filter(|source| !state.seen.contains(source))
                .cloned()
                .collect();
            // Clock-only frames do not replay ancestry or construct new cascade reports.
            let after = if self.motion_captures.restyled || state.before.is_none() || !added.is_empty() {
                self.inspect_cascade(state.node, viewport).map(Arc::new)
            } else {
                state.before.clone()
            };
            if let Some(after) = &after {
                for transition in added {
                    let record = Arc::new(MotionTrigger {
                        time: self.time(),
                        transition,
                        before: state.before.clone(),
                        after: after.clone(),
                    });
                    if state.records.len() == MOTION_TRIGGER_CAPACITY {
                        state.records.pop_front();
                        state.discarded += 1;
                    }
                    state.records.push_back(record);
                    state.revision = state.revision.wrapping_add(1);
                }
            }
            if state.before.is_none() && after.is_some() {
                state.revision = state.revision.wrapping_add(1);
            }
            state.before = after;
            state.seen = current;
        }
    }
}

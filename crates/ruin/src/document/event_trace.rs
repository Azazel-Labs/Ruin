//! Independent, bounded development observers. No observer owns or drains the application's event log.

use crate::Change;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use crate::document::{AnimationEvent, Document, Event, EventKind, NodeId};

/// Maximum number of records held by each observer. Older records are evicted, oldest first.
pub const TRACE_CAPACITY: usize = 128;
const TEXT_LIMIT: usize = 256;

/// An input outcome, animation or transition notification, in emission order within each update.
#[derive(Clone, Debug, PartialEq)]
pub enum TraceEvent {
    Input(Event),
    Animation(AnimationEvent),
    Transition(crate::document::TransitionEvent),
}

/// A snapshot of an event and its target at the time it was recorded.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceRecord {
    pub sequence: u64,
    pub frame: u64,
    /// The document clock, not wall-clock time.
    pub time: f64,
    /// The nearest element to the event target. Text-node presses retain their raw target in `event`.
    pub element: Option<NodeId>,
    /// The target's selector when recorded, retained even after removal or renaming.
    pub selector: Arc<str>,
    pub event: TraceEvent,
    /// A selector, text payload, animation name or transition property exceeded 256 characters and was shortened.
    pub truncated: bool,
}

/// An observer's current bounded history. Reading it does not consume records.
#[derive(Clone, Debug)]
pub struct TraceSnapshot {
    pub revision: u64,
    pub paused: bool,
    /// Records evicted since the last clear.
    pub discarded: u64,
    pub records: Vec<TraceRecord>,
}

/// A development observer, independent of other observers and `set_event_log`.
/// Dropping it stops recording without changing the application's event logging setting.
/// It may be read from another thread while the document stays owned by its page thread.
#[derive(Debug)]
pub struct EventTrace {
    state: Arc<Mutex<TraceState>>,
}

#[derive(Debug, Default)]
pub(crate) struct TraceState {
    revision: u64,
    next: u64,
    paused: bool,
    discarded: u64,
    records: VecDeque<TraceRecord>,
    pub(crate) animations: crate::document::animate::Reporter,
    pub(crate) transitions: crate::document::transition_events::Reporter,
}

pub(crate) type Observer = Weak<Mutex<TraceState>>;

pub(crate) fn lock(state: &Mutex<TraceState>) -> MutexGuard<'_, TraceState> {
    // Observers never run user callbacks while locked. A panicked reader cannot disable the page's input.
    state.lock().unwrap_or_else(|e| e.into_inner())
}

impl EventTrace {
    /// Read only if the history or controls changed since `revision`; `None` reads an initial snapshot.
    pub fn snapshot_since(&self, revision: Option<u64>) -> Option<TraceSnapshot> {
        let state = lock(&self.state);
        (revision != Some(state.revision)).then(|| TraceSnapshot {
            revision: state.revision,
            paused: state.paused,
            discarded: state.discarded,
            records: state.records.iter().cloned().collect(),
        })
    }

    /// How often the history or controls changed.
    #[cfg(feature = "remote")]
    pub(crate) fn revision(&self) -> u64 {
        lock(&self.state).revision
    }

    /// Freeze recording while keeping the existing history. Resuming does not replay missed events.
    pub fn set_paused(&self, paused: bool) -> Change {
        let mut state = lock(&self.state);
        let change = Change::set(&mut state.paused, paused);
        if change.changed() {
            state.revision = state.revision.wrapping_add(1);
        }
        change
    }

    /// Clear this observer only. Sequence numbers remain monotonic across clears.
    pub fn clear(&self) {
        let mut state = lock(&self.state);
        state.records.clear();
        state.discarded = 0;
        state.revision = state.revision.wrapping_add(1);
    }

    /// Whether this observer belongs to `page`, including after the document has moved to another thread.
    pub fn is_for(&self, page: &Document) -> bool {
        let weak = Arc::downgrade(&self.state);
        page.events.traces.iter().any(|entry| entry.ptr_eq(&weak))
    }
}

impl crate::document::events::EventLog {
    pub(crate) fn tracing(&self) -> bool {
        self.traces.iter().any(|trace| trace.strong_count() != 0)
    }

    fn trace(&self, record: TraceRecord) {
        for observer in &self.traces {
            let Some(state) = observer.upgrade() else { continue };
            lock(&state).push(record.clone());
        }
    }
}

impl TraceState {
    pub(crate) fn push(&mut self, mut record: TraceRecord) {
        if self.paused {
            return;
        }
        record.sequence = self.next;
        self.next = self.next.wrapping_add(1);
        if self.records.len() == TRACE_CAPACITY {
            self.records.pop_front();
            self.discarded = self.discarded.saturating_add(1);
        }
        self.records.push_back(record);
        self.revision = self.revision.wrapping_add(1);
    }
}

fn bounded(text: &str, truncated: &mut bool) -> Arc<str> {
    match text.char_indices().nth(TEXT_LIMIT) {
        Some((end, _)) => {
            *truncated = true;
            Arc::from(&text[..end])
        }
        None => Arc::from(text),
    }
}

impl Document {
    /// Start an independent development observer with at most 128 records. Text, animation names and
    /// selector labels are capped at 256 characters each. Capture starts now, not retroactively.
    /// Input outcomes survive frame updates; animation notifications are captured during live updates.
    /// Script mutations are not input events. The application's ordinary event log is unchanged.
    pub fn trace_events(&mut self) -> EventTrace {
        self.events.traces.retain(|trace| trace.strong_count() != 0);
        let mut transitions = crate::document::transition_events::Reporter::default();
        transitions.reset(&self.media, &self.tree);
        let state = Arc::new(Mutex::new(TraceState {
            animations: self.animating.trace_cursor(&self.media, &self.tree),
            transitions,
            ..TraceState::default()
        }));
        self.events.traces.push(Arc::downgrade(&state));
        self.animating.observers.retain(|trace| trace.strong_count() != 0);
        self.animating.observers.push(Arc::downgrade(&state));
        EventTrace { state }
    }

    pub(crate) fn trace_input_event(&self, event: &Event) {
        if !self.events.tracing() {
            return;
        }
        self.events.trace(record(
            &self.tree,
            &self.atoms,
            self.events.frame,
            self.time(),
            TraceEvent::Input(event.clone()),
        ));
    }
}

pub(crate) fn record(
    tree: &crate::dom::Tree,
    atoms: &crate::dom::Atoms,
    frame: u64,
    time: f64,
    mut event: TraceEvent,
) -> TraceRecord {
    let mut truncated = false;
    let node = match &mut event {
        TraceEvent::Input(e) => {
            match &mut e.kind {
                EventKind::Text { text, .. } => *text = bounded(text, &mut truncated),
                EventKind::Keyboard { key, code, .. } => {
                    *key = bounded(key, &mut truncated);
                    *code = bounded(code, &mut truncated);
                }
                _ => {}
            }
            e.node
        }
        TraceEvent::Animation(e) => {
            e.name = bounded(&e.name, &mut truncated);
            e.node
        }
        TraceEvent::Transition(e) => {
            e.property = bounded(&e.property, &mut truncated);
            e.node
        }
    };
    let mut element = Some(node);
    while let Some(n) = element {
        let Some(n) = tree.get(n) else {
            element = None;
            break;
        };
        if n.element().is_some() {
            break;
        }
        element = n.parent();
    }
    let selector = bounded(
        &element
            .map(|n| crate::document::dump::selector(tree, atoms, n))
            .unwrap_or_else(|| "removed node".into()),
        &mut truncated,
    );
    TraceRecord {
        sequence: 0,
        frame,
        time,
        element,
        selector,
        event,
        truncated,
    }
}

#[cfg(test)]
mod tests;

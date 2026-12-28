//! Development observers own animation cursors, so enabling either log cannot reset the other.
use super::*;
use crate::document::event_trace::{TraceEvent, lock, record};

impl Animating {
    pub(crate) fn trace_cursor(&self, media: &Media, tree: &Tree) -> Reporter {
        let mut cursor = Reporter::default();
        cursor.report(true, &self.timelines, media.time, tree);
        cursor
    }

    pub(super) fn trace_active(&self) -> bool {
        self.observers
            .iter()
            .filter_map(|o| o.upgrade())
            .any(|s| lock(&s).animations.active())
    }

    pub(super) fn trace_needs_clock(&self) -> bool {
        self.observers
            .iter()
            .filter_map(|o| o.upgrade())
            .any(|s| lock(&s).animations.needs_clock(&self.timelines))
    }

    pub(super) fn trace_sample(&self, time: f64) {
        for state in self.observers.iter().filter_map(|o| o.upgrade()) {
            lock(&state).animations.sample(&self.timelines, time);
        }
    }

    pub(super) fn trace_sync(&self, time: f64, cx: &Ctx<'_>) {
        for state in self.observers.iter().filter_map(|o| o.upgrade()) {
            let mut state = lock(&state);
            let mut cursor = std::mem::take(&mut state.animations);
            cursor.sync(&self.timelines, time, cx.tree, |e| {
                state.push(record(cx.tree, cx.atoms, cx.frame, time, TraceEvent::Animation(e)));
            });
            state.animations = cursor;
        }
    }

    pub(super) fn trace_retain(&self, time: f64, tree: &Tree, atoms: &crate::dom::Atoms, frame: u64) {
        for state in self.observers.iter().filter_map(|o| o.upgrade()) {
            let mut state = lock(&state);
            let mut cursor = std::mem::take(&mut state.animations);
            cursor.retain(&self.timelines, time, tree, |e| {
                state.push(record(tree, atoms, frame, time, TraceEvent::Animation(e)));
            });
            state.animations = cursor;
        }
    }
}

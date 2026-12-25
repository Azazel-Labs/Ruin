//! Event history and controls shared by every inspector adapter.

use crate::document::{Document, EventKind, EventTrace, NodeId, TraceEvent, TraceSnapshot};
use crate::widgets::{Ui, Var, ui};

#[derive(Clone, Debug, PartialEq)]
struct Line {
    sequence: u64,
    node: Option<NodeId>,
    label: String,
}

#[derive(Debug)]
pub(crate) struct TraceView {
    observer: Option<EventTrace>,
    snapshot: Option<TraceSnapshot>,
    lines: Var<Vec<Line>>,
    status: Var<String>,
    paused: Var<bool>,
    selected_only: Var<bool>,
    clear: Var<u64>,
    cleared: u64,
    selected: Var<Option<NodeId>>,
    last_selection: Option<NodeId>,
    last_filter: bool,
}

impl TraceView {
    pub(crate) fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId, selected: Var<Option<NodeId>>) -> Self {
        let lines = ui.var(Vec::<Line>::new());
        let status = ui.var("Event tracing is not attached".to_owned());
        let paused = ui.var(false);
        let selected_only = ui.var(false);
        let clear = ui.var(0u64);
        ui! { ui, panel, root; [lines, status, paused, selected_only, clear, selected]
            div.rf-events {
                text("Event history")
                div.rf-bar {
                    button.rf-control.ru-button { text("{}", if paused.get() { "Resume" } else { "Pause" }) } => paused.update(|p| *p = !*p)
                    button("Clear") => clear.update(|n| *n = n.wrapping_add(1))
                    button.rf-control.ru-button { text("{}", if selected_only.get() { "Selected only" } else { "All elements" }) }
                        => selected_only.update(|p| *p = !*p)
                }
                text("{}", status.get())
                div.rf-event-list {
                    for line in lines by line.sequence {
                        button.rf-event.ru-button(class:on = line.get().node.is_some() && selected.get() == line.get().node) {
                            text("{}", line.get().label)
                        } => selected.set(line.get().node)
                    }
                }
            }
        }
        Self {
            observer: None,
            snapshot: None,
            lines,
            status,
            paused,
            selected_only,
            clear,
            cleared: 0,
            selected,
            last_selection: None,
            last_filter: false,
        }
    }

    pub(crate) fn observe(&mut self, page: &mut Document) {
        self.selected.set(None);
        self.observer = Some(page.trace_events());
        self.snapshot = None;
        self.paused.set(false);
        self.cleared = self.clear.peek();
        self.lines.set(Vec::new());
    }

    pub(crate) fn reset_if_foreign(&mut self, page: &Document) -> bool {
        if self.observer.as_ref().is_some_and(|trace| !trace.is_for(page)) {
            self.selected.set(None);
            self.observer = None;
            self.snapshot = None;
            self.lines.set(Vec::new());
            self.status.set("Event tracing is not attached".to_owned());
            return true;
        }
        false
    }

    pub(crate) fn sync(&mut self, page: &Document, tree_changed: bool) -> bool {
        if self.reset_if_foreign(page) {
            return true;
        }
        let Some(trace) = &self.observer else { return false };
        trace.set_paused(self.paused.peek());
        if self.cleared != self.clear.peek() {
            trace.clear();
            self.cleared = self.clear.peek();
        }
        let fresh = trace.snapshot_since(self.snapshot.as_ref().map(|s| s.revision));
        let selected = self.selected.peek();
        let filtered = self.selected_only.peek();
        if fresh.is_none() && !tree_changed && self.last_selection == selected && self.last_filter == filtered {
            return false;
        }
        if let Some(snapshot) = fresh {
            self.snapshot = Some(snapshot);
        }
        let snapshot = self.snapshot.as_ref().expect("initial trace snapshot");
        let lines: Vec<_> = snapshot
            .records
            .iter()
            .filter(|r| !filtered || selected.is_some() && r.element == selected)
            .map(|r| {
                let node = r.element.filter(|&n| page.tree().element(n).is_some());
                let detail = match &r.event {
                    TraceEvent::Input(e) => format!("user {} {}", e.user.number(), describe(&e.kind)),
                    TraceEvent::Animation(e) => {
                        format!("animation {:?} {} {:?} ({:.3}s)", e.kind, e.name, e.pseudo, e.elapsed)
                    }
                    TraceEvent::Transition(e) => {
                        format!(
                            "transition {:?} {} {:?} ({:.3}s)",
                            e.kind, e.property, e.pseudo, e.elapsed
                        )
                    }
                };
                Line {
                    sequence: r.sequence,
                    node,
                    label: format!(
                        "#{} frame {} @ {:.3}s {} — {}{}{}",
                        r.sequence,
                        r.frame,
                        r.time,
                        detail,
                        r.selector,
                        if node.is_none() { " (removed)" } else { "" },
                        if r.truncated { " [shortened]" } else { "" }
                    ),
                }
            })
            .collect();
        self.status.set(format!(
            "{} shown / {} retained; {} discarded{}",
            lines.len(),
            snapshot.records.len(),
            snapshot.discarded,
            if snapshot.paused { "; paused" } else { "" }
        ));
        self.lines.set(lines);
        self.last_selection = selected;
        self.last_filter = filtered;
        true
    }
}

fn describe(kind: &EventKind) -> String {
    match kind {
        EventKind::Text { text, .. } => format!("Text {text:?}"),
        EventKind::TouchAdjusted { x, y } => format!("TouchAdjusted from ({x:.1}, {y:.1})"),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests;

//! Event triggers (`event-trigger`): what input does to an element starts, stops and turns round the animations that
//! name its trigger. What input did is kept until the next update, which has the page's styles; the elements that name
//! an event trigger are listed as they're styled, so a page without any does nothing here.

use std::sync::Arc;

use super::trigger::scope;
use super::{Animating, Ctx};
use crate::dom::{NodeId, Tree};
use crate::style::animation::TriggerEvent;

/// The page's event triggers between updates.
#[derive(Clone, Debug, Default)]
pub(crate) struct EventTriggers {
    /// Each one an element names, in order of element.
    named: Vec<Named>,
    /// What input did to those elements since the last update, oldest first.
    queue: Vec<(NodeId, TriggerEvent)>,
}

#[derive(Clone, Debug)]
struct Named {
    node: NodeId,
    name: Arc<str>,
    /// Whether it's active, for one that something deactivates (`enter / exit`); `None` for one that only fires.
    on: Option<bool>,
}

impl EventTriggers {
    /// Whether nothing happened that the next update has to act on.
    pub fn quiet(&self) -> bool {
        self.queue.is_empty()
    }

    /// Whether the page has event triggers, so that input has to say what it did.
    pub fn listens(&self) -> bool {
        !self.named.is_empty()
    }

    /// Keeps that `event` happened to `node`, for the next update, if a trigger of its may hear it.
    pub fn happened(&mut self, node: NodeId, event: TriggerEvent) {
        if self.named.binary_search_by_key(&node, |n| n.node).is_ok() {
            self.queue.push((node, event));
        }
    }

    /// Takes in the triggers `node`, restyled, names now.
    pub(super) fn note(&mut self, cx: &Ctx<'_>, node: NodeId) {
        let from = self.named.partition_point(|n| n.node < node);
        let to = from + self.named[from..].partition_point(|n| n.node == node);
        let style = cx.tree.get(node).and_then(|_| cx.styles.get(node));
        let Some(timelines) = style.and_then(|s| s.timelines.as_deref()) else {
            self.named.drain(from..to);
            return;
        };
        let new: Vec<Named> = (timelines.events.each())
            .map(|(name, source)| {
                let old = self.named[from..to].iter().find(|n| n.name == *name);
                Named {
                    node,
                    name: name.clone(),
                    on: (source.exit.is_some()).then(|| old.and_then(|n| n.on).unwrap_or(false)),
                }
            })
            .collect();
        self.named.splice(from..to, new);
    }

    /// Forgets the triggers of elements no longer in the page.
    pub(super) fn retain(&mut self, tree: &Tree) {
        self.named.retain(|n| tree.get(n.node).is_some());
        self.queue.retain(|(n, _)| tree.get(*n).is_some());
    }

    /// Whether trigger `name`, looked for in `from`, is active: `None` when no element names one there that can be.
    pub(super) fn active(&self, cx: &Ctx<'_>, from: NodeId, name: &str) -> Option<bool> {
        self.named
            .iter()
            .filter(|n| *n.name == *name && n.on.is_some() && scope(cx.tree, cx.styles, n.node, name) == from)
            .map(|n| n.on == Some(true))
            .reduce(|a, b| a || b)
    }
}

impl Animating {
    /// Does what input did since the last update, one thing after another. Returns the elements whose animations that
    /// changed.
    pub(super) fn hear(&mut self, cx: &Ctx<'_>, time: f64) -> Vec<NodeId> {
        let mut out = Vec::new();
        for (node, event) in std::mem::take(&mut self.event_triggers.queue) {
            let style = cx.styles.get(node).and_then(|s| s.timelines.as_deref());
            for (name, source) in style.iter().flat_map(|t| t.events.each()) {
                let from = scope(cx.tree, cx.styles, node, name);
                let Some(exit) = &source.exit else {
                    if source.enter.iter().any(|e| e.is(&event)) {
                        self.pulse(cx, from, name, time, &mut out);
                    }
                    continue;
                };
                // Active, it hears only what ends that, and otherwise only what starts it. Elements that name the same
                // one are all parts of it.
                let on = self.event_triggers.active(cx, from, name) == Some(true);
                if !(if on { exit } else { &source.enter }).iter().any(|e| e.is(&event)) {
                    continue;
                }
                for n in &mut self.event_triggers.named {
                    if n.name == *name && n.on.is_some() && scope(cx.tree, cx.styles, n.node, name) == from {
                        n.on = Some(!on && n.node == node);
                    }
                }
                out.extend(self.fire(cx, time));
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Fires trigger `name` of scope `from`, one that's never active.
    fn pulse(&mut self, cx: &Ctx<'_>, from: NodeId, name: &str, time: f64, out: &mut Vec<NodeId>) {
        for t in &mut self.timelines {
            let Some(triggered) = &mut t.triggered else { continue };
            let named = triggered.raw.trigger.iter().find(|u| *u.name == *name);
            let Some(action) = named.map(|u| u.pulse()) else {
                continue;
            };
            if scope(cx.tree, cx.styles, t.node, name) == from {
                triggered.act(action, time);
                t.play_triggered();
                out.push(t.node);
            }
        }
    }
}

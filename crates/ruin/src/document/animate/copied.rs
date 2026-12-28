//! Carrying animations over to a copy of the page, as far along as they are.

use super::{Animating, Timeline};
use crate::document::copied::{Age, whose};
use crate::dom::Tree;

impl Animating {
    pub(crate) fn ages(&self, tree: &Tree, time: f64) -> Vec<Age> {
        self.timelines
            .iter()
            .filter(|t| t.driven.is_none() && t.triggered.is_none() && !t.user_agent())
            .map(|t| {
                let (node, pseudo) = whose(tree, t.node);
                let played = t.held.map_or(time - t.start, f64::from);
                Age {
                    node,
                    pseudo,
                    name: t.name.clone(),
                    nth: t.nth,
                    seconds: played + f64::from(t.timing.delay),
                }
            })
            .collect()
    }

    /// `timeline`, or, when it's new and began in the page this one is a copy of, as far along as it is there.
    pub(super) fn started_before(&mut self, tree: &Tree, new: bool, mut timeline: Timeline, time: f64) -> Timeline {
        if self.begun.is_empty() || !new || timeline.driven.is_some() || timeline.triggered.is_some() {
            return timeline;
        }
        let (node, pseudo) = whose(tree, timeline.node);
        let found = self
            .begun
            .iter()
            .position(|b| b.age.node == node && b.age.pseudo == pseudo && timeline.is(&b.age.name, b.age.nth));
        if let Some(i) = found {
            timeline.start = self.begun.swap_remove(i).at + f64::from(timeline.timing.delay);
            if let Some(held) = &mut timeline.held {
                *held = (time - timeline.start) as f32;
            }
        }
        timeline
    }
}

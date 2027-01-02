use super::*;
use crate::document::inspect::{MotionAnimation, MotionPhase};

impl Animating {
    pub(crate) fn inspect(&self, node: NodeId, time: f64) -> Vec<MotionAnimation> {
        self.timelines
            .iter()
            .filter(|t| t.node == node)
            .map(|t| MotionAnimation {
                name: t.name.clone(),
                start: t.start,
                elapsed: t.held.map_or(time - t.start, f64::from),
                timing: t.timing.clone(),
                phase: match t.phase(time).0 {
                    Phase::Waiting => MotionPhase::Before,
                    Phase::Playing(iteration) => MotionPhase::Active { iteration },
                    Phase::Ended => MotionPhase::After,
                },
                source: t.source.clone(),
            })
            .collect()
    }
}

pub(crate) fn target(tree: &Tree, node: NodeId) -> (NodeId, PseudoElement) {
    event_target(tree, node)
}

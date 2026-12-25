//! Development-only cascade replay and live motion snapshots; inspection never updates the page or consumes events.
use super::*;
pub use crate::style::selector::PseudoElement;
mod motion;
pub(crate) mod triggers;
pub use motion::{MotionAnimation, MotionEffect, MotionPhase, MotionReport, MotionTrack};
pub use triggers::{MOTION_TRIGGER_CAPACITY, MotionCapture, MotionTrigger, MotionTriggerSnapshot, TransitionSource};

impl Document {
    /// Explain the current base cascade for an element or generated pseudo-element.
    /// Replays its ancestry without layout/paint and without modifying this document.
    /// Call after update to compare with a live frame, or explicitly supply the viewport
    /// to inspect pending input/style changes. Animations and transitions are excluded.
    pub fn inspect_cascade(&self, node: NodeId, viewport: Viewport) -> Option<CascadeReport> {
        let mut atoms = self.atoms.clone();
        let mut index = RuleIndex::new(&self.sheets, self.media_environment(viewport));
        index.set_registered(&self.sheets, self.registered.clone());
        crate::style::cascade::inspect::inspect(
            CascadeInput {
                tree: &self.tree,
                atoms: &mut atoms,
                sheets: &self.sheets,
                index: &index,
                source: self.page,
                viewport: (viewport.width, viewport.height),
            },
            node,
        )
    }
}

#[cfg(test)]
mod inheritance_tests;
#[cfg(test)]
mod tests;

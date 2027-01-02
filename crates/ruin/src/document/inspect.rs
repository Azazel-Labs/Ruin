//! Development-only cascade replay and live motion snapshots; inspection never updates the page or consumes events.
use super::*;
pub use crate::style::selector::PseudoElement;
use crate::style::values::FontUnits;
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
        let mut index = RuleIndex::new(&self.sheets, self.media_environment(viewport)).on_web(self.imports.web);
        index.set_registered(&self.sheets, self.registered.clone());
        crate::style::cascade::inspect::inspect(
            CascadeInput {
                tree: &self.tree,
                atoms: &mut atoms,
                sheets: &self.sheets,
                index: &index,
                source: self.page,
                viewport: (viewport.width, viewport.height),
                fonts: Some(&mut self.measurer()),
            },
            node,
        )
    }

    /// The units of the font a style chooses, for a replay: what the live frame found them to be, or for a font it
    /// hasn't measured, before the first update or after a pending change, measured apart from the page, which is only
    /// read here.
    pub(crate) fn measurer(&self) -> impl FnMut(&ComputedStyle) -> FontUnits + '_ {
        let mut engine = None;
        move |s| {
            let live = self.measured(s);
            live.unwrap_or_else(|| engine.get_or_insert_with(|| self.engine.alike()).font_units(s))
        }
    }

    /// What the live frame found the units of the font `style` chooses to be, if something in it has that font.
    fn measured(&self, style: &ComputedStyle) -> Option<FontUnits> {
        let same = |s: &&ComputedStyle| {
            s.font_family == style.font_family
                && s.font_weight == style.font_weight
                && s.font_style == style.font_style
                && s.font_details == style.font_details
                && s.writing_mode == style.writing_mode
                && s.text_orientation == style.text_orientation
        };
        let (frame, _) = self.current.as_ref()?;
        let mut styles = self
            .tree
            .descendants(self.tree.root())
            .filter_map(|n| frame.styles.get(n));
        styles.find(same).map(|s| s.font_units())
    }
}

#[cfg(test)]
mod inheritance_tests;
#[cfg(test)]
mod tests;

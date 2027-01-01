//! Leaving the content of boxes out of a kept layout, and putting it back (`content-visibility`: see
//! [`Skips`](crate::style::computed::Skips)).

use super::*;
use ruin_css::sort::Sort as _;

/// Has a box whose content is left out (see [`Skips`](crate::style::computed::Skips)) laid out as size containment
/// has it: as big as its style says its content is, or as its content was.
pub(super) fn skipped_size(styles: &Styles, node: NodeId, style: &ComputedStyle, t: &mut crate::flow::Style) {
    t.contain = t.contain | crate::flow::Contain::INLINE_SIZE | crate::flow::Contain::BLOCK_SIZE;
    let skipping = style.skipping();
    let was = |axis: usize| {
        skipping
            .remembers(axis)
            .then(|| styles.skips.size(node, axis))
            .flatten()
    };
    if let Some(w) = was(0) {
        t.contain_intrinsic.width = w;
    }
    if let Some(h) = was(1) {
        t.contain_intrinsic.height = h;
    }
}

impl Layouter {
    /// Whether `node`'s content was left out when its box was made, if it has a box in the kept layout.
    pub fn skipped(&self, node: NodeId) -> Option<bool> {
        self.built.as_ref()?.skipped(node)
    }
}

impl Built {
    fn skipped(&self, n: NodeId) -> Option<bool> {
        let info = self.info.get(n.index()).filter(|i| i.flow.is_some())?;
        Some(info.skipped)
    }

    /// Those of `turned` whose content is laid out though it's to be left out now, or the other way round, with
    /// how deep each is, outermost first. Before letting their boxes go, check that their replacements
    /// can still go where they were. A block that turned inline at the same time needs a new line around it.
    pub(super) fn turned(
        &mut self,
        tree: &Tree,
        styles: &Styles,
        engine: &mut TextEngine,
        turned: &[NodeId],
        fits: impl Fn(&Built, NodeId) -> bool,
    ) -> Option<Vec<(NodeId, crate::flow::NodeId)>> {
        let mut out: Vec<(usize, NodeId)> = turned
            .iter()
            .filter(|&&n| tree.get(n).is_some())
            .filter(|&&n| {
                let skips = styles.get(n).is_some_and(|s| styles.skips.skips(n, s));
                self.skipped(n).is_some_and(|was| was != skips)
            })
            .map(|&n| (tree.ancestors(n).count(), n))
            .collect();
        out.order();
        out.dedup();
        if !out.iter().all(|&(_, n)| fits(self, n)) {
            return None;
        }
        let mut inside = Vec::new();
        let made = out
            .into_iter()
            .filter_map(|(_, n)| {
                // One in another was let go of with it, and is made with it.
                let flow = self.info[n.index()].flow?;
                inside.push(n);
                while let Some(n) = inside.pop() {
                    inside.extend(tree.rendered(n));
                    self.forget(n, engine);
                }
                Some((n, flow))
            })
            .collect();
        Some(made)
    }
}

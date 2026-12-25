//! Leaving the content of boxes out of a kept layout, and putting it back (`content-visibility`: see
//! [`Skips`](crate::style::computed::Skips)).

use super::*;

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
    /// how deep each is, outermost first. The boxes in them are let go of.
    pub(super) fn turned(
        &mut self,
        tree: &Tree,
        styles: &Styles,
        engine: &mut TextEngine,
        turned: &[NodeId],
    ) -> Vec<(NodeId, crate::flow::NodeId)> {
        let mut out: Vec<(usize, NodeId)> = turned
            .iter()
            .filter(|&&n| tree.get(n).is_some())
            .filter(|&&n| {
                let skips = styles.get(n).is_some_and(|s| styles.skips.skips(n, s));
                self.skipped(n).is_some_and(|was| was != skips)
            })
            .map(|&n| (tree.ancestors(n).count(), n))
            .collect();
        out.sort_unstable();
        out.dedup();
        let mut inside = Vec::new();
        out.into_iter()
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
            .collect()
    }
}

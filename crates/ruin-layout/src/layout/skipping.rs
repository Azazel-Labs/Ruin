//! Leaving the content of boxes out of a kept layout, and putting it back (`content-visibility`: see
//! [`Skips`](crate::style::computed::Skips)).

use super::*;
use crate::style::math::Names;

impl Layouter {
    /// Takes in which boxes' content is left out now ([`Styles::skips`], and each one's `content-visibility`)
    /// before [`Layouter::update`] takes in what else changed since `last`, the result of its last pass: those of
    /// `nodes` whose content was laid out and is now left out, or the other way round, are made again, and
    /// everything else keeps what it measured. Returns whether there were any, so that the next update lays the
    /// tree out whole.
    #[allow(clippy::too_many_arguments)]
    pub fn reskip(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        nodes: &[NodeId],
        last: &mut LayoutResult,
    ) -> bool {
        // With no tree kept, the next pass builds one as the styles say.
        let Some(built) = &self.built else { return false };
        let mut turned: Vec<(usize, NodeId)> = nodes
            .iter()
            .filter(|&&n| tree.get(n).is_some() && built.turns(styles, n))
            .map(|&n| (tree.ancestors(n).count(), n))
            .collect();
        if turned.is_empty() {
            return false;
        }
        profiling::scope!("ruin skip content", &format!("{} boxes", turned.len()));
        turned.sort_unstable();
        turned.dedup();
        self.spliced = true;
        let ok = self.settle(Some(last))
            && last.pass == self.pass
            && self
                .built
                .as_mut()
                .is_some_and(|b| b.reskip(tree, atoms, styles, engine, viewport, &turned));
        if !ok && let Some(b) = &mut self.built {
            // Built again by the next update.
            b.info.clear();
        }
        true
    }
}

impl Built {
    /// Whether `n`'s content is laid out though it's to be left out now, or the other way round.
    fn turns(&self, styles: &Styles, n: NodeId) -> bool {
        let Some(info) = self.info.get(n.index()).filter(|i| i.flow.is_some()) else {
            return false;
        };
        styles.get(n).is_some_and(|s| info.skipped != styles.skips.skips(n, s))
    }

    /// Makes the boxes of `turned` again, outermost first with how deep each is, in the places they had. False when
    /// it can't, and the tree must be built again.
    fn reskip(
        &mut self,
        tree: &Tree,
        atoms: &Atoms,
        styles: &Styles,
        engine: &mut TextEngine,
        viewport: Viewport,
        turned: &[(usize, NodeId)],
    ) -> bool {
        if self.info.len() != tree.capacity() || self.root != styles.root || self.viewport != viewport {
            return false;
        }
        let existing = self.boxes.len();
        self.boxes.take_anchor_clash();
        let mut kids = std::mem::take(&mut self.splice_kids);
        let mut ok = true;
        let mut inside = Vec::new();
        for &(_, n) in turned {
            // One in another, whose box was let go of with it or made with it, is as it should be.
            let Some(flow) = self.info[n.index()]
                .flow
                .filter(|&f| (u64::from(f) as usize) < existing)
            else {
                continue;
            };
            let Some(parent) = self.boxes.parent(flow) else {
                ok = false;
                break;
            };
            inside.push(n);
            while let Some(n) = inside.pop() {
                inside.extend(tree.rendered(n));
                self.forget(n, engine);
            }
            let mut b = Builder {
                tree,
                styles,
                engine,
                viewport,
                br: atoms.get("br"),
                replaced: Replaced::new(atoms, self.scrollbar),
                math: Names::new(atoms),
                scratch: std::mem::take(&mut self.inline),
                kids: std::mem::take(&mut self.splice_built),
                built: self,
                like: [None; LIKE],
                anonymous: None,
            };
            let made = b.element(n);
            let (scratch, mut built_kids) = (std::mem::take(&mut b.scratch), std::mem::take(&mut b.kids));
            built_kids.clear();
            (self.inline, self.splice_built) = (scratch, built_kids);
            let Some(made) = made else {
                ok = false;
                break;
            };
            kids.clear();
            kids.extend(
                self.boxes
                    .kids_of(parent)
                    .iter()
                    .map(|&k| if k == flow { made } else { k }),
            );
            self.boxes.set_children(parent, &kids);
        }
        kids.clear();
        self.splice_kids = kids;
        // A new box named as another is, whose order between them this can't keep.
        ok &= !self.boxes.take_anchor_clash();
        self.moved = true;
        self.restyled = true;
        self.frames(styles);
        // What's let go of is cleared away once it's half of it all, by building the tree again.
        ok && self.dead * 2 <= self.boxes.len()
    }
}

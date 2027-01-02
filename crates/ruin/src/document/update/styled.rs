//! An update's first stage: what a change can reach is styled again.

use super::*;

impl Document {
    /// Adds what's styled again around the elements added, moved and taken out to `work`'s roots.
    ///
    /// What was added or moved is styled whole. When a selector tests where a child is among its siblings, so are the
    /// elements it was added to if one tests it of an ancestor; if selectors test it only of the element they style, each
    /// child of theirs is matched again, and its subtree restyled as its style says.
    pub(super) fn mark_splices(&mut self, work: &mut UpdateWork) {
        if self.splices.is_empty() {
            return;
        }
        let UpdateWork { roots, .. } = work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        let index = self.index.as_ref().expect("the rule index");
        let positional = index.positional() || frame.styles.tree_counting;
        let deep = index.positional_ancestors();
        let parents: &[NodeId] = if positional && deep { &self.splices.parents } else { &[] };
        for &node in self.splices.inserted.iter().chain(&self.splices.moved).chain(parents) {
            if node == self.tree.root() {
                // A fragment can have several root elements. The document node itself is not styled,
                // so dependency invalidation must start at its element children.
                roots.extend(
                    self.tree
                        .children(node)
                        .filter(|&n| self.tree.element(n).is_some())
                        .map(|node| RestyleRoot { node, deep: true }),
                );
                continue;
            }
            if self.tree.element(node).is_none() {
                continue;
            }
            match roots.iter_mut().find(|r| r.node == node) {
                Some(r) => r.deep = true,
                None => roots.push(RestyleRoot { node, deep: true }),
            }
        }
        // A `:has()` above what changed can find something else now.
        for &p in &self.splices.parents {
            index.restyle_has_children(&self.tree, p, |node, deep| {
                match roots.iter_mut().find(|r| r.node == node) {
                    Some(r) => r.deep |= deep,
                    None => roots.push(RestyleRoot { node, deep }),
                }
            });
        }
        self.splices.inserted.sort_unstable();
        if positional && !deep {
            for &p in &self.splices.parents {
                if self.tree.get(p).is_none() {
                    continue;
                }
                for node in self.tree.children(p) {
                    // What was added is styled whole already; anything else in twice is only styled twice.
                    if self.tree.element(node).is_some() && self.splices.inserted.binary_search(&node).is_err() {
                        roots.push(RestyleRoot { node, deep: false });
                    }
                }
            }
        }
    }

    /// Restyles `work`'s roots, and the generated boxes that follow their elements' styles, and puts what changed in its
    /// changes.
    pub(super) fn restyle_roots(&mut self, viewport: Viewport, work: &mut UpdateWork) {
        let spliced = !self.splices.is_empty();
        // Samples first, which is no change of style for transitions to start from.
        self.restyle_samples(viewport, work);
        let UpdateWork {
            roots,
            texts_changed,
            changes,
            ..
        } = work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        if spliced || !roots.is_empty() {
            self.animating.restyled();
        }
        if !roots.is_empty() {
            #[cfg(feature = "inspect")]
            {
                self.motion_captures.restyled = true;
            }
            // What's restyled may match other rules for highlights, though its own style stay as it is.
            self.selections.stale |= self.selections.any() || !self.text_marks.is_empty();
            profiling::scope!("ruin restyle", &format!("{} roots", roots.len()));
            frame.styles.leaving = true;
            crate::style::restyle_into(
                CascadeInput {
                    tree: &self.tree,
                    atoms: &mut self.atoms,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    source: self.page,
                    viewport: (viewport.width, viewport.height),
                    fonts: Some(&mut |s| self.engine.font_units(s)),
                },
                &mut frame.styles,
                roots,
                &mut frame.diagnostics,
                changes,
            );
            frame.styles.leaving = false;
        }
        // Generated boxes follow their elements' new styles; one made or taken away is a splice.
        if !frame.styles.generated.is_empty()
            || self.tree.has_generated()
            || self.tree.has_beside()
            || !self.generated_context.is_idle()
        {
            let restyled: Vec<NodeId> = changes.iter().map(|c| c.node).collect();
            generated::sync(
                &mut self.tree,
                &mut self.atoms,
                &mut frame.styles,
                &restyled,
                Some(generated::Changed {
                    splices: &mut self.splices,
                    changes,
                    texts: texts_changed,
                }),
                &mut self.generated_context,
                spliced,
                &self.media,
            );
        } else {
            self.generated_context.clear();
        }
        size_content(&mut frame.styles, &self.media);
        leaving::start(
            &mut self.leaving,
            &self.tree,
            &mut frame.styles,
            changes,
            &mut self.splices,
        );
    }

    /// Restyles the elements whose samples of custom properties' transitions and animations are others at the clock's
    /// time, and says whether there were any.
    pub(super) fn restyle_samples(&mut self, viewport: Viewport, work: &mut UpdateWork) -> bool {
        let (frame, _) = self.current.as_mut().expect("a live frame");
        if self.media.properties.is_empty()
            && self.animating.custom().is_empty()
            && frame.styles.custom_samples.is_empty()
            && self.input.touch.at_rest()
        {
            return false;
        }
        let samples = property::samples(&self.media, &self.animating, &self.input.touch);
        let resampled = property::changed(&frame.styles.custom_samples, &samples, &self.tree);
        frame.styles.custom_samples = samples;
        if resampled.is_empty() {
            return false;
        }
        let spliced = !self.splices.is_empty();
        property::Restyle {
            tree: &mut self.tree,
            atoms: &mut self.atoms,
            sheets: &self.sheets,
            index: self.index.as_ref().expect("the rule index"),
            page: self.page,
            viewport: (viewport.width, viewport.height),
            context: &mut self.generated_context,
            media: &self.media,
            engine: &mut self.engine,
        }
        .run(
            &mut frame.styles,
            &resampled,
            &mut frame.diagnostics,
            &mut work.changes,
            Some((&mut self.splices, &mut work.texts_changed, spliced)),
        );
        true
    }
}

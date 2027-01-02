//! An update's third stage: layout takes in what changed.

use super::*;

impl Document {
    /// Lists what layout has to take in, and says in `so_far` whether that's anything. Returns the boxes whose content is
    /// left out now, or put back.
    pub(super) fn find_unlaid(&mut self, so_far: &mut Progress, work: &mut UpdateWork) -> Vec<NodeId> {
        let UpdateWork {
            texts_changed,
            moved,
            nodes,
            changes,
            ..
        } = work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        // A restyled box may clip what it didn't: what scrolled containers' content reaches is measured again.
        if !changes.is_empty() {
            self.extents.clear();
            self.extents_stale = true;
        }
        // What layout has to take in: styles that change it (or that appeared or went away), and text; but for
        // what was added, which is laid out from its new styles and text.
        moved.extend(changes.iter().filter(|c| c.layout).map(|c| c.node));
        // An `img` whose `image-orientation` changed may have turned its image's natural size.
        if !self.media.images.is_empty() {
            for c in changes.iter().filter(|c| c.layout) {
                if let Some(image) = self.media.images.get(&c.node) {
                    set_natural_size(&mut frame.styles, c.node, image);
                }
            }
        }
        moved.append(texts_changed);
        // Layout transitions and animations move their boxes with the clock: the elements whose sampled values
        // changed (or whose tracks started or ended) are laid out and painted again, as restyled ones are.
        let sampled = moved.len();
        frame
            .styles
            .layout_samples
            .resample(&self.media.tracks, self.media.time, moved);
        so_far.sampled = sampled > 0;
        if moved.len() > sampled {
            let (tree, styles) = (&self.tree, &frame.styles);
            let animated: Vec<NodeId> = moved
                .drain(sampled..)
                .filter(|&n| tree.get(n).is_some() && styles.get(n).is_some())
                .collect();
            moved.extend_from_slice(&animated);
            nodes.extend_from_slice(&animated);
        }
        if so_far.spliced && !self.splices.inserted.is_empty() {
            let (tree, inserted) = (&self.tree, &self.splices.inserted);
            // Siblings are in what was added or not alike: the answer for the last one's parent is kept.
            let mut last: Option<(NodeId, bool)> = None;
            moved.retain(|&n| {
                if inserted.binary_search(&n).is_ok() {
                    return false;
                }
                let Some(p) = tree.get(n).and_then(|n| n.parent()) else {
                    return true;
                };
                let added = match last {
                    Some((q, added)) if q == p => added,
                    _ => {
                        let added = std::iter::once(p)
                            .chain(tree.ancestors(p))
                            .any(|a| inserted.binary_search(&a).is_ok());
                        last = Some((p, added));
                        added
                    }
                };
                !added
            });
        }
        // What's in content left out isn't laid out, and boxes whose content is left out or put back are made again.
        let mut turned = std::mem::take(&mut self.skip.turned);
        skip::turn(&self.tree, frame, &self.layouter, moved, &mut turned);
        // The scroll containers in them come or go.
        self.extents_stale |= !turned.is_empty();
        so_far.relayout =
            so_far.resized || so_far.spliced || !moved.is_empty() || !turned.is_empty() || self.layouter.reads_anew();
        if !so_far.relayout {
            frame.styles.transition_from.clear();
        }
        turned
    }

    /// Lays out what [`Document::find_unlaid`] listed (with `turned`), and has what goes by where boxes are follow it.
    /// `places` is where the boxes that glide to their new places were.
    pub(super) fn lay_out(
        &mut self,
        so_far: &mut Progress,
        turned: &[NodeId],
        places: Option<glide::Places>,
        work: &mut UpdateWork,
        watch: &mut Stopwatch,
    ) {
        let viewport = so_far.viewport;
        let UpdateWork {
            moved,
            nodes,
            texts,
            changes,
            ..
        } = &mut *work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        self.scroll_ranges.clear();
        // What's in view stays there, whatever becomes of what's above it.
        let (page, turns) = (self.page_scroll.1, !turned.is_empty());
        self.anchoring
            .find(&self.tree, frame, &self.media, page, changes, turns);
        frame.viewport = viewport;
        // Structure edits are spliced into the layout tree (or it's built again).
        if so_far.spliced || !turned.is_empty() {
            let splice = crate::layout::Splice {
                parents: &self.splices.parents,
                removed: &self.splices.removed,
                turned,
            };
            self.layouter.splice(
                &self.tree,
                &self.atoms,
                &frame.styles,
                &mut self.engine,
                viewport,
                splice,
                &mut frame.layout,
            );
            self.splices.clear();
        }
        // Texts that move nothing are laid out again in place; anything else makes a new layout, compared
        // with the old for what moved.
        let boxes = nodes.len();
        let made = self.layouter.update(
            &self.tree,
            &self.atoms,
            &frame.styles,
            &mut self.engine,
            viewport,
            moved,
            &mut frame.layout,
            nodes,
            texts,
        );
        // Text of another wording where nothing moves is patched during a view transition too.
        if so_far.running && made.is_none() && nodes.len() == boxes && !so_far.resized && !so_far.spliced {
            (so_far.patchable, so_far.why) = (true, None);
        }
        match made {
            Some(layout) => self.take_layout(so_far, layout, places, work, watch),
            // Boxes or texts laid out again in place: how far what they're in scrolls may have changed.
            None if (nodes.len() > boxes || !texts.is_empty())
                && (self.extents_stale || !self.extents.is_empty() || self.anchoring.any()) =>
            {
                let (input, page) = (&mut self.input, &mut self.page_scroll);
                let held = self
                    .anchoring
                    .hold(&frame.layout, &mut self.media, input, page, viewport.height);
                clamp_scrolls(
                    &self.tree,
                    &frame.styles,
                    &frame.layout,
                    &mut self.media,
                    nodes,
                    &mut self.scroll_ranges,
                    &mut self.extents,
                    self.extents_stale,
                    Some((boxes, texts.as_slice())),
                );
                nodes.extend(held);
                self.extents_stale = false;
                self.carousels.laid_out();
                (self.gliders).start(places, &mut self.media, &frame.styles, &frame.layout, nodes);
            }
            None => (self.gliders).start(places, &mut self.media, &frame.styles, &frame.layout, nodes),
        }
        let UpdateWork { nodes, only_moved, .. } = work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        frame.styles.transition_from.clear();
        watch.lap(Stage::Layout);
        // Transform animations of percentages of boxes that changed size are worked out again, and
        // scroll-driven ones follow their timelines as this layout has them.
        let cx = animate::animation_ctx!(self, viewport, &frame.styles, &frame.layout);
        self.animating.resize(&mut self.media, &cx, nodes);
        self.animating.follow(&mut self.media, &cx, None, nodes);
        // Anchored boxes are placed again: where they follow their anchors to, and whether they show.
        self.movers.read(&self.layouter);
        if !self.movers.is_empty() || !self.media.follow.is_empty() || !self.media.hidden.is_empty() {
            anchored::follow(
                &self.movers,
                self.page_scroll,
                &self.looks.placed,
                &frame.layout,
                &mut self.media,
                nodes,
                only_moved,
            );
        }
        watch.lap(Stage::Animate);
    }

    /// Puts a new `layout` in place of the last, and finds what it moved. A list that can't be patched for it takes its new
    /// shape in a splice, if it can.
    fn take_layout(
        &mut self,
        so_far: &mut Progress,
        layout: LayoutResult,
        places: Option<glide::Places>,
        work: &mut UpdateWork,
        watch: &mut Stopwatch,
    ) {
        let viewport = so_far.viewport;
        let UpdateWork { nodes, texts, .. } = work;
        let (frame, paint_index) = self.current.as_mut().expect("a live frame");
        so_far.replaced = true;
        let old = std::mem::replace(&mut frame.layout, layout);
        // What came in by a transform of its own size has one now.
        let mut late = std::mem::take(&mut frame.styles.transition_from);
        if !late.is_empty() {
            transition(
                &mut self.media,
                TransitionCtx {
                    tree: &self.tree,
                    styles: &frame.styles,
                    layout: &old,
                    fresh: Some(&frame.layout),
                    late: true,
                    viewport: (viewport.width, viewport.height),
                    registry: self.index.as_ref().expect("the rule index").registry(),
                },
                &mut late,
                false,
                nodes,
            );
            frame.styles.transition_from = late;
        }
        let (restyled, laid_out) = (nodes.len(), texts.len());
        so_far.patchable =
            !so_far.viewing && layout_moves(&old, &frame.layout, paint_index, &frame.styles, nodes, texts);
        if !so_far.patchable {
            nodes.truncate(restyled);
            texts.truncate(laid_out);
        }
        let (input, page) = (&mut self.input, &mut self.page_scroll);
        nodes.extend(
            self.anchoring
                .hold(&frame.layout, &mut self.media, input, page, viewport.height),
        );
        // An inline element gets a box, or loses it, with text alone.
        let rescan = self.extents_stale || !frame.layout.same_shape(&old);
        clamp_scrolls(
            &self.tree,
            &frame.styles,
            &frame.layout,
            &mut self.media,
            nodes,
            &mut self.scroll_ranges,
            &mut self.extents,
            rescan,
            None,
        );
        self.extents_stale = false;
        self.carousels.laid_out();
        (self.gliders).start(places, &mut self.media, &frame.styles, &frame.layout, nodes);
        // Rows added to a scroll container or taken out of it, and children added to or taken out of
        // other boxes, are spliced into the list, with where they went, and what moved patched after.
        if !so_far.patchable && !so_far.viewing {
            watch.lap(Stage::Layout);
            so_far.reshaped = crate::paint::splice(
                &mut frame.display_list,
                paint_index,
                &old,
                nodes,
                texts,
                &self.tree,
                &self.atoms,
                &frame.styles,
                &frame.layout,
                &mut self.engine,
                (viewport.width, viewport.height),
                &self.media,
            );
            so_far.patchable = so_far.reshaped;
            if so_far.reshaped {
                so_far.reshape = paint_index.take_splice(Vec::new());
                so_far.unspliced = paint_index.take_unspliced();
            } else {
                so_far.why = paint_index.take_fallback();
            }
            watch.lap(Stage::Paint);
        }
        // Those faded by other boxes than they were, though drawn where they were.
        nodes.extend(
            old.faded_otherwise(&frame.layout)
                .filter(|&n| self.tree.get(n).is_some()),
        );
        self.layouter.recycle(old);
    }
}

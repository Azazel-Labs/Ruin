//! An update's last stage: the display list takes in what changed, patched, spliced or built again.

use super::*;

impl Document {
    /// Lists what paint has to redo: the restyled elements, and what moved. Returns where the boxes that glide to their new
    /// places are.
    pub(super) fn find_unpainted(&mut self, so_far: &mut Progress, work: &mut UpdateWork) -> Option<glide::Places> {
        let UpdateWork {
            svgs_changed,
            scrolled,
            translated,
            repainted,
            nodes,
            recolored,
            changes,
            path,
            ..
        } = work;
        let (frame, paint_index) = self.current.as_mut().expect("a live frame");
        // What paint has to redo: the restyled elements, and what moved.
        nodes.extend(changes.iter().map(|c| c.node));
        self.carousels
            .styled(&self.tree, &frame.styles, changes.iter().map(|c| c.node));
        self.looks
            .sync(&self.tree, &frame.styles, changes.iter().map(|c| c.node));
        // Boxes with a transition of `-ruin-move` go to where a change puts them from where they are.
        let restyled = changes.iter().map(|c| c.node);
        self.gliders.sync(&self.tree, &frame.styles, restyled);
        let places = (so_far.relayout && !so_far.resized && (so_far.spliced || so_far.sampled))
            .then(|| self.gliders.places(&frame.layout, &self.media));
        // What's drawn in an svg is painted with the svg's box (in a document with one).
        if self.has_svg
            && let Some(svg) = self.atoms.get("svg")
        {
            svg_roots(&self.tree, svg, nodes, path, svgs_changed);
            svg_roots(&self.tree, svg, &unboxed(translated, &frame.layout), path, svgs_changed);
            // What reads from an svg (a use, a clip path, a gradient) is repainted when any svg changes.
            let readers = paint_index.readers();
            if !readers.is_empty()
                && svgs_changed
                    .iter()
                    .any(|&n| self.tree.element(n).is_some_and(|e| e.tag == svg))
            {
                nodes.extend_from_slice(readers);
            }
        }
        // Moved boxes are repainted as restyled ones are.
        so_far.restyled = !changes.is_empty()
            || !svgs_changed.is_empty()
            || !translated.is_empty()
            || !repainted.is_empty()
            || so_far.transitioned;
        // Boxes restyled in their colors alone, laid out where they were, are recolored in place (paint tells apart
        // those a translate or a transition moved, which may give them a transform).
        if !so_far.relayout && svgs_changed.is_empty() && scrolled.is_empty() {
            recolored.extend(
                changes
                    .iter()
                    .filter(|c| c.recolor && repainted.binary_search(&c.node).is_err())
                    .map(|c| c.node),
            );
            recolored.sort_unstable();
        }
        discrete::repaint_widths(
            &self.tree,
            &frame.styles,
            &self.media,
            &frame.display_list.tracks,
            translated,
            nodes,
        );
        // What's near the view is looked for again once a box may be elsewhere: scrolls alone say so themselves.
        let moves = |&n: &NodeId| (frame.styles.get(n)).is_some_and(|s| crate::paint::may_move(s, &self.media, n));
        self.skip.stale |= frame.styles.skipping
            && (so_far.relayout
                || !translated.is_empty()
                || changes.iter().any(|c| !c.recolor)
                || repainted.iter().any(moves));
        nodes.append(translated);
        nodes.append(repainted);
        // A view transition draws the page's boxes elsewhere than they're laid out, which a patch follows only while
        // they stay where they are.
        so_far.running = self.media.view_transition.is_some();
        // One that just ended is still in the list, its pictures among what they show: nothing there is patched.
        so_far.viewing = so_far.running || paint_index.shows_view();
        so_far.patchable = !so_far.viewing || (so_far.running && !so_far.relayout);
        so_far.why = (!so_far.patchable).then_some(Fallback::ViewTransition);
        places
    }

    /// Moves the anchored boxes whose anchors scroll, which may show or hide them, and says whether it did.
    pub(super) fn follow_scrolls(&mut self, so_far: &Progress, work: &mut UpdateWork) -> bool {
        let UpdateWork {
            scrolled,
            nodes,
            only_moved,
            ..
        } = work;
        let (frame, _) = self.current.as_ref().expect("a live frame");
        let followed = !so_far.relayout
            && !scrolled.is_empty()
            && !self.movers.anchored.is_empty()
            && anchored::follow(
                &self.movers,
                self.page_scroll,
                &self.looks.placed,
                &frame.layout,
                &mut self.media,
                nodes,
                only_moved,
            );
        self.skip.stale |= followed;
        followed
    }

    /// The update when nothing changed but maybe how far containers are scrolled: each one's transform is rewritten.
    /// `None` when the list needs more than that.
    pub(super) fn paint_scrolls(
        &mut self,
        so_far: &mut Progress,
        work: &mut UpdateWork,
        watch: &mut Stopwatch,
    ) -> Option<Damage> {
        let viewport = so_far.viewport;
        let UpdateWork { scrolled, .. } = work;
        let (frame, paint_index) = self.current.as_mut().expect("a live frame");
        if scrolled.is_empty() {
            self.history.path(PaintPath::None, None);
            return Some(Damage::None);
        }
        watch.lap(Stage::Layout);
        // Scrolling alone rewrites each scroll container's transform.
        if let Some(ranges) = crate::paint::scroll(
            &mut frame.display_list,
            paint_index,
            &frame.layout,
            &frame.styles,
            &self.media,
            scrolled,
        ) {
            self.history.path(PaintPath::Scroll, None);
            return Some(if ranges.is_empty() {
                Damage::None
            } else {
                Damage::Paint(ranges)
            });
        }
        let scroll_why = paint_index.take_fallback();
        // Into a chunk that draws other children: those that left go and those that came are drawn, and then
        // the content moves; a list that took other children is new whatever finishes it.
        so_far.reshaped = crate::paint::slide(
            &mut frame.display_list,
            paint_index,
            scrolled,
            &self.tree,
            &self.atoms,
            &frame.styles,
            &frame.layout,
            &mut self.engine,
            (viewport.width, viewport.height),
            &self.media,
        );
        if so_far.reshaped
            && let Some(ranges) = crate::paint::scroll(
                &mut frame.display_list,
                paint_index,
                &frame.layout,
                &frame.styles,
                &self.media,
                scrolled,
            )
        {
            return Some(self.spliced(ranges, scroll_why));
        }
        so_far.why = paint_index.take_fallback().or(scroll_why);
        None
    }

    /// Highlights selected and marked text where it's laid out now: the texts whose highlights changed are drawn again, and
    /// every text when the layout was made again (their indices may have moved).
    pub(super) fn highlight_texts(&mut self, so_far: &mut Progress, work: &mut UpdateWork) {
        let viewport = so_far.viewport;
        let UpdateWork { texts, .. } = work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        let lit = self.selections.any() || !self.text_marks.is_empty() || !self.media.highlights.is_empty();
        if self.selections.stale || (so_far.relayout && lit) {
            self.selections.stale = false;
            let changed = highlight::highlights(
                (&self.selections, &self.text_marks),
                CascadeInput {
                    tree: &self.tree,
                    atoms: &mut self.atoms,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    source: self.page,
                    viewport: (viewport.width, viewport.height),
                    fonts: None,
                },
                &frame.layout,
                &mut frame.styles,
                &mut frame.diagnostics,
                &mut self.media.highlights,
                texts,
            );
            if so_far.replaced && (changed || !self.media.highlights.is_empty()) {
                so_far.patchable = false;
                so_far.why = Some(Fallback::HighlightsMoved);
            }
        }
    }

    /// Patches what `work` lists in the display list. `None` when its shape changes in a way that has to be built again.
    pub(super) fn patch_paint(&mut self, so_far: &mut Progress, work: &mut UpdateWork) -> Option<Damage> {
        let viewport = so_far.viewport;
        let UpdateWork {
            svgs_changed,
            nodes,
            recolored,
            only_moved,
            texts,
            ..
        } = work;
        let (frame, paint_index) = self.current.as_mut().expect("a live frame");
        nodes.sort_unstable();
        // A translated box nothing else changed only moved: just its transform is rewritten.
        only_moved.retain(|n| {
            let at = nodes.partition_point(|x| x < n);
            nodes.get(at + 1) != Some(n)
        });
        nodes.dedup();
        // Boxes that only draw something else in their content box (an animation's next frame, an svg's
        // drawing), unless they're repainted whole anyway. One that only moved has just its transform
        // rewritten, so its content is drawn again too (a `lottie` in a box a transform animation moves).
        svgs_changed.sort_unstable();
        svgs_changed.dedup();
        svgs_changed.retain(|n| nodes.binary_search(n).is_err() || only_moved.binary_search(n).is_ok());
        let canvas = frame.display_list.canvas;
        let Some(ranges) = crate::paint::patch(
            &mut frame.display_list,
            paint_index,
            nodes,
            recolored,
            only_moved,
            svgs_changed,
            texts,
            &self.tree,
            &self.atoms,
            &frame.styles,
            &frame.layout,
            &mut self.engine,
            (viewport.width, viewport.height),
            &self.media,
        ) else {
            so_far.why = paint_index.take_fallback().or(so_far.why);
            return None;
        };
        if so_far.reshaped {
            return Some(self.finish_reshape(so_far, ranges, canvas));
        }
        // A box's decor that took more commands or fewer (a background that shows on hover) was spliced.
        if paint_index.spliced() {
            return Some(self.spliced(ranges, None));
        }
        // A canvas color that changed alone is a patch of no commands.
        Some(if ranges.is_empty() && frame.display_list.canvas == canvas {
            self.history.path(PaintPath::None, None);
            Damage::None
        } else {
            self.history.path(PaintPath::Patch, None);
            Damage::Paint(ranges)
        })
    }

    /// What a renderer takes in when the list was spliced and then patched: the splice, then what the patch changed in place
    /// (`ranges`) or spliced after it. That's one splice to it, unless either can't be spliced in (a layer came or went)
    /// or the canvas changed from `canvas`.
    fn finish_reshape(
        &mut self,
        so_far: &mut Progress,
        ranges: Vec<Range<usize>>,
        canvas: crate::style::values::Color,
    ) -> Damage {
        let (frame, paint_index) = self.current.as_mut().expect("a live frame");
        let mut edit = match so_far.reshape.take() {
            Some(edit) if frame.display_list.canvas == canvas => edit,
            edit => {
                let why = match edit {
                    Some(_) => Fallback::CanvasColorChanged,
                    None => Fallback::LayerSpliced,
                };
                if let Some(edit) = edit {
                    paint_index.give_back_splice(edit);
                }
                if let Some(edit) = paint_index.take_splice(ranges) {
                    paint_index.give_back_splice(edit);
                }
                let at = so_far.unspliced.or(paint_index.take_unspliced());
                let at = at.filter(|_| why == Fallback::LayerSpliced);
                self.history.path_for(PaintPath::Reshape, Some(why), at);
                return Damage::Full;
            }
        };
        if !paint_index.spliced() {
            edit.change(&ranges);
            paint_index.give_back(ranges);
            self.history.path(PaintPath::Splice, None);
            return Damage::Splice(edit);
        }
        match paint_index.take_splice(ranges) {
            Some(next) => {
                edit.then(&next, frame.display_list.cmds.len());
                paint_index.give_back_splice(next);
                self.history.path(PaintPath::Splice, None);
                Damage::Splice(edit)
            }
            None => {
                paint_index.give_back_splice(edit);
                let at = paint_index.take_unspliced();
                self.history
                    .path_for(PaintPath::Reshape, Some(Fallback::LayerSpliced), at);
                Damage::Full
            }
        }
    }

    /// What a renderer takes in of a splice alone, `ranges` having changed in place: all of the list when it can't be
    /// spliced in. `why` says why the list wasn't only patched, for the history.
    fn spliced(&mut self, ranges: Vec<Range<usize>>, why: Option<Fallback>) -> Damage {
        let (_, paint_index) = self.current.as_mut().expect("a live frame");
        match paint_index.take_splice(ranges) {
            Some(edit) => {
                self.history.path(PaintPath::Splice, why);
                Damage::Splice(edit)
            }
            None => {
                let at = paint_index.take_unspliced();
                self.history
                    .path_for(PaintPath::Reshape, Some(Fallback::LayerSpliced), at);
                Damage::Full
            }
        }
    }

    /// Builds the display list again, from the live styles and layout.
    pub(super) fn repaint(&mut self, so_far: &Progress) -> Damage {
        let viewport = so_far.viewport;
        let (frame, paint_index) = self.current.as_mut().expect("a live frame");
        crate::paint::rebuild(
            &mut frame.display_list,
            paint_index,
            &self.tree,
            &self.atoms,
            &frame.styles,
            &frame.layout,
            &mut self.engine,
            (viewport.width, viewport.height),
            &self.media,
        );
        self.history.path(PaintPath::Rebuild, so_far.why);
        Damage::Full
    }
}

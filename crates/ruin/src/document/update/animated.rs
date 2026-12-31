//! An update's second stage: animations and transitions start, stop and follow what was restyled.

use super::*;

impl Document {
    /// Starts, changes and stops animations and transitions with the restyled elements' styles, and says whether that
    /// draws anything otherwise.
    pub(super) fn animate_restyled(&mut self, so_far: &Progress, work: &mut UpdateWork) -> bool {
        let Progress {
            viewport,
            media_changed,
            resized,
            spliced,
            ..
        } = *so_far;
        let UpdateWork {
            texts_changed,
            scrolled,
            translated,
            only_moved,
            changes,
            ..
        } = &mut *work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        if !self.splices.removed.is_empty() {
            self.animating.retain(
                &self.media,
                &self.tree,
                #[cfg(feature = "event-trace")]
                (&self.atoms, self.events.frame),
            );
            self.media.tracks.retain(|t| self.tree.get(t.node).is_some());
            self.media.ramps.retain(|r| self.tree.get(r.node).is_some());
        }
        // Keyframe animations start, change or stop with the styles, and end with the clock; so do transitions.
        // The boxes whose drawing that changes (painted or not, in a layer or not) are painted again.
        let mut media_nodes: Vec<NodeId> = if media_changed {
            self.tree
                .descendants(self.tree.root())
                .chain(self.tree.generated_boxes())
                .chain(self.tree.scroll_parts())
                .collect()
        } else {
            Vec::new()
        };
        media_nodes.sort_unstable();
        media_nodes.dedup();
        // Of the boxes translated, or moved by a transform animation paint follows, those that only moved, unless
        // something else changes them too (see below): what animations and transitions repaint goes with them.
        // (Those whose text stroke's width animates draw their text again: few, and those of most pages none.)
        let strokes = self
            .media
            .tracks
            .iter()
            .any(|t| t.property == Animatable::TextStrokeWidth);
        only_moved.extend(
            translated
                .iter()
                .filter(|&&n| !strokes || self.media.track(n, Animatable::TextStrokeWidth).is_none()),
        );
        // Triggers that follow scrolling look at where boxes are once they're laid out.
        self.animating.awaiting_layout =
            resized || spliced || !texts_changed.is_empty() || changes.iter().any(|c| c.layout);
        let mut animated = (media_changed || !changes.is_empty() || !self.animating.idle(&self.media))
            && self.animating.sync(
                &mut self.media,
                &animate::animation_ctx!(self, viewport, &frame.styles, &frame.layout),
                changes
                    .iter()
                    .filter(|_| !media_changed)
                    .map(|c| c.node)
                    .chain(media_nodes)
                    .chain(self.splices.removed.iter().copied()),
                translated,
            );
        // Scroll-driven animations of what scrolled move with it, without a restyle.
        if !scrolled.is_empty() {
            animated |= self.animating.follow(
                &mut self.media,
                &animate::animation_ctx!(self, viewport, &frame.styles, &frame.layout),
                Some(scrolled.as_slice()),
                translated,
            );
        }
        // Transitions of registered custom properties start from what restyled elements were; with them and the
        // keyframe animations just started, the elements whose samples changed are restyled again.
        let registry = self.index.as_ref().expect("the rule index").registry().clone();
        if !frame.styles.transition_from.is_empty() || !self.media.properties.is_empty() {
            property::transition(
                &mut self.media,
                &registry,
                &self.tree,
                &frame.styles,
                (viewport.width, viewport.height),
                &frame.styles.transition_from,
            );
        }
        let before = changes.len();
        if self.restyle_samples(viewport, work) {
            self.animating.restyled();
            let (frame, _) = self.current.as_ref().expect("a live frame");
            animated |= self.animating.sync(
                &mut self.media,
                &animate::animation_ctx!(self, viewport, &frame.styles, &frame.layout),
                work.changes[before..].iter().map(|c| c.node),
                &mut work.translated,
            );
        }
        let UpdateWork {
            translated, changes, ..
        } = work;
        let (frame, _) = self.current.as_mut().expect("a live frame");
        let mut from = std::mem::take(&mut frame.styles.transition_from);
        let drawn = animated | (!from.is_empty() || !self.media.tracks.is_empty() || !self.media.ramps.is_empty())
            && transition(
                &mut self.media,
                TransitionCtx {
                    tree: &self.tree,
                    styles: &frame.styles,
                    layout: &frame.layout,
                    fresh: None,
                    late: false,
                    viewport: (viewport.width, viewport.height),
                    registry: &registry,
                },
                &mut from,
                !changes.is_empty(),
                translated,
            );
        frame.styles.transition_from = from;
        drawn
    }
}

//! One pass of an update: what it takes in, and the short way through one with nothing to take in.

use super::*;

impl Document {
    /// Runs another `pass` of an update that changed `before` so far: what both changed.
    pub(crate) fn joined(
        &mut self,
        before: Damage,
        pass: fn(&mut Self, Viewport) -> Damage,
        viewport: Viewport,
    ) -> Damage {
        let after = pass(self, viewport);
        let now = self.current.as_ref().map_or(0, |f| f.0.display_list.cmds.len());
        field::join(before, after, now)
    }

    pub(crate) fn update_pass(&mut self, viewport: Viewport) -> Damage {
        profiling::scope!("ruin update pass");
        #[cfg(feature = "inspect")]
        {
            self.motion_captures.restyled = false;
        }
        let quiet = self.is_quiet(viewport);
        // Tests and debug builds take the long way too, and see that it finds nothing either.
        if quiet && !cfg!(debug_assertions) {
            self.animating.awaiting_layout = false;
            self.history.path(PaintPath::None, None);
            #[cfg(feature = "inspect")]
            self.sync_motion_captures(viewport);
            return Damage::None;
        }
        let mut work = std::mem::take(&mut self.work);
        std::mem::swap(&mut self.restyle, &mut work.roots);
        self.restyle_at.clear();
        std::mem::swap(&mut self.texts_changed, &mut work.texts_changed);
        std::mem::swap(&mut self.svgs_changed, &mut work.svgs_changed);
        std::mem::swap(&mut self.scrolled, &mut work.scrolled);
        std::mem::swap(&mut self.translated, &mut work.translated);
        work.translated.sort_unstable();
        work.translated.dedup();
        std::mem::swap(&mut self.repainted, &mut work.repainted);
        work.repainted.sort_unstable();
        work.repainted.dedup();
        self.note_asked(&work);
        let mut watch = Stopwatch::start(self.timing.on || self.history.on);
        let mut damage = self.update_with(viewport, &mut work, &mut watch);
        self.follow_text_fields(&mut damage);
        // What an update does after its last lap is paint's.
        watch.lap(Stage::Paint);
        if self.timing.on {
            watch.add_to(&mut self.timing.last);
        }
        if self.history.on {
            watch.add_to(&mut self.history.pending.timings);
        }
        self.note_done(&work, &damage);
        self.skip.stale |= damage == Damage::Full;
        self.anchoring.told.clear();
        work.clear();
        self.work = work;
        debug_assert!(!quiet || damage == Damage::None, "a quiet page changed: {damage:?}");
        #[cfg(feature = "inspect")]
        self.sync_motion_captures(viewport);
        damage
    }

    /// Draws the page's text from what [`Document::set_text_fields`] said since: the list is the same but for that, and a
    /// renderer takes it whole.
    fn follow_text_fields(&mut self, damage: &mut Damage) {
        if let Some((frame, _)) = &mut self.current
            && frame.display_list.text_fields != self.media.text_fields
        {
            frame.display_list.text_fields = self.media.text_fields;
            *damage = Damage::Full;
            self.history.path(PaintPath::Reshape, Some(Fallback::TextFieldsChanged));
        }
    }

    /// Whether a pass has nothing to take in: nothing changed since the last one, and nothing moves with the clock. Most
    /// frames of most pages are so, and asking it all here runs much less code than a pass that finds nothing to do. It
    /// may say no of a page that's quiet, so what's rare is asked in the plainest way.
    ///
    /// Whatever else makes a pass do something must be asked here too.
    pub(super) fn is_quiet(&self, viewport: Viewport) -> bool {
        let (Some((frame, painted)), Some(index)) = (&self.current, &self.index) else {
            return false;
        };
        let (media, animating) = (&self.media, &self.animating);
        // What was changed.
        !self.restructured
            && self.restyle.is_empty()
            && self.restyle_at.is_empty()
            && self.texts_changed.is_empty()
            && self.svgs_changed.is_empty()
            && self.scrolled.is_empty()
            && self.translated.is_empty()
            && self.repainted.is_empty()
            && self.splices.is_empty()
            && self.skip.turned.is_empty()
            && !self.selections.stale
            && self.anchoring.told.is_empty()
            // What moves with the clock, a finger or the styles just made.
            && media.tracks.is_empty()
            && media.ramps.is_empty()
            && media.properties.is_empty()
            && animating.idle(media)
            && animating.custom().is_empty()
            && self.input.touch.at_rest()
            && self.leaving.is_empty()
            && self.generated_context.is_idle()
            && !self.tree.has_generated()
            && !self.tree.has_beside()
            && frame.styles.generated.is_empty()
            && frame.styles.custom_samples.is_empty()
            && frame.styles.transition_from.is_empty()
            && frame.styles.layout_samples.is_empty()
            && media.view_transition.is_none()
            && !painted.shows_view()
            // What it's in, and what its text is drawn from.
            && frame.display_list.text_fields == media.text_fields
            && frame.viewport == viewport
            && index.environment() == self.media_environment(viewport)
    }
}

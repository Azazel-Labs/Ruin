//! A frame made from scratch, and the live one as it is.

use super::*;

/// Lays a document out: with where its images are opaque, which a float's shape can be.
pub(super) fn layouter(images: &Arc<ShapeImages>) -> Layouter {
    let mut l = Layouter::default();
    l.set_opaque_rows(Arc::clone(images) as _);
    l
}

impl Document {
    /// Computes styles, lays out and paints, from scratch.
    pub fn frame(&mut self, viewport: Viewport) -> Frame {
        profiling::scope!("ruin frame");
        self.sync_selects();
        self.sync_areas();
        #[cfg(feature = "code-editor")]
        self.sync_code(viewport);
        self.sync_scenes();
        self.sync_fits();
        let live = self.catch_up_animations();
        let mut frame = self.run(viewport, false, &mut Stopwatch::start(false)).0;
        // The first frame of a page never updated: its scroll buttons and markers show where it's scrolled too.
        if self.current.is_none() && (self.tree.has_beside() || self.carousels.any()) {
            self.carousels
                .styled(&self.tree, &frame.styles, self.tree.descendants(self.tree.root()));
            for _ in 0..carousel::PASSES {
                self.current = Some((frame, PaintIndex::default()));
                let changed = self.sync_carousels();
                frame = self.current.take().expect("the frame just put there").0;
                if !changed {
                    break;
                }
                frame = self.run(viewport, false, &mut Stopwatch::start(false)).0;
            }
        }
        #[cfg(feature = "code-editor")]
        if self.current.is_none() && self.has_code_editors() {
            frame = self.settle_fresh_code(frame, viewport);
        }
        // Cameras that keep something in view are placed for the size this layout gave their boxes.
        if self.fit_views(&frame.layout) {
            frame = self.run(viewport, false, &mut Stopwatch::start(false)).0;
        }
        if let Some((tracks, animating)) = live {
            (self.media.tracks, self.animating) = (tracks, animating);
        }
        self.show_films(&mut frame.display_list);
        frame
    }

    /// The live frame, as of the last [`Document::update`].
    pub fn current(&self) -> Option<&Frame> {
        self.current.as_ref().map(|c| &c.0)
    }

    /// The live frame with the text engine, for a renderer to draw the frame's display list (rasterizing new
    /// glyphs with the engine) without copying it.
    pub fn current_with_engine(&mut self) -> Option<(&Frame, &mut TextEngine)> {
        Some((&self.current.as_ref()?.0, &mut self.engine))
    }
}

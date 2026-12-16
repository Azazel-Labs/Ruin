//! An optional, separate document over the page. Its fonts and deltas never enter the inspected document.

use sprig_document::FrameDelta;
use sprig_reflector::InspectorPanel;

use crate::*;

mod input;
#[cfg(feature = "gpu")]
mod render;
#[cfg(feature = "gpu")]
pub(crate) use render::InspectorGpu;
#[cfg(test)]
mod tests;

pub(crate) struct Inspector {
    doc: Document,
    panel: InspectorPanel,
    fresh: bool,
    scale: Option<f32>,
    /// Whether the page's next update records what it touched, for the frame capture taken after it.
    capturing: bool,
}

#[derive(Default)]
pub(crate) struct InspectorFrame {
    pub(crate) delta: FrameDelta,
    pub(crate) visible: bool,
    pub(crate) fresh: bool,
}

impl Inspector {
    pub(crate) fn is_animating(&self) -> bool {
        self.doc.is_animating()
    }

    /// The inspector's document, when it has the keyboard (`input` says whether it does).
    pub(crate) fn keyboard_document<'a>(&'a self, input: &sprig_reflector::InspectorInput) -> Option<&'a Document> {
        input.captures_keyboard().then_some(&self.doc)
    }

    /// The panel's pointer cursor, when it has the pointer (`input` says whether it does).
    pub(crate) fn cursor<'a>(&'a self, input: &sprig_reflector::InspectorInput) -> Option<&'a str> {
        input.captures_pointer().then(|| self.doc.cursor(User::FIRST))
    }

    fn new(page: &mut Document) -> Self {
        let (doc, panel) = InspectorPanel::create(page);
        Self {
            doc,
            panel,
            fresh: true,
            scale: None,
            capturing: false,
        }
    }

    pub(crate) fn reset_selection(&mut self, page: &mut Document) {
        // A reloaded document can reuse node indices; they do not name the same elements.
        self.panel.observe(page);
    }

    fn record(
        &mut self,
        page: &Document,
        changed: bool,
        view: Viewport,
        scroll: f32,
        scale: f32,
        out: &mut InspectorFrame,
    ) {
        self.panel.sync(&mut self.doc, page, changed, scroll);
        let mut damage = self.doc.update(view);
        if self.scale != Some(scale) {
            self.doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        self.doc.record_delta(&damage, scale, &mut out.delta);
        self.doc.give_back_damage(damage);
        self.scale = Some(scale);
        out.visible = true;
        out.fresh = std::mem::take(&mut self.fresh);
    }
}

impl Page {
    pub(crate) fn record_inspector(&mut self, damage: &Damage, out: &mut InspectorFrame) {
        let view = Viewport {
            width: self.size.0 as f32 / self.scale,
            height: self.height(),
            auto_height: false,
        };
        if let Some(inspector) = &mut self.inspector {
            inspector.doc.set_time(self.doc.time());
            inspector.record(&self.doc, *damage != Damage::None, view, self.scroll, self.scale, out);
            if let Some(site) = inspector.panel.take_open_request()
                && let Err(e) = sprig_reflector::open_in_editor(&site)
            {
                eprintln!(
                    "can't open {} in an editor (set SPRIG_EDITOR): {e}",
                    sprig_reflector::full_site(&site)
                );
            }
            // Capture frame: the next update records what it touched, and the frame after it is captured.
            if inspector.capturing {
                inspector.capturing = false;
                if let Some(capture) = sprig_render::capture::FrameCapture::current(&mut self.doc, self.scale) {
                    inspector.panel.show_capture(capture);
                }
            } else if inspector.panel.take_capture_request() {
                self.doc.record_update_detail();
                inspector.capturing = true;
            }
            if inspector.panel.take_close_request() {
                // The panel's Close button, as Ctrl+Shift+W: the next frame drops its scene.
                self.toggle_inspector();
            }
        } else if out.visible {
            // Recycled packets release the old inspector scene after closing.
            *out = InspectorFrame::default();
        }
    }
}

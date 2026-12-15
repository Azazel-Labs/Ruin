//! The widget inspector in a clip: `key Ctrl+Shift+W` opens it over the page as `sprig view` does, input goes to
//! the panel or the page by the same routing, and each frame draws the panel's document over the page's.

use sprig::{Document, Input, User, Viewport};

#[cfg(feature = "inspector")]
use sprig::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute};

#[derive(Default)]
pub(super) struct Inspect {
    #[cfg(feature = "inspector")]
    input: InspectorInput,
    #[cfg(feature = "inspector")]
    overlay: Option<(Document, InspectorPanel)>,
}

#[cfg(feature = "inspector")]
impl Inspect {
    /// Sends `input` to the open panel or the page, as the window's host routes it.
    pub(super) fn send(&mut self, page: &mut Document, input: Input<'_>) {
        let overlay = self
            .overlay
            .as_mut()
            .map(|(document, panel)| InspectorOverlay { document, panel });
        match self.input.route(page, overlay, input) {
            InspectorRoute::Page => {
                page.input(User::FIRST, input);
            }
            InspectorRoute::Consumed => {}
            InspectorRoute::Toggle => {
                self.overlay = match self.overlay.take() {
                    Some(_) => None,
                    None => Some(InspectorPanel::create(page)),
                };
            }
        }
    }

    /// The open panel's document, which steps aim into before the page.
    pub(super) fn document(&self) -> Option<&Document> {
        self.overlay.as_ref().map(|(doc, _)| doc)
    }

    /// Brings the open panel up to date with the page, laid out at `viewport`, and returns its document.
    pub(super) fn update(&mut self, page: &Document, changed: bool, viewport: Viewport) -> Option<&mut Document> {
        let (doc, panel) = self.overlay.as_mut()?;
        doc.set_time(page.time());
        panel.sync(doc, page, changed, 0.0);
        if panel.take_close_request() {
            self.overlay = None;
            return None;
        }
        let (doc, _) = self.overlay.as_mut()?;
        doc.update(viewport);
        Some(doc)
    }
}

#[cfg(not(feature = "inspector"))]
impl Inspect {
    pub(super) fn send(&mut self, page: &mut Document, input: Input<'_>) {
        page.input(User::FIRST, input);
    }

    pub(super) fn document(&self) -> Option<&Document> {
        None
    }

    pub(super) fn update(&mut self, _: &Document, _: bool, _: Viewport) -> Option<&mut Document> {
        None
    }
}

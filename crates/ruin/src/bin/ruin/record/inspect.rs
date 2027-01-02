//! The widget inspector in a clip: `key Ctrl+Shift+W` opens it over the page as `ruin view` does, input goes to
//! the panel or the page by the same routing, and each frame draws the panel's document over the page's.

use ruin::{Document, Input, User, Viewport};

#[cfg(feature = "inspector")]
use ruin::reflector::{PageFrame, PageInspector};

#[derive(Default)]
pub(super) struct Inspect {
    #[cfg(feature = "inspector")]
    inspector: PageInspector,
}

#[cfg(feature = "inspector")]
impl Inspect {
    /// Sends `input` to the open panel or the page, as the window's host routes it.
    pub(super) fn send(&mut self, page: &mut Document, input: Input<'_>) {
        if !self.inspector.input(page, input) {
            page.input(User::FIRST, input);
        }
    }

    /// The open panel's document, which steps aim into before the page.
    pub(super) fn document(&self) -> Option<&Document> {
        self.inspector.document()
    }

    /// Brings the open panel up to date with the page, laid out at `viewport` and drawn at `scale`, and returns its
    /// document.
    pub(super) fn update(
        &mut self,
        page: &mut Document,
        changed: bool,
        viewport: Viewport,
        scale: f32,
    ) -> Option<&mut Document> {
        self.inspector.follow(page, PageFrame::new(scale).with_changed(changed));
        let doc = self.inspector.document_mut()?;
        doc.set_time(page.time());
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

    pub(super) fn update(&mut self, _: &mut Document, _: bool, _: Viewport, _: f32) -> Option<&mut Document> {
        None
    }
}

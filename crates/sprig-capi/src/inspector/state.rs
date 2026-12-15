use crate::document::SprigDocument;
use sprig::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute};
use sprig::{Document, Input, User};

pub(crate) struct Overlay {
    pub(crate) doc: Box<SprigDocument>,
    pub(crate) panel: InspectorPanel,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) overlay: Option<Overlay>,
    /// The source line last clicked in the panel, until the host takes it.
    pub(crate) open: Option<sprig::CodeSite>,
    input: InspectorInput,
}

impl State {
    pub(crate) fn captures_keyboard(&self) -> bool {
        self.overlay.is_some() && self.input.captures_keyboard()
    }

    pub(crate) fn cursor(&self) -> Option<&str> {
        self.overlay
            .as_ref()
            .filter(|_| self.input.captures_pointer())
            .map(|o| o.doc.doc.cursor(User::FIRST))
    }

    pub(crate) fn input(&mut self, page: &mut Document, input: Input<'_>) -> bool {
        let overlay = self.overlay.as_mut().map(|o| InspectorOverlay {
            document: &mut o.doc.doc,
            panel: &mut o.panel,
        });
        match self.input.route(page, overlay, input) {
            InspectorRoute::Page => false,
            InspectorRoute::Consumed => true,
            InspectorRoute::Toggle => {
                self.overlay = if self.overlay.is_some() {
                    None
                } else {
                    let (doc, panel) = InspectorPanel::create(page);
                    Some(Overlay {
                        doc: Box::new(SprigDocument::new(doc)),
                        panel,
                    })
                };
                true
            }
        }
    }

    pub(crate) fn update(&mut self, page: &Document, size: (u32, u32), scale: f32, changed: bool) {
        if let Some(o) = self.overlay.as_mut() {
            o.panel.sync(&mut o.doc.doc, page, changed, 0.0);
            if let Some(site) = o.panel.take_open_request() {
                self.open = Some(site);
            }
            if o.panel.take_close_request() {
                // The panel's Close button, as the shortcut.
                self.overlay = None;
                return;
            }
            o.doc.update_frame(size.0, size.1, scale);
        }
    }
}

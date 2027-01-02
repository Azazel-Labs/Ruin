use crate::document::RuinDocument;
use ruin::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute, PageFrame};
use ruin::{Document, Input, User};

pub(crate) struct Overlay {
    pub(crate) doc: Box<RuinDocument>,
    pub(crate) panel: InspectorPanel,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) overlay: Option<Overlay>,
    /// The source line last clicked in the panel, until the host takes it.
    pub(crate) open: Option<ruin::CodeSite>,
    input: InspectorInput,
}

impl State {
    /// The panel's document, while what's typed goes to it: its filter boxes are text fields.
    pub(crate) fn typed_in(&mut self) -> Option<&mut Document> {
        let o = self.overlay.as_mut().filter(|_| self.input.captures_keyboard())?;
        Some(&mut o.doc.doc)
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
                self.toggle(page);
                true
            }
        }
    }

    fn toggle(&mut self, page: &mut Document) {
        self.overlay = if self.overlay.is_some() {
            None
        } else {
            let (doc, panel) = InspectorPanel::create(page);
            Some(Overlay {
                doc: Box::new(RuinDocument::new(doc)),
                panel,
            })
        };
    }

    /// Opens or closes it, as the shortcut does.
    pub(crate) fn set_open(&mut self, page: &mut Document, open: bool) {
        if open != self.overlay.is_some() {
            // What the page had of the keyboard and the pointer is let go.
            page.input(User::FIRST, Input::Blur);
            self.toggle(page);
        }
    }

    /// `page` took the place of `old`: what was picked and folded there is so here.
    pub(crate) fn replace_page(&mut self, old: &Document, page: &mut Document) {
        if let Some(o) = self.overlay.as_mut() {
            o.panel.replace_page(Some(old), page);
        }
    }

    /// What the core drawing `page` did with its newest update.
    #[cfg(feature = "gpu")]
    pub(crate) fn rendered(&mut self, page: &mut Document, note: ruin::document::RenderNote) {
        if let Some(o) = self.overlay.as_mut()
            && let Some(frame) = page.frame_history().last().map(|r| r.frame)
        {
            o.panel.note_render(page, frame, note);
        }
    }

    pub(crate) fn update(&mut self, page: &mut Document, size: (u32, u32), scale: f32, changed: bool) {
        if let Some(o) = self.overlay.as_mut() {
            o.doc.doc.set_time(page.time());
            // The core has the frame after this: what it did with it comes to `rendered`.
            o.panel
                .follow(&mut o.doc.doc, page, PageFrame::new(scale).with_changed(changed));
            if let Some(site) = o.panel.take_open_request() {
                self.open = Some(site);
            }
            if o.panel.take_close_request() {
                // The panel's Close button, as the shortcut.
                self.set_open(page, false);
                return;
            }
            o.doc.update_frame(size.0, size.1, scale);
        }
    }
}

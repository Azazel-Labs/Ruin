//! Optional inspector overlay, using the same renderer as the inspected page.
use crate::page::Page;
#[cfg(feature = "selftest")]
mod selftest;
use godot::classes::Texture2D;
use godot::prelude::*;
use ruin::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute, PageFrame};
use ruin::{Document, Input, User};

pub struct Overlay {
    pub page: Page,
    pub panel: InspectorPanel,
}

#[derive(Default)]
pub struct Inspector {
    pub overlay: Option<Box<Overlay>>,
    input: InspectorInput,
}

impl Inspector {
    pub fn input(&mut self, page: &mut Document, event: Input<'_>, gpu: bool) -> bool {
        let overlay = self.overlay.as_mut().map(|o| InspectorOverlay {
            document: &mut o.page.doc,
            panel: &mut o.panel,
        });
        match self.input.route(page, overlay, event) {
            InspectorRoute::Page => false,
            InspectorRoute::Consumed => true,
            InspectorRoute::Toggle => {
                self.set_open(page, self.overlay.is_none(), gpu);
                true
            }
        }
    }

    /// Opens or closes it from code, as the shortcut does: what the page had of the input is let go.
    pub fn show(&mut self, page: &mut Document, open: bool, gpu: bool) {
        if open != self.overlay.is_some() {
            page.input(User::FIRST, Input::Blur);
            self.set_open(page, open, gpu);
        }
    }

    /// `page` took the place of `old`, as its files changed: what was picked and folded there is so here.
    pub fn replace_page(&mut self, old: &Document, page: &mut Document) {
        if let Some(o) = &mut self.overlay {
            o.panel.replace_page(Some(old), page);
        }
    }

    /// Opens it over `page`, drawn on the GPU when `gpu`, or closes it.
    fn set_open(&mut self, page: &mut Document, open: bool, gpu: bool) {
        self.overlay = open.then(|| {
            let (mut doc, panel) = InspectorPanel::create(page);
            doc.set_clipboard(Some(Box::new(crate::input::GodotClipboard)));
            Box::new(Overlay {
                page: Page::from_document(doc, gpu),
                panel,
            })
        });
    }

    /// Brings the panel up to date with the page's frame and draws it over the page, `size` device pixels big.
    /// Returns whether what's shown changed.
    pub fn frame(&mut self, page: &mut Document, frame: PageFrame<'_>, size: (u32, u32), time: f64) -> bool {
        let Some(o) = self.overlay.as_mut() else { return false };
        o.panel.follow(&mut o.page.doc, page, frame);
        if let Some(site) = o.panel.take_open_request()
            && let Err(e) = ruin::reflector::open_in_editor(&site)
        {
            godot_warn!(
                "Can't open {} in an editor (set RUIN_EDITOR): {e}",
                ruin::reflector::full_site(&site)
            );
        }
        if o.panel.take_close_request() {
            self.show(page, false, false);
            return true;
        }
        o.page.frame(size, frame.scale, time)
    }

    pub fn is_open(&self) -> bool {
        self.overlay.is_some()
    }

    /// The panel's document, while what's typed goes to it: its filter boxes are text fields.
    pub fn typed_in(&self) -> Option<&Document> {
        let o = self.overlay.as_ref().filter(|_| self.input.captures_keyboard())?;
        Some(&o.page.doc)
    }

    pub fn texture(&self) -> Option<Gd<Texture2D>> {
        self.overlay.as_ref().and_then(|o| o.page.texture())
    }

    pub fn cursor(&self) -> Option<&str> {
        self.overlay
            .as_ref()
            .filter(|_| self.input.captures_pointer())
            .map(|o| o.page.doc.cursor(User::FIRST))
    }
}

//! Optional inspector overlay, using the same renderer as the inspected page.
use crate::page::Page;
#[cfg(feature = "selftest")]
mod selftest;
use godot::classes::Texture2D;
use godot::prelude::*;
use ruin::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute};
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
                self.overlay = if self.overlay.is_some() {
                    None
                } else {
                    let (mut doc, panel) = InspectorPanel::create(page);
                    doc.set_clipboard(Some(Box::new(crate::input::GodotClipboard)));
                    Some(Box::new(Overlay {
                        page: Page::from_document(doc, gpu),
                        panel,
                    }))
                };
                true
            }
        }
    }

    /// Returns whether it drew the panel.
    pub fn frame(&mut self, page: &Document, size: (u32, u32), scale: f32, time: f64, changed: bool) -> bool {
        self.overlay.as_mut().is_some_and(|o| {
            o.panel.sync(&mut o.page.doc, page, changed, 0.0);
            o.page.frame(size, scale, time)
        })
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

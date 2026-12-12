//! Optional development overlay; the host retires its target through the render thread.
use crate::{ViewBase, frame::Surface};
use sprig::reflector::{InspectorInput, InspectorOverlay, InspectorPanel, InspectorRoute};
use sprig::{Document, Input, User, Viewport};
pub(crate) mod selftest;
#[cfg(test)]
mod tests;

pub(crate) const SLOT: i32 = 1;

pub(crate) struct Overlay {
    pub doc: Document,
    pub panel: InspectorPanel,
    surface: Surface,
}

pub(crate) struct Inspector {
    pub overlay: Option<Overlay>,
    input: InspectorInput,
    slot: i32,
}

impl Default for Inspector {
    fn default() -> Self {
        Self::new(SLOT)
    }
}

impl Inspector {
    pub fn new(slot: i32) -> Self {
        Self {
            overlay: None,
            input: Default::default(),
            slot,
        }
    }
    pub fn visible(&self) -> bool {
        self.overlay.is_some()
    }

    pub fn input(&mut self, base: &impl ViewBase, page: &mut Document, event: Input<'_>) -> bool {
        let overlay = self.overlay.as_mut().map(|o| InspectorOverlay {
            document: &mut o.doc,
            panel: &mut o.panel,
        });
        match self.input.route(page, overlay, event) {
            InspectorRoute::Page => false,
            InspectorRoute::Consumed => true,
            InspectorRoute::Toggle => {
                self.overlay = if self.overlay.is_some() {
                    base.release_slot(self.slot);
                    None
                } else {
                    let (doc, panel) = InspectorPanel::create(page);
                    Some(Overlay {
                        doc,
                        panel,
                        surface: Surface::new(),
                    })
                };
                true
            }
        }
    }

    pub fn frame(&mut self, base: &impl ViewBase, page: &Document, size: (u32, u32), scale: f32, changed: bool) {
        if let Some(o) = &mut self.overlay {
            o.panel.sync(&mut o.doc, page, changed, 0.0);
            let damage = o.doc.update(Viewport {
                width: size.0 as f32 / scale,
                height: size.1 as f32 / scale,
                auto_height: false,
            });
            o.surface.follow(&mut o.doc, damage, scale, size);
            o.surface.send(base, self.slot, size);
        }
    }

    pub fn cursor(&self) -> Option<&str> {
        self.overlay
            .as_ref()
            .filter(|_| self.input.captures_pointer())
            .map(|o| o.doc.cursor(User::FIRST))
    }
}

//! Optional development overlay; the host retires its target through the render thread.
use crate::{ViewBase, frame::Surface};
use ruin::reflector::{PageFrame, PageInspector};
use ruin::render::RenderCore;
use ruin::{DisplayList, Document, Input, Viewport};
pub(crate) mod selftest;
#[cfg(test)]
mod tests;

pub(crate) const SLOT: i32 = 1;

pub(crate) struct Inspector {
    pub over: PageInspector,
    /// What draws the open panel, and which opening of it.
    surface: Option<(u64, Surface)>,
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
            over: PageInspector::default(),
            surface: None,
            slot,
        }
    }
    pub fn visible(&self) -> bool {
        self.over.is_open()
    }

    pub fn input(&mut self, base: &impl ViewBase, page: &mut Document, event: Input<'_>) -> bool {
        let taken = self.over.input(page, event);
        self.retire(base);
        taken
    }

    /// Lets go of a closed panel's target.
    fn retire(&mut self, base: &impl ViewBase) {
        let open = self.over.is_open().then(|| self.over.generation());
        if self.surface.as_ref().is_some_and(|(of, _)| open != Some(*of)) {
            self.surface = None;
            base.release_slot(self.slot);
        }
    }

    /// After the page's own frame, which `drawn` has: brings the panel up to date with it and draws it over the page.
    pub fn frame(
        &mut self,
        base: &impl ViewBase,
        page: &mut Document,
        drawn: Option<(&RenderCore, &DisplayList)>,
        size: (u32, u32),
        scale: f32,
        changed: bool,
    ) {
        let mut frame = PageFrame::new(scale).with_changed(changed);
        frame.drawn = drawn;
        self.over.follow(page, frame);
        if let Some(site) = self.over.panel_mut().and_then(|p| p.take_open_request())
            && let Err(e) = ruin::reflector::open_in_editor(&site)
        {
            ferreal::error!(
                "Ruin: can't open {} in an editor (set RUIN_EDITOR): {e}",
                ruin::reflector::full_site(&site)
            );
        }
        self.retire(base);
        let generation = self.over.generation();
        if let Some(doc) = self.over.document_mut() {
            let (_, surface) = self.surface.get_or_insert_with(|| (generation, Surface::new()));
            let damage = doc.update(Viewport {
                width: size.0 as f32 / scale,
                height: size.1 as f32 / scale,
                auto_height: false,
            });
            surface.follow(doc, damage, scale, size);
            surface.send(base, self.slot, size);
        }
    }

    pub fn cursor(&self) -> Option<&str> {
        self.over.cursor()
    }
}

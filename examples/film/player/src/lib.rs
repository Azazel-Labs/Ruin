//! "The secret life of a button" as one WebAssembly file: its scenes, which Ruin lays out and draws as they play, its
//! sounds, which are worked out in code, and the player's controls, which are a page of Ruin's too.
//!
//! The website's page has a smaller one, and fetches the rest as the film goes on (`store`).
//!
//! What's here builds anywhere, and is what the tests run. The browser's side is in `web`, and `pack.mjs` puts it all
//! in one HTML file.

/// Compiles the GPU's shaders in the background, as the playground does.
#[cfg(target_arch = "wasm32")]
#[path = "../../../../crates/ruin-web/src/ahead.rs"]
mod ahead;
pub mod controls;
pub mod film;
#[cfg(target_arch = "wasm32")]
mod gpu;
pub mod layout;
pub mod pace;
pub mod sound;
pub mod store;
pub mod voice;
#[cfg(target_arch = "wasm32")]
mod web;
pub mod words;

use ruin::paint::cpu::Renderer;
use ruin::style::values::Color;
use ruin::{Damage, Document, ListChange, ScaledList, Viewport};

/// Draws pages on the CPU, one after another into the same picture, and again only where they change.
pub struct Picture {
    cpu: Renderer,
    backdrop: Option<Color>,
    list: ScaledList,
}

impl Picture {
    /// Pages drawn over `backdrop`, or see-through where they are.
    pub fn new(backdrop: Option<Color>) -> Picture {
        let mut cpu = Renderer::new();
        if let Some(color) = backdrop {
            cpu.set_backdrop(color);
        }
        Picture {
            cpu,
            backdrop,
            list: ScaledList::new(),
        }
    }

    /// Another page is drawn next. Nothing is kept: a page numbers its fonts itself, so the renderer would take the
    /// last one's letters for this one's.
    pub fn forget(&mut self) {
        *self = Picture::new(self.backdrop);
    }

    /// Brings `doc` up to date, `size` CSS pixels large, and draws it at `scale`. Returns the parts of [`Picture::image`]
    /// that were drawn again.
    pub fn draw(&mut self, doc: &mut Document, size: (f32, f32), scale: f32) -> Vec<(u32, u32, u32, u32)> {
        let damage = doc.update(Viewport {
            width: size.0,
            height: size.1,
            auto_height: false,
        });
        self.paint(doc, damage, size, scale)
    }

    /// [`Picture::draw`] for a page just updated, with `damage`.
    pub fn paint(
        &mut self,
        doc: &mut Document,
        damage: Damage,
        size: (f32, f32),
        scale: f32,
    ) -> Vec<(u32, u32, u32, u32)> {
        let list = &doc.current().expect("it was just updated").display_list;
        let moves = !list.animated.is_empty() && self.list.get().is_some_and(|(drawn, _)| drawn.time != list.time);
        let same = matches!(damage, Damage::None) && self.list.get().is_some_and(|(_, drawn)| drawn == scale);
        if same && !moves {
            return Vec::new();
        }
        let output = ((size.0 * scale).round(), (size.1 * scale).round());
        let full = matches!(
            self.list.update_for_size(list, &damage, scale, output),
            ListChange::Full(_)
        );
        let changed = match &damage {
            _ if full => None,
            Damage::None => Some(&[][..]),
            Damage::Paint(ranges) => Some(&ranges[..]),
            Damage::Splice(_) | Damage::Full => None,
        };
        let (list, _) = self.list.get().expect("it was just updated");
        self.cpu.render(list, doc.engine_mut(), changed);
        doc.give_back_damage(damage);
        self.cpu.redrawn().collect()
    }

    /// What was drawn last.
    pub fn image(&self) -> &ruin::Image {
        self.cpu.image()
    }
}

#[cfg(test)]
mod tests;

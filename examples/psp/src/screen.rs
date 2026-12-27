//! The page's pixels, drawn only where it changed.

use ruin::paint::cpu;
use ruin::{Damage, Document, FrameDelta, Mirror, Viewport};

/// A rectangle of pixels: left, top, width and height.
pub type Area = (u32, u32, u32, u32);

/// A page drawn by Ruin's CPU renderer.
pub struct Screen {
    size: (u32, u32),
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    /// Whether it has been drawn, and whether anything moved by itself then: how that came to rest is still to be drawn.
    drawn: bool,
    moving: bool,
}

impl Screen {
    pub fn new(size: (u32, u32)) -> Screen {
        Screen {
            size,
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            renderer: cpu::Renderer::new(),
            drawn: false,
            moving: false,
        }
    }

    /// Lays `doc` out as it is at `time`, draws what changed, and says where.
    pub fn draw(&mut self, doc: &mut Document, time: f64) -> Vec<Area> {
        doc.set_time(time);
        let mut damage = doc.update(Viewport {
            width: self.size.0 as f32,
            height: self.size.1 as f32,
            auto_height: false,
        });
        // An animated picture between two frames isn't moving.
        let moves = doc.next_frame_at().is_some_and(|t| t <= doc.time());
        if self.drawn && damage == Damage::None && !moves && !self.moving {
            return Vec::new();
        }
        self.moving = moves;
        if !std::mem::replace(&mut self.drawn, true) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        doc.record_delta(&damage, 1.0, &mut self.delta);
        doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        self.renderer.set_view(self.size, (0.0, 0.0));
        let (list, glyphs) = (&self.mirror.list, &mut self.mirror.glyphs);
        if let Some(edit) = self.delta.splice() {
            self.renderer.render_spliced(list, glyphs, edit);
        } else {
            let changed = (!self.delta.is_full()).then_some(self.delta.ranges());
            self.renderer.render(list, glyphs, changed);
        }
        self.renderer.redrawn().collect()
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Red, green, blue and alpha, by rows, the color not multiplied by the alpha.
    pub fn pixels(&self) -> &[u8] {
        &self.renderer.image().pixels
    }
}

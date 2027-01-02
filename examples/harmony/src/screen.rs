//! The page on the phone's screen, on the surface the system lends the app while it's in front.

mod cpu;
mod gpu;

use std::sync::Arc;

use ruin::document::{FrameDelta, Mirror};
use ruin::{Damage, Document};
use winit::window::Window;

pub struct Screen {
    painter: Painter,
    /// What an update changed, on its way to `mirror`: the page as it's drawn.
    delta: FrameDelta,
    mirror: Mirror,
    /// The scale and size it was last drawn at.
    drawn: Option<(f32, (u32, u32))>,
    /// What's on the surface isn't the page as it is.
    stale: bool,
}

/// A phone has a GPU. Where there's none, the system's own graphics are worked out on the CPU, as in the emulator:
/// drawing on the CPU straight away is quicker than having it pretend to be a GPU, whose shaders it compiles first.
enum Painter {
    Gpu(Box<gpu::Painter>),
    Cpu(cpu::Painter),
}

impl Screen {
    pub fn open(window: &Arc<dyn Window>) -> Result<Screen, String> {
        let painter = match gpu::Painter::open(window) {
            Ok(painter) => Painter::Gpu(Box::new(painter)),
            Err(why) => {
                log::info!("drawing on the CPU: {why}");
                Painter::Cpu(cpu::Painter::open(window)?)
            }
        };
        Ok(Screen {
            painter,
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            drawn: None,
            stale: true,
        })
    }

    /// The system gave the app a surface again, as it came back to the front.
    pub fn resume(&mut self, window: &Arc<dyn Window>) -> Result<(), String> {
        self.stale = true;
        match &mut self.painter {
            Painter::Gpu(painter) => painter.resume(window),
            Painter::Cpu(painter) => painter.resume(window),
        }
    }

    /// The system takes the surface back, as the app is hidden.
    pub fn suspend(&mut self) {
        match &mut self.painter {
            Painter::Gpu(painter) => painter.suspend(),
            Painter::Cpu(painter) => painter.suspend(),
        }
    }

    /// Draws `doc`, whose last update changed `damage`, on a surface of `size` at `scale` pixels to a CSS one. Every
    /// update's damage has to come here, in order.
    pub fn draw(&mut self, doc: &mut Document, mut damage: Damage, scale: f32, size: (u32, u32)) {
        if self.drawn.is_none_or(|(before, _)| before != scale) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        self.stale |= damage != Damage::None || doc.is_animating() || self.drawn != Some((scale, size));
        self.drawn = Some((scale, size));
        if !self.stale {
            return;
        }
        doc.record_delta(&damage, scale, &mut self.delta);
        doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        let shown = match &mut self.painter {
            Painter::Gpu(painter) => painter.draw(&mut self.mirror, &self.delta, size),
            Painter::Cpu(painter) => painter.draw(&mut self.mirror, &self.delta, size),
        };
        self.stale = !shown;
    }

    /// Whether another frame is wanted though nothing on the page moves.
    pub fn is_stale(&self) -> bool {
        let has_surface = match &self.painter {
            Painter::Gpu(painter) => painter.has_surface(),
            Painter::Cpu(painter) => painter.has_surface(),
        };
        self.stale && has_surface
    }
}

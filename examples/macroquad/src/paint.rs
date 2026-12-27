//! Pages into textures: drawn by Ruin's CPU renderer, with only what it drew copied.

use std::cell::RefCell;

use macroquad::miniquad::{FilterMode, MipmapFilterMode, TextureId};
use macroquad::texture::Texture2D;
use macroquad::window::{InternalGlContext, get_internal_gl};
use ruin::paint::cpu;
use ruin::{Damage, Document, FrameDelta, Mirror};

/// Where a page's pixels go: RGBA, 8 bits each, the color not multiplied by the alpha, the top row first.
pub(crate) trait Target {
    /// How big it is, once it holds a page.
    fn size(&self) -> Option<(u32, u32)>;
    /// Makes it `size`, holding `pixels`.
    fn replace(&mut self, size: (u32, u32), pixels: &[u8]);
    /// Puts `pixels` in the part `size` big at `(x, y)`.
    fn write(&mut self, at: (u32, u32), size: (u32, u32), pixels: &[u8]);
}

/// Keeps a target showing a document.
pub(crate) struct Painter<T> {
    pub target: T,
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    /// The scale and size of the last drawing.
    drawn: Option<(f32, (u32, u32))>,
    /// Whether anything moved by itself at the last drawing: how it came to rest is still to be drawn.
    moving: bool,
    /// A part of the page with its rows end to end, as textures take them.
    packed: Vec<u8>,
}

impl<T: Target> Painter<T> {
    pub fn new(target: T) -> Painter<T> {
        Painter {
            target,
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            renderer: cpu::Renderer::new(),
            drawn: None,
            moving: false,
            packed: Vec::new(),
        }
    }

    /// The next document is another one.
    pub fn forget(&mut self) {
        self.mirror = Mirror::new();
        self.renderer = cpu::Renderer::new();
        self.drawn = None;
    }

    /// Draws what `doc`'s last update changed, `damage`, at `scale` pixels to a CSS one, into a target of `size`
    /// pixels. Every update's damage has to come here, in order.
    pub fn paint(&mut self, doc: &mut Document, mut damage: Damage, scale: f32, size: (u32, u32)) {
        // An animated picture between two frames isn't moving.
        let moves = doc.next_frame_at().is_some_and(|t| t <= doc.time());
        if damage == Damage::None && !moves && !self.moving && self.drawn == Some((scale, size)) {
            return;
        }
        self.moving = moves;
        if self.drawn.is_none_or(|(before, _)| before != scale) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        self.drawn = Some((scale, size));
        doc.record_delta(&damage, scale, &mut self.delta);
        doc.give_back_damage(damage);

        self.mirror.apply(&self.delta);
        let whole = self.delta.is_full() || self.delta.splice().is_some();
        self.renderer.set_view(size, (0.0, 0.0));
        let changed = (!whole).then_some(self.delta.ranges());
        self.renderer
            .render(&self.mirror.list, &mut self.mirror.glyphs, changed);

        let image = self.renderer.image();
        if self.target.size() != Some(size) {
            self.target.replace(size, &image.pixels);
            return;
        }
        let row = image.width as usize * 4;
        for (x, y, w, h) in self.renderer.redrawn() {
            let rows = y as usize * row..(y + h) as usize * row;
            // A part as wide as the page is in one piece already.
            if w == image.width {
                self.target.write((x, y), (w, h), &image.pixels[rows]);
                continue;
            }
            let (from, to) = (x as usize * 4, (x + w) as usize * 4);
            self.packed.clear();
            for line in image.pixels[rows].chunks_exact(row) {
                self.packed.extend_from_slice(&line[from..to]);
            }
            self.target.write((x, y), (w, h), &self.packed);
        }
    }
}

thread_local! {
    /// The textures of pages that are gone. A page may go while macroquad still has it to draw, or after macroquad
    /// itself, as the game quits, so its texture is deleted later.
    static GONE: RefCell<Vec<TextureId>> = const { RefCell::new(Vec::new()) };
}

/// A texture of macroquad's.
///
/// It's miniquad's rather than a [`Texture2D`] of macroquad's own: `build_textures_atlas` copies those into an atlas,
/// where a page would stay as it was then.
#[derive(Default)]
pub(crate) struct Gpu {
    texture: Option<(TextureId, (u32, u32))>,
}

impl Gpu {
    /// The texture, to draw with.
    pub fn texture(&self) -> Option<Texture2D> {
        self.texture.map(|(id, _)| Texture2D::from_miniquad_texture(id))
    }

    fn let_go(&mut self) {
        if let Some((id, _)) = self.texture.take() {
            // Quitting drops thread locals too, in an order of its own.
            let _ = GONE.try_with(|gone| gone.borrow_mut().push(id));
        }
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        self.let_go();
    }
}

impl Target for Gpu {
    fn size(&self) -> Option<(u32, u32)> {
        self.texture.map(|(_, size)| size)
    }

    fn replace(&mut self, size: (u32, u32), pixels: &[u8]) {
        self.let_go();
        delete_gone();
        let gl = gl().quad_context;
        let (w, h) = (size.0 as u16, size.1 as u16);
        let id = gl.new_texture_from_rgba8(w, h, pixels);
        // It's drawn a pixel to a pixel.
        gl.texture_set_filter(id, FilterMode::Nearest, MipmapFilterMode::None);
        self.texture = Some((id, size));
    }

    fn write(&mut self, (x, y): (u32, u32), (w, h): (u32, u32), pixels: &[u8]) {
        if let Some((id, _)) = self.texture {
            gl().quad_context
                .texture_update_part(id, x as i32, y as i32, w as i32, h as i32, pixels);
        }
    }
}

/// Deletes the textures of pages that are gone.
pub(crate) fn delete_gone() {
    let gone = GONE.take();
    if gone.is_empty() {
        return;
    }
    let mut gl = gl();
    // What macroquad has yet to draw may use them.
    gl.flush();
    for id in gone {
        gl.quad_context.delete_texture(id);
    }
}

fn gl() -> InternalGlContext<'static> {
    // SAFETY: macroquad's context is made before the game's code runs and is only ever used on its thread, which
    // macroquad checks. What this returns is let go of before anything else asks macroquad for its context.
    unsafe { get_internal_gl() }
}

#[cfg(test)]
mod tests;

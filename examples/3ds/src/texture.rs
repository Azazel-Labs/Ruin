//! A page's pixels as the 3DS's graphics chip reads a texture.

use ruin::paint::cpu;
use ruin::{Damage, Document, FrameDelta, Mirror};

/// Every page's texture is this big: the chip takes powers of two, and this is the first that holds a screen.
pub const WIDTH: usize = 512;
pub const HEIGHT: usize = 256;

/// A page drawn by Ruin's CPU renderer, only where it changed, in squares of 8 by 8 pixels with each one's pixels in the
/// chip's own order.
pub struct Texture {
    /// Alpha, blue, green, red, the color not multiplied by the alpha.
    pub pixels: Vec<u8>,
    size: (u32, u32),
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    /// Whether it has been drawn, and whether anything moved by itself then: how that came to rest is still to be drawn.
    drawn: bool,
    moving: bool,
}

impl Texture {
    /// For a page of `size` pixels, of which it shows the top left corner of a texture.
    pub fn new(size: (u32, u32)) -> Texture {
        assert!(size.0 as usize <= WIDTH && size.1 as usize <= HEIGHT);
        Texture {
            pixels: vec![0; WIDTH * HEIGHT * 4],
            size,
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            renderer: cpu::Renderer::new(),
            drawn: false,
            moving: false,
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Draws what `doc`'s last update changed. Returns whether the pixels did.
    pub fn draw(&mut self, doc: &mut Document, mut damage: Damage) -> bool {
        // An animated picture between two frames isn't moving.
        let moves = doc.next_frame_at().is_some_and(|t| t <= doc.time());
        if self.drawn && damage == Damage::None && !moves && !self.moving {
            return false;
        }
        self.moving = moves;
        if !std::mem::replace(&mut self.drawn, true) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        doc.record_delta(&damage, 1.0, &mut self.delta);
        doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        let whole = self.delta.is_full() || self.delta.splice().is_some();
        self.renderer.set_view(self.size, (0.0, 0.0));
        let changed = (!whole).then_some(self.delta.ranges());
        self.renderer
            .render(&self.mirror.list, &mut self.mirror.glyphs, changed);
        let image = self.renderer.image();
        let mut any = false;
        for (x, y, w, h) in self.renderer.redrawn() {
            any = true;
            for row in y..y + h {
                let start = (row * image.width + x) as usize * 4;
                let line = &image.pixels[start..start + w as usize * 4];
                for (pixel, column) in line.as_chunks::<4>().0.iter().zip(x as usize..) {
                    let [r, g, b, a] = *pixel;
                    let at = place(column, row as usize) * 4;
                    self.pixels[at..at + 4].copy_from_slice(&[a, b, g, r]);
                }
            }
        }
        any
    }

    /// The pixels as a picture has them: red, green, blue and alpha, by rows.
    pub fn picture(&self) -> Vec<u8> {
        let mut picture = Vec::with_capacity((self.size.0 * self.size.1) as usize * 4);
        for y in 0..self.size.1 as usize {
            for x in 0..self.size.0 as usize {
                let at = place(x, y) * 4;
                picture.extend(self.pixels[at..at + 4].iter().rev());
            }
        }
        picture
    }
}

/// Where the chip has a pixel: squares of 8 by 8 by rows, and in one, the bits of `x` and `y` in turns.
fn place(x: usize, y: usize) -> usize {
    let spread = |v: usize| (v & 1) | (v & 2) << 1 | (v & 4) << 2;
    (y / 8 * (WIDTH / 8) + x / 8) * 64 + (spread(x) | spread(y) << 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_pixel_has_a_place_of_its_own() {
        let mut taken = vec![false; WIDTH * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                assert!(!std::mem::replace(&mut taken[place(x, y)], true));
            }
        }
        // As the chip's documents number the first square's pixels, and the next one's.
        assert_eq!([place(1, 0), place(0, 1), place(2, 0), place(7, 7)], [1, 2, 4, 63]);
        assert_eq!([place(8, 0), place(0, 8)], [64, 64 * 64]);
    }
}

//! A document in a window something else made: an audio plugin's, which the music app owns, or one from a windowing
//! library [`window`](crate::window) isn't built on (SDL, GLFW, baseview, a toolkit of your own).
//!
//! [`Surface`] takes anything with [`raw_window_handle`]'s handles, draws the page on the CPU and puts only the parts
//! that changed in the window. It makes no window, thread or event loop, and never waits for the display: input, time
//! and when to draw stay the host's. Several in one process share nothing.
//!
//! ```no_run
//! # use ruin::surface::{Surface, raw_window_handle::{HasDisplayHandle, HasWindowHandle}};
//! # use ruin::{Document, Viewport};
//! # fn host(window: impl HasDisplayHandle + HasWindowHandle + Clone) -> Result<(), ruin::surface::SurfaceError> {
//! let mut doc = Document::from_html("panel.html", "<button>Mute</button>");
//! let mut surface = Surface::new(window)?;
//! // Whenever the window's system asks for a frame, or something changed:
//! let (size, scale) = ((1200, 800), 1.5); // device pixels, and device pixels to a CSS pixel
//! doc.set_time(0.016);
//! let damage = doc.update(Viewport { width: 800.0, height: 800.0 / 1.5, auto_height: false });
//! surface.draw(&mut doc, damage, scale, size)?;
//! # Ok(()) }
//! ```

use crate::Change;
use std::num::NonZeroU32;

pub use raw_window_handle;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::document::{Damage, Document, FrameDelta, Mirror};
use crate::jobs::Pool;
use crate::paint::cpu;
use crate::style::values::Color;

/// Why a [`Surface`] couldn't be made or drawn to: the window is gone, or the system refused.
#[derive(Debug)]
pub struct SurfaceError(String);

impl std::fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SurfaceError {}

fn failed(what: &str) -> impl Fn(softbuffer::SoftBufferError) -> SurfaceError + '_ {
    move |e| SurfaceError(format!("{what}: {e}"))
}

/// A part of the window, in device pixels: x, y, width, height.
type Rect = (u32, u32, u32, u32);

/// A window that shows a document, drawn on the CPU. See [the module](self).
///
/// Use it on the thread the window belongs to: some systems let no other draw there.
pub struct Surface<W: HasDisplayHandle + HasWindowHandle> {
    window: softbuffer::Surface<W, W>,
    /// How big the window's pixels are, once they've been asked for.
    size: Option<(u32, u32)>,
    picture: Picture,
    /// The window lost what it showed.
    exposed: bool,
}

impl<W: HasDisplayHandle + HasWindowHandle + Clone> Surface<W> {
    /// A surface on `window`, which stays its owner's.
    ///
    /// # Errors
    ///
    /// When `window` is no longer there, or is of a kind that takes no pixels.
    pub fn new(window: W) -> Result<Surface<W>, SurfaceError> {
        let display = softbuffer::Context::new(window.clone()).map_err(failed("the window's display"))?;
        Ok(Surface {
            window: softbuffer::Surface::new(&display, window).map_err(failed("the window"))?,
            size: None,
            picture: Picture::new(Pool::default()),
            exposed: true,
        })
    }
}

impl<W: HasDisplayHandle + HasWindowHandle> Surface<W> {
    /// Draws what `doc`'s last update changed, `damage`, at `scale` device pixels to a CSS one, in a window of `size`
    /// device pixels, and shows it. Every update's damage has to come here, in order. Returns whether there was
    /// anything to show: a page that's still costs nothing.
    ///
    /// # Errors
    ///
    /// When the window is gone, or the system refused the pixels.
    ///
    /// # Panics
    ///
    /// Before `doc`'s first update.
    pub fn draw(
        &mut self,
        doc: &mut Document,
        damage: Damage,
        scale: f32,
        size: (u32, u32),
    ) -> Result<bool, SurfaceError> {
        profiling::scope!("ruin draw surface");
        let (Some(width), Some(height)) = (NonZeroU32::new(size.0), NonZeroU32::new(size.1)) else {
            // A window folded away: what changed is still to be drawn once it's back.
            doc.give_back_damage(damage);
            self.picture.forget();
            return Ok(false);
        };
        let drew = self.picture.draw(doc, damage, scale, size);
        if !drew && !self.exposed && self.size == Some(size) {
            return Ok(false);
        }
        if self.size != Some(size) {
            self.window
                .resize(width, height)
                .map_err(failed("the window's new size"))?;
            self.size = Some(size);
            self.exposed = true;
        }
        let mut pixels = self.window.buffer_mut().map_err(failed("the window's pixels"))?;
        // The pixels hold what was shown last, or, new or one of several the system turns between, something older.
        if self.exposed || pixels.age() != 1 {
            self.picture.copy((0, 0, size.0, size.1), &mut pixels);
            pixels.present().map_err(failed("showing the window"))?;
        } else {
            let mut shown = Vec::new();
            for part in self.picture.renderer.redrawn() {
                self.picture.copy(part, &mut pixels);
                if let (Some(width), Some(height)) = (NonZeroU32::new(part.2), NonZeroU32::new(part.3)) {
                    let (x, y) = (part.0, part.1);
                    shown.push(softbuffer::Rect { x, y, width, height });
                }
            }
            pixels
                .present_with_damage(&shown)
                .map_err(failed("showing the window"))?;
        }
        self.exposed = false;
        Ok(true)
    }

    /// Splits big drawings (a whole page, much of one changing) across `jobs`' threads: rayon's global pool by default
    /// with Ruin's `threads` feature, the calling thread alone otherwise. A library the host may unload, such as an
    /// audio plugin, can't leave a pool's threads behind: [`Scoped`](crate::jobs::Scoped)'s end with each drawing.
    pub fn set_jobs(&mut self, jobs: Pool) -> Change {
        self.picture.jobs = jobs.clone();
        self.picture.renderer.set_jobs(jobs)
    }

    /// The window lost what it showed, as the system says when it uncovers one: the next [`Surface::draw`] shows the
    /// whole page again, drawing none of it anew.
    pub fn expose(&mut self) {
        self.exposed = true;
    }

    /// The next document is another one, such as the page read again.
    pub fn forget(&mut self) {
        self.picture.forget();
    }
}

/// The page's picture, kept from frame to frame.
struct Picture {
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    jobs: Pool,
    /// The scale and size it was last drawn at.
    drawn: Option<(f32, (u32, u32))>,
    /// Whether anything moved by itself then: how it came to rest is still to be drawn.
    moving: bool,
}

impl Picture {
    fn new(jobs: Pool) -> Picture {
        let mut renderer = cpu::Renderer::new();
        renderer.set_jobs(jobs.clone());
        // Nothing shows through a window: the page is on white, as in a browser.
        renderer.set_backdrop(Color::WHITE);
        Picture {
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            renderer,
            jobs,
            drawn: None,
            moving: false,
        }
    }

    fn forget(&mut self) {
        *self = Picture::new(self.jobs.clone());
    }

    /// Draws what changed. Returns whether anything may have.
    fn draw(&mut self, doc: &mut Document, mut damage: Damage, scale: f32, size: (u32, u32)) -> bool {
        let moves = doc.moves();
        if damage == Damage::None && !moves && !self.moving && self.drawn == Some((scale, size)) {
            return false;
        }
        self.moving = moves;
        if self.drawn.is_none_or(|(before, _)| before != scale) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        self.drawn = Some((scale, size));
        doc.record_delta(&damage, scale, &mut self.delta);
        doc.give_back_damage(damage);

        self.mirror.apply(&self.delta);
        self.renderer.set_view(size, (0.0, 0.0));
        let (list, glyphs) = (&self.mirror.list, &mut self.mirror.glyphs);
        if let Some(edit) = self.delta.splice() {
            self.renderer.render_spliced(list, glyphs, edit);
        } else {
            let changed = (!self.delta.is_full()).then_some(self.delta.ranges());
            self.renderer.render(list, glyphs, changed);
        }
        true
    }

    /// Copies a part of the picture into a window's `pixels`: a row of it after another, each `0RGB`.
    fn copy(&self, (x, y, w, h): Rect, pixels: &mut [u32]) {
        let image = self.renderer.image();
        let width = image.width as usize;
        for row in y as usize..(y + h) as usize {
            let span = row * width + x as usize..row * width + (x + w) as usize;
            let from = image.pixels[span.start * 4..span.end * 4].as_chunks::<4>().0;
            for (to, &[r, g, b, _]) in pixels[span].iter_mut().zip(from) {
                *to = u32::from_be_bytes([0, r, g, b]);
            }
        }
    }
}

#[cfg(test)]
mod tests;

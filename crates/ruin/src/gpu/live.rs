//! Keeping what a renderer draws in step with a page, with [`Renderer::update`], or with a list the caller scales, with
//! [`Renderer::prepare`], [`Renderer::patch`] and [`Renderer::splice`].

use std::ops::Range;

use crate::document::{Damage, Document, ListChange, ScaledList, Viewport};
use crate::paint::{DisplayList, Splice};
use crate::text::GlyphSource;

use super::{Renderer, wgpu};

/// The page [`Renderer::update`] last brought the renderer up to date with.
pub(super) struct Live {
    /// Which document it was, and which of its pictures ([`Document::picture`]).
    picture: (u64, u64),
    /// The picture's commands in device pixels.
    list: ScaledList,
    /// Whether something was moving in it by the clock.
    moving: bool,
}

impl Renderer {
    /// Updates `doc` for `viewport` ([`Document::update`]) and brings this renderer up to date with it, at `scale`
    /// device pixels to a CSS pixel: only what changed is built and uploaded. Returns whether the page looks different
    /// from the last time, so there's a frame worth drawing with [`Renderer::render`].
    ///
    /// Call it once a frame with the page's time set ([`Document::set_time`]), and it's all a page on your own device
    /// takes: there's no [`Damage`] to follow, nor a scaled list to keep.
    ///
    /// ```no_run
    /// # use ruin::document::{Document, Viewport};
    /// # use ruin::gpu::{Renderer, wgpu};
    /// # fn frame(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::TextureView, renderer: &mut Renderer,
    /// #          doc: &mut Document, seconds: f64) {
    /// let viewport = Viewport { width: 1280.0, height: 720.0, auto_height: false };
    /// doc.set_time(seconds);
    /// if renderer.update(device, queue, doc, viewport, 2.0) {
    ///     let mut encoder = device.create_command_encoder(&Default::default());
    ///     renderer.render(&mut encoder, target); // 2560 by 1440 pixels
    ///     queue.submit([encoder.finish()]);
    /// }
    /// # }
    /// ```
    ///
    /// A target that's new, or that something else drew over, needs drawing whatever this returns. When the page was
    /// updated elsewhere since, when `doc` is another document than the last, or when [`Renderer::prepare`] and the like
    /// were called in between, everything is uploaded again.
    pub fn update(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        doc: &mut Document,
        viewport: Viewport,
        scale: f32,
    ) -> bool {
        let before = doc.picture();
        // Taken out, as preparing by hand lets go of it.
        let last = self.live.take();
        // Another document's fonts have the same numbers: its glyphs aren't this one's.
        if last.as_ref().is_none_or(|l| l.picture.0 != before.0) {
            self.forget_glyphs();
        }
        let last = last.filter(|l| l.picture == before);
        let known = last.is_some();
        let mut live = last.unwrap_or_else(|| Live {
            picture: before,
            list: ScaledList::new(),
            moving: false,
        });
        let damage = doc.update(viewport);
        let (frame, engine) = doc.current_with_engine().expect("a frame after an update");
        let rescaled = live.list.get().is_some_and(|(_, s)| s != scale);
        match live.list.update(&frame.display_list, &damage, scale) {
            ListChange::Time(time) => _ = self.set_time(time),
            ListChange::Patch(list, ranges) => {
                self.patch(device, queue, list, ranges, engine);
            }
            ListChange::Splice(list, edit) => {
                self.splice(device, queue, list, edit, engine);
            }
            ListChange::Full(list) => self.prepare(device, queue, list, engine),
        }
        // What stopped moving since the last frame is drawn once more, where it stopped.
        let moving = doc.is_animating();
        let changed = !known || rescaled || damage != Damage::None || moving || live.moving;
        doc.note_render(self.core.last_update().note());
        doc.give_back_damage(damage);
        live.picture = doc.picture();
        live.moving = moving;
        self.live = Some(live);
        changed
    }

    /// Uploads a display list (in device pixels: see [`DisplayList::scaled`]) to draw with [`Renderer::render`].
    /// Glyphs not drawn before are rasterized into the atlas from the outlines `engine` gives: the document's
    /// [`TextEngine`](ruin::text::TextEngine), or a [`Glyphs`](ruin::text::Glyphs) of the renderer's own when it draws on
    /// another thread.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DisplayList,
        engine: &mut dyn GlyphSource,
    ) {
        self.live = None;
        self.core.prepare(list, engine);
        self.sync(device, queue, true);
    }

    /// Updates the commands in `ranges` (indices into `list.cmds`) after they changed in place, with the list's
    /// length and every other command the same (its page size may differ): the display list
    /// [`Renderer::prepare`] last uploaded, patched.
    /// Only their instances are rewritten, in the room each command was given (glyph runs get some to spare, and
    /// unused instances draw nothing). A change that can't be patched (one that needs more instances than that,
    /// or draws outside its layer's texture) falls back to [`Renderer::prepare`]; returns whether it patched.
    pub fn patch(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DisplayList,
        ranges: &[Range<usize>],
        engine: &mut dyn GlyphSource,
    ) -> bool {
        self.live = None;
        let patched = self.core.patch(list, ranges, engine);
        self.sync(device, queue, !patched);
        patched
    }

    /// Updates the display list [`Renderer::prepare`] last uploaded after `edit` took commands out of it and put
    /// others in ([`Splice`]): only what was added is built and uploaded. One that
    /// can't be spliced falls back to [`Renderer::prepare`]; returns whether it spliced.
    pub fn splice(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DisplayList,
        edit: &Splice,
        engine: &mut dyn GlyphSource,
    ) -> bool {
        self.live = None;
        let spliced = self.core.splice(list, edit, engine);
        self.sync(device, queue, !spliced);
        spliced
    }
}

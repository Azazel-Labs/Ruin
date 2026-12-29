//! Renderers whose shaders compile on a thread of their own ([`Renderer::new_in_background`]), and what's ready of them.

use super::Renderer;
use crate::paint::{Blend, DisplayList};

/// Whether a renderer that blends as `blend` says can draw into targets of `format`: it panics when not.
pub(super) fn check_target(format: wgpu::TextureFormat, blend: Blend) {
    match blend {
        Blend::Srgb => assert!(
            !super::is_srgb(format),
            "Ruin blends in sRGB: use a non-sRGB target format or view, or make the renderer with Blend::Linear"
        ),
        Blend::Linear => assert!(
            super::holds_light(format),
            "blending in linear light takes an sRGB or a float target format, not {format:?}"
        ),
    }
}

impl Renderer {
    /// [`Renderer::new`], compiling the shaders on a thread of its own: it returns at once, takes display lists
    /// ([`Renderer::prepare`]), and waits for the compile when it draws. So look at [`Renderer::ready_for`]
    /// before each draw, and show something else until then, as a window of [`ruin::window`] shows the CPU
    /// renderer's pixels.
    ///
    /// What most pages need compiles first, with smaller shaders in place of the biggest, which come after. `done` is
    /// called on that thread after each, so twice: ask for a frame there.
    ///
    /// On OpenGL, which one thread uses at a time, they compile on the thread that first draws, or asks whether
    /// they're ready, and `done` is called once, before this returns.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new_in_background(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        done: impl Fn() + Send + 'static,
    ) -> Renderer {
        Renderer::with_blend_in_background(device, format, Blend::Srgb, done)
    }

    /// [`Renderer::new_in_background`], blending as `blend` says, into a `format` that goes with it
    /// ([`Renderer::with_blend`]).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_blend_in_background(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        blend: Blend,
        done: impl Fn() + Send + 'static,
    ) -> Renderer {
        check_target(format, blend);
        super::stand_in::warn_of_crashes(device);
        let pipelines = super::Pipelines::in_background(device, format, blend, done);
        Renderer::with_pipelines(device, format, pipelines)
    }

    /// Whether its shaders are compiled, so drawing doesn't wait for them: always, but for a while after
    /// [`Renderer::new_in_background`] or [`Renderer::with_blend_in_background`], on it and its siblings.
    pub fn ready(&self) -> bool {
        self.shared.ready()
    }

    /// Whether the shaders `list` needs are compiled, so drawing it doesn't wait: sooner than
    /// [`Renderer::ready`], unless it clips to a curved `clip-path`.
    pub fn ready_for(&self, list: &DisplayList) -> bool {
        self.shared.ready_for(list)
    }

    /// Draws pages with the shaders that stand in for the biggest one while it compiles, from here on: for tests that
    /// they draw the same. Takes a renderer made by [`Renderer::new_in_background`], or a sibling of one.
    #[doc(hidden)]
    pub fn draw_in_parts(&mut self) {
        self.in_parts = true;
    }
}

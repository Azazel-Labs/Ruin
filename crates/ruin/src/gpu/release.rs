//! Letting go of GPU memory as soon as nothing will draw with it, and counting what the renderer holds.
//!
//! Dropping a wgpu texture or buffer frees it at once natively, but in a browser it only drops a JavaScript
//! object, whose GPU memory waits for the garbage collector: a page that makes a texture a frame (a 3D view
//! drawn on the GPU) can hold gigabytes before it runs. So what the renderer replaces is destroyed, which a
//! browser does when the work already submitted with it is done. Not at once: a copy into it may be recorded and
//! not yet submitted (staged uploads are recorded at the next render), so it's destroyed at the render after the
//! next, when the frame that could still have used it has been handed to the queue.
//!
//! Until then, one just like a texture or buffer about to be made is used again instead: a 3D view that changes
//! each frame draws into the texture it drew into two frames before, with the depth texture and buffers it used
//! then, and makes none.

use crate::gpu::{Renderer, external::ExternalTexture};

/// A texture or buffer the renderer no longer uses.
pub(crate) enum Gpu {
    Texture(wgpu::Texture),
    Buffer(wgpu::Buffer),
}

impl Gpu {
    fn bytes(&self) -> u64 {
        match self {
            Gpu::Texture(t) => texture_bytes(t),
            Gpu::Buffer(b) => b.size(),
        }
    }

    fn destroy(self) {
        match self {
            Gpu::Texture(t) => t.destroy(),
            Gpu::Buffer(b) => b.destroy(),
        }
    }
}

/// What the renderer let go of, destroyed two renders on (see the module's documentation).
#[derive(Default)]
pub(crate) struct Retired {
    now: Vec<Gpu>,
    last: Vec<Gpu>,
}

impl Retired {
    pub(crate) fn texture(&mut self, t: wgpu::Texture) {
        self.now.push(Gpu::Texture(t));
    }

    pub(crate) fn buffer(&mut self, b: wgpu::Buffer) {
        self.now.push(Gpu::Buffer(b));
    }

    /// A render begins: what was let go of before the last one is destroyed.
    pub(crate) fn render(&mut self) {
        for g in self.last.drain(..) {
            g.destroy();
        }
        std::mem::swap(&mut self.now, &mut self.last);
    }

    fn bytes(&self) -> u64 {
        self.now.iter().chain(&self.last).map(Gpu::bytes).sum()
    }

    /// A texture let go of before the last render, of this size, format and usage, to use instead of a new one:
    /// whatever drew with it or into it has been submitted, so what's drawn into it now comes after.
    pub(crate) fn reuse_texture(
        &mut self,
        size: wgpu::Extent3d,
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
    ) -> Option<wgpu::Texture> {
        let i = self.last.iter().position(|g| {
            matches!(g, Gpu::Texture(t) if t.size() == size && t.format() == format && t.usage() == usage
                && t.mip_level_count() == 1 && t.sample_count() == 1)
        })?;
        match self.last.swap_remove(i) {
            Gpu::Texture(t) => Some(t),
            Gpu::Buffer(_) => unreachable!("matched a texture"),
        }
    }

    /// A buffer let go of before the last render, with this usage and room for `len` bytes but not four times
    /// as many, as [`Retired::reuse_texture`] gives a texture.
    pub(crate) fn reuse_buffer(&mut self, len: u64, usage: wgpu::BufferUsages) -> Option<wgpu::Buffer> {
        let i = self.last.iter().position(
            |g| matches!(g, Gpu::Buffer(b) if b.usage() == usage && (len..len.saturating_mul(4)).contains(&b.size())),
        )?;
        match self.last.swap_remove(i) {
            Gpu::Buffer(b) => Some(b),
            Gpu::Texture(_) => unreachable!("matched a buffer"),
        }
    }

    fn destroy_all(&mut self) {
        for g in self.now.drain(..).chain(self.last.drain(..)) {
            g.destroy();
        }
    }
}

/// The GPU memory a [`Renderer`] holds, in bytes (see [`Renderer::gpu_memory`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuMemory {
    /// Its textures: the atlases, layer textures, the kept frame, and the images it drew on the GPU or uploaded
    /// (not a host's own, given with [`Renderer::set_texture`]).
    pub textures: u64,
    /// Its buffers: the draw data, and staging.
    pub buffers: u64,
    /// What it has let go of and destroys at its next renders.
    pub releasing: u64,
}

impl GpuMemory {
    /// All of it.
    pub fn total(&self) -> u64 {
        self.textures + self.buffers + self.releasing
    }
}

pub(crate) fn texture_bytes(t: &wgpu::Texture) -> u64 {
    let texel = t.format().block_copy_size(None).unwrap_or(4) as u64;
    let s = t.size();
    s.width as u64 * s.height as u64 * s.depth_or_array_layers as u64 * texel
}

impl Renderer {
    /// The GPU memory this renderer holds, as it made it (what the driver adds for alignment isn't counted). It
    /// goes back down as what a page used is let go of: layer textures a few renders after nothing draws into
    /// them, a 3D view's image when it's drawn again or gone.
    pub fn gpu_memory(&self) -> GpuMemory {
        let mut textures = texture_bytes(&self.atlas.texture) + texture_bytes(&self.empty);
        textures += self.images.as_ref().map_or(0, |i| texture_bytes(&i.texture));
        textures += self.pool.iter().map(|t| texture_bytes(&t.texture)).sum::<u64>();
        textures += self
            .external
            .values()
            .filter_map(|e| e.owned.as_ref())
            .map(texture_bytes)
            .sum::<u64>();
        textures += self.retained.as_ref().map_or(0, |r| texture_bytes(&r.texture));
        let buffers = self.buffers.iter().map(|b| b.buffer.size()).sum::<u64>() + self.uploads.staging_bytes();
        GpuMemory {
            textures,
            buffers,
            releasing: self.retired.bytes(),
        }
    }

    /// Lets go of external images no pass draws any more (`keep` says which stay).
    pub(crate) fn retire_external(&mut self, mut keep: impl FnMut(u64, &ExternalTexture) -> bool) {
        let retired = &mut self.retired;
        self.external.retain(|&id, t| {
            let kept = keep(id, t);
            if !kept && let Some(owned) = t.owned.take() {
                retired.texture(owned);
            }
            kept
        });
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.retired.destroy_all();
        self.atlas.texture.destroy();
        self.empty.destroy();
        if let Some(i) = &self.images {
            i.texture.destroy();
        }
        for t in &self.pool {
            t.texture.destroy();
        }
        for e in self.external.values() {
            if let Some(t) = &e.owned {
                t.destroy();
            }
        }
        if let Some(r) = &self.retained {
            r.texture.destroy();
        }
        for b in &self.buffers {
            b.buffer.destroy();
        }
        self.uploads.destroy();
    }
}

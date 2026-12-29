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
//!
//! A host may bring a page up to date many times without drawing it: behind a loading screen, say, or in a window that's
//! covered. A picture's texture that came and went between two renders was never in a frame, so there's no frame to wait
//! for: it's used again at once, and few are kept ([`SPARES`]). Waiting for a render would keep one for each update.

use std::collections::HashSet;

use crate::gpu::Renderer;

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

/// Most textures no frame ever drew that are kept to be used again.
const SPARES: usize = 8;

/// What the renderer let go of, destroyed two renders on (see the module's documentation).
#[derive(Default)]
pub(crate) struct Retired {
    now: Vec<Gpu>,
    last: Vec<Gpu>,
    /// The pictures' textures given out since the last render: no frame has drawn them yet.
    undrawn: HashSet<wgpu::Texture>,
    /// Those of them let go of since, oldest first, at most [`SPARES`].
    spares: Vec<wgpu::Texture>,
}

impl Retired {
    pub(crate) fn texture(&mut self, t: wgpu::Texture) {
        if !self.undrawn.remove(&t) {
            self.now.push(Gpu::Texture(t));
            return;
        }
        if self.spares.len() == SPARES {
            self.spares.remove(0).destroy();
        }
        self.spares.push(t);
    }

    /// A texture for a picture as `desc` says, one let go of when there's one like it. All that's written or drawn into
    /// it has to go to the queue before the renderer is next asked for anything, not into a host's encoder.
    pub(crate) fn picture_texture(
        &mut self,
        device: &wgpu::Device,
        desc: &wgpu::TextureDescriptor<'_>,
    ) -> wgpu::Texture {
        let texture =
            (self.reuse_texture(desc.size, desc.format, desc.usage)).unwrap_or_else(|| device.create_texture(desc));
        self.undrawn.insert(texture.clone());
        texture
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
        for t in self.spares.drain(..) {
            t.destroy();
        }
        self.undrawn.clear();
    }

    fn bytes(&self) -> u64 {
        let spares = self.spares.iter().map(texture_bytes).sum::<u64>();
        self.now.iter().chain(&self.last).map(Gpu::bytes).sum::<u64>() + spares
    }

    /// A texture let go of before the last render or never drawn, of this size, format and usage, to use instead of a new
    /// one: whatever drew with it or into it has been submitted, so what's drawn into it now comes after.
    fn reuse_texture(
        &mut self,
        size: wgpu::Extent3d,
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
    ) -> Option<wgpu::Texture> {
        let suits = |t: &wgpu::Texture| {
            (t.size(), t.format(), t.usage()) == (size, format, usage)
                && t.mip_level_count() == 1
                && t.sample_count() == 1
        };
        if let Some(i) = self.spares.iter().position(suits) {
            return Some(self.spares.remove(i));
        }
        let i = (self.last.iter()).position(|g| matches!(g, Gpu::Texture(t) if suits(t)))?;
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
        for t in self.spares.drain(..) {
            t.destroy();
        }
    }
}

/// The GPU memory a [`Renderer`] holds, in bytes (see [`Renderer::gpu_memory`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuMemory {
    /// Its textures: the atlases, layer textures, the kept frame, and the pictures it drew on the GPU or uploaded
    /// (not a host's own, given with [`Renderer::set_texture`]).
    pub textures: u64,
    /// Its buffers: the draw data, and staging.
    pub buffers: u64,
    /// What it has let go of and destroys at its next renders, or draws pictures into again until then.
    pub releasing: u64,
}

impl GpuMemory {
    /// All of it.
    pub fn total(&self) -> u64 {
        self.textures + self.buffers + self.releasing
    }
}

pub(crate) fn texture_bytes(t: &wgpu::Texture) -> u64 {
    let block = t.format().block_copy_size(None).unwrap_or(4) as u64;
    let (s, (bw, bh)) = (t.size(), t.format().block_dimensions());
    s.width.div_ceil(bw) as u64 * s.height.div_ceil(bh) as u64 * s.depth_or_array_layers as u64 * block
}

impl Renderer {
    /// The GPU memory this renderer holds, as it made it (what the driver adds for alignment isn't counted). It
    /// goes back down as what a page used is let go of: layer textures a few renders after nothing draws into
    /// them, a picture's texture when nothing draws it (but for the last few: [`RenderCore::image_stats`](crate::render::RenderCore::image_stats)), a 3D view's
    /// when it's drawn again too.
    pub fn gpu_memory(&self) -> GpuMemory {
        let mut textures = texture_bytes(&self.atlas.texture) + texture_bytes(&self.empty);
        textures += self.images.as_ref().map_or(0, |i| texture_bytes(&i.texture));
        textures += self.pool.iter().map(|t| texture_bytes(&t.texture)).sum::<u64>();
        textures += self.pictures.owned().map(texture_bytes).sum::<u64>();
        textures += self.retained.as_ref().map_or(0, |r| texture_bytes(&r.texture));
        textures += self
            .records
            .iter()
            .flat_map(|r| r.textures())
            .map(texture_bytes)
            .sum::<u64>();
        let buffers = self.buffers.iter().map(|b| b.buffer.size()).sum::<u64>() + self.uploads.staging_bytes();
        GpuMemory {
            textures,
            buffers,
            releasing: self.retired.bytes(),
        }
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
        for t in self.pictures.owned() {
            t.destroy();
        }
        if let Some(r) = &self.retained {
            r.texture.destroy();
        }
        for t in self.records.iter().flat_map(|r| r.textures()) {
            t.destroy();
        }
        for b in &self.buffers {
            b.buffer.destroy();
        }
        self.uploads.destroy();
    }
}

//! The texture of an HDR renderer's colors past white ([`RenderCore::lights`](crate::render::RenderCore::lights)).

use std::sync::Arc;

use crate::gpu::{Blend, Pipelines, Renderer, texture_desc};
use crate::render::LIGHTS_WIDTH;

/// The palette's texture, and the queue its colors that move with the clock are written through.
pub(crate) struct Palette {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    queue: Option<wgpu::Queue>,
}

impl Palette {
    /// A texture of at least `rows` rows of colors.
    pub fn new(device: &wgpu::Device, rows: u32) -> Palette {
        let texture = device.create_texture(&texture_desc(
            "ruin lights",
            (LIGHTS_WIDTH, rows.next_power_of_two()),
            wgpu::TextureFormat::Rgba32Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        ));
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Palette {
            texture,
            view,
            queue: None,
        }
    }

    /// Writes `colors` from color `from` on, whole rows at a time.
    fn write(&self, colors: &[[f32; 4]], from: usize) {
        let Some(queue) = &self.queue else { return };
        let width = LIGHTS_WIDTH as usize;
        for (y, row) in colors.chunks(width).enumerate().skip(from / width) {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: y as u32,
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                bytemuck::cast_slice(row),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: None,
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: row.len() as u32,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
}

impl Renderer {
    /// [`Renderer::with_blend`], drawing colors brighter than white (`color(srgb-linear 4 2 1)`) as they are, rather than
    /// clipped to it: into `format` targets, which must be float ones (`Rgba16Float`).
    ///
    /// With [`Blend::Srgb`] a page looks as it does in 8 bits, and what the target holds is sRGB-encoded, on past 1
    /// along the curve (what wgpu calls `ExtendedSrgb`): [`HdrOutput`](crate::gpu::HdrOutput) blooms it and makes it what a display takes.
    /// With [`Blend::Linear`] it's linear light, 1 being white, as an engine's HDR scene is, for the engine to bloom and
    /// tone map with the rest.
    pub fn hdr(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Renderer {
        use wgpu::TextureFormat::{Rgba16Float, Rgba32Float};
        profiling::scope!("ruin create renderer");
        assert!(
            matches!(format, Rgba16Float | Rgba32Float),
            "colors brighter than white take a float target format, not {format:?}"
        );
        Renderer::with_pipelines(device, format, Arc::new(Pipelines::new(device, format, blend, true)))
    }

    /// Whether it draws colors brighter than white as they are ([`Renderer::hdr`]).
    pub fn is_hdr(&self) -> bool {
        self.shared.hdr
    }

    /// Whether anything it last prepared may be past white, for [`HdrOutput::render`](crate::gpu::HdrOutput::render): a
    /// color, or a float texture of the host's. What the host draws in a canvas is the host's to know.
    pub fn has_light(&self) -> bool {
        self.is_hdr()
            && (self.core.has_light()
                || (self.core.textures()).any(|p| {
                    let texture = p.key.and_then(|k| self.textures.get(&k));
                    texture.is_some_and(|t| t.format() == wgpu::TextureFormat::Rgba16Float)
                }))
    }

    /// Brings the palette's texture up to the core's. Returns whether it's another texture, to bind.
    pub(crate) fn sync_lights(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let Some(palette) = &mut self.lights else { return false };
        if palette.queue.is_none() {
            palette.queue = Some(queue.clone());
        }
        let Some(mut from) = self.core.take_lights_changed() else {
            return false;
        };
        let rows = (self.core.lights().len() as u32).div_ceil(LIGHTS_WIDTH);
        let grew = rows > palette.texture.height();
        if grew {
            let queue = palette.queue.take();
            let old = std::mem::replace(palette, Palette::new(device, rows));
            palette.queue = queue;
            self.retired.texture(old.texture);
            from = 0;
        }
        palette.write(self.core.lights(), from);
        grew
    }

    /// Writes the colors past white that moved with the clock: there's room for them already.
    pub(crate) fn move_lights(&mut self) {
        if let Some(palette) = &self.lights
            && let Some(from) = self.core.take_lights_changed()
        {
            palette.write(self.core.lights(), from);
        }
    }
}

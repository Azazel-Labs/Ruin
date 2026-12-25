//! The texture of an HDR renderer's colors past white ([`RenderCore::lights`](crate::render::RenderCore::lights)).

use crate::gpu::{Renderer, texture_desc};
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

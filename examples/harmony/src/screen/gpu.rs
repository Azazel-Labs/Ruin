//! Drawing with the phone's GPU, through Vulkan or OpenGL ES.

use std::sync::Arc;

use ruin::document::{FrameDelta, Mirror};
use ruin::gpu::{Renderer, block_on, wanted_features, wanted_limits, wgpu};
use winit::window::Window;

pub struct Painter {
    surface: Option<wgpu::Surface<'static>>,
    instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// The surface's format without sRGB encoding, which Ruin draws in.
    format: wgpu::TextureFormat,
    renderer: Renderer,
}

/// Whether what the system calls a GPU is worked out on the CPU. wgpu knows most of those, but not Mesa's "softpipe".
fn is_software(info: &wgpu::AdapterInfo) -> bool {
    let name = info.name.to_lowercase();
    info.device_type == wgpu::DeviceType::Cpu || ["softpipe", "swrast", "llvmpipe"].iter().any(|s| name.contains(s))
}

impl Painter {
    /// What draws on `window`, or why no GPU does.
    pub fn open(window: &Arc<dyn Window>) -> Result<Painter, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let info = adapter.get_info();
        if is_software(&info) {
            return Err(format!("{} is no GPU", info.name));
        }
        log::info!("drawing with {} through {:?}", info.name, info.backend);
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wanted_features(&adapter),
            required_limits: wanted_limits(&adapter),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let size = window.surface_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("the window's surface can't be drawn on")?;
        let format = config.format.remove_srgb_suffix();
        if format != config.format {
            config.view_formats.push(format);
        }
        // DEBT(until this starts on the CPU, as `ruin::window` does in `window/start.rs`): the app shows nothing until
        // every shader has compiled, the first time a phone runs it.
        let mut renderer = Renderer::new(&device, format);
        renderer.set_backdrop(Some(wgpu::Color::WHITE));
        surface.configure(&device, &config);
        Ok(Painter {
            surface: Some(surface),
            instance,
            device,
            queue,
            config,
            format,
            renderer,
        })
    }

    pub fn resume(&mut self, window: &Arc<dyn Window>) -> Result<(), String> {
        let surface = self
            .instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        surface.configure(&self.device, &self.config);
        self.surface = Some(surface);
        Ok(())
    }

    pub fn suspend(&mut self) {
        self.surface = None;
    }

    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }

    /// Draws the page, `delta` of which changed. Returns whether it's on the surface.
    pub fn draw(&mut self, page: &mut Mirror, delta: &FrameDelta, size: (u32, u32)) -> bool {
        let (device, queue) = (&self.device, &self.queue);
        let Mirror { list, glyphs, .. } = page;
        let kept = if delta.is_full() {
            false
        } else if let Some(edit) = delta.splice() {
            self.renderer.splice(device, queue, list, edit, glyphs)
        } else {
            self.renderer.patch(device, queue, list, delta.ranges(), glyphs)
        };
        if !kept {
            self.renderer.prepare(device, queue, list, glyphs);
        }
        self.renderer.set_time(delta.time());

        let Some(surface) = &self.surface else { return false };
        if size != (self.config.width, self.config.height) {
            (self.config.width, self.config.height) = size;
            surface.configure(device, &self.config);
        }
        let texture = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                surface.configure(device, &self.config);
                return false;
            }
            _ => return false,
        };
        self.renderer.set_view(size, (0.0, 0.0));
        let target = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.format),
            ..Default::default()
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.renderer.render(&mut encoder, &target);
        queue.submit([encoder.finish()]);
        queue.present(texture);
        true
    }
}

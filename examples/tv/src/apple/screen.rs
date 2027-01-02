//! Drawing the page on a view: by the GPU on its Metal layer, or on the CPU where that can't be.

use objc2::rc::Retained;
use objc2_quartz_core::CAMetalLayer;
use objc2_ui_kit::UIView;
use ruin::document::{FrameDelta, Mirror};
use ruin::gpu::{Renderer, block_on, wanted_features, wanted_limits, wgpu};
use ruin::surface::Surface;
use ruin::surface::raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, UiKitWindowHandle, WindowHandle,
};
use ruin::{Damage, Document};

pub enum Screen {
    Gpu(Box<Gpu>),
    Cpu(Box<Surface<View>>),
}

impl Screen {
    /// What draws on `view`, `size` pixels big, whose layer is a `CAMetalLayer`.
    pub fn open(view: Retained<UIView>, size: (u32, u32)) -> Result<Screen, String> {
        match Gpu::open(&view, size) {
            Ok(gpu) => {
                eprintln!("the page is drawn by the GPU");
                Ok(Screen::Gpu(Box::new(gpu)))
            }
            Err(e) => {
                eprintln!("the page is drawn on the CPU: {e}");
                let surface = Surface::new(View(view)).map_err(|e| e.to_string())?;
                Ok(Screen::Cpu(Box::new(surface)))
            }
        }
    }

    /// Draws `doc`, whose last update changed `damage`, on `size` pixels, `scale` of them to a CSS one. Every update's
    /// damage has to come here, in order.
    pub fn draw(&mut self, doc: &mut Document, damage: Damage, scale: f32, size: (u32, u32)) {
        match self {
            Screen::Gpu(gpu) => gpu.draw(doc, damage, scale, size),
            Screen::Cpu(surface) => {
                if let Err(e) = surface.draw(doc, damage, scale, size) {
                    eprintln!("the page wasn't drawn: {e}");
                }
            }
        }
    }
}

/// A view as Ruin's CPU surface takes one.
#[derive(Clone)]
pub struct View(Retained<UIView>);

impl HasWindowHandle for View {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let handle = UiKitWindowHandle::new(std::ptr::NonNull::from(&*self.0).cast());
        // SAFETY: the view lives as long as this does, which keeps it.
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::UiKit(handle)) })
    }
}

impl HasDisplayHandle for View {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::uikit())
    }
}

pub struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// The surface's format without sRGB encoding, which Ruin draws in.
    format: wgpu::TextureFormat,
    renderer: Renderer,
    /// What an update changed, on its way to `mirror`: the page as it's drawn.
    delta: FrameDelta,
    mirror: Mirror,
    /// The scale it was last drawn at.
    scale: Option<f32>,
    /// What's on the layer isn't the page as it is.
    stale: bool,
}

impl Gpu {
    fn open(view: &UIView, size: (u32, u32)) -> Result<Gpu, String> {
        let layer = view.layer();
        let layer = layer
            .downcast_ref::<CAMetalLayer>()
            .ok_or("the view's layer isn't Metal's")?;
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        // DEBT(until wgpu 31.0.2, with gfx-rs/wgpu#11365): as it makes a device, wgpu tries out indirect command
        // buffers, and Apple's simulators stop the app for that. With this flag it doesn't, but it doesn't take the
        // simulator's GPU either, so the CPU draws there.
        if cfg!(target_abi = "sim") {
            desc.flags |= wgpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE;
        }
        let instance = wgpu::Instance::new(desc);
        let layer = std::ptr::from_ref(layer).cast_mut().cast();
        // SAFETY: it's a `CAMetalLayer`, and wgpu's surface keeps it.
        let surface = unsafe { instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer)) }
            .map_err(|e| e.to_string())?;
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wanted_features(&adapter),
            required_limits: wanted_limits(&adapter),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let mut config = surface
            .get_default_config(&adapter, size.0.max(1), size.1.max(1))
            .ok_or("the layer can't be drawn on")?;
        let format = config.format.remove_srgb_suffix();
        if format != config.format {
            config.view_formats.push(format);
        }
        let mut renderer = Renderer::new(&device, format);
        renderer.set_backdrop(Some(wgpu::Color::BLACK));
        surface.configure(&device, &config);
        Ok(Gpu {
            surface,
            device,
            queue,
            config,
            format,
            renderer,
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            scale: None,
            stale: true,
        })
    }

    fn draw(&mut self, doc: &mut Document, mut damage: Damage, scale: f32, size: (u32, u32)) {
        if self.scale.replace(scale) != Some(scale) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        let resized = size != (self.config.width, self.config.height);
        self.stale |= resized || damage != Damage::None || doc.is_animating();
        if !self.stale {
            return;
        }
        doc.record_delta(&damage, scale, &mut self.delta);
        doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        let (device, queue) = (&self.device, &self.queue);
        let Mirror { list, glyphs, .. } = &mut self.mirror;
        let kept = if self.delta.is_full() {
            false
        } else if let Some(edit) = self.delta.splice() {
            self.renderer.splice(device, queue, list, edit, glyphs)
        } else {
            self.renderer.patch(device, queue, list, self.delta.ranges(), glyphs)
        };
        if !kept {
            self.renderer.prepare(device, queue, list, glyphs);
        }
        self.renderer.set_time(self.delta.time());
        if resized {
            (self.config.width, self.config.height) = size;
            self.surface.configure(device, &self.config);
        }
        self.stale = !self.show();
    }

    /// Puts the page on the layer. Returns whether it's there.
    fn show(&mut self) -> bool {
        let texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            _ => return false,
        };
        self.renderer
            .set_view((self.config.width, self.config.height), (0.0, 0.0));
        let target = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.format),
            ..Default::default()
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.renderer.render(&mut encoder, &target);
        self.queue.submit([encoder.finish()]);
        self.queue.present(texture);
        true
    }
}

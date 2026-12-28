//! Draws the film with WebGPU, where the browser has it: at the screen's own size, which takes a processor longer than
//! a frame. It starts as `ruin-web` does, Ruin's playground: the CPU draws until the shaders are compiled.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ruin::gpu::{Renderer, wgpu};
use ruin::{Damage, Document, ListChange, ScaledList};
use web_sys::HtmlCanvasElement;

use crate::ahead::compiled_ahead;

/// The frames in a row the canvas may have nothing to draw into before the CPU draws again.
const MISSED: u32 = 60;

pub struct Gpu {
    canvas: HtmlCanvasElement,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    view: wgpu::TextureFormat,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    list: ScaledList,
    /// The largest canvas side it draws.
    pub widest: u32,
    submitted: bool,
    /// Its first frame is in the canvas.
    shows: Arc<AtomicBool>,
    /// The browser took the device away.
    lost: Arc<AtomicBool>,
    /// What's uploaded isn't in the canvas yet.
    stale: bool,
    missed: u32,
}

impl Gpu {
    /// Opens the GPU to draw into `canvas`, its shaders compiled, or says why there's none.
    pub async fn open(canvas: HtmlCanvasElement) -> Result<Gpu, String> {
        if !wgpu::util::is_browser_webgpu_supported().await {
            return Err("this browser has no WebGPU".into());
        }
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::BROWSER_WEBGPU;
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(|e| e.to_string())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("film"),
                required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        let lost = Arc::new(AtomicBool::new(false));
        let gone = lost.clone();
        device.set_device_lost_callback(move |_, _| gone.store(true, Ordering::Relaxed));
        let formats = surface.get_capabilities(&adapter).formats;
        let plain =
            |f: &&wgpu::TextureFormat| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm);
        let format = *formats
            .iter()
            .find(plain)
            .or(formats.first())
            .ok_or("the canvas has no formats")?;
        let view = format.remove_srgb_suffix();
        let config = wgpu::SurfaceConfiguration {
            // Copies out for what blurs what's under it, and in for the parts of the last frame that stay.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            format,
            width: canvas.width().max(1),
            height: canvas.height().max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: if view == format { Vec::new() } else { vec![view] },
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);
        let mut renderer = compiled_ahead(&device, || Renderer::new(&device, view)).await;
        renderer.set_backdrop(Some(wgpu::Color::WHITE));
        renderer.set_retained(true);
        Ok(Gpu {
            widest: device.limits().max_texture_dimension_2d,
            canvas,
            surface,
            config,
            view,
            device,
            queue,
            renderer,
            list: ScaledList::new(),
            submitted: false,
            shows: Arc::default(),
            lost,
            stale: true,
            missed: 0,
        })
    }

    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Its first frame is on the screen, or on its way there.
    pub fn shows(&self) -> bool {
        self.shows.load(Ordering::Relaxed)
    }

    /// Its first frame isn't there yet: the next ones wait for it, rather than queue up behind it.
    pub fn waits(&self) -> bool {
        self.submitted && !self.shows()
    }

    /// Another page is drawn next, with fonts of its own.
    pub fn forget(&mut self) {
        self.list.forget();
        self.renderer.forget_glyphs();
    }

    /// Draws `doc`, just updated with `damage`, `size` pixels large, at `scale` pixels to each of its own.
    pub fn draw(&mut self, doc: &mut Document, damage: Damage, size: (u32, u32), scale: f32) -> Result<(), String> {
        let (device, queue) = (&self.device, &self.queue);
        let list = &doc.current().expect("it was just updated").display_list;
        let moves = !list.animated.is_empty() && self.list.get().is_some_and(|(drawn, _)| drawn.time != list.time);
        let resized = size != (self.config.width, self.config.height);
        self.stale |= moves || resized || !matches!(damage, Damage::None);
        match self.list.update(list, &damage, scale) {
            ListChange::Time(t) => _ = self.renderer.set_time(t),
            ListChange::Patch(list, ranges) => {
                self.renderer.patch(device, queue, list, ranges, doc.engine_mut());
            }
            ListChange::Splice(list, edit) => {
                self.renderer.splice(device, queue, list, edit, doc.engine_mut());
            }
            ListChange::Full(list) => {
                self.renderer.prepare(device, queue, list, doc.engine_mut());
                self.stale = true;
            }
        }
        doc.give_back_damage(damage);
        if !self.stale {
            return Ok(());
        }
        if resized {
            self.canvas.set_width(size.0);
            self.canvas.set_height(size.1);
            (self.config.width, self.config.height) = size;
            self.surface.configure(device, &self.config);
        }
        use wgpu::CurrentSurfaceTexture::{Suboptimal, Success};
        let (Success(texture) | Suboptimal(texture)) = self.surface.get_current_texture() else {
            // A few frames may find nothing to draw into, as when the canvas is resized under them.
            self.surface.configure(device, &self.config);
            self.missed += 1;
            return if self.missed < MISSED {
                Ok(())
            } else {
                Err("the canvas has nothing to draw into".into())
            };
        };
        self.missed = 0;
        let target = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.view),
            ..Default::default()
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.renderer.set_view(size, (0.0, 0.0));
        self.renderer.render(&mut encoder, &target);
        queue.submit([encoder.finish()]);
        if !self.submitted {
            self.submitted = true;
            let shows = self.shows.clone();
            queue.on_submitted_work_done(move || shows.store(true, Ordering::Relaxed));
        }
        queue.present(texture);
        self.stale = false;
        Ok(())
    }
}

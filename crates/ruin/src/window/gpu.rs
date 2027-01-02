//! GPU surface, retained scene and presentation for a window owned by the host.

use std::sync::Arc;

use crate::gpu::{Renderer, block_on, wgpu};
use winit::window::Window;

use crate::document::{DisplayList, GlyphSource, ListChange};
use crate::window::Options;
use crate::window::gfx::View;
use crate::window::hdr::HdrWindow;
use crate::window::recover::{self, Loss};
use crate::window::software::Overlays;
use crate::window::start::{self, Start};

pub(crate) struct Gpu {
    pub(crate) window: Arc<Window>,
    /// The instance and adapter the page's surface came from: another window's surface is made with them.
    pub(crate) instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    /// What it presents to; none while the system has taken the window's surface back ([`Gpu::suspend`]).
    surface: Option<wgpu::Surface<'static>>,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// The last texture taken fit the window less well than it could (it was suboptimal): the surface is configured
    /// again before the next is taken, since it can't be while one is held.
    suboptimal: bool,
    /// The format Ruin draws in: the surface's, without sRGB encoding, or a float one with `hdr`.
    pub(crate) view_format: wgpu::TextureFormat,
    /// What brings a page with colors past white to the surface; none unless the app asked for it.
    hdr: Option<HdrWindow>,
    pub(crate) renderer: Renderer,
    /// What draws the page until the shaders it needs have compiled; the renderer's list is behind meanwhile.
    start: Option<Start>,
    /// Whether the window lost a GPU before this one.
    again: bool,
    /// Whether the device was lost, and the queue its error handler asks.
    pub(crate) loss: Arc<Loss>,
    _asked: Arc<wgpu::Queue>,
    /// Whether nothing shows through the window.
    opaque: bool,
    canvases: Option<crate::window::SharedCanvases>,
    /// Who shows the next frame, when that isn't this thread.
    #[cfg(target_os = "ios")]
    pub(crate) look: Option<std::sync::mpsc::Sender<crate::window::uikit::Ready>>,
    /// The perf overlay and the inspector over the page, each drawn by a renderer of its own.
    pub(crate) perf: Option<OverlayGpu>,
    #[cfg(feature = "inspector")]
    pub(crate) inspector: Option<OverlayGpu>,
}

/// An overlay's document drawn over the page: its display list as the page's thread sent it, and the renderer
/// drawing it.
pub(crate) struct OverlayGpu {
    mirror: crate::document::Mirror,
    pub(crate) renderer: Renderer,
    /// The renderer hasn't taken the mirror's list in, as its shaders were compiling: the first draw does.
    behind: bool,
}

impl OverlayGpu {
    /// Takes in the overlay's part of a frame (`delta`, and whether it's shown and a new document), on a sibling
    /// of `page`'s renderer named `name`: shown afresh, it compiles no shader.
    pub(crate) fn prepare(
        slot: &mut Option<Self>,
        (delta, visible, fresh): (&crate::document::FrameDelta, bool, bool),
        gpu: (&wgpu::Device, &wgpu::Queue, &Renderer),
        name: &str,
    ) {
        if !visible {
            *slot = None;
            return;
        }
        let (device, queue, page) = gpu;
        if fresh || slot.is_none() {
            let mut renderer = page.sibling();
            renderer.set_debug_name(name);
            *slot = Some(OverlayGpu {
                mirror: crate::document::Mirror::new(),
                renderer,
                behind: false,
            });
        }
        let overlay = slot.as_mut().expect("just made");
        overlay.mirror.apply(delta);
        if overlay.behind || !page.ready_for(&overlay.mirror.list) {
            overlay.behind = true;
            return;
        }
        let crate::document::Mirror { list, glyphs, .. } = &mut overlay.mirror;
        let r = &mut overlay.renderer;
        if delta.is_full() {
            r.prepare(device, queue, list, glyphs);
        } else if let Some(edit) = delta.splice() {
            r.splice(device, queue, list, edit, glyphs);
        } else if !delta.ranges().is_empty() {
            r.patch(device, queue, list, delta.ranges(), glyphs);
        }
        r.set_time(delta.time());
    }

    /// The overlay `mirror` has, drawn from here on by a sibling of `page` named `name`.
    fn taking(mirror: crate::document::Mirror, page: &Renderer, name: &str) -> OverlayGpu {
        let mut renderer = page.sibling();
        renderer.set_debug_name(name);
        OverlayGpu {
            mirror,
            renderer,
            behind: true,
        }
    }

    /// Draws it over what's on `target`, `size` device pixels.
    pub(crate) fn render(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        size: (u32, u32),
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
    ) {
        if std::mem::take(&mut self.behind) {
            let crate::document::Mirror { list, glyphs, .. } = &mut self.mirror;
            self.renderer.prepare(device, queue, list, glyphs);
            self.renderer.set_time(list.time);
        }
        self.renderer.set_view(size, (0.0, 0.0));
        self.renderer.render(encoder, target);
    }
}

impl Gpu {
    pub(crate) fn open(window: Arc<Window>, options: &Options) -> Result<Gpu, String> {
        let instance = recover::instance();
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let takes_cpu = !crate::window::gfx::declines_cpu_adapter(options.renderer);
        Gpu::open_on(instance, surface, window, options, takes_cpu, false)
    }

    /// Opens the GPU that `surface`, `window`'s and `instance`'s, can be drawn on with. An adapter that is a CPU
    /// standing in for a GPU is turned down unless `takes_cpu`. `again` when the window lost a GPU before.
    pub(crate) fn open_on(
        instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
        window: Arc<Window>,
        options: &Options,
        takes_cpu: bool,
        again: bool,
    ) -> Result<Gpu, String> {
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| format!("no GPU adapter: {e}"))?;
        let info = adapter.get_info();
        if crate::gpu::is_cpu_adapter(&info) && !takes_cpu {
            return Err(format!(
                "the only GPU adapter, {}, is the CPU standing in for one",
                info.name
            ));
        }
        crate::gpu::draws_with(&adapter)?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ruin"),
            // Timestamps where the GPU has them, to time frames when asked to, and the adapter's own format
            // features, so 3D views draw with every sample count it supports.
            required_features: crate::gpu::wanted_features(&adapter),
            required_limits: crate::gpu::wanted_limits(&adapter),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|e| format!("no GPU device: {e}"))?;
        let asked = Arc::new(queue.clone());
        let loss = Loss::watch(&device, &asked, &window);
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .or_else(|| caps.formats.first().copied())
            .ok_or("the window's surface has no formats")?;
        let mut view_format = format.remove_srgb_suffix();
        let size = crate::window::system::size(&window);
        let mut config = wgpu::SurfaceConfiguration {
            // Copies out too, where the surface allows them, so a backdrop filter blurs what's under it; and in,
            // so the frame kept from the last is copied in rather than drawn whole.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | (caps.usages & (wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST)),
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: if options.vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            },
            desired_maximum_frame_latency: 2,
            alpha_mode: alpha_mode(&caps.alpha_modes, options.transparent),
            view_formats: if view_format == format {
                Vec::new()
            } else {
                vec![view_format]
            },
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let hdr = options.hdr.then(|| {
            view_format = crate::gpu::HdrOutput::PAGE_FORMAT;
            let hdr = HdrWindow::new(&surface, &adapter, &device, &mut config);
            if options.log_events {
                println!("{}", hdr.described());
            }
            hdr
        });
        recover::configure(&surface, &device, &config)?;
        // The CPU renderer draws the page till the shaders have compiled; then a frame is asked for, which the GPU
        // draws. Where it can't, the first frame waits for them.
        let start = match hdr {
            Some(_) => None,
            None => Start::new(&config, !options.transparent, options.canvases.clone(), again),
        };
        let ask = Arc::downgrade(&window);
        let mut renderer = match hdr {
            Some(_) => Renderer::hdr(&device, view_format, crate::gpu::Blend::Srgb),
            None => Renderer::new_in_background(&device, view_format, move || {
                if let Some(window) = ask.upgrade() {
                    window.request_redraw();
                }
            }),
        };
        renderer.set_samples3d_supported(crate::gpu::samples3d_supported(&adapter, &device));
        // Nothing's under the page in a window of its own: it's on white, as in a browser, or on nothing for the
        // desktop to show through.
        renderer.set_backdrop(Some(if options.transparent {
            wgpu::Color::TRANSPARENT
        } else {
            wgpu::Color::WHITE
        }));
        // Its frame is kept, and drawn again only where the page changes.
        renderer.set_retained(true);
        renderer.set_atlas_budget(options.atlas_budget);
        renderer.set_image_budget(options.image_budget);
        // A build for Tracy times the GPU for its timeline.
        let traced = cfg!(feature = "tracy-lan");
        renderer.set_gpu_timing(&queue, options.show_fps || options.gpu_passes || traced);
        Ok(Gpu {
            window,
            instance,
            adapter,
            surface: Some(surface),
            device,
            queue,
            config,
            suboptimal: false,
            view_format,
            hdr,
            renderer,
            start,
            again,
            loss,
            _asked: asked,
            opaque: !options.transparent,
            canvases: options.canvases.clone(),
            #[cfg(target_os = "ios")]
            look: None,
            perf: None,
            #[cfg(feature = "inspector")]
            inspector: None,
        })
    }

    /// Whether drawing a frame asks the window something.
    #[cfg(target_os = "ios")]
    pub(crate) fn asks_window(&self) -> bool {
        self.start.is_some() || self.canvases.is_some()
    }

    fn show(&mut self, texture: wgpu::SurfaceTexture) {
        #[cfg(target_os = "ios")]
        if let Some(look) = self.look.take() {
            let queue = self.queue.clone();
            let (done, shown) = std::sync::mpsc::channel::<()>();
            // If nobody waits for it any more, it's shown as the error drops it.
            _ = look.send(crate::window::uikit::Ready::new(move || {
                queue.present(texture);
                drop(done);
            }));
            // The surface has no other texture to give until this one is shown.
            _ = shown.recv();
            return;
        }
        self.queue.present(texture);
    }

    /// Lets go of the window's surface, which the system is taking back; the device and everything drawn stay.
    pub(crate) fn suspend(&mut self) {
        self.surface = None;
    }

    /// Presents to `surface` from here on: the window's, given back.
    pub(crate) fn resume(&mut self, surface: wgpu::Surface<'static>) -> Result<(), String> {
        if !surface
            .get_capabilities(&self.adapter)
            .formats
            .contains(&self.config.format)
        {
            return Err("the window came back with a surface of another format".into());
        }
        self.surface = Some(surface);
        // Configured before its first texture is taken.
        self.suboptimal = true;
        Ok(())
    }

    /// The overlays over the page, for what draws it once this GPU was lost.
    pub(crate) fn take_overlays(&mut self) -> Overlays {
        Overlays {
            perf: self.perf.take().map(|o| o.mirror),
            #[cfg(feature = "inspector")]
            inspector: self.inspector.take().map(|o| o.mirror),
        }
    }

    /// Draws `overlays` over the page from here on.
    pub(crate) fn give_overlays(&mut self, overlays: Overlays) {
        let page = &self.renderer;
        self.perf = overlays.perf.map(|m| OverlayGpu::taking(m, page, "ruin perf overlay"));
        #[cfg(feature = "inspector")]
        {
            self.inspector = overlays
                .inspector
                .map(|m| OverlayGpu::taking(m, page, "ruin inspector"));
        }
    }

    /// Whether `texture`, an app's, can be bound: one of a GPU that was lost can't.
    pub(crate) fn takes(&self, texture: &wgpu::Texture) -> bool {
        !self.again || recover::is_of(texture, &self.device)
    }

    /// Takes in a frame's change to the display list.
    pub(crate) fn prepare(&mut self, change: ListChange<'_>, glyphs: &mut dyn GlyphSource) {
        let gpu = (&self.device, &self.queue);
        start::prepare(&mut self.start, &mut self.renderer, gpu, change, glyphs);
    }

    pub(crate) fn forget_glyphs(&mut self) {
        if let Some(start) = &mut self.start {
            start.forget_glyphs();
        }
        self.renderer.forget_glyphs();
    }

    /// Draws `list`, the one last prepared, at `view` and presents it, the canvases as the page is at its time.
    /// Returns false when the surface had to be configured again and nothing was drawn: the caller tries again.
    /// Without a surface there's nothing to draw on, now or on another try.
    pub(crate) fn present(&mut self, list: &DisplayList, glyphs: &mut dyn GlyphSource, view: View) -> bool {
        let time = list.time;
        let ready = self.renderer.ready_for(list);
        let gpu = (&self.device, &self.queue);
        let again = || Start::new(&self.config, self.opaque, self.canvases.clone(), self.again);
        start::hand_over(&mut self.start, &mut self.renderer, gpu, (list, glyphs), ready, again);
        let Some(surface) = &self.surface else { return true };
        if view.0 != (self.config.width, self.config.height) || self.suboptimal {
            (self.config.width, self.config.height) = view.0;
            self.suboptimal = false;
            surface.configure(&self.device, &self.config);
            if let Some(hdr) = &mut self.hdr {
                hdr.follow(surface, &self.adapter);
            }
        }
        self.renderer.set_view(view.0, view.1);
        #[cfg(target_os = "ios")]
        super::uikit::before_frame();
        let acquired = {
            profiling::scope!("ruin wait for surface");
            surface.get_current_texture()
        };
        let texture = match acquired {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                self.suboptimal = true;
                t
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                surface.configure(&self.device, &self.config);
                return false;
            }
            // Nothing but another device makes the surface valid again. The driver's news of the loss may wait for the
            // device to be polled.
            wgpu::CurrentSurfaceTexture::Validation => {
                _ = self.device.poll(wgpu::PollType::Poll);
                self.loss.set("the window's surface is no longer valid");
                return true;
            }
            _ => return true,
        };
        if let Some(start) = &mut self.start {
            let scale = self.window.scale_factor() as f32;
            start.draw(&self.queue, &texture.texture, (list, glyphs), view, scale);
            self.queue.submit([]);
            self.window.pre_present_notify();
            self.show(texture);
            return true;
        }
        let shown = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.config.format.remove_srgb_suffix()),
            ..Default::default()
        });
        // Past white, the page is drawn into a texture of its own, which is then brought to the window.
        let target = match &mut self.hdr {
            Some(hdr) => hdr.output.page(&self.device, view.0).clone(),
            None => shown.clone(),
        };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ruin window frame"),
        });
        match &self.canvases {
            Some(canvases) => {
                let (device, queue) = (&self.device, &self.queue);
                let scale = self.window.scale_factor() as f32;
                canvases.0.frame(
                    &crate::window::CanvasFrame {
                        device,
                        queue,
                        time,
                        scale,
                        size: view.0,
                    },
                    &mut encoder,
                );
                self.renderer.render_with(&mut encoder, &target, |draw, encoder| {
                    let canvas = crate::window::CanvasDraw {
                        device,
                        queue,
                        draw,
                        time,
                        scale,
                    };
                    canvases.0.draw(&canvas, encoder);
                });
            }
            None => self.renderer.render(&mut encoder, &target),
        }
        if let Some(perf) = &mut self.perf {
            perf.render((&self.device, &self.queue), view.0, &mut encoder, &target);
        }
        #[cfg(feature = "inspector")]
        if let Some(inspector) = &mut self.inspector {
            inspector.render((&self.device, &self.queue), view.0, &mut encoder, &target);
        }
        if let Some(hdr) = &mut self.hdr {
            // A canvas may hold anything.
            let light = crate::gpu::Light::when(self.canvases.is_some() || self.renderer.has_light());
            hdr.output
                .render(&self.device, &self.queue, &mut encoder, &shown, light);
        }
        {
            profiling::scope!("ruin submit");
            self.queue.submit([encoder.finish()]);
        }
        self.window.pre_present_notify();
        profiling::scope!("ruin present surface");
        self.show(texture);
        true
    }
}

/// How the window's surface is composited: opaque, or for a see-through window premultiplied (Ruin's colors
/// are), else whatever lets the desktop show through.
fn alpha_mode(modes: &[wgpu::CompositeAlphaMode], transparent: bool) -> wgpu::CompositeAlphaMode {
    use wgpu::CompositeAlphaMode as Mode;
    let wanted: &[Mode] = if transparent {
        &[Mode::PreMultiplied, Mode::PostMultiplied, Mode::Inherit]
    } else {
        &[Mode::Opaque]
    };
    wanted
        .iter()
        .copied()
        .find(|m| modes.contains(m))
        .or_else(|| modes.first().copied())
        .unwrap_or(Mode::Auto)
}

impl Gpu {
    pub(crate) fn prepare_perf(&mut self, frame: &crate::window::overlay::OverlayFrame) {
        let gpu = (&self.device, &self.queue, &self.renderer);
        OverlayGpu::prepare(
            &mut self.perf,
            (&frame.delta, frame.visible, frame.fresh),
            gpu,
            "ruin perf overlay",
        );
    }
}

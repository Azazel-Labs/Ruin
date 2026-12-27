//! The inspector in an OS window of its own: opened on the window's thread, drawn where the page is drawn (the
//! render thread, or the one thread), with the page window's renderer: on the GPU the same device and compiled
//! pipelines, on the CPU a renderer of its own.

use std::sync::Arc;

use crate::document::{FrameDelta, ListChange, Mirror};
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

use crate::window::input::Input;

/// How the inspector's window is drawn by the page window's backend, made on the window's thread: a GPU surface
/// on the page's GPU instance, or the CPU renderer's presenter.
pub(crate) enum WindowSurface {
    #[cfg(feature = "window")]
    Gpu(Arc<Window>, wgpu::Surface<'static>),
    Software(Box<crate::window::software::Software>),
}

/// What makes [`WindowSurface`]s for windows the window's thread opens: the page window's backend, kept on that
/// thread.
#[derive(Clone)]
pub(crate) enum SurfaceMaker {
    #[cfg(feature = "window")]
    Gpu(wgpu::Instance),
    Software,
}

impl From<crate::window::gfx::Surfaces> for SurfaceMaker {
    fn from(page: crate::window::gfx::Surfaces) -> SurfaceMaker {
        match page {
            #[cfg(feature = "window")]
            crate::window::gfx::Surfaces::Gpu(instance) => SurfaceMaker::Gpu(instance),
            // Its own window is new, which no GPU drew in.
            _ => SurfaceMaker::Software,
        }
    }
}

impl SurfaceMaker {
    fn make(&self, window: Arc<Window>) -> Result<WindowSurface, String> {
        match self {
            #[cfg(feature = "window")]
            SurfaceMaker::Gpu(instance) => {
                let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
                Ok(WindowSurface::Gpu(window, surface))
            }
            SurfaceMaker::Software => {
                let options = crate::window::Options::default();
                crate::window::software::Software::open(window, &options).map(|s| WindowSurface::Software(Box::new(s)))
            }
        }
    }
}

/// The inspector's window as the window's thread keeps it: which opening it is, and the window, for its events.
pub(crate) struct Opened {
    pub(crate) generation: u64,
    pub(crate) window: Arc<Window>,
}

/// Opens the inspector's window beside `page` (where the screen has room), and what draws in it.
pub(crate) fn open(
    event_loop: &ActiveEventLoop,
    maker: &SurfaceMaker,
    page: &Window,
    name: &str,
) -> Result<(Arc<Window>, WindowSurface, Input), String> {
    let mut attrs = Window::default_attributes()
        .with_title(format!("Inspector - {name} - Ruin"))
        .with_inner_size(LogicalSize::new(960.0, 720.0));
    if let (Ok(at), Some(screen)) = (page.outer_position(), page.current_monitor()) {
        let size = page.outer_size();
        let scale = page.scale_factor();
        let right = at.x + size.width as i32 + 8;
        let fits = (right + (960.0 * scale) as i32) <= screen.position().x + screen.size().width as i32;
        if fits {
            attrs = attrs.with_position(PhysicalPosition::new(right, at.y));
        }
    }
    let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
    let surface = maker.make(window.clone())?;
    let size = window.inner_size();
    let opened = Input::Resized {
        size: (size.width.max(1), size.height.max(1)),
        scale: window.scale_factor() as f32,
        density: crate::window::density::of_window(&window),
    };
    Ok((window, surface, opened))
}

/// The inspector's frame for its own window: its change, how big the window is, and the surface to draw it on,
/// the first frame after the window opened.
#[derive(Default)]
pub(crate) struct OwnFrame {
    pub(crate) delta: FrameDelta,
    pub(crate) visible: bool,
    pub(crate) fresh: bool,
    pub(crate) size: (u32, u32),
    pub(crate) surface: Option<Box<WindowSurface>>,
}

/// Draws the inspector in its own window.
pub(crate) enum Presenter {
    #[cfg(feature = "window")]
    Gpu(Box<gpu::OwnGpu>),
    /// The CPU renderer's presenter, the inspector's display list, and the window's size.
    Software(Box<crate::window::software::Software>, Box<Mirror>, (u32, u32)),
}

impl Presenter {
    /// Takes in `frame`'s change, making the presenter from its surface the first time; drops it when the frame
    /// isn't shown. `gpu` is the page window's GPU, when it draws on one.
    pub(crate) fn prepare(
        slot: &mut Option<Presenter>,
        frame: &mut OwnFrame,
        #[cfg(feature = "window")] gpu: Option<&crate::window::gpu::Gpu>,
    ) -> Result<(), String> {
        if !frame.visible {
            *slot = None;
            return Ok(());
        }
        if let Some(surface) = frame.surface.take() {
            *slot = Some(match *surface {
                #[cfg(feature = "window")]
                WindowSurface::Gpu(window, surface) => {
                    // A GPU lost since the window opened: the page is told, and opens it again.
                    let Some(gpu) = gpu else { return Ok(()) };
                    Presenter::Gpu(Box::new(gpu::OwnGpu::new(window, surface, gpu, frame.size)?))
                }
                WindowSurface::Software(software) => Presenter::Software(software, Box::default(), frame.size),
            });
        }
        match slot {
            None => Ok(()),
            #[cfg(feature = "window")]
            Some(Presenter::Gpu(own)) => {
                own.prepare(frame, gpu.ok_or(NO_GPU)?);
                Ok(())
            }
            Some(Presenter::Software(software, mirror, size)) => {
                *size = frame.size;
                if frame.fresh {
                    **mirror = Mirror::new();
                    software.forget();
                }
                mirror.apply(&frame.delta);
                let list = &mirror.list;
                let delta = &frame.delta;
                software.prepare(if delta.is_full() {
                    ListChange::Full(list)
                } else if let Some(edit) = delta.splice() {
                    ListChange::Splice(list, edit)
                } else {
                    ListChange::Patch(list, delta.ranges())
                })
            }
        }
    }

    /// Draws what's prepared and presents it.
    pub(crate) fn present(
        &mut self,
        #[cfg(feature = "window")] gpu: Option<&crate::window::gpu::Gpu>,
    ) -> Result<(), String> {
        match self {
            #[cfg(feature = "window")]
            Presenter::Gpu(own) => {
                own.present(gpu.ok_or(NO_GPU)?);
                Ok(())
            }
            Presenter::Software(software, mirror, size) => {
                let Mirror { list, glyphs, .. } = &mut **mirror;
                software
                    .present(list, glyphs, (*size, (0.0, 0.0)), || false)
                    .map(|_| ())
            }
        }
    }
}

#[cfg(feature = "window")]
const NO_GPU: &str = "the inspector's window has a GPU surface and the page doesn't";

#[cfg(feature = "window")]
mod gpu {
    use std::sync::Arc;

    use crate::document::Mirror;
    use crate::gpu::{Renderer, wgpu};
    use winit::window::Window;

    use super::OwnFrame;
    use crate::window::gpu::Gpu;

    /// The inspector's window on the page's GPU device, drawn with the page renderer's compiled pipelines.
    pub(crate) struct OwnGpu {
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        /// The last texture taken fit the window less well than it could (it was suboptimal): the surface is configured
        /// again before the next is taken, since it can't be while one is held.
        suboptimal: bool,
        mirror: Mirror,
        renderer: Renderer,
    }

    impl OwnGpu {
        pub(super) fn new(
            window: Arc<Window>,
            surface: wgpu::Surface<'static>,
            gpu: &Gpu,
            size: (u32, u32),
        ) -> Result<OwnGpu, String> {
            let caps = surface.get_capabilities(&gpu.adapter);
            // The page's format, so the page's pipelines draw here too; failing that, the surface's first.
            let format = caps
                .formats
                .iter()
                .copied()
                .find(|f| f.remove_srgb_suffix() == gpu.view_format)
                .or_else(|| caps.formats.first().copied())
                .ok_or("the inspector window's surface has no formats")?;
            let view_format = format.remove_srgb_suffix();
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width: size.0.max(1),
                height: size.1.max(1),
                present_mode: wgpu::PresentMode::AutoNoVsync,
                desired_maximum_frame_latency: 2,
                alpha_mode: caps
                    .alpha_modes
                    .first()
                    .copied()
                    .unwrap_or(wgpu::CompositeAlphaMode::Auto),
                view_formats: if view_format == format {
                    Vec::new()
                } else {
                    vec![view_format]
                },
                color_space: wgpu::SurfaceColorSpace::Auto,
            };
            surface.configure(&gpu.device, &config);
            let mut renderer = if view_format == gpu.view_format {
                gpu.renderer.sibling()
            } else {
                Renderer::new(&gpu.device, view_format)
            };
            renderer.set_backdrop(Some(wgpu::Color::BLACK));
            renderer.set_debug_name("ruin inspector window");
            Ok(OwnGpu {
                window,
                surface,
                config,
                suboptimal: false,
                mirror: Mirror::new(),
                renderer,
            })
        }

        pub(super) fn prepare(&mut self, frame: &OwnFrame, gpu: &Gpu) {
            let size = (frame.size.0.max(1), frame.size.1.max(1));
            if size != (self.config.width, self.config.height) || self.suboptimal {
                (self.config.width, self.config.height) = size;
                self.suboptimal = false;
                self.surface.configure(&gpu.device, &self.config);
            }
            if frame.fresh {
                self.mirror = Mirror::new();
                self.renderer.forget_glyphs();
            }
            self.mirror.apply(&frame.delta);
            let Mirror { list, glyphs, .. } = &mut self.mirror;
            let (device, queue, r) = (&gpu.device, &gpu.queue, &mut self.renderer);
            if frame.delta.is_full() {
                r.prepare(device, queue, list, glyphs);
            } else if let Some(edit) = frame.delta.splice() {
                r.splice(device, queue, list, edit, glyphs);
            } else if !frame.delta.ranges().is_empty() {
                r.patch(device, queue, list, frame.delta.ranges(), glyphs);
            }
            r.set_time(frame.delta.time());
        }

        pub(super) fn present(&mut self, gpu: &Gpu) {
            // Nothing to draw with while the page's first frames are the CPU's.
            if !self.renderer.ready_for(&self.mirror.list) {
                return;
            }
            let size = (self.config.width, self.config.height);
            let texture = match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(t) => t,
                wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                    self.suboptimal = true;
                    t
                }
                wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                    // Drawn again next frame, as every frame draws.
                    self.surface.configure(&gpu.device, &self.config);
                    return;
                }
                _ => return,
            };
            let target = texture.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.config.view_formats.first().copied().unwrap_or(self.config.format)),
                ..Default::default()
            });
            let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ruin inspector window frame"),
            });
            self.renderer.set_view(size, (0.0, 0.0));
            self.renderer.render(&mut encoder, &target);
            gpu.queue.submit([encoder.finish()]);
            self.window.pre_present_notify();
            gpu.queue.present(texture);
        }
    }
}

/// Brings the window's thread's inspector window in line with the page's `wish` (see
/// [`crate::window::Page::inspector_window_wish`]): closes one no longer wished for, and opens one for a new opening,
/// beside `page`, made to be drawn by `maker`. Returns what to tell the page of it.
pub(crate) fn settle(
    own: &mut Option<Opened>,
    wish: Option<u64>,
    event_loop: &ActiveEventLoop,
    maker: Option<&SurfaceMaker>,
    page: Option<&Window>,
    name: &str,
) -> Option<super::InspectorEvent> {
    if own.as_ref().map(|o| o.generation) == wish {
        return None;
    }
    *own = None;
    let generation = wish?;
    let (maker, page) = maker.zip(page)?;
    Some(match open(event_loop, maker, page, name) {
        Ok((window, surface, opened)) => {
            *own = Some(Opened {
                generation,
                window: window.clone(),
            });
            super::InspectorEvent::Opened {
                generation,
                window: Some(window),
                surface: Some(Box::new(surface)),
                opened,
            }
        }
        Err(error) => super::InspectorEvent::Failed { generation, error },
    })
}

/// What `event` of window `id` says to the page, when `id` is the inspector's own window: None when it's another
/// window's.
pub(crate) fn event(
    own: &Option<Opened>,
    id: winit::window::WindowId,
    event: &winit::event::WindowEvent,
) -> Option<Option<super::InspectorEvent>> {
    let own = own.as_ref().filter(|o| o.window.id() == id)?;
    Some(if matches!(event, winit::event::WindowEvent::CloseRequested) {
        Some(super::InspectorEvent::Closed(own.generation))
    } else {
        Input::of(event, &own.window).map(super::InspectorEvent::Input)
    })
}

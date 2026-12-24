//! Window ownership and backend selection shared by both threading models.

use crate::document::{DisplayList, GlyphSource, ListChange};
use crate::window::{Options, app::Textures, density, fps::Fps, input::Input};
use std::path::Path;
use std::sync::Arc;
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Fullscreen, Icon, Window, WindowLevel};

pub(crate) type View = ((u32, u32), (f32, f32));

/// Which native renderer to use. The CPU renderer is always in; the GPU one with feature `gpu`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Renderer {
    /// Try the GPU when compiled in, falling back to Ruin's CPU renderer if initialization fails. An adapter that
    /// is a CPU standing in for a GPU (WARP, lavapipe, llvmpipe) is turned down for the CPU renderer too: it draws
    /// from its first frame, where the stand-in first spends seconds to minutes translating the paint shader.
    /// Canvas nodes and external textures need [`Renderer::Gpu`] there.
    #[default]
    Auto,
    /// Require a GPU adapter/device, a CPU standing in for one included; report initialization errors without
    /// falling back.
    Gpu,
    /// Render and present CPU pixels without creating a GPU instance, surface, adapter or device.
    Software,
}

enum Backend {
    #[cfg(feature = "window")]
    Gpu(Box<crate::window::gpu::Gpu>),
    Software(Box<crate::window::software::Software>),
}

/// A surface for a window the system gave one back to, as Android does when its app is shown again.
pub(crate) enum NewSurface {
    #[cfg(feature = "window")]
    Gpu(wgpu::Surface<'static>),
    Software(Box<crate::window::software::Surface>),
}

/// What makes a window's surface again. It's kept on the window's thread, as some systems let only that thread
/// make one.
#[derive(Clone)]
pub(crate) enum Surfaces {
    #[cfg(feature = "window")]
    Gpu(wgpu::Instance),
    Software,
}

impl Surfaces {
    pub(crate) fn make(&self, window: &Arc<Window>) -> Result<NewSurface, String> {
        Ok(match self {
            #[cfg(feature = "window")]
            Surfaces::Gpu(instance) => {
                NewSurface::Gpu(instance.create_surface(window.clone()).map_err(|e| e.to_string())?)
            }
            Surfaces::Software => NewSurface::Software(Box::new(crate::window::software::surface(window)?)),
        })
    }
}

pub(crate) struct Gfx {
    pub(crate) window: Arc<Window>,
    backend: Backend,
    fps: Option<Fps>,
    /// The inspector in a window of its own, drawn by this backend.
    #[cfg(feature = "inspector")]
    own: Option<crate::window::inspector::window::Presenter>,
}

impl Gfx {
    pub(crate) fn open(event_loop: &ActiveEventLoop, page: &Path, options: &Options) -> Result<Self, String> {
        let name = page
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let title = options.title.clone().unwrap_or_else(|| format!("{name} - Ruin"));
        let fps = (options.show_fps || options.gpu_passes)
            .then(|| Fps::new(title.clone(), options.show_fps, options.gpu_passes));
        let icon = options
            .icon
            .as_ref()
            .map(|i| Icon::from_rgba(i.rgba.clone(), i.width, i.height))
            .transpose()
            .map_err(|e| format!("the window's icon: {e}"))?;
        let mut attrs = Window::default_attributes()
            .with_title(title)
            .with_inner_size(LogicalSize::new(options.size.0, options.size.1))
            .with_window_icon(icon)
            .with_decorations(options.decorations)
            .with_resizable(options.resizable)
            .with_maximized(options.maximized)
            .with_transparent(options.transparent)
            .with_fullscreen(options.fullscreen.then_some(Fullscreen::Borderless(None)))
            // AccessKit's adapter is made before the window's first shown; it shows the window.
            .with_visible(!cfg!(feature = "access"));
        if let Some((w, h)) = options.min_size {
            attrs = attrs.with_min_inner_size(LogicalSize::new(w, h));
        }
        if let Some((w, h)) = options.max_size {
            attrs = attrs.with_max_inner_size(LogicalSize::new(w, h));
        }
        if options.always_on_top {
            attrs = attrs.with_window_level(WindowLevel::AlwaysOnTop);
        }
        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        let backend = Self::backend(window.clone(), options)?;
        Ok(Self {
            window,
            backend,
            fps,
            #[cfg(feature = "inspector")]
            own: None,
        })
    }

    /// What makes the window's surface again after [`Gfx::suspend`].
    pub(crate) fn surfaces(&self) -> Surfaces {
        match &self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => Surfaces::Gpu(gpu.instance.clone()),
            Backend::Software(_) => Surfaces::Software,
        }
    }

    /// Lets go of the window's surface, which the system is taking back (Android does when its app is hidden).
    /// Frames are still taken in, and shown once there's a surface again.
    pub(crate) fn suspend(&mut self) {
        match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => gpu.suspend(),
            Backend::Software(cpu) => cpu.suspend(),
        }
    }

    /// Presents to `surface`, made by [`Gfx::surfaces`], from here on.
    pub(crate) fn resume(&mut self, surface: NewSurface) -> Result<(), String> {
        match (&mut self.backend, surface) {
            #[cfg(feature = "window")]
            (Backend::Gpu(gpu), NewSurface::Gpu(surface)) => gpu.resume(surface),
            (Backend::Software(cpu), NewSurface::Software(surface)) => {
                cpu.resume(*surface);
                Ok(())
            }
            #[cfg(feature = "window")]
            _ => Err("the window's new surface is another renderer's".into()),
        }
    }

    /// What makes the surfaces of other windows this backend draws in, on the window's thread.
    #[cfg(feature = "inspector")]
    pub(crate) fn surface_maker(&self) -> crate::window::inspector::window::SurfaceMaker {
        match &self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => crate::window::inspector::window::SurfaceMaker::Gpu(gpu.instance.clone()),
            Backend::Software(_) => crate::window::inspector::window::SurfaceMaker::Software,
        }
    }

    fn backend(window: Arc<Window>, options: &Options) -> Result<Backend, String> {
        select(
            options.renderer,
            || {
                #[cfg(feature = "window")]
                {
                    Some(crate::window::gpu::Gpu::open(window.clone(), options).map(|gpu| Backend::Gpu(Box::new(gpu))))
                }
                #[cfg(not(feature = "window"))]
                {
                    None
                }
            },
            || {
                crate::window::software::Software::open(window.clone(), options)
                    .map(|cpu| Backend::Software(Box::new(cpu)))
            },
        )
    }

    pub(crate) fn opened(&self) -> Input {
        let size = self.window.inner_size();
        Input::Resized {
            size: (size.width.max(1), size.height.max(1)),
            scale: self.window.scale_factor() as f32,
            density: density::of_window(&self.window),
        }
    }

    /// The system's light or dark setting, where it tells its windows (Windows and macOS).
    pub(crate) fn scheme(&self) -> Option<Input> {
        self.window.theme().map(Input::scheme)
    }

    /// The GPU the window draws with, for the app, when it's drawn on one.
    #[cfg(feature = "window")]
    pub(crate) fn gpu_context(&self) -> Option<crate::window::GpuContext> {
        match &self.backend {
            Backend::Gpu(g) => Some(crate::window::GpuContext {
                instance: g.instance.clone(),
                adapter: g.adapter.clone(),
                device: g.device.clone(),
                queue: g.queue.clone(),
                format: g.view_format,
            }),
            Backend::Software(_) => None,
        }
    }

    pub(crate) fn forget_glyphs(&mut self) {
        match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => gpu.renderer.forget_glyphs(),
            Backend::Software(cpu) => cpu.forget(),
        }
    }

    /// Prepares a frame's change, then binds the app's textures that came with it.
    pub(crate) fn prepare(
        &mut self,
        change: ListChange<'_>,
        glyphs: &mut dyn GlyphSource,
        textures: &mut Textures,
    ) -> Result<(), String> {
        self.prepare_list(change, glyphs)?;
        #[cfg(feature = "window")]
        match &mut self.backend {
            Backend::Gpu(g) => {
                for (key, texture) in textures.set.drain(..) {
                    if let Err(e) = g.renderer.set_texture(&g.queue, key, texture) {
                        eprintln!("the app's texture {key}: {e}");
                    }
                }
            }
            Backend::Software(_) => textures.set.clear(),
        }
        #[cfg(not(feature = "window"))]
        let _ = textures;
        Ok(())
    }

    fn prepare_list(&mut self, change: ListChange<'_>, glyphs: &mut dyn GlyphSource) -> Result<(), String> {
        profiling::scope!("ruin prepare draws");
        match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(g) => {
                match change {
                    ListChange::Time(t) => g.renderer.set_time(t),
                    ListChange::Full(list) => g.renderer.prepare(&g.device, &g.queue, list, glyphs),
                    ListChange::Patch(list, ranges) => {
                        g.renderer.patch(&g.device, &g.queue, list, ranges, glyphs);
                        g.renderer.set_time(list.time);
                    }
                    ListChange::Splice(list, edit) => {
                        g.renderer.splice(&g.device, &g.queue, list, edit, glyphs);
                        g.renderer.set_time(list.time);
                    }
                }
                Ok(())
            }
            Backend::Software(cpu) => {
                let _ = glyphs;
                cpu.prepare(change)
            }
        }
    }

    /// Takes in the perf overlay's part of a frame.
    pub(crate) fn prepare_perf(&mut self, frame: &crate::window::overlay::OverlayFrame) -> Result<(), String> {
        match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => gpu.prepare_perf(frame),
            Backend::Software(cpu) => cpu.prepare_perf(frame)?,
        }
        Ok(())
    }

    /// What the GPU renderer did with the list it was last given, for the page's frame history; nothing on the
    /// CPU, which draws it whole where it changed.
    pub(crate) fn render_note(&self) -> Option<crate::document::RenderNote> {
        match &self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => Some(gpu.renderer.core().last_update().note()),
            Backend::Software(_) => None,
        }
    }

    #[cfg(feature = "inspector")]
    pub(crate) fn prepare_inspector(
        &mut self,
        frame: &mut crate::window::inspector::InspectorFrame,
    ) -> Result<(), String> {
        match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => gpu.prepare_inspector(frame),
            Backend::Software(cpu) => cpu.prepare_inspector(frame)?,
        }
        #[cfg(feature = "window")]
        let gpu = match &self.backend {
            Backend::Gpu(gpu) => Some(&**gpu),
            Backend::Software(_) => None,
        };
        crate::window::inspector::window::Presenter::prepare(
            &mut self.own,
            &mut frame.own,
            #[cfg(feature = "window")]
            gpu,
        )
    }

    pub(crate) fn present(
        &mut self,
        list: &DisplayList,
        glyphs: &mut dyn GlyphSource,
        view: View,
    ) -> Result<bool, String> {
        profiling::scope!("ruin present");
        let shown = match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => {
                let _ = glyphs;
                gpu.present(view, list.time)
            }
            Backend::Software(cpu) => {
                cpu.present(list, glyphs, view)?;
                true
            }
        };
        if shown {
            profiling::finish_frame!();
        }
        if shown && let Some(fps) = &mut self.fps {
            let gpu = match &mut self.backend {
                #[cfg(feature = "window")]
                Backend::Gpu(gpu) => gpu.renderer.gpu_frame_time().map(|t| crate::window::fps::GpuSample {
                    frame: t.frame,
                    ms: t.ms,
                    table: fps.wants_table().then(|| t.to_string()),
                }),
                Backend::Software(_) => None,
            };
            fps.tick(&self.window, gpu);
        }
        #[cfg(feature = "inspector")]
        if let Some(own) = &mut self.own {
            #[cfg(feature = "window")]
            let gpu = match &self.backend {
                Backend::Gpu(gpu) => Some(&**gpu),
                Backend::Software(_) => None,
            };
            own.present(
                #[cfg(feature = "window")]
                gpu,
            )?;
        }
        Ok(shown)
    }
}

/// Whether to turn down an adapter that is a CPU standing in for a GPU, for Ruin's CPU renderer (see
/// [`Renderer::Auto`]).
#[cfg(any(feature = "window", test))]
pub(crate) fn declines_cpu_adapter(renderer: Renderer) -> bool {
    renderer == Renderer::Auto
}

/// Defer initialization so explicit software never enters GPU code. None means the GPU feature is absent.
fn select<T>(
    renderer: Renderer,
    gpu: impl FnOnce() -> Option<Result<T, String>>,
    software: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let failure = if renderer == Renderer::Software {
        None
    } else {
        match gpu() {
            Some(Ok(backend)) => return Ok(backend),
            result if renderer == Renderer::Gpu => {
                return result.unwrap_or_else(|| Err("the GPU window backend is not compiled in".into()));
            }
            Some(Err(error)) => Some(error),
            None => None,
        }
    };
    match (software(), failure) {
        (Ok(backend), failure) => {
            if let Some(error) = failure {
                eprintln!("{error}; using native software rendering");
            }
            Ok(backend)
        }
        (Err(error), Some(gpu)) => Err(format!("{gpu}; {error}")),
        (Err(error), None) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_declines_a_cpu_adapter_only_for_the_software_backend() {
        assert!(declines_cpu_adapter(Renderer::Auto));
        assert!(!declines_cpu_adapter(Renderer::Gpu));
    }

    #[test]
    fn selection_defers_unused_backends_and_preserves_initialization_errors() {
        assert_eq!(
            select(Renderer::Software, || panic!("must not initialize GPU"), || Ok("cpu")),
            Ok("cpu")
        );
        assert_eq!(
            select(
                Renderer::Auto,
                || Some(Ok("gpu")),
                || panic!("must not initialize software")
            ),
            Ok("gpu")
        );
        assert_eq!(select(Renderer::Auto, || None, || Ok("cpu")), Ok("cpu"));
        for cause in ["adapter unavailable", "device unavailable", "surface unavailable"] {
            assert_eq!(
                select(Renderer::Auto, || Some(Err(cause.into())), || Ok("cpu")),
                Ok("cpu")
            );
            assert_eq!(
                select::<()>(
                    Renderer::Gpu,
                    || Some(Err(cause.into())),
                    || panic!("explicit GPU must fail")
                ),
                Err(cause.into())
            );
            assert_eq!(
                select::<()>(
                    Renderer::Auto,
                    || Some(Err(cause.into())),
                    || Err("native surface unavailable".into())
                ),
                Err(format!("{cause}; native surface unavailable"))
            );
        }
        assert!(
            select::<()>(Renderer::Gpu, || None, || panic!("explicit GPU must fail"))
                .unwrap_err()
                .contains("not compiled in")
        );
    }
}

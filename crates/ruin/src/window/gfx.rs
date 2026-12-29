//! Window ownership and backend selection shared by both threading models.

#[cfg(feature = "window")]
use crate::Change;
use crate::document::{DisplayList, GlyphSource, ListChange};
use crate::window::{Options, app::Textures, density, fps::Fps, input::Input, system};
use std::path::Path;
use std::sync::Arc;
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use winit::window::{Fullscreen, Icon, Window, WindowLevel};

pub(crate) type View = ((u32, u32), (f32, f32));

#[cfg(feature = "window")]
mod recovery;
#[cfg(feature = "window")]
use recovery::Recovery;

/// Which native renderer to use. The CPU renderer is always in; the GPU one with feature `gpu`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Renderer {
    /// Try the GPU when compiled in, falling back to Ruin's CPU renderer if initialization fails. An adapter that
    /// is a CPU standing in for a GPU (WARP, lavapipe, llvmpipe) is turned down for the CPU renderer too: it draws
    /// from its first frame, where the stand-in first spends seconds to minutes translating the paint shader.
    ///
    /// On a GPU, the CPU renderer still draws the first frames: a driver new to Ruin's shaders takes seconds to
    /// compile them, which it does in the background, and the GPU takes over at the next frame after.
    /// A page with an app's textures ([`AppFrame::set_texture`](crate::window::AppFrame::set_texture)) waits for the
    /// shaders instead, and a canvas shows what [`Canvases::paint`](crate::window::Canvases::paint) draws till then,
    /// or what's under it.
    /// Canvas nodes and external textures need [`Renderer::Gpu`] there.
    ///
    /// A GPU that's lost while the window is open (its driver crashed or was updated) is opened again, and the CPU
    /// renderer draws the page for as long as that takes, with [`Renderer::Gpu`] too: see
    /// [`Canvases::gpu_lost`](crate::window::Canvases::gpu_lost) and
    /// [`AppFrame::gpu`](crate::window::AppFrame::gpu) for what an app does then.
    #[default]
    Auto,
    /// Require a GPU adapter/device, a CPU standing in for one included; report initialization errors without
    /// falling back. On WARP, Windows' stand-in, most pages then end the program, as its shader compiler crashes.
    Gpu,
    /// Render and present CPU pixels without creating a GPU instance, surface, adapter or device.
    Software,
}

enum Backend {
    #[cfg(feature = "window")]
    Gpu(Box<crate::window::gpu::Gpu>),
    Software(Box<crate::window::software::Software>),
}

/// A surface for a window the system gave one back to, as Android does when its app is shown again, or that needs
/// another one since its GPU was lost.
pub(crate) enum NewSurface {
    #[cfg(feature = "window")]
    Gpu(wgpu::Instance, wgpu::Surface<'static>),
    /// For the CPU's pixels, in a window that a GPU drew in ([`crate::window::recover::Copied`]).
    #[cfg(feature = "window")]
    Copied(wgpu::Instance, wgpu::Surface<'static>),
    Software(Box<crate::window::software::Surface>),
}

/// What makes a window's surface again. It's kept on the window's thread, as some systems let only that thread
/// make one.
#[derive(Clone, Debug)]
pub(crate) enum Surfaces {
    #[cfg(feature = "window")]
    Gpu(wgpu::Instance),
    #[cfg(feature = "window")]
    Copied(wgpu::Instance),
    Software,
}

impl Surfaces {
    pub(crate) fn make(&self, window: &Arc<Window>) -> Result<NewSurface, String> {
        Ok(match self {
            #[cfg(feature = "window")]
            Surfaces::Gpu(instance) => {
                let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
                NewSurface::Gpu(instance.clone(), surface)
            }
            #[cfg(feature = "window")]
            Surfaces::Copied(instance) => {
                let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
                NewSurface::Copied(instance.clone(), surface)
            }
            Surfaces::Software => NewSurface::Software(Box::new(crate::window::software::surface(window)?)),
        })
    }
}

pub(crate) struct Gfx {
    pub(crate) window: Arc<Window>,
    backend: Backend,
    fps: Option<Fps>,
    /// How many frames in a row weren't shown: see [`OUTGROWN`].
    outgrown: u32,
    /// The inspector in a window of its own, drawn by this backend.
    #[cfg(feature = "inspector")]
    own: Option<crate::window::inspector::window::Presenter>,
    #[cfg(feature = "window")]
    recovery: Recovery,
}

/// What the window tells a Linux desktop that its app is.
#[cfg(target_os = "linux")]
pub(super) fn app_id(options: &Options) -> Option<String> {
    options.app_id.clone().or_else(|| {
        let program = std::env::current_exe().ok()?;
        Some(program.file_name()?.to_string_lossy().into_owned())
    })
}

/// How many frames in a row aren't shown because the window has another size by now ([`outgrew`]). The frame for the window's new size is on its
/// way, unless the window's sized faster than that.
const OUTGROWN: u32 = 2;

/// Whether a frame of `size` would be shown stretched, since `window` has another size by now: Wayland fits whatever's
/// drawn to the size the window was last given, as when a phone's keyboard comes up under it. Until a frame of the new
/// size it shows the last one as it was.
fn outgrew(window: &Window, size: (u32, u32)) -> bool {
    let now = window.inner_size();
    cfg!(target_os = "linux")
        && size != (now.width.max(1), now.height.max(1))
        && window
            .display_handle()
            .is_ok_and(|d| matches!(d.as_raw(), RawDisplayHandle::Wayland(_)))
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
            .with_window_icon(icon)
            .with_decorations(options.decorations)
            .with_resizable(options.resizable)
            .with_maximized(options.maximized)
            .with_transparent(options.transparent)
            .with_fullscreen(options.fullscreen.then_some(Fullscreen::Borderless(None)))
            // AccessKit's adapter is made before the window's first shown; it shows the window.
            .with_visible(!cfg!(feature = "access"));
        #[cfg(target_os = "linux")]
        if let Some(id) = app_id(options) {
            // The same name for X11, which calls it the window's class.
            attrs = winit::platform::wayland::WindowAttributesExtWayland::with_name(attrs, id.clone(), id);
        }
        // A phone's window is its screen; iOS would leave the rest of it black around one of another size.
        if !crate::window::PHONE {
            attrs = attrs.with_inner_size(LogicalSize::new(options.size.0, options.size.1));
        }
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
            outgrown: 0,
            #[cfg(feature = "window")]
            recovery: Recovery::new(&backend, options),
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

    /// Draws on `surface`, which the system gave back.
    #[cfg(not(feature = "window"))]
    pub(crate) fn give(
        &mut self,
        surface: Result<NewSurface, String>,
        _: Option<&DisplayList>,
        _: &mut dyn GlyphSource,
    ) -> Result<(), String> {
        self.resume(surface?)
    }

    #[cfg(not(feature = "window"))]
    pub(crate) fn waits(&self) -> bool {
        false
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
    fn resume(&mut self, surface: NewSurface) -> Result<(), String> {
        match (&mut self.backend, surface) {
            #[cfg(feature = "window")]
            (Backend::Gpu(gpu), NewSurface::Gpu(_, surface)) => gpu.resume(surface),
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
        self.surfaces().into()
    }

    fn backend(window: Arc<Window>, options: &Options) -> Result<Backend, String> {
        let renderer = match options.color_vision {
            Some(_) => Renderer::Software,
            None => options.renderer,
        };
        select(
            renderer,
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
        let size = system::size(&self.window);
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
            Backend::Gpu(gpu) => gpu.forget_glyphs(),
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
        #[cfg(feature = "window")]
        self.recover();
        self.prepare_list(change, glyphs)?;
        #[cfg(feature = "window")]
        match &mut self.backend {
            Backend::Gpu(g) => {
                for (key, texture) in textures.set.drain(..) {
                    if texture.as_ref().is_some_and(|t| !g.takes(t)) {
                        eprintln!("the app's texture {key} is of a GPU that was lost: see AppFrame::gpu");
                    } else if let Change::Failed(e) = g.renderer.set_texture(&g.queue, key, texture) {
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
                g.prepare(change, glyphs);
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

    /// Has the next frame shown by who `look` sends it to, the window's thread, which waits for it. A frame that asks the
    /// window's scale as it's drawn (an app's canvases, or shaders still compiling) would wait for that thread in turn, so
    /// it's shown at once.
    #[cfg(all(target_os = "ios", feature = "window"))]
    pub(crate) fn show_with(&mut self, look: std::sync::mpsc::Sender<crate::window::uikit::Ready>) {
        if let Backend::Gpu(gpu) = &mut self.backend
            && !gpu.asks_window()
        {
            gpu.look = Some(look);
        }
    }

    pub(crate) fn present(
        &mut self,
        list: &DisplayList,
        glyphs: &mut dyn GlyphSource,
        view: View,
    ) -> Result<bool, String> {
        profiling::scope!("ruin present");
        #[cfg(feature = "window")]
        self.recover();
        let skips = self.outgrown < OUTGROWN;
        let late = || skips && outgrew(&self.window, view.0);
        if late() {
            self.outgrown += 1;
            return Ok(true);
        }
        let shown = match &mut self.backend {
            #[cfg(feature = "window")]
            Backend::Gpu(gpu) => gpu.present(list, glyphs, view),
            Backend::Software(cpu) => {
                // The CPU may take long enough to draw it that the window has another size after it.
                if !cpu.present(list, glyphs, view, late)? {
                    self.outgrown += 1;
                    return Ok(true);
                }
                true
            }
        };
        self.outgrown = 0;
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
        // It may have been lost as it drew.
        #[cfg(feature = "window")]
        self.recover();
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

//! Window ownership and backend selection shared by both threading models.

use crate::{Options, density, fps::Fps, input::Input};
use sprig_document::{DisplayList, GlyphSource, ListChange};
use std::path::Path;
use std::sync::Arc;
use winit::{dpi::LogicalSize, event_loop::ActiveEventLoop, window::Window};

pub(crate) type View = ((u32, u32), (f32, f32));

/// Which native renderer to use. Only enabled backends can be selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Renderer {
    /// Try the GPU when compiled in, falling back to native CPU presentation if initialization fails. With the
    /// software backend compiled in, an adapter that is a CPU standing in for a GPU (WARP, lavapipe, llvmpipe) is
    /// turned down for Sprig's own CPU renderer, which draws from its first frame where the stand-in first spends
    /// seconds translating the paint shader. Canvas nodes and external textures need [`Renderer::Gpu`] there.
    #[default]
    Auto,
    /// Require a GPU adapter/device, a CPU standing in for one included; report initialization errors without
    /// falling back.
    Gpu,
    /// Render and present CPU pixels without creating a GPU instance, surface, adapter or device.
    Software,
}

enum Backend {
    #[cfg(feature = "gpu")]
    Gpu(Box<crate::gpu::Gpu>),
    #[cfg(feature = "software")]
    Software(Box<crate::software::Software>),
}

pub(crate) struct Gfx {
    pub(crate) window: Arc<Window>,
    backend: Backend,
    fps: Option<Fps>,
}

impl Gfx {
    pub(crate) fn open(event_loop: &ActiveEventLoop, page: &Path, options: &Options) -> Result<Self, String> {
        let name = page
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let title = format!("{name} - Sprig");
        let fps = options.show_fps.then(|| Fps::new(title.clone()));
        let attrs = Window::default_attributes()
            .with_title(title)
            .with_inner_size(LogicalSize::new(options.size.0, options.size.1));
        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        let backend = Self::backend(window.clone(), options)?;
        Ok(Self { window, backend, fps })
    }

    fn backend(window: Arc<Window>, options: &Options) -> Result<Backend, String> {
        select(
            options.renderer,
            || {
                #[cfg(feature = "gpu")]
                {
                    Some(crate::gpu::Gpu::open(window.clone(), options).map(|gpu| Backend::Gpu(Box::new(gpu))))
                }
                #[cfg(not(feature = "gpu"))]
                {
                    None
                }
            },
            || {
                #[cfg(feature = "software")]
                {
                    crate::software::Software::open(window.clone(), options).map(|cpu| Backend::Software(Box::new(cpu)))
                }
                #[cfg(not(feature = "software"))]
                {
                    let _ = &window;
                    Err("the software window backend is not compiled in".into())
                }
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

    pub(crate) fn forget_glyphs(&mut self) {
        match &mut self.backend {
            #[cfg(feature = "gpu")]
            Backend::Gpu(gpu) => gpu.renderer.forget_glyphs(),
            #[cfg(feature = "software")]
            Backend::Software(cpu) => cpu.forget(),
            // With neither backend enabled, open always returns an error. References to an empty enum
            // are nevertheless considered inhabited by exhaustiveness checking.
            #[cfg(not(any(feature = "gpu", feature = "software")))]
            _ => {}
        }
    }

    pub(crate) fn prepare(&mut self, change: ListChange<'_>, glyphs: &mut dyn GlyphSource) -> Result<(), String> {
        match &mut self.backend {
            #[cfg(feature = "gpu")]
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
            #[cfg(feature = "software")]
            Backend::Software(cpu) => {
                let _ = glyphs;
                cpu.prepare(change)
            }
            #[cfg(not(any(feature = "gpu", feature = "software")))]
            _ => {
                let _ = (change, glyphs);
                Err("no native renderer is compiled in".into())
            }
        }
    }

    #[cfg(feature = "inspector")]
    pub(crate) fn prepare_inspector(&mut self, frame: &crate::inspector::InspectorFrame) -> Result<(), String> {
        match &mut self.backend {
            #[cfg(feature = "gpu")]
            Backend::Gpu(gpu) => {
                gpu.prepare_inspector(frame);
                Ok(())
            }
            #[cfg(feature = "software")]
            Backend::Software(cpu) => cpu.prepare_inspector(frame),
            #[cfg(not(any(feature = "gpu", feature = "software")))]
            _ => {
                let _ = frame;
                Err("no native renderer is compiled in".into())
            }
        }
    }

    pub(crate) fn present(
        &mut self,
        list: &DisplayList,
        glyphs: &mut dyn GlyphSource,
        view: View,
    ) -> Result<bool, String> {
        let shown = match &mut self.backend {
            #[cfg(feature = "gpu")]
            Backend::Gpu(gpu) => {
                let _ = glyphs;
                gpu.present(view, list.time)
            }
            #[cfg(feature = "software")]
            Backend::Software(cpu) => {
                cpu.present(list, glyphs, view)?;
                true
            }
            #[cfg(not(any(feature = "gpu", feature = "software")))]
            _ => {
                let _ = (list, glyphs, view);
                false
            }
        };
        if shown && let Some(fps) = &mut self.fps {
            fps.tick(&self.window);
        }
        Ok(shown)
    }
}

/// Whether to turn down an adapter that is a CPU standing in for a GPU, for the software backend (see
/// [`Renderer::Auto`]). Without that backend compiled in, the stand-in is all there is.
#[cfg(any(feature = "gpu", test))]
pub(crate) fn declines_cpu_adapter(renderer: Renderer, software: bool) -> bool {
    renderer == Renderer::Auto && software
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
        assert!(declines_cpu_adapter(Renderer::Auto, true));
        assert!(!declines_cpu_adapter(Renderer::Auto, false));
        assert!(!declines_cpu_adapter(Renderer::Gpu, true));
        assert!(!declines_cpu_adapter(Renderer::Gpu, false));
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

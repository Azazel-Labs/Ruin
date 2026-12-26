//! The steps of getting over a lost GPU ([`recover`] has what they're made of).

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{Backend, Gfx, NewSurface, Surfaces};
use crate::document::{DisplayList, GlyphSource, ListChange};
use crate::window::Options;
use crate::window::gpu::Gpu;
use crate::window::recover::{self, COPIES, Copied, Finder};
use crate::window::software::{Software, Surface};
use winit::window::Window;

/// Getting over a lost GPU: [`Gfx::present`] finds the loss, and the CPU renderer stands in from then on. The caller
/// makes the surface [`Gfx::wanted`] asks for on the window's thread and gives it ([`Gfx::give`]): one for the GPU
/// opened again, which draws from then on, or, where that failed or the last GPU was lost soon after it was opened, one
/// for the CPU's pixels. Meanwhile a thread looks for a GPU ([`Finder`]), and what it
/// finds is given a surface as the first was.
pub(super) struct Recovery {
    /// What a GPU is opened with.
    options: Options,
    /// When the GPU that draws, or drew last, was opened, and whether it may be a CPU standing in for one.
    opened: Instant,
    takes_cpu: bool,
    /// How long the last look for a GPU waited. `None` until a GPU is lost, and again once one has lasted: such a loss
    /// has the GPU opened again at once.
    wait: Option<Duration>,
    finder: Option<Finder>,
    /// The surface it needs, to be asked for, and whether one was asked for and hasn't come.
    wants: Option<Surfaces>,
    asked: bool,
    /// What the window draws with changed since [`Gfx::changed`] last said, and whether the inspector's window has to
    /// be opened again for it.
    changed: bool,
    reopen: bool,
}

/// What the window draws with now, for its threads: what makes its surfaces, the app's GPU, and whether the
/// inspector's own window drew with a GPU that's gone.
pub(crate) struct Changed {
    pub(crate) surfaces: Surfaces,
    pub(crate) gpu: Option<crate::window::GpuContext>,
    pub(crate) reopen: bool,
}

impl Recovery {
    pub(super) fn new(backend: &Backend, options: &Options) -> Recovery {
        let cpu = match backend {
            Backend::Gpu(gpu) => gpu.adapter.get_info().device_type == wgpu::DeviceType::Cpu,
            Backend::Software(_) => false,
        };
        Recovery {
            options: recover::kept(options),
            opened: Instant::now(),
            takes_cpu: cpu,
            wait: None,
            finder: None,
            wants: None,
            asked: false,
            changed: false,
            reopen: false,
        }
    }

    /// Draws on the CPU, and looks for a GPU after a wait longer than the last, which it returns in seconds.
    fn look(&mut self, window: &Arc<Window>) -> u64 {
        let wait = recover::longer(self.wait.unwrap_or_default());
        self.wait = Some(wait);
        self.finder = Finder::start(window, wait, self.takes_cpu);
        self.want_pixels();
        wait.as_secs()
    }

    fn want_pixels(&mut self) {
        self.wants = Some(if COPIES {
            Surfaces::Copied(Copied::instance())
        } else {
            Surfaces::Software
        });
    }
}

impl Gfx {
    /// The surface it needs in place of the one a lost GPU had, once each time: the caller makes it on the window's
    /// thread, and gives it to [`Gfx::give`].
    pub(crate) fn wanted(&mut self) -> Option<Surfaces> {
        let wants = self.recovery.wants.take();
        self.recovery.asked |= wants.is_some();
        wants
    }

    /// Whether it draws nothing until it's given the surface it asked for.
    pub(crate) fn waits(&self) -> bool {
        self.recovery.asked && matches!(&self.backend, Backend::Software(cpu) if !cpu.has_surface())
    }

    /// What the window draws with, when that changed since the last call.
    pub(crate) fn changed(&mut self) -> Option<Changed> {
        std::mem::take(&mut self.recovery.changed).then(|| Changed {
            surfaces: self.surfaces(),
            gpu: self.gpu_context(),
            // It opens on what makes the surfaces from here on, so not while that's undecided.
            reopen: !self.recovery.asked && self.recovery.wants.is_none() && std::mem::take(&mut self.recovery.reopen),
        })
    }

    /// Lets go of a GPU that was lost, and asks for a surface to draw on again.
    fn lose(&mut self) {
        let Backend::Gpu(gpu) = &mut self.backend else { return };
        profiling::scope!("ruin loses the GPU");
        let why = match gpu.loss.why() {
            why if why.is_empty() => why,
            why => format!(" ({why})"),
        };
        let overlays = gpu.take_overlays();
        let canvases = self.recovery.options.canvases.clone();
        let cpu = Software::stand_in(self.window.clone(), canvases.clone(), overlays);
        gpu.suspend();
        #[cfg(feature = "inspector")]
        if matches!(self.own, Some(crate::window::inspector::window::Presenter::Gpu(_))) {
            self.own = None;
            self.recovery.reopen = true;
        }
        self.backend = Backend::Software(Box::new(cpu));
        let recovery = &mut self.recovery;
        recovery.changed = true;
        if canvases.is_some_and(|c| !c.0.gpu_lost()) {
            eprintln!("the GPU was lost{why}: the CPU draws the page from here on, as its canvases don't start over");
            recovery.want_pixels();
            return;
        }
        if recovery.opened.elapsed() >= recover::LASTED {
            recovery.wait = None;
        }
        if recovery.wait.is_none() {
            recovery.wait = Some(Duration::ZERO);
            eprintln!("the GPU was lost{why}: opening it again");
            recovery.wants = Some(Surfaces::Gpu(recover::instance()));
        } else {
            let wait = recovery.look(&self.window);
            eprintln!("the GPU was lost again{why}: the CPU draws the page for {wait} s or more");
        }
    }

    /// Draws on `surface` from here on, what [`Gfx::wanted`] asked for or the system gave back, beginning with `list`.
    /// The window goes on without one that failed.
    pub(crate) fn give(
        &mut self,
        surface: Result<NewSurface, String>,
        list: Option<&DisplayList>,
        glyphs: &mut dyn GlyphSource,
    ) -> Result<(), String> {
        self.recovery.asked = false;
        let Backend::Software(cpu) = &mut self.backend else {
            return surface.and_then(|surface| self.resume(surface));
        };
        let recovery = &mut self.recovery;
        // The surface it had goes first: a window has one at a time.
        cpu.suspend();
        let opened = match surface {
            Ok(NewSurface::Gpu(instance, surface)) => {
                profiling::scope!("ruin opens the GPU again");
                let window = self.window.clone();
                Gpu::open_on(instance, surface, window, &recovery.options, recovery.takes_cpu, true)
            }
            Ok(NewSurface::Copied(instance, surface)) => {
                match Copied::open(&instance, surface) {
                    Ok(copied) => cpu.resume(Surface::Copied(Box::new(copied))),
                    Err(e) => eprintln!("the CPU can't draw in the window: {e}"),
                }
                recovery.changed = true;
                return Ok(());
            }
            Ok(NewSurface::Software(surface)) => {
                cpu.resume(*surface);
                recovery.changed = true;
                return Ok(());
            }
            Err(e) => Err(e),
        };
        match opened {
            Ok(mut gpu) => {
                gpu.give_overlays(cpu.take_overlays());
                self.backend = Backend::Gpu(Box::new(gpu));
                recovery.opened = Instant::now();
                recovery.changed = true;
                eprintln!("the GPU draws the page again");
                match list {
                    Some(list) => self.prepare_list(ListChange::Full(list), glyphs),
                    None => Ok(()),
                }
            }
            Err(e) => {
                let wait = recovery.look(&self.window);
                eprintln!("the GPU isn't back ({e}): the CPU draws the page for {wait} s or more");
                Ok(())
            }
        }
    }

    /// Before a frame is taken in or drawn: a GPU that was lost, or one found again, changes what draws.
    pub(super) fn recover(&mut self) {
        match &mut self.backend {
            Backend::Gpu(gpu) => {
                if gpu.loss.is_lost() {
                    self.lose();
                }
            }
            Backend::Software(cpu) => {
                if let Some(instance) = self.recovery.finder.as_ref().and_then(|f| f.found()) {
                    self.recovery.finder = None;
                    self.recovery.wants = Some(Surfaces::Gpu(instance));
                    cpu.suspend();
                }
            }
        }
    }
}

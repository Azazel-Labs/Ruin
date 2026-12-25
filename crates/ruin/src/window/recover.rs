//! Getting over a lost GPU: its driver crashed, was updated or reset, or the GPU was unplugged. Everything made on it
//! is gone. The window opens the GPU again at once, and where that fails, or it was lost a moment ago too, the CPU
//! renderer draws the page until a GPU is found (`gfx/recovery.rs` has the steps).

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use crate::gpu::{block_on, wgpu};
use crate::window::Options;
use winit::window::Window;

/// How long a GPU has to last for its loss to count as the first again.
pub(crate) const LASTED: Duration = Duration::from_secs(60);
/// The first wait before a GPU that couldn't be opened, or was lost again soon, is tried again. Each wait after is
/// twice the last, up to [`LONGEST`].
const FIRST: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_secs(300);

/// The wait after `last`.
pub(crate) fn longer(last: Duration) -> Duration {
    (last * 2).clamp(FIRST, LONGEST)
}

/// Whether a device was lost, and why. The driver's news comes on any thread.
#[derive(Default)]
pub(crate) struct Loss {
    lost: AtomicBool,
    why: Mutex<String>,
}

impl Loss {
    /// Watches `device`, whose queue is `queue`: a loss asks `window` for a frame, which finds it. Errors that a lost
    /// device makes are left out; any other stops the program, as wgpu's own handler does.
    pub(crate) fn watch(device: &wgpu::Device, queue: &Arc<wgpu::Queue>, window: &Arc<Window>) -> Arc<Loss> {
        let loss = Arc::new(Loss::default());
        let (told, window) = (loss.clone(), Arc::downgrade(window));
        device.set_device_lost_callback(move |_, why| {
            told.set(&why);
            if let Some(window) = window.upgrade() {
                window.request_redraw();
            }
        });
        let (known, queue, asking) = (loss.clone(), Arc::downgrade(queue), AtomicBool::new(false));
        device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            // The first errors of a lost device can come before the news: work it's given brings that.
            if !known.is_lost() && !asking.swap(true, Relaxed) {
                if let Some(queue) = Weak::upgrade(&queue) {
                    queue.submit([]);
                }
                asking.store(false, Relaxed);
            }
            if !known.is_lost() {
                panic!("wgpu error: {error}");
            }
        }));
        loss
    }

    pub(crate) fn set(&self, why: &str) {
        if !self.lost.swap(true, Relaxed)
            && let Ok(mut kept) = self.why.lock()
        {
            why.clone_into(&mut kept);
        }
    }

    pub(crate) fn is_lost(&self) -> bool {
        self.lost.load(Relaxed)
    }

    pub(crate) fn why(&self) -> String {
        self.why.lock().map(|w| w.clone()).unwrap_or_default()
    }
}

/// An instance to open a window's GPU with. One made before a driver went away may not see the new one.
pub(crate) fn instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env())
}

/// Looks for a GPU on a thread of its own while the CPU draws, less and less often, until it finds one or it's
/// dropped.
pub(crate) struct Finder {
    found: Receiver<wgpu::Instance>,
    /// Ends the thread's waits when it's dropped.
    _keep: Sender<()>,
}

impl Finder {
    /// Looks after `wait`, and asks `window` for a frame once there's a GPU. One that's a CPU standing in for a GPU
    /// doesn't count unless `takes_cpu`.
    pub(crate) fn start(window: &Arc<Window>, mut wait: Duration, takes_cpu: bool) -> Option<Finder> {
        let (tell, found) = mpsc::channel();
        let (keep, ended) = mpsc::channel::<()>();
        let window = Arc::downgrade(window);
        let look = move || {
            while ended.recv_timeout(wait) == Err(RecvTimeoutError::Timeout) {
                if let Some(instance) = usable(takes_cpu) {
                    _ = tell.send(instance);
                    if let Some(window) = window.upgrade() {
                        window.request_redraw();
                    }
                    return;
                }
                wait = longer(wait);
            }
        };
        let thread = std::thread::Builder::new().name("ruin finds a GPU".into());
        thread.spawn(look).ok().map(|_| Finder { found, _keep: keep })
    }

    pub(crate) fn found(&self) -> Option<wgpu::Instance> {
        self.found.try_recv().ok()
    }
}

/// An instance that has a GPU which makes a device.
fn usable(takes_cpu: bool) -> Option<wgpu::Instance> {
    let instance = instance();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    if adapter.get_info().device_type == wgpu::DeviceType::Cpu && !takes_cpu {
        return None;
    }
    block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::downlevel_defaults(),
        ..Default::default()
    }))
    .ok()?;
    Some(instance)
}

/// What the CPU's pixels go to a window through once a GPU has drawn in it, on Windows: there, a window that a GPU's
/// swapchain has shown pictures in doesn't show what's drawn into it any other way. The device is WARP, the system's
/// own GPU in software, which no driver can take away. It only copies the pixels, so it compiles no shader.
pub(crate) struct Copied {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pixels: Vec<u32>,
}

/// Whether a window that a GPU has drawn in needs [`Copied`].
pub(crate) const COPIES: bool = cfg!(windows);

impl Copied {
    /// The instance to make the window's surface with.
    pub(crate) fn instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::DX12,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        })
    }

    pub(crate) fn open(instance: &wgpu::Instance, surface: wgpu::Surface<'static>) -> Result<Copied, String> {
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter: true,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| format!("no software adapter: {e}"))?;
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ruin copies"),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| format!("no software device: {e}"))?;
        let caps = surface.get_capabilities(&adapter);
        let (format, usage) = (wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureUsages::COPY_DST);
        if !caps.formats.contains(&format) || !caps.usages.contains(usage) {
            return Err("the window's surface takes no pixels".into());
        }
        let config = wgpu::SurfaceConfiguration {
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: 0,
            height: 0,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: Vec::new(),
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        Ok(Copied {
            surface,
            device,
            queue,
            config,
            pixels: Vec::new(),
        })
    }

    pub(crate) fn resize(&mut self, (width, height): (u32, u32)) -> Result<(), String> {
        (self.config.width, self.config.height) = (width, height);
        configure(&self.surface, &self.device, &self.config)
    }

    /// Shows what `fill` draws: a pixel each, 0RGB, rows top to bottom.
    pub(crate) fn draw(&mut self, window: &Window, fill: impl FnOnce(&mut [u32])) -> Result<(), String> {
        use wgpu::CurrentSurfaceTexture as Taken;
        let (width, height) = (self.config.width, self.config.height);
        self.pixels.resize(width as usize * height as usize, 0);
        fill(&mut self.pixels);
        for p in &mut self.pixels {
            *p |= 0xff00_0000;
        }
        let taken = match self.surface.get_current_texture() {
            Taken::Outdated | Taken::Lost => {
                configure(&self.surface, &self.device, &self.config)?;
                self.surface.get_current_texture()
            }
            taken => taken,
        };
        let texture = match taken {
            Taken::Success(t) | Taken::Suboptimal(t) => t,
            Taken::Validation => return Err("the software device was lost".into()),
            _ => return Ok(()),
        };
        self.queue.write_texture(
            texture.texture.as_image_copy(),
            bytemuck::cast_slice(&self.pixels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: None,
            },
            texture.texture.size(),
        );
        self.queue.submit([]);
        window.pre_present_notify();
        self.queue.present(texture);
        Ok(())
    }
}

/// Configures `surface`, or says why it can't be.
pub(crate) fn configure(
    surface: &wgpu::Surface<'static>,
    device: &wgpu::Device,
    config: &wgpu::SurfaceConfiguration,
) -> Result<(), String> {
    let errors = device.push_error_scope(wgpu::ErrorFilter::Validation);
    surface.configure(device, config);
    block_on(errors.pop()).map_or(Ok(()), |e| Err(format!("the window's surface: {e}")))
}

/// Whether `texture`, one that can be bound, is of `device` rather than of one before it.
pub(crate) fn is_of(texture: &wgpu::Texture, device: &wgpu::Device) -> bool {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ruin whose texture"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        }],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let errors = device.push_error_scope(wgpu::ErrorFilter::Validation);
    _ = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ruin whose texture"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(&view),
        }],
    });
    block_on(errors.pop()).is_none()
}

/// The part of `options` a window's GPU is opened with, to open it again.
pub(crate) fn kept(options: &Options) -> Options {
    Options {
        renderer: options.renderer,
        vsync: options.vsync,
        transparent: options.transparent,
        show_fps: options.show_fps,
        gpu_passes: options.gpu_passes,
        atlas_budget: options.atlas_budget,
        image_atlas_budget: options.image_atlas_budget,
        canvases: options.canvases.clone(),
        ..Options::default()
    }
}

#[cfg(all(test, any(windows, target_os = "linux")))]
mod window_test;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_double_from_a_second_to_five_minutes() {
        let mut wait = Duration::ZERO;
        let waits: Vec<_> = std::iter::from_fn(|| {
            wait = longer(wait);
            Some(wait.as_secs())
        })
        .take(11)
        .collect();
        assert_eq!(waits, [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300]);
    }

    /// What an app sets right after a loss may be of the GPU that's gone, which binding would stop the program for.
    #[test]
    fn a_texture_of_a_device_before_is_told_apart() {
        // Not the tests' shared device: this one is destroyed.
        let Ok(adapter) = block_on(instance().request_adapter(&wgpu::RequestAdapterOptions::default())) else {
            return;
        };
        let open = || block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).map(|d| d.0);
        let (Ok(before), Ok(now)) = (open(), open()) else {
            return;
        };
        let texture = |device: &wgpu::Device| {
            device.create_texture(&crate::gpu::texture_desc(
                "app",
                (4, 4),
                wgpu::TextureFormat::Rgba8Unorm,
                wgpu::TextureUsages::TEXTURE_BINDING,
            ))
        };
        assert!(is_of(&texture(&now), &now));
        assert!(!is_of(&texture(&before), &now));
        let old = texture(&before);
        before.destroy();
        assert!(!is_of(&old, &now));
    }
}

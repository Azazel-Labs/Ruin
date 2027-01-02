//! A headless device, and the blocking executor that gets it (native only).

use std::sync::OnceLock;

/// The process's headless device, opened the first time one is asked for.
static SHARED: OnceLock<Option<(wgpu::Device, wgpu::Queue, u32)>> = OnceLock::new();

/// A device for headless rendering (tests, `ruin render --gpu`): the default adapter, or the first whose name
/// holds `WGPU_ADAPTER_NAME` (any case) when it's set, as `"basic render"` picks Direct3D's software one;
/// `None` when there's no GPU (or software rasterizer) to use, or none of that name. It has timestamp queries where the
/// adapter does, for
/// [`Renderer::set_gpu_timing`](crate::gpu::Renderer::set_gpu_timing). With `RUIN_NO_STORAGE_BUFFERS` set, it's one whose
/// shaders read none, as in WebGL 2, to test what's drawn there.
///
/// The software one that's in Windows, WARP, is only taken by name, as its shader compiler crashes on most pages. So on a
/// Windows PC without a graphics driver this is `None`: draw with
/// [`ruin::paint::cpu::Renderer`](crate::paint::cpu::Renderer) there. Microsoft's newer WARP is taken: put `d3d10warp.dll`
/// of the NuGet package `Microsoft.Direct3D.WARP`, 1.0.23 or newer, in a folder `WARP` beside the program, or its full path
/// in the environment variable `RUIN_WARP`.
///
/// It's one device for the whole process, opened on the first call: renderers on it compile the paint shader
/// once between them, however many are made and dropped, which saves many seconds each on software Direct3D.
pub fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    SHARED.get_or_init(open).clone().map(|(d, q, _)| (d, q))
}

/// A renderer drawing into `format` targets on the headless device ([`headless_device`]), with the device and its
/// queue: a sibling of one renderer per format kept for the process, so tests and tools that make renderer after
/// renderer compile the paint shader once per format. `None` without a GPU.
pub fn headless_renderer(format: wgpu::TextureFormat) -> Option<(wgpu::Device, wgpu::Queue, crate::gpu::Renderer)> {
    headless_renderer_blended(format, crate::paint::Blend::Srgb)
}

/// [`headless_renderer`], blending as `blend` says ([`Renderer::with_blend`](crate::gpu::Renderer::with_blend)): one
/// renderer is kept per format and blend.
pub fn headless_renderer_blended(
    format: wgpu::TextureFormat,
    blend: crate::paint::Blend,
) -> Option<(wgpu::Device, wgpu::Queue, crate::gpu::Renderer)> {
    headless_kept(format, blend, false)
}

/// [`headless_renderer`], drawing colors brighter than white as they are, into
/// [`HdrOutput::PAGE_FORMAT`](crate::gpu::HdrOutput::PAGE_FORMAT) targets that blend as `blend` says
/// ([`Renderer::hdr`](crate::gpu::Renderer::hdr)): one renderer is kept per blend.
pub fn headless_renderer_hdr(blend: crate::paint::Blend) -> Option<(wgpu::Device, wgpu::Queue, crate::gpu::Renderer)> {
    headless_kept(crate::gpu::HdrOutput::PAGE_FORMAT, blend, true)
}

fn headless_kept(
    format: wgpu::TextureFormat,
    blend: crate::paint::Blend,
    hdr: bool,
) -> Option<(wgpu::Device, wgpu::Queue, crate::gpu::Renderer)> {
    use std::sync::{Mutex, PoisonError};
    static KEPT: Mutex<Vec<crate::gpu::Renderer>> = Mutex::new(Vec::new());
    let (device, queue, samples) = SHARED.get_or_init(open).clone()?;
    // Compiling holds the lock, so renderers asked for at once on other threads share this compile.
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let same = |r: &&crate::gpu::Renderer| r.format == format && r.blend() == blend && r.is_hdr() == hdr;
    let renderer = match kept.iter().find(same) {
        Some(template) => template.sibling(),
        None => {
            let template = match hdr {
                true => crate::gpu::Renderer::hdr(&device, format, blend),
                false => crate::gpu::Renderer::with_blend(&device, format, blend),
            };
            template.set_samples3d_supported(samples);
            let renderer = template.sibling();
            kept.push(template);
            renderer
        }
    };
    Some((device, queue, renderer))
}

/// The instance Ruin opens a GPU with when it makes the device itself.
pub(crate) fn instance() -> wgpu::Instance {
    #[cfg(windows)]
    super::stand_in::load_shipped_warp();
    let desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    // As it makes a device, wgpu 31.0.1 tries out indirect command buffers, and Apple's simulators stop the app for
    // that. With this flag it doesn't, but it doesn't take the simulator's GPU either, so the CPU draws there. This goes
    // once wgpu 31.0.2 is out, with gfx-rs/wgpu#11365.
    #[cfg(target_abi = "sim")]
    let desc = {
        let mut desc = desc;
        desc.flags |= wgpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE;
        desc
    };
    wgpu::Instance::new(desc)
}

/// Whether Ruin can draw with `adapter`, or what it lacks. A device can be made of one that lacks it, and only making the
/// pipelines would fail then, which stops the program.
pub(crate) fn draws_with(adapter: &wgpu::Adapter) -> Result<(), String> {
    match missing(adapter.get_downlevel_capabilities().flags) {
        None => Ok(()),
        Some(what) => Err(format!("the GPU's driver, {}, has no {what}", adapter.get_info().name)),
    }
}

/// What Ruin's shaders need that a driver with `flags` lacks. OpenGL ES lets a driver leave them out, and those of many
/// phones without Vulkan have none for vertices.
fn missing(flags: wgpu::DownlevelFlags) -> Option<&'static str> {
    use wgpu::DownlevelFlags as Has;
    [
        (Has::VERTEX_STORAGE, "storage buffers in vertex shaders"),
        (Has::FRAGMENT_STORAGE, "storage buffers in fragment shaders"),
    ]
    .into_iter()
    .find(|(needed, _)| !flags.contains(*needed))
    .map(|(_, what)| what)
}

fn open() -> Option<(wgpu::Device, wgpu::Queue, u32)> {
    let instance = instance();
    let adapter = match std::env::var("WGPU_ADAPTER_NAME") {
        Ok(name) => {
            let name = name.to_lowercase();
            let all = block_on(instance.enumerate_adapters(wgpu::Backends::all()));
            let found = all
                .into_iter()
                .find(|a| a.get_info().name.to_lowercase().contains(&name));
            if found.is_none() {
                eprintln!("ruin: no GPU adapter named like WGPU_ADAPTER_NAME={name:?}");
            }
            found?
        }
        Err(_) => {
            let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
            let info = adapter.get_info();
            if super::stand_in::crashes(&info) {
                eprintln!(
                    "ruin: the only GPU adapter, {} {}, is the CPU standing in for one, and its shader compiler crashes on \
                     most pages: not using it. Microsoft's newer WARP draws them ({})",
                    info.name,
                    info.driver,
                    super::stand_in::HOW
                );
                return None;
            }
            adapter
        }
    };
    draws_with(&adapter).ok()?;
    let mut limits = crate::gpu::wanted_limits(&adapter);
    if std::env::var_os("RUIN_NO_STORAGE_BUFFERS").is_some() {
        limits = wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
    }
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("ruin"),
        required_features: crate::gpu::wanted_features(&adapter),
        required_limits: limits,
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..Default::default()
    }))
    .ok()?;
    let samples = crate::gpu::samples3d_supported(&adapter, &device);
    Some((device, queue, samples))
}

/// A minimal blocking executor: wgpu's native futures resolve after a poll, or at once.
pub fn block_on<F: Future>(f: F) -> F::Output {
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};
    struct Thread(std::thread::Thread);
    impl Wake for Thread {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Thread(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut f = std::pin::pin!(f);
    loop {
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[cfg(test)]
mod tests;

//! A headless device, and the blocking executor that gets it (native only).

use std::sync::OnceLock;

/// The process's headless device, opened the first time one is asked for.
static SHARED: OnceLock<Option<(wgpu::Device, wgpu::Queue)>> = OnceLock::new();

/// A device for headless rendering (tests, `sprig render --gpu`): the default adapter, or `None` when there's
/// no GPU (or software rasterizer) to use. It has timestamp queries where the adapter does, for
/// [`Renderer::set_gpu_timing`](crate::Renderer::set_gpu_timing).
///
/// It's one device for the whole process, opened on the first call: renderers on it compile the paint shader
/// once between them, however many are made and dropped, which saves many seconds each on software Direct3D.
pub fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    SHARED.get_or_init(open).clone()
}

/// Whether `device` is the process's headless device.
pub(crate) fn is_shared(device: &wgpu::Device) -> bool {
    SHARED
        .get()
        .and_then(Option::as_ref)
        .is_some_and(|(shared, _)| shared == device)
}

fn open() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("sprig"),
        required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
        required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        trace: wgpu::Trace::Off,
    }))
    .ok()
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

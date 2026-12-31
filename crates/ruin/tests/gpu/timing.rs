//! Frames timed on the GPU draw what untimed ones do, and their time comes back, from all of a frame's passes
//! (layers, filters, a backdrop's); a device without timestamp queries draws as before with no time.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Document, Viewport};
use ruin::gpu::{GpuPass, Renderer, block_on, wgpu};
use ruin::{Change, SetError};

use crate::common::*;

/// A page of several passes: a filtered layer, and glass with a filtered backdrop over a pattern. It has no
/// background: over an opaque one, a frame like the last keeps its backdrop and has no pass for it to time.
const HTML: &str = r##"<style>
body {margin:0}
#under {position:absolute;width:160px;height:120px;
    background:repeating-linear-gradient(90deg,#e64 0px,#39e 9px,#e64 18px)}
#glass {position:absolute;left:12px;top:15px;width:85px;height:65px;border-radius:12px;background:#fff2;
    backdrop-filter:blur(3px) brightness(0.7)}
#blurred {position:absolute;left:80px;top:60px;width:60px;height:40px;background:#3a3;filter:blur(2px)}
</style><body><div id="under"></div><div id="glass"></div><div id="blurred"></div></body>"##;

const VIEW: Viewport = Viewport {
    width: 160.0,
    height: 120.0,
    auto_height: false,
};

/// What `get` gives once it gives something, which takes it a moment at most.
pub(crate) fn until<T>(mut get: impl FnMut() -> Option<T>) -> T {
    let start = std::time::Instant::now();
    loop {
        if let Some(got) = get() {
            return got;
        }
        assert!(start.elapsed().as_secs() < 30, "still not there after 30 seconds");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[test]
fn timed_frames_draw_the_same_and_say_what_they_took() {
    let Some(mut gpu) = gpu() else { return };
    let has = gpu.device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
    let timed = gpu.renderer.set_gpu_timing(&gpu.queue, true);
    assert_eq!(
        timed,
        if has {
            Change::Changed
        } else {
            Change::Failed(SetError::NotTaken)
        }
    );
    let mut doc = Document::from_html("timed.html", HTML);
    compare("timed-frame", &mut doc, &mut gpu, VIEW, 1.0);
    // Frames recorded into encoders that are never submitted leave nothing waiting.
    for _ in 0..8 {
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 160,
                height: 120,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        gpu.renderer.render(&mut encoder, &view);
        drop(encoder);
    }
    for _ in 0..3 {
        gpu.renderer.capture(&gpu.device, &gpu.queue, (160, 120));
    }
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    // A test on another thread may be handing over this one's times just now, so a frame can finish between the two.
    let (time, frame) = until(|| {
        let (time, frame) = (gpu.renderer.gpu_time(), gpu.renderer.gpu_frame_time());
        (!has || frame.as_ref().is_some_and(|f| Some(f.ms) == time)).then_some((time, frame))
    });
    if has {
        let ms = time.expect("a submitted, finished frame has its time");
        assert!(ms.is_finite() && (0.0..10_000.0).contains(&ms), "{ms} ms");
        // Each pass has its own time: the frame's target, the filtered layer's, the backdrop's.
        let frame = frame.expect("and its passes' times");
        assert_eq!(frame.ms, ms);
        assert!(frame.passes.len() >= 3, "{:?}", frame.passes);
        assert!(
            frame.passes.iter().any(|p| p.0 == GpuPass::Target(0)),
            "{:?}",
            frame.passes
        );
        assert!(
            frame.passes.iter().any(|p| matches!(p.0, GpuPass::Backdrop(_))),
            "{:?}",
            frame.passes
        );
        let sum: f64 = frame.passes.iter().map(|p| p.1).sum();
        assert!(
            frame.passes.iter().all(|p| p.1 >= 0.0) && sum <= ms * 1.01 + 1e-6,
            "{ms} ms: {:?}",
            frame.passes
        );
        // Each span has a name, and the frame prints as a table of them.
        assert_eq!(frame.names.len(), frame.passes.len(), "{:?}", frame.names);
        assert!(frame.names.iter().any(|n| n.starts_with("frame")), "{:?}", frame.names);
        let table = frame.to_string();
        assert!(table.starts_with("GPU frame") && table.contains("frame ("), "{table}");
        // Another frame comes after it.
        gpu.renderer.capture(&gpu.device, &gpu.queue, (160, 120));
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        until(|| gpu.renderer.gpu_frame_time().filter(|next| next.frame > frame.frame));
    } else {
        assert_eq!(time, None);
        assert_eq!(frame, None);
    }
    // Off again, there's no time.
    let off = gpu.renderer.set_gpu_timing(&gpu.queue, false);
    assert_eq!(off.changed(), has, "{off:?}");
    assert_eq!(gpu.renderer.set_gpu_timing(&gpu.queue, false), Change::Unchanged);
    gpu.renderer.capture(&gpu.device, &gpu.queue, (160, 120));
    assert_eq!(gpu.renderer.gpu_time(), None);
}

#[test]
fn a_device_without_timestamps_times_nothing() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let Ok(adapter) = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) else {
        eprintln!("no GPU adapter: skipping");
        return;
    };
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
        ..Default::default()
    }))
    .expect("a device");
    let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    assert_eq!(
        renderer.set_gpu_timing(&queue, true),
        Change::Failed(SetError::NotTaken)
    );
    assert_eq!(renderer.gpu_time(), None);
}

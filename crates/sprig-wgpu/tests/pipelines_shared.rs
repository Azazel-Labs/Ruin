//! Renderers from `headless_renderer` share one compile of the paint shader per format, however many are made and
//! dropped: tests that make a renderer per case must not compile it per case, which takes seconds on software
//! adapters. And a renderer on a device of another instance compiles its own (wgpu tells devices apart only within
//! an instance), so it never draws with another device's pipelines.

use sprig_wgpu::{Renderer, block_on, headless_device, headless_renderer, wgpu};

#[test]
fn headless_renderers_compile_once_per_format() {
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let Some((device, _queue, first)) = headless_renderer(format) else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let (again, _) = headless_device().unwrap();
    assert!(device == again, "the headless device is one device for the process");
    let (_, _, second) = headless_renderer(format).unwrap();
    assert!(first.shares_pipelines(&second));
    drop(first);
    drop(second);
    // Dropped and asked for again: still the same compile.
    let (_, _, third) = headless_renderer(format).unwrap();
    let (_, _, fourth) = headless_renderer(format).unwrap();
    assert!(third.shares_pipelines(&fourth));
    assert!(third.shares_pipelines(&third.sibling()));
    // Another format is another compile.
    let (_, _, other) = headless_renderer(wgpu::TextureFormat::Bgra8Unorm).unwrap();
    assert!(!other.shares_pipelines(&third));
}

#[test]
fn a_device_of_another_instance_draws_with_its_own_pipelines() {
    let Some((_, _, headless)) = headless_renderer(wgpu::TextureFormat::Rgba8Unorm) else {
        return;
    };
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    assert!(!renderer.shares_pipelines(&headless));
    // It draws on its own device without touching the headless one's pipelines.
    renderer.capture(&device, &queue, (8, 8));
}

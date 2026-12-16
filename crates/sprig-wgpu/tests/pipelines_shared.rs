//! Renderers on the headless device share one compile of the paint shader, however many are made and dropped:
//! tests that make a renderer per case must not compile it per case, which takes seconds on software adapters.

use sprig_wgpu::{Renderer, headless_device, wgpu};

#[test]
fn renderers_on_the_headless_device_compile_once() {
    let Some((device, _queue)) = headless_device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let (again, _) = headless_device().unwrap();
    assert!(device == again, "the headless device is one device for the process");
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let first = Renderer::new(&device, format);
    let second = Renderer::new(&again, format);
    assert!(first.shares_pipelines(&second));
    drop(first);
    drop(second);
    // Dropped and made again: still the same pipelines.
    let third = Renderer::new(&device, format);
    let fourth = Renderer::new(&device, format);
    assert!(third.shares_pipelines(&fourth));
    assert!(third.shares_pipelines(&third.sibling()));
    // Another format is another compile.
    let other = Renderer::new(&device, wgpu::TextureFormat::Bgra8Unorm);
    assert!(!other.shares_pipelines(&third));
}

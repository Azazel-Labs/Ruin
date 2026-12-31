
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

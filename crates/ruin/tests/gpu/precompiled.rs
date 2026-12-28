//! On Direct3D 12, with the feature `precompiled`, every pipeline of a renderer is made of shaders compiled as the
//! program was built, and draws what the CPU does. The rest of these tests draw with them too when `WGPU_BACKEND=dx12`
//! picks that API.

use ruin::document::{Document, Viewport};
use ruin::gpu::{Renderer, block_on, wanted_features, wgpu};

use crate::common::*;

/// Something for each shader: fills, text, borders, gradients, a layer, a path, a big blur, and a box and a blur in a
/// curved clip path.
const HTML: &str = r##"<html><head><style>
body { margin: 0; background: #f4f0e8; font-size: 15px }
div { position: absolute; width: 90px; height: 60px }
#a { left: 10px; top: 10px; background: #3a6ea5; border: 3px dashed #222; border-radius: 12px }
#b { left: 120px; top: 10px; background: repeating-linear-gradient(30deg, #264653 4px, #e9c46a 9px, #264653 14px) }
#c { left: 230px; top: 10px; opacity: 0.5; isolation: isolate; background: #a53a6e }
#d { left: 10px; top: 100px; background: #393; filter: blur(12px) }
#e { left: 120px; top: 100px; transform: rotate(5deg) scale(1.1); clip-path: path('M 0 0 L 80 0 Q 60 30 40 60 Z') }
#e > * { left: 0; width: 60px; background: #e64 }
#e > :last-child { left: 40px; filter: blur(12px) }
svg { position: absolute; left: 230px; top: 100px }
</style></head><body><div id="a">Some text</div><div id="b"></div><div id="c"><div id="a">In a layer</div></div><div id="d"></div>
<div id="e"><div></div><div></div></div>
<svg width="80" height="60"><path d="M 5 5 C 60 0 80 30 40 55 Z" fill="#63c"/></svg></body></html>"##;

/// A Direct3D 12 device, and whether it's of a real GPU. GitHub's runners have only WARP, the CPU standing in for one,
/// which takes minutes to draw anything with the page's shader: there the pipelines are made, which has Direct3D check
/// each shader against them, and nothing is drawn.
fn direct3d() -> Option<(wgpu::Device, wgpu::Queue, bool)> {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    desc.backends = wgpu::Backends::DX12;
    let instance = wgpu::Instance::new(desc);
    let options = wgpu::RequestAdapterOptions {
        force_fallback_adapter: std::env::var_os("RUIN_TEST_WARP").is_some(),
        ..Default::default()
    };
    let Ok(adapter) = block_on(instance.request_adapter(&options)) else {
        eprintln!("no Direct3D 12 adapter: skipped");
        return None;
    };
    let real = adapter.get_info().device_type != wgpu::DeviceType::Cpu;
    if !wanted_features(&adapter).contains(wgpu::Features::PASSTHROUGH_SHADERS) {
        assert!(
            std::env::var_os("RUIN_NEEDS_DXC").is_none(),
            "no shaders were compiled ahead"
        );
        eprintln!("no DXC when this was built: skipped");
        return None;
    }
    let desc = wgpu::DeviceDescriptor {
        required_features: wanted_features(&adapter),
        ..Default::default()
    };
    let (device, queue) = block_on(adapter.request_device(&desc)).ok()?;
    Some((device, queue, real))
}

const VIEW: Viewport = Viewport {
    width: 340.0,
    height: 190.0,
    auto_height: false,
};

#[test]
fn shaders_compiled_ahead_draw_what_the_cpu_does() {
    let Some((device, queue, real)) = direct3d() else {
        return;
    };
    let mut doc = Document::from_html("ahead.html", HTML);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    assert!(renderer.compiled_ahead(), "wgpu had to compile a shader");
    // While the biggest shader is made, its stand-ins draw.
    let done = std::sync::Arc::new(std::sync::Barrier::new(2));
    let told = done.clone();
    let mut parts = Renderer::new_in_background(&device, wgpu::TextureFormat::Rgba8Unorm, move || _ = told.wait());
    done.wait();
    done.wait();
    assert!(parts.compiled_ahead(), "wgpu had to compile a stand-in");
    if !real {
        return;
    }
    let mut gpu = Gpu {
        device,
        queue,
        renderer,
    };
    for scale in [1.0, 2.0] {
        compare("ahead", &mut doc, &mut gpu, VIEW, scale);
    }
    parts.draw_in_parts();
    gpu.renderer = parts;
    compare("ahead-parts", &mut doc, &mut gpu, VIEW, 1.0);
}

/// Shaders for linear light are compiled ahead only with the feature for them. Without it wgpu compiles them, which
/// takes too long to do here where that's FXC.
#[cfg(feature = "precompiled-linear")]
#[test]
fn shaders_compiled_ahead_blend_in_linear_light() {
    let Some((device, queue, real)) = direct3d() else {
        return;
    };
    let mut doc = Document::from_html("ahead.html", HTML);
    let renderer = Renderer::with_blend(&device, wgpu::TextureFormat::Rgba8UnormSrgb, ruin::gpu::Blend::Linear);
    assert!(renderer.compiled_ahead(), "wgpu had to compile a shader");
    if real {
        let mut gpu = Gpu {
            device,
            queue,
            renderer,
        };
        compare_linear("ahead", &mut doc, &mut gpu, VIEW, 1.0);
    }
}

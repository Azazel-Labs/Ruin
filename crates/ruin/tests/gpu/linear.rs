//! A renderer that blends in linear light ([`Renderer::with_blend`]) draws what the CPU reference draws blending so,
//! into an sRGB target: every kind of item, filters, blurs behind glass, blend modes, masks, vectors and effects.
//! What its colors must be is the smoke test's `linear_light`.

use ruin::document::{Document, Image, User, Viewport};
use ruin::gpu::{Blend, Renderer, headless_renderer_blended, wgpu};
use ruin::test::PAGES;

use crate::common::*;

fn viewport(width: f32, height: f32) -> Viewport {
    Viewport {
        width,
        height,
        auto_height: true,
    }
}

#[test]
fn every_item_kind_matches_the_cpu_reference_in_linear_light() {
    let Some(mut gpu) = gpu_linear() else { return };
    for (name, html, view) in [
        ("vectors", crate::parity::VECTORS, viewport(600.0, 400.0)),
        ("transforms", crate::parity::TRANSFORMS, viewport(400.0, 300.0)),
        ("mixed", MIXED, viewport(400.0, 300.0)),
    ] {
        let mut doc = Document::from_html(&format!("{name}.html"), html);
        gpu.renderer.forget_glyphs();
        for scale in [1.0, 2.0] {
            compare_linear(name, &mut doc, &mut gpu, view, scale);
        }
    }
    for page in PAGES.iter().filter(|p| p.steps.is_empty()) {
        let mut doc = page.open();
        gpu.renderer.forget_glyphs();
        for scale in [1.0, 2.0] {
            compare_linear(page.name, &mut doc, &mut gpu, page.viewport(), scale);
        }
    }
}

/// Blend modes in and out of groups, masks by alpha and by luminance, tinted images' shadows, and a filter over what's
/// see-through.
const MIXED: &str = r##"<html><head><style>
body { margin: 0; padding: 10px; background: linear-gradient(120deg, #ffd166, #118ab2); font-size: 14px }
.row { display: flex; gap: 12px; margin-bottom: 12px }
.row > div { position: relative; width: 60px; height: 50px; background: #e63946; border-radius: 8px }
.group { opacity: 0.6; isolation: isolate }
.multiply { mix-blend-mode: multiply } .screen { mix-blend-mode: screen } .overlay { mix-blend-mode: overlay }
.dodge { mix-blend-mode: color-dodge } .hue { mix-blend-mode: hue } .soft { mix-blend-mode: soft-light }
.alpha { mask: linear-gradient(90deg, #000, transparent) }
.light { mask: linear-gradient(90deg, #fff, #000) luminance }
.tint { filter: opacity(0.6) hue-rotate(120deg) drop-shadow(3px 3px 2px #06d6a0) }
i { position: absolute; left: 20px; top: 15px; width: 30px; height: 30px; background: #2a9d8fc0 }
</style></head><body>
<div class="row"><div class="multiply"></div><div class="screen"></div><div class="overlay"></div>
  <div class="dodge"></div><div class="hue"></div><div class="soft"></div></div>
<div class="row"><div class="group"><i class="multiply"></i></div><div class="group"><i class="screen"></i>Text</div>
  <div class="alpha">Alpha</div><div class="light">Light</div><div class="tint"><i></i></div></div>
</body></html>"##;

/// Drawn into 16-bit float: an effect is many faint layers, and into an 8-bit target the GPU rounds each to a step of
/// sRGB. lavapipe rounds them wrong too, by up to 0.9 of a step and mostly up on dark colors: 7 steps in all here.
#[test]
fn effects_match_the_cpu_reference_in_linear_light() {
    let format = wgpu::TextureFormat::Rgba16Float;
    let Some((device, queue, mut renderer)) = headless_renderer_blended(format, Blend::Linear) else {
        eprintln!("no GPU adapter: skipping the GPU comparison");
        return;
    };
    let html = r##"<html><head><style>
        body { margin: 0; background: #101018 }
        .zap { width: 60px; height: 30px; margin: 18px; background: #224; effect: lightning;
               --lightning-color: #8cf; --lightning-reach: 8px }
        </style></head><body><div class="zap"></div><div class="zap" style="opacity: 0.5"></div></body></html>"##;
    let mut doc = Document::from_html("zap.html", html);
    doc.register_effect("lightning", ruin::fx::lightning::Lightning::default());
    doc.set_time(0.0);
    for time in [0.1, 0.45, 0.8, 1.3] {
        doc.set_time(time);
        let list = doc.frame(viewport(110.0, 120.0)).display_list.scaled(2.0);
        let cpu = ruin::paint::cpu::render_blended(&list, doc.engine_mut(), Blend::Linear, &mut |_| None);
        renderer.prepare(&device, &queue, &list, doc.engine_mut());
        let gpu = capture_light(&device, &queue, &mut renderer, (cpu.width, cpu.height));
        check_linear(&format!("effects-{time}"), &cpu, &gpu, 2.0);
    }
}

/// What `renderer`, which draws into 16-bit float, last prepared: an opaque page, its light as sRGB.
fn capture_light(device: &wgpu::Device, queue: &wgpu::Queue, renderer: &mut Renderer, (w, h): (u32, u32)) -> Image {
    let size = wgpu::Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("light"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        #[cfg(feature = "wgpu")]
        texture_binding_view_dimension: None,
    });
    let row = (w * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("light readback"),
        size: u64::from(row * h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    renderer.render(
        &mut encoder,
        &texture.create_view(&wgpu::TextureViewDescriptor::default()),
    );
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        size,
    );
    queue.submit([encoder.finish()]);
    staging.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the readback finishes");
    let data = staging.slice(..).get_mapped_range().expect("the readback is mapped");
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for r in data.chunks(row as usize) {
        for p in r[..(w * 8) as usize].chunks(8) {
            let at = |k: usize| from_half(u16::from_le_bytes([p[k * 2], p[k * 2 + 1]]));
            let c = Blend::Linear.encoded([at(0), at(1), at(2), at(3)]);
            pixels.extend(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    Image {
        width: w,
        height: h,
        pixels,
    }
}

/// A 16-bit float that's no infinity or NaN.
fn from_half(bits: u16) -> f32 {
    let (exponent, fraction) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023) / 1024.0);
    let v = match exponent {
        0 => fraction * 2f32.powi(-14),
        e => (1.0 + fraction) * 2f32.powi(e - 15),
    };
    if bits >> 15 == 1 { -v } else { v }
}

/// The root cleared to a page's background, and a frame kept and drawn again in part, are in the target's light.
#[test]
fn a_cleared_and_a_kept_frame_are_the_pages_colors() {
    let Some(mut gpu) = gpu_linear() else { return };
    let html = r##"<html><head><style>
        html { background: #336699 }
        i { position: absolute; left: 10px; top: 10px; width: 20px; height: 20px; background: #80408080 }
        i:hover { background: #40804080 }
    </style></head><body><i id="i"></i></body></html>"##;
    let mut doc = Document::from_html("kept.html", html);
    let view = Viewport {
        width: 64.0,
        height: 48.0,
        auto_height: false,
    };
    let i = doc.element_by_id("i").unwrap();
    gpu.renderer.set_backdrop(Some(wgpu::Color::WHITE));
    gpu.renderer.set_retained(true);
    for hovered in [None, Some(i), None] {
        doc.set_hovered(User::FIRST, hovered);
        doc.update(view);
        let list = doc.current().unwrap().display_list.clone();
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (64, 48));
        assert_eq!(image.pixel(50, 40), [0x33, 0x66, 0x99, 255], "the page's background");
        let cpu = ruin::paint::cpu::render_blended(&list, doc.engine_mut(), Blend::Linear, &mut |_| None);
        check_linear("kept", &cpu, &image, 1.0);
    }
}

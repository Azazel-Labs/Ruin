//! A renderer that goes from page to page, as a playground does, lets go of what each page needed: after the HUD,
//! the radar, the map and a 3D view drawing lit solids every frame, the HUD again takes the GPU memory it took the
//! first time and asks the same work of it. In a browser a texture or buffer that's only dropped stays until the
//! garbage collector runs, so a 3D view that made new ones each frame used to leave gigabytes behind.
//!
//! Without a GPU the test says so and passes.

use std::path::Path;

use ruin::document::view3d::Camera;
use ruin::document::{Document, Viewport};
use ruin::gpu::{GpuMemory, wgpu};
use ruin::render::FrameStats;

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 640.0,
    height: 480.0,
    auto_height: false,
};
const SIZE: (u32, u32) = (640, 480);

/// Renders enough frames, at 60 a second, for a layer texture no pass uses any more to go back (see the
/// renderer's pool) and what it let go of to be destroyed.
const SETTLE: u32 = 130;

const VIEW3D: &str = r#"<html><head><style>
body { margin: 0; background: #0e1116 }
#v { position: absolute; left: 20px; top: 20px; width: 600px; height: 440px; background: #161b22 }
</style></head><body><div id="v"></div></body></html>"#;

/// Draws `count` frames of `doc` into `target`, at 60 a second, with `each` changing it before each.
fn frames(
    gpu: &mut Gpu,
    doc: &mut Document,
    target: &wgpu::TextureView,
    count: u32,
    mut each: impl FnMut(&mut Document, u32),
) {
    gpu.renderer.forget_glyphs();
    for i in 0..count {
        each(doc, i);
        let frame = doc.frame(VIEW);
        gpu.renderer
            .prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
        gpu.renderer.set_time(f64::from(i) / 60.0);
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        gpu.renderer.render(&mut encoder, target);
        gpu.queue.submit([encoder.finish()]);
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    }
}

fn page(name: &str) -> Document {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(name);
    Document::open(&path).unwrap()
}

/// The HUD, settled: what it holds and what its last frame asks of the GPU.
fn hud(gpu: &mut Gpu, target: &wgpu::TextureView) -> (GpuMemory, FrameStats) {
    let mut doc = page("hud.html");
    frames(gpu, &mut doc, target, SETTLE, |_, _| {});
    (gpu.renderer.gpu_memory(), gpu.renderer.core().frame_stats())
}

#[test]
fn leaving_a_page_lets_go_of_what_it_needed() {
    let Some(mut gpu) = gpu() else { return };
    gpu.renderer = gpu.renderer.sibling();
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("released target"),
        size: wgpu::Extent3d {
            width: SIZE.0,
            height: SIZE.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let (memory, stats) = hud(&mut gpu, &target);

    for name in ["radar.html", "map.html"] {
        let mut doc = page(name);
        frames(&mut gpu, &mut doc, &target, 20, |_, _| {});
    }
    let mut doc = Document::from_html("view3d.html", VIEW3D);
    let v = doc.element_by_id("v").unwrap();
    frames(&mut gpu, &mut doc, &target, 30, |doc, i| {
        let yaw = i as f32 * 6.0;
        doc.set_camera3d(v, Camera::orbit([0.0; 3], yaw, 35.0, 22.0).fov_deg(40.0));
        doc.draw3d(v, crate::views3d::radar);
    });
    let busy = gpu.renderer.gpu_memory();
    assert!(
        busy.total() > memory.total(),
        "the 3D view took no more memory than the HUD ({busy:?} against {memory:?}): the test no longer tests anything"
    );

    let (after, after_stats) = hud(&mut gpu, &target);
    assert_eq!(
        (after.textures, after.buffers),
        (memory.textures, memory.buffers),
        "the HUD holds more after other pages than the first time: {after:?} against {memory:?}"
    );
    assert_eq!(after.releasing, 0, "{after:?}");
    assert_eq!(after_stats, stats, "the HUD asks more of the GPU after other pages");
}

/// A 3D view that changes every frame draws into textures it drew into before, which must show this frame's
/// view, not one of theirs: what it draws after many frames is what a fresh renderer draws of the same view.
#[test]
fn a_3d_view_drawn_again_into_old_textures_shows_the_new_frame() {
    let Some(gpu) = gpu() else { return };
    let mut doc = Document::from_html("view3d.html", VIEW3D);
    let v = doc.element_by_id("v").unwrap();
    let mut kept = gpu.renderer.sibling();
    let mut last = None;
    for i in 0..8 {
        doc.set_camera3d(v, Camera::orbit([0.0; 3], i as f32 * 20.0, 35.0, 22.0).fov_deg(40.0));
        doc.draw3d(v, crate::views3d::radar);
        let frame = doc.frame(VIEW);
        kept.prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
        last = Some(kept.capture(&gpu.device, &gpu.queue, SIZE));
    }
    let frame = doc.frame(VIEW);
    let mut fresh = gpu.renderer.sibling();
    fresh.prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
    let fresh = fresh.capture(&gpu.device, &gpu.queue, SIZE);
    let last = last.unwrap();
    if last.pixels != fresh.pixels {
        save(&out_dir().join("released-3d-kept.png"), &last);
        save(&out_dir().join("released-3d-fresh.png"), &fresh);
        panic!(
            "the 3D view drawn into old textures differs from a fresh renderer's (images in {})",
            out_dir().display()
        );
    }
}

/// A page brought up to date without being drawn, behind a loading screen say, keeps no more for that however long it
/// goes on, and shows its newest frame once it's drawn.
#[test]
fn a_3d_view_updated_without_being_drawn_keeps_no_more_memory() {
    let Some(gpu) = gpu() else { return };
    let mut doc = Document::from_html("view3d.html", VIEW3D);
    let v = doc.element_by_id("v").unwrap();
    let mut hidden = gpu.renderer.sibling();
    let mut update = |renderer: &mut ruin::gpu::Renderer, i: u32| {
        doc.set_camera3d(v, Camera::orbit([0.0; 3], i as f32 * 20.0, 35.0, 22.0).fov_deg(40.0));
        doc.draw3d(v, crate::views3d::radar);
        let frame = doc.frame(VIEW);
        renderer.prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut());
    };
    for i in 0..20 {
        update(&mut hidden, i);
    }
    let early = hidden.gpu_memory();
    for i in 20..80 {
        update(&mut hidden, i);
    }
    assert_eq!(
        hidden.gpu_memory(),
        early,
        "60 more updates kept more, and nothing was drawn"
    );
    let shown = hidden.capture(&gpu.device, &gpu.queue, SIZE);
    let mut fresh = gpu.renderer.sibling();
    update(&mut fresh, 79);
    let fresh = fresh.capture(&gpu.device, &gpu.queue, SIZE);
    if shown.pixels != fresh.pixels {
        save(&out_dir().join("released-hidden.png"), &shown);
        save(&out_dir().join("released-hidden-fresh.png"), &fresh);
        panic!(
            "the page drawn at last isn't its newest frame (images in {})",
            out_dir().display()
        );
    }
}

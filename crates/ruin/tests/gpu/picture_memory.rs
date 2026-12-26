//! What the GPU memory of a page's pictures comes to: a page of a few photos, and one of many icons.
//!
//! Without a GPU the tests say so and pass.

use std::sync::Arc;

use ruin::document::{Document, Viewport};
use ruin::gpu::{Renderer, wgpu};
use ruin::image::Image;
use ruin::render::PassItem;

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 1280.0,
    height: 900.0,
    auto_height: false,
};

/// A picture of its own, `w` by `h`, that no other `seed` gives.
fn picture(w: u32, h: u32, seed: u32) -> Arc<Image> {
    let mut pixels = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        for x in 0..w {
            pixels.extend_from_slice(&[(x + seed * 40) as u8, (y * 2) as u8, (seed * 23) as u8, 255]);
        }
    }
    Arc::new(Image::from_premultiplied_rgba8(w, h, pixels).unwrap())
}

/// Four photos from a camera, each 500 pixels wide on the page.
fn photos() -> Document {
    let tags: String = (0..4).map(|i| format!("<img src='photo{i}'>")).collect();
    let html = format!("<style>body {{ margin: 0 }} img {{ width: 500px; height: 375px }}</style><body>{tags}</body>");
    let mut doc = Document::from_html("photos.html", &html);
    for i in 0..4 {
        doc.set_image(&format!("photo{i}"), picture(4000, 3000, i));
    }
    doc
}

/// Two hundred icons, 32 pixels a side on the page and 64 in their files.
fn icons() -> Document {
    let tags: String = (0..200).map(|i| format!("<img src='icon{i}'>")).collect();
    let html = format!("<style>body {{ margin: 0 }} img {{ width: 32px; height: 32px }}</style><body>{tags}</body>");
    let mut doc = Document::from_html("icons.html", &html);
    for i in 0..200 {
        doc.set_image(&format!("icon{i}"), picture(64, 64, i));
    }
    doc
}

/// One photo that covers the page.
fn cover() -> Document {
    let html = "<style>body { margin: 0 } img { width: 1280px; height: 900px }</style><body><img src='cover'></body>";
    let mut doc = Document::from_html("cover.html", html);
    doc.set_image("cover", picture(2560, 1800, 1));
    doc
}

/// The bytes of textures `renderer` holds after drawing `doc` at `scale`.
fn drawn(gpu: &Gpu, renderer: &mut Renderer, doc: &mut Document, scale: f32) -> u64 {
    let frame = doc.frame(VIEW);
    let list = frame.display_list.scaled(scale);
    renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let size = ((VIEW.width * scale) as u32, (VIEW.height * scale) as u32);
    renderer.capture(&gpu.device, &gpu.queue, size);
    renderer.gpu_memory().textures
}

#[test]
fn pictures_take_the_memory_they_are_drawn_at() {
    let Some(gpu) = gpu() else { return };
    let mut empty = Document::from_html("empty.html", "<body></body>");
    for scale in [1.0, 2.0] {
        // Each page's pictures take what's drawn of them, and the icons the image atlas they share.
        let pixels = |w: u64, h: u64| (w as f32 * h as f32 * scale * scale * 4.0) as u64;
        let pages = [
            ("photos", photos(), 4 * pixels(500, 375)),
            ("cover", cover(), pixels(1280, 900)),
            ("icons", icons(), 1024 * 1024 * 4),
        ];
        for (name, mut doc, most) in pages {
            let mut renderer = gpu.renderer.sibling();
            let none = drawn(&gpu, &mut renderer, &mut empty, scale);
            let some = drawn(&gpu, &mut renderer, &mut doc, scale);
            drop(doc);
            let after = drawn(&gpu, &mut renderer, &mut empty, scale);
            println!(
                "{name} at {scale}x: {} KiB of pictures, {} KiB after them",
                (some - none) / 1024,
                (after - none) / 1024
            );
            assert!(some - none <= most, "{name} at {scale}x");
            assert_eq!(after, none, "{name} at {scale}x: nothing stays of a page that's gone");
        }
    }
}

/// A page of `n` pictures drawn `side` pixels wide from files of `file`, with a word after each as a list has.
fn sheet_page(n: u32, side: u32, file: (u32, u32)) -> Document {
    let tags: String = (0..n)
        .map(|i| format!("<div><img src='p{i}'><b>Item</b></div>"))
        .collect();
    let html = format!(
        "<style>body {{ margin: 0; font-size: 11px }} div {{ float: left; margin: 1px }} img {{ width: {side}px }}</style>{tags}"
    );
    let mut doc = Document::from_html("sheet.html", &html);
    for i in 0..n {
        doc.set_image(&format!("p{i}"), picture(file.0, file.1, i));
    }
    doc
}

/// What the longest side of a picture that shares the image atlas should be: prints the memory, draws and frame time of
/// pages of icons and of photos with none sharing, up to 64 texels, and up to 128. To run on a CI runner, for its times.
#[test]
#[ignore = "a measurement"]
fn what_sharing_the_image_atlas_costs_and_saves() {
    let Some(gpu) = gpu() else { return };
    println!("{:?}", gpu.device.adapter_info());
    println!("page, scale, limit: textures, KiB of them, KiB of the atlas, picture draws, ms a frame (median)");
    for (name, n, side, file) in [
        ("200 icons of 16", 200, 16, (128, 128)),
        ("200 icons of 24", 200, 24, (128, 128)),
        ("200 icons of 32", 200, 32, (128, 128)),
        ("100 icons of 48", 100, 48, (256, 256)),
        ("4 photos", 4, 500, (2000, 1500)),
    ] {
        for scale in [1.0, 2.0, 3.0] {
            let mut doc = sheet_page(n, side, file);
            let list = doc.frame(VIEW).display_list.scaled(scale);
            for limit in [0, 64, 128] {
                let mut renderer = gpu.renderer.sibling();
                renderer.set_icon_side(limit);
                renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                let core = renderer.core();
                let draws = (0..core.passes().len())
                    .flat_map(|p| core.draw_items(p))
                    .filter(|i| {
                        matches!(
                            i,
                            PassItem::Textured(..) | PassItem::Instances(_) | PassItem::Trimmed(..)
                        )
                    })
                    .count();
                let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d {
                        width: (VIEW.width * scale) as u32,
                        height: (VIEW.height * scale) as u32,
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
                let view = target.create_view(&Default::default());
                let mut times: Vec<f64> = (0..120)
                    .map(|_| {
                        let start = std::time::Instant::now();
                        let mut encoder = gpu.device.create_command_encoder(&Default::default());
                        renderer.render(&mut encoder, &view);
                        gpu.queue.submit([encoder.finish()]);
                        gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                        start.elapsed().as_secs_f64() * 1000.0
                    })
                    .skip(20)
                    .collect();
                times.sort_by(f64::total_cmp);
                let stats = renderer.image_stats();
                println!(
                    "{name}, {scale}x, {limit}: {}, {}, {}, {draws}, {:.3}",
                    stats.textures,
                    stats.bytes / 1024,
                    stats.atlas_bytes / 1024,
                    times[times.len() / 2]
                );
            }
        }
    }
}

/// What the GPU's memory gives a texture of each size: prints it, on a backend that says (Direct3D 12 and Vulkan).
#[test]
#[ignore = "a measurement"]
fn what_a_texture_takes() {
    let Some(gpu) = gpu() else { return };
    println!("{:?}", gpu.device.adapter_info());
    for (format, texel) in [
        (wgpu::TextureFormat::Rgba8Unorm, 4),
        (wgpu::TextureFormat::Bc7RgbaUnorm, 1),
    ] {
        if !(gpu.device.features()).contains(format.required_features()) {
            continue;
        }
        for side in [8u32, 16, 32, 48, 64, 72, 96, 128, 144, 192, 256] {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("measured"),
                size: wgpu::Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let report = gpu.device.generate_allocator_report();
            let taken = report.and_then(|r| {
                r.allocations
                    .iter()
                    .find(|a| a.name.contains("measured"))
                    .map(|a| a.size)
            });
            println!(
                "{format:?} {side}x{side}: {} bytes of pixels, takes {taken:?}",
                side * side * texel
            );
            drop(texture);
            gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        }
    }
}

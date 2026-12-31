//! Pages of more pictures than a GPU binds at once, drawn with many bound and with one at a time.
//!
//! Without a GPU the test says so and passes, and so it does where the GPU's shaders can't choose among textures.

use std::sync::Arc;

use ruin::document::{Document, Viewport};
use ruin::gpu::{Renderer, block_on, headless_device, wanted_features, wanted_limits, wgpu};
use ruin::image::Image;
use ruin::render::{PassItem, TEXTURES_AT_ONCE};

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 2010.0,
    height: 700.0,
    auto_height: false,
};
const SIZE: (u32, u32) = (2010, 700);
/// Each picture is one color, which says which it is, and just big enough to have a texture of its own.
const SIDE: u32 = 65;

fn picture(which: u32) -> Arc<Image> {
    let color = [
        (which % 8 * 30) as u8,
        (which / 8 % 8 * 30) as u8,
        (which / 64 * 60) as u8,
        255,
    ];
    Arc::new(Image::from_premultiplied_rgba8(SIDE, SIDE, color.repeat((SIDE * SIDE) as usize)).unwrap())
}

/// A page that shows pictures `shown`, each over a box, 30 to a row.
fn page(shown: std::ops::Range<u32>) -> Document {
    let tags: String = shown.clone().map(|i| format!("<div><img src='p{i}'></div>")).collect();
    let html = format!(
        "<style>body {{ margin: 0; background: white }} div {{ float: left; padding: 1px; background: #234 }} \
         img {{ display: block }}</style>{tags}"
    );
    let mut doc = Document::from_html("pictures.html", &html);
    for i in shown {
        doc.set_image(&format!("p{i}"), picture(i));
    }
    doc
}

/// A device and a renderer on it, which binds many pictures at once if `many`.
fn open(many: bool) -> Option<(wgpu::Device, wgpu::Queue, Renderer)> {
    // Nor on WARP, which crashes: this turns it down.
    headless_device()?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    let arrays = wgpu::Features::TEXTURE_BINDING_ARRAY;
    if many && !wanted_features(&adapter).contains(arrays) {
        return None;
    }
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: match many {
            true => wanted_features(&adapter),
            false => wanted_features(&adapter) - arrays,
        },
        required_limits: wanted_limits(&adapter),
        ..Default::default()
    }))
    .ok()?;
    let renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    Some((device, queue, renderer))
}

#[test]
fn many_pictures_are_one_draw_and_look_the_same() {
    let (Some(mut many), Some(mut one)) = (open(true), open(false)) else {
        eprintln!("no GPU whose shaders choose among textures: skipping");
        return;
    };
    // More than are bound at once; others in part, which take the places of those gone; and few.
    for shown in [0..300, 200..400, 390..396, 0..300] {
        let mut doc = page(shown.clone());
        let list = doc.frame(VIEW).display_list.clone();
        let mut images = Vec::new();
        for (device, queue, renderer) in [&mut many, &mut one] {
            renderer.prepare(device, queue, &list, doc.engine_mut());
            images.push(renderer.capture(device, queue, SIZE));
        }
        assert_within_rounding(&format!("pictures {shown:?}, many at once"), &images[1], &images[0]);
        // Each is its own color, at its place.
        for (at, which) in shown.clone().enumerate() {
            let (column, row) = (at as u32 % 30, at as u32 / 30);
            let (x, y) = (column * 67 + 33, row * 67 + 33);
            let k = ((y * SIZE.0 + x) * 4) as usize;
            assert_eq!(
                images[0].pixels[k..k + 4],
                picture(which).rgba(0)[..4],
                "picture {which}"
            );
        }
        let draws = |renderer: &Renderer| {
            (renderer.core().draw_items(0))
                .filter(|item| matches!(item, PassItem::Textured(..)))
                .count()
        };
        let count = shown.len();
        assert_eq!(draws(&one.2), count, "one at a time");
        assert!(
            draws(&many.2) <= count.div_ceil(TEXTURES_AT_ONCE as usize) + 2,
            "{count} pictures took {} draws",
            draws(&many.2)
        );
    }
}

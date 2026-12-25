//! A renderer whose shaders compile on a thread of their own takes a page at once, says when it can draw it and when
//! everything's compiled, and draws what one that compiled them first does, also with the smaller shaders that stand
//! in for the biggest one meanwhile.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use ruin::document::{Document, Viewport};
use ruin::gpu::{Renderer, wgpu};

use crate::common::*;

#[test]
fn shaders_compiled_in_the_background_draw_the_same() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    };
    let mut doc = Document::from_html(
        "background.html",
        "<style>div { width: 90px; height: 50px; border-radius: 9px; background: linear-gradient(#36c, #c63) }</style>\
         <div></div><p>Ready</p>",
    );
    doc.update(vp);
    let list = doc.current().unwrap().display_list.clone();
    let (device, queue) = (gpu.device.clone(), gpu.queue.clone());
    let (done, told) = mpsc::channel();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = Renderer::new_in_background(&device, format, move || _ = done.send(()));
    // It takes the page before it's ready, and drawing waits for what the page needs.
    renderer.prepare(&device, &queue, &list, doc.engine_mut());
    let drawn = renderer.capture(&device, &queue, (200, 120));
    assert!(renderer.ready_for(&list) && renderer.sibling().ready_for(&list));
    let soon = Duration::from_secs(120);
    told.recv_timeout(soon).expect("it says it can draw most pages");
    told.recv_timeout(soon).expect("it says it's done");
    assert!(renderer.ready() && renderer.sibling().ready());
    assert_eq!(drawn, renderer.capture(&device, &queue, (200, 120)));
    gpu.renderer.prepare(&device, &queue, &list, doc.engine_mut());
    assert!(gpu.renderer.ready());
    assert_eq!(drawn, gpu.renderer.capture(&device, &queue, (200, 120)));
}

/// A page in a curved clip path needs a shader that compiles last: drawing it waits, and it's drawn the same.
#[test]
fn a_curved_clip_path_waits_for_its_shader() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    };
    let mut doc = Document::from_html(
        "curved.html",
        "<style>div { width: 90px; height: 60px; background: #36c;
         transform: rotate(5deg) scale(1.1); clip-path: path('M 0 0 L 80 0 Q 60 30 40 60 Z') }</style>\
         <div></div>",
    );
    doc.update(vp);
    let list = doc.current().unwrap().display_list.clone();
    let (device, queue) = (gpu.device.clone(), gpu.queue.clone());
    let mut renderer = Renderer::new_in_background(&device, wgpu::TextureFormat::Rgba8Unorm, || {});
    assert!(!renderer.ready_for(&list) || renderer.ready());
    renderer.prepare(&device, &queue, &list, doc.engine_mut());
    let drawn = renderer.capture(&device, &queue, (200, 120));
    assert!(renderer.ready() && renderer.ready_for(&list));
    gpu.renderer.prepare(&device, &queue, &list, doc.engine_mut());
    assert_eq!(drawn, gpu.renderer.capture(&device, &queue, (200, 120)));
}

/// Every example, drawn with the shaders that stand in for the page's.
#[test]
fn the_stand_in_shaders_draw_what_the_page_shader_does() {
    let Some(mut gpu) = gpu() else { return };
    let (device, queue) = (gpu.device.clone(), gpu.queue.clone());
    let mut parts = Renderer::new_in_background(&device, wgpu::TextureFormat::Rgba8Unorm, || {});
    parts.draw_in_parts();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    for page in pages {
        let mut doc = Document::open(&page).unwrap();
        doc.define_layout("radial", ruin::layout::custom::Radial);
        doc.update(Viewport {
            width: 1000.0,
            height: 750.0,
            auto_height: false,
        });
        let list = doc.current().unwrap().display_list.clone();
        let mut draw = |r: &mut Renderer| {
            // Each document numbers its fonts afresh.
            r.forget_glyphs();
            r.prepare(&device, &queue, &list, doc.engine_mut());
            r.capture(&device, &queue, (1000, 750))
        };
        let (whole, drawn) = (draw(&mut gpu.renderer), draw(&mut parts));
        assert_within_rounding(&format!("{} in parts", page.display()), &whole, &drawn);
    }
}

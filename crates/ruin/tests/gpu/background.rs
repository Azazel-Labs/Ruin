//! A renderer whose shaders compile on a thread of their own takes a page at once, says when it's ready, and draws
//! what one that compiled them first does.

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
    // It takes the page before it's ready, and drawing waits.
    renderer.prepare(&device, &queue, &list, doc.engine_mut());
    let drawn = renderer.capture(&device, &queue, (200, 120));
    assert!(renderer.ready() && renderer.sibling().ready());
    told.recv_timeout(Duration::from_secs(10)).expect("it says it's done");
    gpu.renderer.prepare(&device, &queue, &list, doc.engine_mut());
    assert!(gpu.renderer.ready());
    assert_eq!(drawn, gpu.renderer.capture(&device, &queue, (200, 120)));
}

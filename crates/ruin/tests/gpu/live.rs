//! `Renderer::update` keeps a page drawn, whatever happens to it between two frames, as drawing it afresh does.

use ruin::document::{Document, User, Viewport};

use crate::common::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; padding: 12px; font-size: 14px; background: #203040; color: white }
    .card { margin: 8px; padding: 8px; background: #456; border-radius: 6px }
    .card:hover { background: #a64 }
    .list { height: 60px; overflow: auto; background: #123 }
    .list p { margin: 4px }
    .bar { width: 20px; height: 10px; background: #fc0; transition: transform 1s linear }
    .bar.on { transform: translateX(100px) }
</style></head><body>
    <div class="card"><p id="a">Hello</p></div>
    <div class="bar" id="bar"></div>
    <div class="list" id="list"><p>one</p><p>two</p><p>three</p><p>four</p><p>five</p><p>six</p><p>seven</p></div>
</body></html>"#;

const VIEWPORT: Viewport = Viewport {
    width: 240.0,
    height: 200.0,
    auto_height: false,
};

/// Updates the renderer, then compares what it draws with the CPU's drawing of the page. Returns what the update did.
fn step(name: &str, gpu: &mut Gpu, doc: &mut Document, scale: f32) -> bool {
    let changed = gpu.renderer.update(&gpu.device, &gpu.queue, doc, VIEWPORT, scale);
    let size = ((VIEWPORT.width * scale) as u32, (VIEWPORT.height * scale) as u32);
    let drawn = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
    let frame = doc.current().unwrap().clone();
    check(&format!("live-{name}"), &doc.render(&frame, scale), &drawn, scale);
    changed
}

#[test]
fn a_page_stays_drawn_through_every_kind_of_change() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("live.html", PAGE);
    let find = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
    assert!(step("first", &mut gpu, &mut doc, 1.5));
    assert!(!step("same", &mut gpu, &mut doc, 1.5), "nothing changed");
    assert_eq!(gpu.renderer.uploaded(), 0);

    let a = find(&doc, "a");
    doc.set_text(a, "Hello again, at more length");
    assert!(step("text", &mut gpu, &mut doc, 1.5));
    doc.set_hovered(User::FIRST, Some(a));
    assert!(step("hover", &mut gpu, &mut doc, 1.5));
    let list = find(&doc, "list");
    doc.scroll_to(list, (0.0, 70.0));
    assert!(step("scroll", &mut gpu, &mut doc, 1.5));
    assert!(step("scale", &mut gpu, &mut doc, 2.0));

    // A transition the renderer moves by the clock: a frame each time, one where it stops, then none.
    let bar = find(&doc, "bar");
    doc.set_class(bar, "on", true);
    assert!(step("start", &mut gpu, &mut doc, 2.0));
    doc.set_time(0.5);
    assert!(step("halfway", &mut gpu, &mut doc, 2.0));
    doc.set_time(3.0);
    assert!(step("stopped", &mut gpu, &mut doc, 2.0));
    doc.set_time(4.0);
    assert!(!step("still", &mut gpu, &mut doc, 2.0));

    // Updated without the renderer: what it missed is drawn.
    doc.set_text(a, "Missed");
    doc.update(VIEWPORT);
    assert!(step("missed", &mut gpu, &mut doc, 2.0));
    // Another document, whose fonts have the same numbers, and back.
    let mut other = Document::from_html(
        "other.html",
        "<body style='font-family:monospace'><p>Hello, other</p></body>",
    );
    assert!(step("other", &mut gpu, &mut other, 2.0));
    assert!(step("back", &mut gpu, &mut doc, 2.0));
    // Something else drawn by hand with the same renderer.
    let frame = other.current().unwrap().display_list.scaled(2.0);
    gpu.renderer
        .prepare(&gpu.device, &gpu.queue, &frame, other.engine_mut());
    doc.set_text(a, "After");
    assert!(step("by-hand", &mut gpu, &mut doc, 2.0));
}

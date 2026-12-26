//! A root target cleared to the color of the fill under the rest ([`ruin::render::RenderCore::root_clear`]), the
//! fill left out, is the frame drawn with it, pixel for pixel: a page's background over the whole view, and an
//! opaque canvas color, and a box over the whole view that hides the background.

use ruin::document::{Document, Image, Viewport};
use ruin::gpu::wgpu;

use crate::common::*;

/// What `html` draws at `size` on white, and what the renderer cleared its root to.
fn draw(gpu: &Gpu, html: &str, (w, h): (u32, u32), target: (u32, u32)) -> (Image, Option<[f64; 4]>) {
    let mut doc = Document::from_html("cleared.html", html);
    doc.update(Viewport {
        width: w as f32,
        height: h as f32,
        auto_height: false,
    });
    let list = doc.current().unwrap().display_list.clone();
    let mut r = gpu.renderer.sibling();
    r.set_backdrop(Some(wgpu::Color::WHITE));
    // A view the target's size, the page at its top left: drawn into a bigger target without one, the page would
    // be stretched over it.
    r.set_view(target, (0.0, 0.0));
    r.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let image = r.capture(&gpu.device, &gpu.queue, target);
    (image, r.core().root_clear(target).map(|(color, _)| color))
}

/// Fails unless `a` and `b` are the same where they overlap.
fn same_where_both(name: &str, a: &Image, b: &Image) {
    let (w, h) = (a.width.min(b.width) as usize, a.height.min(b.height) as usize);
    let row = |image: &Image, y: usize| image.pixels[y * image.width as usize * 4..][..w * 4].to_vec();
    if (0..h).any(|y| row(a, y) != row(b, y)) {
        let dir = out_dir();
        save(&dir.join(format!("{name}-cleared.png")), a);
        save(&dir.join(format!("{name}-drawn.png")), b);
        panic!(
            "{name}: a cleared root differs from one drawn (images in {})",
            dir.display()
        );
    }
}

#[test]
fn a_cleared_root_is_the_frame_drawn_with_its_background() {
    let Some(gpu) = gpu() else { return };
    let rows = "<p>Row <b>one</b></p><p style='background: #fff8; border-radius: 6px'>Row two</p>".repeat(6);
    // The background of a box over the whole view: a body's would fill a bigger target too.
    let html = format!(
        "<style>body {{ margin: 0 }} main {{ padding: 8px; min-height: 100vh; box-sizing: border-box; \
         background: #e3e9f1; font-size: 13px }}</style><body><main>{rows}</main></body>"
    );
    let size = (160, 120);
    // A target a column wider than the page shows what the box doesn't cover, so it's drawn.
    let (cleared, color) = draw(&gpu, &html, size, size);
    let (drawn, none) = draw(&gpu, &html, size, (size.0 + 1, size.1));
    assert!(color.is_some(), "the root wasn't cleared to the background");
    assert_eq!(none, None, "a target the box doesn't cover was cleared");
    same_where_both("box", &cleared, &drawn);
}

#[test]
fn a_root_is_cleared_to_an_opaque_canvas_color() {
    let Some(gpu) = gpu() else { return };
    let html = "<html style='background: rgb(31, 97, 141)'><body style='color: white'><p>Over the canvas</p>\
                </body></html>";
    for target in [(160, 120), (161, 300)] {
        let (image, color) = draw(&gpu, html, (160, 120), target);
        assert_eq!(color, Some([31.0, 97.0, 141.0, 255.0].map(|v| v / 255.0)), "{target:?}");
        let last = image.pixels.len() - 4;
        assert_eq!(
            image.pixels[last..],
            [31, 97, 141, 255],
            "{target:?}: the bottom right corner"
        );
    }
}

/// A box over the whole view that hides the page's background under it, such as a map's ground, is what the root
/// is cleared to, whether it's drawn whole or, partly under an opaque panel, in pieces; the background isn't drawn.
#[test]
fn a_root_is_cleared_to_a_box_over_the_whole_view() {
    let Some(gpu) = gpu() else { return };
    for (name, panel) in [
        ("ground", ""),
        ("ground-under-a-panel", "<div class='panel'>Panel</div>"),
    ] {
        let html = format!(
            "<style>body {{ margin: 0; font-size: 13px }} main {{ height: 100vh; background: #e3e9f1 }}
             .ground {{ position: absolute; inset: 0; background: rgb(10, 23, 36); color: white }}
             .panel {{ position: absolute; left: 10px; top: 10px; width: 140px; height: 130px; background: #345 }}
             </style><body><main><div class='ground'><p>Over the ground</p>{panel}</div></main></body>"
        );
        let size = (160, 160);
        let (cleared, color) = draw(&gpu, &html, size, size);
        let (drawn, none) = draw(&gpu, &html, size, (size.0 + 1, size.1));
        assert_eq!(color, Some([10.0, 23.0, 36.0, 255.0].map(|v| v / 255.0)), "{name}");
        assert_eq!(none, None, "{name}: a target the ground doesn't cover was cleared");
        same_where_both(name, &cleared, &drawn);
    }
}

//! A clip path drawn from a mask (a `path()`: basic shapes are covered exactly, with none) bigger than the atlas of
//! masks can grow to, under a small atlas budget, is drawn from a mask kept at a lower resolution, where it used to
//! be left out with what it clips: what the CPU reference draws, apart from its edges' antialiasing.
//!
//! Without a GPU the tests say so and pass.

use ruin::document::{Document, Viewport};

use crate::common::*;

const WIDE: &str = r##"<html><head><style>
body { margin: 0; background: #f4f0e8 }
.band { width: 1400px; height: 160px; background: linear-gradient(90deg, #c33, #36c);
    clip-path: path('M 0 32 L 420 0 L 1400 56 L 1260 160 L 70 128 Z') }
</style></head><body><div class="band"></div></body></html>"##;

#[test]
fn a_clip_path_bigger_than_the_atlas_draws_at_a_lower_resolution() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("wide-clip.html", WIDE);
    let viewport = Viewport {
        width: 1400.0,
        height: 160.0,
        auto_height: false,
    };
    // With room for its mask, the band is what the CPU draws.
    compare("wide-clip", &mut doc, &mut gpu, viewport, 1.0);
    // 1 MiB: an atlas 1024 texels square, which the band's mask, 1400 pixels wide, can't fit whole.
    let Some(mut gpu) = crate::common::gpu() else { return };
    gpu.renderer.set_atlas_budget(1 << 20);
    let frame = doc.frame(viewport);
    let cpu = doc.render(&frame, 1.0);
    let list = frame.display_list.scaled(1.0);
    let image = gpu
        .renderer
        .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    assert_eq!((cpu.width, cpu.height), (image.width, image.height));
    // Inside the band and outside it, the colors are the CPU's; only pixels along its edges, antialiased from a
    // mask at half the resolution, may differ by more than rounding (here a line about three pixels wide, 5% of
    // the image).
    let (mut off, mut far) = (0usize, 0usize);
    for (a, b) in cpu.pixels.chunks(4).zip(image.pixels.chunks(4)) {
        let d = composited_difference(a, b);
        off += usize::from(d > ROUNDING);
        far += usize::from(d > 160);
    }
    let total = (cpu.width * cpu.height) as usize;
    eprintln!("wide clip: {off} of {total} pixels off by more than {ROUNDING}, {far} by more than 160");
    assert!(
        off * 100 < total * 8,
        "{off} of {total} pixels differ: the band isn't drawn as the CPU draws it"
    );
    assert_eq!(
        far, 0,
        "pixels far from the CPU's: the band is left out, or its mask misplaced"
    );
}

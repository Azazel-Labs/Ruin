use sprig_document::{Document, Viewport};
use sprig_paint::{Cmd, cpu};
mod common;
use common::*;

#[test]
fn glyph_strokes_match_cpu_at_small_large_and_scaled_sizes() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "stroke coverage",
        r#"<style>
        body {margin:30px;background:white} #small {font-size:24px}
        #large {font-size:64px} #italic {font-size:48px;font-style:italic}
        </style><body><div id='small'>AgMW</div><div id='large'>AgMW</div><div id='italic'>AgMW</div></body>"#,
    );
    let frame = doc.frame(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    let mut patches = 0;
    for scale in [1.0, 2.0] {
        let mut list = frame.display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for width in [1.0, 5.0, 20.0, 0.0] {
            let mut ranges = Vec::new();
            for (i, cmd) in list.cmds.iter_mut().enumerate() {
                if let Cmd::Glyphs { stroke, skew, .. } = cmd {
                    *stroke = width * scale;
                    *skew = 0.2;
                    ranges.push(i..i + 1);
                }
            }
            let cpu_image = cpu::render(&list, doc.engine_mut());
            patches += usize::from(
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut()),
            );
            let patched = gpu
                .renderer
                .capture(&gpu.device, &gpu.queue, (list.size.0 as u32, list.size.1 as u32));
            check(&format!("text-stroke-{width}-patched"), &cpu_image, &patched, scale);
            let rebuilt = gpu
                .renderer
                .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            check(&format!("text-stroke-{width}-rebuilt"), &patched, &rebuilt, scale);
        }
    }
    assert!(patches >= 4, "the test must exercise incremental glyph changes");
}

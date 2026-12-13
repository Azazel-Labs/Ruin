//! Explicit and originating-font decoration widths use the same existing commands on both backends.
use sprig_document::{Damage, Document, Viewport};
mod common;
use common::*;

#[test]
fn decoration_thickness_patches_match_cpu_and_fresh_gpu() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 320.0,
        height: 200.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html(
            "thickness",
            "<style>body{margin:8px;background:white;font-size:20px;line-height:1.6}div{text-decoration:underline red 2px}#double{text-decoration-style:double}#dots{text-decoration-style:dotted}#dash{text-decoration:overline dashed blue 10%}#wave{text-decoration:line-through wavy green from-font}span{font-size:12px}</style><div id='solid'>Solid <span>small</span></div><div id='double'>Double</div><div id='dots'>Dots</div><div id='dash'>Dash</div><div id='wave'>Wave</div>",
        );
        doc.update(vp);
        let mut list = doc.current().unwrap().display_list.scaled(scale);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for (index, value) in ["4px", "15%", "from-font", "calc(1px + 10%)", "0"]
            .into_iter()
            .enumerate()
        {
            for id in ["solid", "double", "dots", "dash", "wave"] {
                let node = doc.element_by_id(id).unwrap();
                doc.set_attr(node, "style", Some(&format!("text-decoration-thickness:{value}")));
            }
            let damage = doc.update(vp);
            match &damage {
                Damage::Paint(ranges) => {
                    list.patch_scaled(&doc.current().unwrap().display_list, ranges, scale);
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut());
                }
                Damage::None => {}
                _ => {
                    list = doc.current().unwrap().display_list.scaled(scale);
                    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            let size = ((vp.width * scale) as u32, (vp.height * scale) as u32);
            let actual = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
            let frame = doc.current().unwrap().clone();
            let cpu = doc.render(&frame, scale);
            check(&format!("decoration-thickness-{index}"), &cpu, &actual, scale);
            let mut fresh = sprig_wgpu::Renderer::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm);
            let rebuilt = fresh.render_image(
                &gpu.device,
                &gpu.queue,
                &frame.display_list.scaled(scale),
                doc.engine_mut(),
            );
            assert_eq!(actual.pixels, rebuilt.pixels, "patched vs fresh at {scale}, {value}");
        }
    }
}

//! Independent color tracks on one border, including static sides and ONE_COLOR expansion.
use sprig_document::{Damage, Document, Viewport};
mod common;
use common::*;

#[test]
fn independent_border_colors_patch_and_tick_like_fresh_cpu_and_gpu() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 160.0,
        height: 110.0,
        auto_height: false,
    };
    for (index, style) in ["solid", "dashed", "dotted", "double"].into_iter().enumerate() {
        for scale in [1.0, 1.5] {
            let html = format!(
                "<style>body{{margin:4px;background:white}}div{{width:50px;height:32px;border:6px {style} black;border-radius:4px;background:#acf;transition:border-color 2s linear,border-right-color 1s .5s linear,border-left-color 0s,border-radius 3s linear}}.on{{border-color:rgba(240,80,60,.5);border-radius:14px}}#k{{width:45px;height:20px;animation:top 2s linear infinite alternate,right 3s linear infinite alternate}}@keyframes top{{to{{border-top-color:blue}}}}@keyframes right{{to{{border-right-color:transparent}}}}</style><div id='a'></div><div id='k'></div>"
            );
            let mut doc = Document::from_html("border-colors", &html);
            doc.update(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let node = doc.element_by_id("a").unwrap();
            let mut list = doc.current().unwrap().display_list.scaled(scale);
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            let mut clock_only = 0;
            for (time, change) in [
                (0.0, Some(true)),
                (0.25, None),
                (0.5, None),
                (0.75, None),
                (1.0, Some(false)),
                (1.25, None),
                (1.5, None),
                (2.0, None),
                (3.0, None),
            ] {
                doc.set_time(time);
                if let Some(on) = change {
                    doc.set_class(node, "on", on);
                }
                let damage = doc.update(vp);
                match &damage {
                    Damage::None => {
                        gpu.renderer.set_time(time);
                        assert!(gpu.renderer.uploaded() <= 4, "only the clock uploads");
                        clock_only += 1;
                    }
                    Damage::Paint(ranges) => {
                        list.patch_scaled(&doc.current().unwrap().display_list, ranges, scale);
                        gpu.renderer
                            .patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut());
                    }
                    _ => {
                        list = doc.current().unwrap().display_list.scaled(scale);
                        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                    }
                }
                let size = ((vp.width * scale) as u32, (vp.height * scale) as u32);
                let image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
                let frame = doc.current().unwrap().clone();
                let cpu = doc.render(&frame, scale);
                let name = format!("border-colors-{index}-{scale}-{time}");
                check(&name, &cpu, &image, scale);
                let fresh = frame.display_list.scaled(scale);
                let mut renderer = sprig_wgpu::Renderer::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm);
                let reference = renderer.render_image(&gpu.device, &gpu.queue, &fresh, doc.engine_mut());
                // Retained and fresh clocks count from different bases (seams.rs): equal to within rounding.
                assert_within_rounding(&format!("fresh GPU {name}"), &reference, &image);
                doc.give_back_damage(damage);
            }
            assert!(clock_only >= 4);
        }
    }
}

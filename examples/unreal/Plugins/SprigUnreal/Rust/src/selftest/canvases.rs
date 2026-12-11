//! The native CLI harness installs its GPU pattern renderer in slots 180/181; this is the matching CPU host.
use super::*;
const SLOT: i32 = 180;
const FRESH: i32 = 181;
const HTML: &str = r#"<html><head><style>
body {margin:0;padding:10px;background:#f4f1ea}
canvas {display:block;width:120px;height:60px;border:3px solid #345;padding:4px;margin:8px}
.round {border-radius:20px}
.turned {transform:rotate(12deg) scale(1.1,.85)}
.clip {width:90px;height:42px;overflow:hidden;border-radius:14px}
.clip canvas {width:180px}
.filtered {filter:blur(1px);opacity:.6}
.masked {mask-image:linear-gradient(black,transparent)}
.glass {position:absolute;left:30px;top:32px;width:70px;height:34px;backdrop-filter:invert(1)}
.cover {position:absolute;left:45px;top:50px;width:40px;height:10px;background:#c53}
.moved {margin-left:22px}
</style></head><body><canvas id='main'></canvas><div class='glass'></div><div class='cover'></div>
<canvas class='round'></canvas><canvas class='turned'></canvas><div class='clip'><canvas></canvas></div>
<canvas class='filtered'></canvas><canvas class='masked'></canvas>
</body></html>"#;

pub(super) fn cpu_image(doc: &mut Document, scale: f32) -> Option<Image> {
    let list = doc.current()?.display_list.scaled(scale);
    Some(sprig::paint::cpu::render_with(&list, doc.engine_mut(), &mut |slot| {
        let (x0, y0, w, h) = slot.region;
        let mut pixels = Vec::with_capacity((w * h * 4) as usize);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                pixels.extend_from_slice(&[
                    (x * 7 % 256) as u8,
                    (y * 5 % 256) as u8,
                    (slot.node.index() * 40 % 256) as u8,
                    255,
                ]);
            }
        }
        Some(Image {
            width: w,
            height: h,
            pixels,
        })
    }))
}

pub(super) fn run(base: &impl ViewBase) -> Vec<Outcome> {
    let mut out = Vec::new();
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html("canvases.html", HTML);
        let main = doc.element_by_id("main").unwrap();
        let viewport = Viewport {
            width: 220.0,
            height: 620.0,
            auto_height: false,
        };
        let mut surface = Surface::new();
        for step in 0..3 {
            if step == 1 {
                doc.set_class(main, "moved", true);
            }
            if step == 2 {
                doc.set_class(main, "round", true);
            }
            out.push(frame(
                base,
                SLOT,
                &format!("canvases@{scale}x-{step}"),
                &mut doc,
                &mut surface,
                viewport,
                scale,
            ));
            if !doc.diagnostics().is_empty() {
                out.push(failure("canvas diagnostics"));
            }
        }
        let mut fresh = Surface::new();
        out.push(frame(
            base,
            FRESH,
            &format!("canvases-fresh@{scale}x"),
            &mut doc,
            &mut fresh,
            viewport,
            scale,
        ));
        if base.read_pixels(SLOT) != base.read_pixels(FRESH) {
            out.push(failure("retained canvas pixels differ from fresh"));
        }
    }
    base.release_slot(SLOT);
    base.release_slot(FRESH);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canvas_scene_is_diagnostic_free_and_preserves_generational_ids() {
        let mut doc = Document::from_html("canvases.html", HTML);
        let damage = doc.update(Viewport {
            width: 220.0,
            height: 620.0,
            auto_height: false,
        });
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let mut surface = Surface::new();
        surface.follow(&mut doc, damage, 1.5, (330, 930));
        let mut count = 0;
        for (p, pass) in surface.core.passes().iter().enumerate() {
            for item in &pass.items {
                if let sprig::render::PassItem::Host(h) = item {
                    let place = surface.core.host_place(p, *h).expect("visible canvas");
                    assert!(place.node.to_bits() > u64::from(u32::MAX));
                    assert!(place.scissor[2] > 0 && place.scissor[3] > 0);
                    count += 1;
                }
            }
        }
        assert_eq!(count, 6);
    }
}

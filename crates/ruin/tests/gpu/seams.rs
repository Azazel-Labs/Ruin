//! Retained seam geometry follows its animated parent without painting or uploading new shapes each tick.

use ruin::document::{Damage, Document, Viewport};
use ruin::paint::Cmd;

use crate::common::*;

const HTML: &str = r#"<html><head><style>
    body {margin:18px;background:white}
    #p {width:100px;height:50px;border:4px solid #143578;background:#e9be3a;
        animation:round 1s linear infinite alternate}
    #c {background:#dc2648;width:52px;height:50px}
    @keyframes round {from {border-radius:0} to {border-radius:70% 40% 60% 20%}}
    </style></head><body><div id='p'><div id='c'></div></div></body></html>"#;

#[test]
fn seam_radii_advance_from_the_clock_and_survive_geometry_patches() {
    let Some(mut gpu) = gpu() else { return };
    let mut fresh = gpu.renderer.sibling();
    let vp = Viewport {
        width: 160.0,
        height: 110.0,
        auto_height: false,
    };
    for parent in [
        "",
        "overflow:hidden;transform:rotate(13deg)",
        "border-width:3px 7px 5px 9px;transform:scale(.8,1.2)",
    ] {
        for scale in [1.0, 1.5] {
            let mut doc = Document::from_html("seams.html", HTML);
            let p = doc.element_by_id("p").unwrap();
            let c = doc.element_by_id("c").unwrap();
            doc.set_attr(p, "style", Some(parent));
            doc.update(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let mut list = doc.current().unwrap().display_list.scaled(scale);
            assert!(list.cmds.iter().any(|c| matches!(c, Cmd::SeamUnderlay(_))));
            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            let size = ((vp.width * scale) as u32, (vp.height * scale) as u32);
            for step in 0..5 {
                if step != 0 {
                    match step {
                        1 => {
                            doc.set_attr(c, "style", Some("width:75px;border-radius:9px 20px 5px 0"));
                        }
                        2 => {
                            doc.set_attr(p, "style", Some(&format!("{parent};width:110px;margin-left:5px")));
                        }
                        3 => {
                            doc.set_attr(c, "style", Some("width:52px;height:50px"));
                        }
                        // Shorter than the corners are long.
                        _ => {
                            doc.set_attr(c, "style", Some("width:100px;height:12px"));
                        }
                    }
                    let damage = doc.update(vp);
                    if step == 1 {
                        assert!(
                            matches!(damage, Damage::Paint(_)),
                            "child edit must exercise a paint patch: {damage:?}"
                        );
                    }
                    let frame = doc.current().unwrap();
                    match damage {
                        Damage::Paint(ranges) => {
                            list.patch_scaled(&frame.display_list, &ranges, scale);
                            let patched = gpu
                                .renderer
                                .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
                            if step == 1 {
                                assert!(patched, "child radius binding must patch in place");
                            }
                        }
                        Damage::None => panic!("geometry edit did not damage the frame"),
                        _ => {
                            list = frame.display_list.scaled(scale);
                            gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                        }
                    }
                }
                for time in [0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0] {
                    doc.set_time(time);
                    assert_eq!(doc.update(vp), Damage::None);
                    let frame = doc.current().unwrap().clone();
                    gpu.renderer.set_time(time);
                    assert_tick_upload(&gpu.renderer, 1, "seam radii");
                    let actual = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
                    check("seam-radii", &doc.render(&frame, scale), &actual, scale);
                    fresh.prepare(
                        &gpu.device,
                        &gpu.queue,
                        &frame.display_list.scaled(scale),
                        doc.engine_mut(),
                    );
                    let expected = fresh.capture(&gpu.device, &gpu.queue, size);
                    // The retained clock counts from the last prepare's time, the fresh one from now: the same
                    // instant can land an f32 ulp apart, which may tip an edge pixel's rounding.
                    assert_within_rounding(
                        &format!("retained seam vs fresh: {parent}, {step}, {time}, {scale}"),
                        &expected,
                        &actual,
                    );
                }
            }
        }
    }
}

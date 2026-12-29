use super::*;
use crate::fx::effect::{Effect, Frame, Inputs, Param};

struct Rounded;
impl Effect for Rounded {
    fn params(&self) -> Vec<Param> {
        Vec::new()
    }
    fn reach(&self, _: &Inputs<'_>) -> f32 {
        0.0
    }
    fn paint(&self, fx: &mut crate::fx::Fx, frame: &Frame<'_>) {
        let r = frame.shape.rect;
        fx.rect(
            [r.x, r.y],
            [r.w, r.h],
            frame.shape.radii[0],
            &crate::fx::Fill::new(Color::WHITE),
        );
    }
}

#[test]
fn host_callbacks_and_effects_receive_the_current_radius_without_document_paint() {
    let vp = Viewport {
        width: 180.0,
        height: 180.0,
        auto_height: false,
    };
    for transform in ["none", "translate(9px, 7px)", "scale(1.2, 0.8) rotate(20deg)"] {
        for effects in [false, true] {
            let element = if effects {
                "<div id='p'></div>"
            } else {
                "<canvas id='p'></canvas>"
            };
            let html = format!(
                r#"<html><head><style>
                body {{margin:20px;background:black}}
                #p {{display:block;width:70px;height:50px;padding:3px;border:2px solid blue;
                    transform:{transform};transform-origin:0 0;animation:round 1s linear both;{}}}
                @keyframes round {{from {{border-radius:0}} to {{border-radius:30px}}}}
                </style></head><body>{element}</body></html>"#,
                if effects { "effect:rounded" } else { "" }
            );
            let make = || {
                let mut doc = Document::from_html("host-radii.html", &html);
                doc.register_effect("rounded", Rounded);
                doc
            };
            for scale in [1.0, 1.5] {
                let mut doc = make();
                doc.update(vp);
                let list = doc.current().unwrap().display_list.scaled(scale);
                let mut core = RenderCore::new(4096);
                core.prepare(&list, doc.engine_mut());
                let mut replay = Replay::default();
                replay.apply(&mut core, "first");
                let targets = core.targets().to_vec();
                for time in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    doc.set_time(time);
                    assert_eq!(doc.update(vp), Damage::None);
                    core.set_time(time);
                    if !effects {
                        assert!(core.uploaded() <= 4);
                    }
                    assert_eq!(core.targets(), targets);
                    replay.apply(&mut core, "clock");
                    let mut still = make();
                    still.set_stylesheet(
                        "still.css",
                        &format!("#p {{animation:none;border-radius:{}px}}", time * 30.0),
                    );
                    let frame = still.frame(vp);
                    assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
                    let mut expected = RenderCore::new(4096);
                    expected.prepare(&frame.display_list.scaled(scale), still.engine_mut());
                    assert_eq!(core.hosts.len(), 1);
                    let radii = core.host_radii(&core.hosts[0]);
                    let want = expected.hosts[0].shape.radii;
                    for (a, b) in radii.into_iter().zip(want) {
                        assert!(
                            (a - b).abs() < 1e-4,
                            "{transform}, effect {effects}, {time}, scale {scale}: {a} != {b}"
                        );
                    }
                    if effects {
                        assert_eq!(
                            bytemuck::cast_slice::<_, u8>(core.fx.instances()),
                            bytemuck::cast_slice::<_, u8>(expected.fx.instances())
                        );
                    } else {
                        let place = core.host_place(core.hosts[0].pass, 0).unwrap();
                        assert_eq!(place.radii, radii);
                    }
                }
            }
        }
    }
}

#[test]
fn host_radius_retracking_and_geometry_patches_match_a_fresh_core() {
    let vp = Viewport {
        width: 220.0,
        height: 180.0,
        auto_height: false,
    };
    for effects in [false, true] {
        let element = if effects { "div" } else { "canvas" };
        let mut doc = Document::from_html(
            "host-patch.html",
            &format!(
                r#"<html><head><style>
            body {{margin:10px}} #p {{width:70px;height:50px;padding:3px;border:2px solid blue;{}}}
            @keyframes round {{from {{border-radius:0}} to {{border-radius:45%}}}}
            </style></head><body><{element} id='p'></{element}></body></html>"#,
                if effects { "effect:rounded" } else { "" }
            ),
        );
        doc.register_effect("rounded", Rounded);
        let node = doc.element_by_id("p").unwrap();
        doc.update(vp);
        let mut core = RenderCore::new(4096);
        core.prepare(&doc.current().unwrap().display_list.scaled(1.5), doc.engine_mut());
        let mut replay = Replay::default();
        replay.apply(&mut core, "initial");
        for (time, style) in [
            (0.0, "animation:round 1s linear infinite alternate"),
            (
                0.3,
                "animation:round 1s linear infinite alternate;transform:scale(1.2,0.8)",
            ),
            (
                0.4,
                "animation:round 1s linear infinite alternate;animation-play-state:paused;transform:translate(5px,8px)",
            ),
            (0.7, "animation:round 1s linear infinite alternate;width:90px"),
            (1.0, "animation:none;border-radius:0"),
            (
                1.1,
                "animation:round 1s linear infinite alternate;transform:rotate(15deg)",
            ),
        ] {
            doc.set_time(time);
            doc.set_attr(node, "style", Some(style));
            let damage = doc.update(vp);
            let list = doc.current().unwrap().display_list.scaled(1.5);
            match &damage {
                Damage::Full => core.prepare(&list, doc.engine_mut()),
                Damage::Paint(ranges) => {
                    core.patch(&list, ranges, doc.engine_mut());
                }
                Damage::Splice(edit) => {
                    core.splice(&list, edit, doc.engine_mut());
                }
                Damage::None => _ = core.set_time(time),
            }
            replay.apply(&mut core, style);
            let mut fresh = RenderCore::new(4096);
            fresh.prepare(&list, doc.engine_mut());
            assert_eq!(core.hosts.len(), fresh.hosts.len());
            for (a, b) in core.hosts.iter().zip(&fresh.hosts) {
                assert_eq!(a.shape, b.shape, "{style}");
                assert_eq!(a.bounds, b.bounds, "{style}");
                assert_eq!(core.host_radii(a), fresh.host_radii(b), "{style}");
                assert_eq!(a.masked, b.masked, "{style}");
            }
            assert!(
                bytemuck::cast_slice::<_, u8>(core.fx.instances())
                    == bytemuck::cast_slice::<_, u8>(fresh.fx.instances()),
                "{style}"
            );
            doc.give_back_damage(damage);
        }
    }
}

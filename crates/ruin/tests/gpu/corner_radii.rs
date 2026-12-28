//! Independent corner clocks reduce overlap jointly, including clips, shadows and static corners.
use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

#[test]
fn independent_corner_radii_patch_and_tick_like_fresh_cpu_and_gpu() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 160.0,
        height: 110.0,
        auto_height: false,
    };
    for (index, style) in ["solid", "double"].into_iter().enumerate() {
        for scale in [1.0, 1.5] {
            let html = format!(
                "<style>body{{margin:4px;background:white}}div{{width:50px;height:32px;border:6px {style} black;border-radius:4px 7px 11px 16px;background:#acf;box-shadow:2px 2px 3px #777,inset 1px 2px 2px #fa8;transition:border-top-left-radius 2s linear,border-top-right-radius 1s .5s linear,border-bottom-right-radius 3s linear,border-bottom-left-radius 0s}}.on{{border-radius:80px 65px 30px 10px}}#a{{overflow:hidden}}#a>span{{display:block;width:70px;height:42px;background:#da7;border-radius:3px}}#k{{width:45px;height:20px;animation:tl 2s linear infinite alternate,tr 3s linear infinite alternate}}@keyframes tl{{to{{border-top-left-radius:65px}}}}@keyframes tr{{to{{border-top-right-radius:45px}}}}</style><div id='a'><span></span></div><div id='k'></div>"
            );
            let mut doc = Document::from_html("corner-radii", &html);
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
                        assert_tick_upload(&gpu.renderer, 1, "corner radii");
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
                let name = format!("corner-radii-{index}-{scale}-{time}");
                check(&name, &cpu, &image, scale);
                let fresh = frame.display_list.scaled(scale);
                let mut renderer = gpu.renderer.sibling();
                let reference = renderer.render_image(&gpu.device, &gpu.queue, &fresh, doc.engine_mut());
                // Retained and fresh clocks count from different bases (seams.rs): equal to within rounding.
                assert_within_rounding(&format!("fresh GPU {name}"), &reference, &image);
                doc.give_back_damage(damage);
            }
            assert!(clock_only >= 4);
        }
    }
}

/// Boxes whose corners have two radii, as everything that draws a box's corners draws them.
const ELLIPSES: &str = r##"<html><head><style>
    body { margin: 0; background: white }
    div { position: absolute; width: 120px; height: 70px; box-sizing: border-box; background: #3a6ea5 }
    #fill { left: 10.5px; top: 10.25px; border-radius: 50% / 60% 60% 40% 40% }
    #percent { left: 150px; top: 10px; border-radius: 50%; background: rgba(200, 40, 120, 0.7) }
    #gradient { left: 290px; top: 10px; border-radius: 10px 40px 20px 5px / 30px 10px 5px 20px;
        background: linear-gradient(30deg, #e64, #fc4 60%, #2a6) }
    #conic { left: 430px; top: 10px; border-radius: 60px 20px / 20px 50px;
        background: conic-gradient(from 20deg, #e63946, #ffb703, #219ebc, #e63946) }
    #uneven { left: 10px; top: 100px; border: solid #143578; border-width: 2px 10px 6px 20px; border-radius: 40px / 24px }
    #round-uneven { left: 150px; top: 100px; border: solid; border-width: 12px 3px 3px 12px; border-radius: 24px;
        border-color: #a22 #2a2 #22a #aa2; background: #eee }
    #double { left: 290px; top: 100px; border: 9px double #143578; border-radius: 45px 12px / 20px }
    #dashed { left: 430px; top: 100px; border: 4px dashed #143578; border-radius: 50px / 25px; background: none }
    #clip { left: 10px; top: 190px; overflow: hidden; border: 3px solid #333; border-radius: 55px / 30px }
    #clip i { position: absolute; left: -10px; top: -10px; width: 70px; height: 100px; background: #fc4 }
    #clip b { position: absolute; left: 60px; top: 5px; width: 80px; height: 30px; background: #e64; border-radius: 6px }
    #shadow { left: 150px; top: 190px; border-radius: 50px / 20px; box-shadow: 4px 5px 6px 2px #0008, 0 0 0 3px #f80 }
    #inset { left: 290px; top: 190px; border-radius: 50px / 20px; background: #eee;
        box-shadow: inset 4px 5px 6px 2px #000a, inset 0 0 0 3px #f80 }
    #outline { left: 430px; top: 190px; border-radius: 40px / 15px; outline: 3px solid #f80; outline-offset: 2px }
    #turned { left: 30px; top: 300px; border-radius: 50% / 30%; border: 5px solid #143578; background: #fc4;
        transform: rotate(25deg) }
    #scaled { left: 180px; top: 300px; border-radius: 40px 10px / 12px 30px; transform: scale(1.3, 0.7) skewX(12deg) }
    #inside { left: 310px; top: 290px; clip-path: inset(5px 10px round 50px 5px / 10px 30px) }
    #layer { left: 440px; top: 290px; overflow: hidden; border-radius: 55px / 20px; opacity: 0.6; transform: rotate(-8deg) }
    #layer i { position: absolute; left: 0; top: 0; width: 60px; height: 70px; background: #fc4 }
    #tab { left: 10px; top: 400px; height: 12px; border-radius: 20px 20px 0 0 / 11px 11px 0 0 }
    #tiny { left: 150px; top: 400px; width: 7px; height: 5px; border-radius: 3px / 2px }
</style></head><body>
    <div id="fill"></div><div id="percent"></div><div id="gradient"></div><div id="conic"></div>
    <div id="uneven"></div><div id="round-uneven"></div><div id="double"></div><div id="dashed"></div>
    <div id="clip"><i></i><b></b></div><div id="shadow"></div><div id="inset"></div><div id="outline"></div>
    <div id="turned"></div><div id="scaled"></div><div id="inside"></div><div id="layer"><i></i></div>
    <div id="tab"></div><div id="tiny"></div>
</body></html>"##;

#[test]
fn corners_with_two_radii_match_the_cpu() {
    let Some(mut gpu) = gpu() else {
        assert!(std::env::var_os("RUIN_REQUIRE_GPU").is_none(), "GPU required");
        return;
    };
    let vp = Viewport {
        width: 580.0,
        height: 430.0,
        auto_height: false,
    };
    for scale in [1.0, 1.25, 2.0] {
        let mut doc = Document::from_html("ellipses.html", ELLIPSES);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        compare(&format!("ellipses@{scale}"), &mut doc, &mut gpu, vp, scale);
    }
}

#[test]
fn corners_with_two_radii_animate_as_the_cpu_draws_them() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 300.0,
        height: 100.0,
        auto_height: false,
    };
    let html = "<style>body{margin:0;background:white}div{position:absolute;top:10px;width:120px;height:70px;box-sizing:border-box;\
        border:4px solid #143578;background:#fc4;overflow:hidden;box-shadow:2px 2px 3px #777;animation:r 1s linear both}\
        #a{left:10px}#b{left:150px;border-width:2px 12px 8px 4px}i{position:absolute;inset:0 50% 0 0;background:#e64}\
        @keyframes r{from{border-radius:4px}to{border-radius:50% / 60% 20px 40% 0}}</style>\
        <div id='a'><i></i></div><div id='b'></div>";
    let mut doc = Document::from_html("ellipses-move.html", html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.current().unwrap().display_list.scaled(1.0);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    for time in [0.0, 0.2, 0.5, 0.8, 1.0] {
        doc.set_time(time);
        assert_eq!(doc.update(vp), Damage::None, "at {time}");
        gpu.renderer.set_time(time);
        let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (300, 100));
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, 1.0);
        check(&format!("ellipses-move-{time}"), &cpu, &image, 1.0);
    }
}

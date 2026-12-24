//! Text-shadow animations retain glyphs and filter targets while offsets, blur and colors change.
use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

#[test]
fn animated_text_shadows_match_the_cpu_without_rebuilding_glyphs() {
    let Some(mut gpu) = gpu() else { return };
    let html = r#"<html><head><style>
        body {margin:15px; background:white; font-size:22px; color:#245}
        #p {transition:text-shadow 1s linear,color 1s linear}
        #p.on {text-shadow:8px -4px 5px #f008,-3px 4px 2px #0088; color:#a22}
        #p::before {content:'!'}
        #own {text-shadow:0 2px 1px green}
        #none {text-shadow:none}
        #key {animation:shadows 2s linear infinite alternate; font-style:italic}
        @keyframes shadows {from {text-shadow:none} 50% {text-shadow:4px 2px 6px red} to {text-shadow:-2px 4px 0px blue, 3px -1px 2px green}}
        #clip {width:100px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;animation:shadows 1s linear infinite alternate}
        #turn {position:absolute;left:125px;top:25px;width:60px;height:60px;transform:rotate(90deg);animation:shadows 1s linear infinite alternate}
        #large {font-size:64px;animation:shadows 1s linear infinite alternate;color:transparent}
    </style></head><body><div id="p">A<span>B</span><span id="own">C</span><span id="none">D</span></div>
        <div id="key">Shadows</div><div id="clip">Truncated shadows</div><div id="turn">Turn</div><div id="large">Big</div></body></html>"#;
    let vp = Viewport {
        width: 220.0,
        height: 200.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("text-shadows.html", html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    let key = doc.element_by_id("key").unwrap();
    let text = doc.tree().children(key).next().unwrap();
    for scale in [1.0, 1.5] {
        doc.set_time(0.0);
        doc.set_class(p, "on", false);
        doc.update(vp);
        let mut clock_frames = 0;
        // Not at 0.75 or 1.25: the turned text's shadow is half a pixel off there at 1.5x, a tie the GPU and the CPU
        // may round apart, as Intel Macs do.
        for (time, change) in [
            (0.0, Some(true)),
            (0.25, None),
            (0.5, None),
            (0.6, None),
            (0.77, None),
            (0.8, Some(false)),
            (0.9, None),
            (1.1, None),
            (1.2, None),
            (1.27, None),
            (1.75, None),
            (2.25, None),
        ] {
            doc.set_time(time);
            if let Some(on) = change {
                doc.set_class(p, "on", on);
            }
            if time == 0.6 {
                doc.set_text(text, if scale == 1.0 { "Changed" } else { "Updated" });
            }
            if time == 1.1 {
                doc.set_attr(key, "style", Some("animation-play-state:paused"));
            }
            if time == 1.2 {
                doc.set_attr(key, "style", Some("animation-play-state:running"));
            }
            let damage = doc.update(vp);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(vp).display_list, "fresh at {time}");
            let list = frame.display_list.scaled(scale);
            if damage == Damage::None && time > 0.0 {
                gpu.renderer.set_time(time);
                clock_frames += 1;
            } else if let Damage::Paint(ranges) = damage {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, &ranges, doc.engine_mut());
            } else {
                gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            }
            let actual = gpu.renderer.capture(
                &gpu.device,
                &gpu.queue,
                ((vp.width * scale) as u32, (vp.height * scale) as u32),
            );
            check(
                &format!("text-shadow-{time}"),
                &doc.render(&frame, scale),
                &actual,
                scale,
            );
        }
        assert!(clock_frames >= 5);
    }
}

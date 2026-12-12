//! Native marker leaves survive incremental list changes and share CPU/GPU clipping.
use sprig_document::{Document, ListChange, ScaledList, Viewport};
use std::sync::Arc;
mod common;
use common::*;

#[test]
fn native_list_changes_match_cpu_and_fresh_gpu_frames() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(
        "lists.html",
        r#"<style>
body{margin:0;padding:24px;background:white;font-size:16px;line-height:24px}
ol{padding-left:48px;margin:0}li::marker{font-size:24px;color:#386fa4}
@counter-style tally{system:additive;additive-symbols:10 T,5 V,1 I;prefix:'[';suffix:'] '}
.named{list-style-type:tally}
.arabic{list-style-type:arabic-indic}.hebrew{list-style-type:hebrew}
.chinese{list-style-type:trad-chinese-formal}.ethiopic{list-style-type:ethiopic-numeric}
.arrow{list-style-type:disclosure-closed}.open{list-style-type:disclosure-open}
.symbols{list-style-type:symbols(numeric "a" "b")}
.fixed{list-style-type:symbols(fixed "Z")}
.symbolic{list-style-type:symbols("x")}
.empty{list-style-type:symbols(cyclic "")}
.inside{list-style-position:inside}.rtl{direction:rtl;padding-right:48px}
.image{list-style-image:url(marker.png)}.gradient{list-style-image:linear-gradient(135deg,red,blue)}
.animated li::marker{animation:mark 2s linear infinite}
.paused li::marker{animation-play-state:paused}
@keyframes mark{to{color:red;text-shadow:2px 1px 0px blue;-webkit-text-stroke-width:2px;-webkit-text-stroke-color:green;opacity:0;transform:translateX(70px)}}
.nested::before,.nested::after{display:list-item;content:'Generated';list-style:decimal outside}
.nested::before::marker{color:red;content:'[' counter(list-item) '] '}
.nested::after::marker{color:blue;content:'<' counter(list-item) '> '}
.nested.image::before,.nested.image::after{list-style-image:url(marker.png)}
.nested.image::before::marker,.nested.image::after::marker{content:normal}
.nested.inside::before,.nested.inside::after{list-style-position:inside}
.nested.animated::before::marker,.nested.animated::after::marker{animation:mark 2s linear infinite}
.nested.hide::before{content:none}.nested.block::after{display:block}
.clip{height:42px;overflow:hidden}.short{line-height:12px}
</style><body><ol id="list"><li>One</li><li id="value">Two <small>small</small></li><li>Three</li><li></li></ol></body>"#,
    );
    let list = doc.element_by_id("list").unwrap();
    let item = doc.element_by_id("value").unwrap();
    let vp = Viewport {
        width: 320.0,
        height: 220.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5, 2.0] {
        doc.set_stylesheet("counter.css", "");
        let mut scaled = ScaledList::new();
        for (i, class) in [
            "",
            "inside",
            "inside short",
            "rtl",
            "clip",
            "inside clip",
            "image",
            "image",
            "image inside",
            "image rtl",
            "image clip",
            "gradient",
            "gradient inside",
            "animated",
            "animated inside",
            "animated inside paused",
            "animated rtl",
            "nested",
            "nested inside",
            "nested animated",
            "nested animated rtl",
            "nested image",
            "nested image inside",
            "nested hide",
            "nested block",
            "symbols",
            "symbols inside",
            "symbols rtl",
            "fixed inside",
            "symbolic",
            "empty inside",
            "named",
            "named inside",
            "named rtl",
            "named inside",
            "arabic inside",
            "hebrew inside rtl",
            "chinese inside",
            "ethiopic inside",
            "arrow inside",
            "arrow inside rtl",
            "open inside rtl",
            "",
        ]
        .into_iter()
        .enumerate()
        {
            if i == 6 || i == 7 || i == 9 || i == 21 {
                let (w, h, c) = if i == 9 {
                    (24, 8, 150)
                } else {
                    (12, 18, if i == 6 { 100 } else { 200 })
                };
                doc.set_image(
                    "marker.png",
                    Arc::new(
                        sprig_document::sprig_image::Image::from_rgba8(w, h, [c, 20, 80, 255].repeat((w * h) as usize))
                            .unwrap(),
                    ),
                );
            } else if i == 10 {
                doc.remove_image("marker.png");
            }
            if i == 33 {
                doc.set_stylesheet(
                    "counter.css",
                    "@counter-style tally{system:extends lower-alpha;prefix:'(';suffix:') '}",
                );
            } else if i == 34 {
                doc.set_stylesheet(
                    "counter.css",
                    "@counter-style tally{system:fixed 200;symbols:X;fallback:upper-roman;prefix:'<';suffix:'> '}",
                );
            }
            doc.set_time(i as f64 * 0.5);
            doc.set_attr(list, "class", Some(class));
            doc.set_attr(list, "start", Some(if i % 2 == 0 { "7" } else { "99" }));
            doc.set_attr(item, "value", (i == 4).then_some("3"));
            let damage = doc.update(vp);
            let frame = doc.current().unwrap().clone();
            match scaled.update(&frame.display_list, &damage, scale) {
                ListChange::Time(t) => gpu.renderer.set_time(t),
                ListChange::Patch(list, ranges) => {
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, list, ranges, doc.engine_mut());
                }
                ListChange::Splice(list, edit) => {
                    gpu.renderer
                        .splice(&gpu.device, &gpu.queue, list, edit, doc.engine_mut());
                }
                ListChange::Full(list) => gpu.renderer.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut()),
            }
            let rendered = gpu.renderer.capture(
                &gpu.device,
                &gpu.queue,
                ((vp.width * scale) as u32, (vp.height * scale) as u32),
            );
            let cpu = doc.render(&frame, scale);
            check(&format!("lists-{i}"), &cpu, &rendered, scale);
            let fresh = doc.frame(vp);
            let rebuilt = gpu.renderer.render_image(
                &gpu.device,
                &gpu.queue,
                &fresh.display_list.scaled(scale),
                doc.engine_mut(),
            );
            check(&format!("lists-{i}-fresh"), &rendered, &rebuilt, scale);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}

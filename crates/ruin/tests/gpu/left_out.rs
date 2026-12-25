//! Content that `content-visibility: auto` leaves out until it's near the view, drawn by a renderer that keeps what it
//! drew: it splices in what comes and takes out what goes, and draws what drawing the whole list would.

use ruin::document::{Damage, Document, Viewport};

use crate::common::{check, gpu};

#[test]
fn sections_that_come_and_go_as_they_scroll_match_the_cpu() {
    let Some(mut gpu) = gpu() else { return };
    let mut html = String::from(
        "<style>body { margin: 0; font-size: 13px; background: white }
        #list { margin: 10px; height: 200px; overflow-y: auto; border: 2px solid #88a; border-radius: 10px }
        section { content-visibility: auto; contain-intrinsic-size: 60px; padding: 4px; border-bottom: 1px solid #ccd }
        .c { background: linear-gradient(90deg, #fff, #ccf) } p { margin: 3px 0 }
        b { background: #dde; border-radius: 6px; padding: 0 6px }</style><div id=list>",
    );
    for i in 0..120 {
        let class = if i % 3 == 0 { " class=c" } else { "" };
        html += &format!("<section{class}><h3>Section {i}</h3>");
        for p in 0..i % 5 {
            html += &format!("<p>Line {p} of <b>{i}</b></p>");
        }
        html += "</section>";
    }
    let mut doc = Document::from_html("left-out.html", &html);
    let viewport = Viewport {
        width: 240.0,
        height: 240.0,
        auto_height: false,
    };
    let scale = 1.5;
    assert_eq!(doc.update(viewport), Damage::Full);
    let mut list = doc.current().unwrap().display_list.scaled(scale);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let scroller = doc.element_by_id("list").unwrap();
    let mut spliced = 0;
    for (i, y) in [90.0, 180.0, 400.0, 430.0, 5000.0, 4900.0, 4700.0, 0.0]
        .into_iter()
        .enumerate()
    {
        doc.scroll_to(scroller, (0.0, y));
        let damage = doc.update(viewport);
        let frame = doc.current().unwrap();
        match &damage {
            Damage::Splice(edit) => {
                list.splice_scaled(&frame.display_list, edit, scale);
                let kept = gpu
                    .renderer
                    .splice(&gpu.device, &gpu.queue, &list, edit, doc.engine_mut());
                spliced += usize::from(kept);
            }
            Damage::Paint(ranges) => {
                list.patch_scaled(&frame.display_list, ranges, scale);
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut());
            }
            Damage::Full => {
                list = frame.display_list.scaled(scale);
                gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
            }
            Damage::None => {}
        }
        let last = doc.frame_history().last().map(|r| (r.path, r.fallback));
        println!("scrolled to {y}: {last:?}, {spliced} spliced");
        doc.give_back_damage(damage);
        let size = (list.size.0.ceil() as u32, list.size.1.ceil() as u32);
        let gpu_image = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        let frame = doc.current().unwrap().clone();
        let cpu = doc.render(&frame, scale);
        check(&format!("left-out-{i}"), &cpu, &gpu_image, scale);
    }
    assert!(spliced >= 4, "{spliced} spliced");
}

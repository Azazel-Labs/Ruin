//! Boxes gliding to where they're laid out, and pages fading into others: drawn by a renderer that's told only what
//! each frame changed, as the CPU draws them afresh.
use crate::common::*;
use ruin::document::{Damage, Document, Viewport};

const VIEW: Viewport = Viewport {
    width: 320.0,
    height: 200.0,
    auto_height: false,
};

const PAGE: &str = "<html><head><style>body{margin:0;background:#dde;font-size:14px}\
    .row{display:flex;gap:8px;padding:8px}.card{width:60px;height:40px;background:linear-gradient(#28c,#c2a);\
    border-radius:9px;border:2px solid #123;box-shadow:0 3px 8px #0008;color:#fff;overflow:hidden}\
    .lit{color:#fd0;background:#262}.big{width:180px;height:120px}</style><style>RULES</style></head><body><div class='row' id='row'>\
    <div class='card one' id='a'>One</div><div class='card' id='b'>Two</div><div class='card' id='c'>Three</div></div>\
    <p id='p'>Some text of the page</p></body></html>";

/// Brings `gpu` to the document's live frame with what `damage` says changed, and checks what it draws.
fn draw(name: &str, doc: &mut Document, gpu: &mut Gpu, damage: &Damage) {
    let frame = doc.current().unwrap().clone();
    let list = &frame.display_list;
    let kept = match damage {
        Damage::None => {
            gpu.renderer.set_time(doc.time());
            true
        }
        Damage::Paint(ranges) => gpu
            .renderer
            .patch(&gpu.device, &gpu.queue, list, ranges, doc.engine_mut()),
        _ => false,
    };
    if !kept {
        gpu.renderer.prepare(&gpu.device, &gpu.queue, list, doc.engine_mut());
    }
    let image = gpu.renderer.capture(&gpu.device, &gpu.queue, (320, 200));
    check(name, &doc.render(&frame, 1.0), &image, 1.0);
}

fn run<T>(name: &str, rules: &str, change: impl FnOnce(&mut Document) -> T) {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html(name, &PAGE.replace("RULES", rules));
    let damage = doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    draw(name, &mut doc, &mut gpu, &damage);
    change(&mut doc);
    for (k, time) in [0.0, 0.1, 0.35, 0.6, 0.9, 1.0].into_iter().enumerate() {
        doc.set_time(time);
        // Halfway, something else on the page changes how it looks, and is patched in.
        if k == 3 {
            class(&mut doc, "b", "card lit");
        }
        let damage = doc.update(VIEW);
        assert!(k != 3 || damage != Damage::Full, "{name}");
        draw(&format!("{name}-{k}"), &mut doc, &mut gpu, &damage);
    }
    assert!(!doc.is_animating());
}

fn class(doc: &mut Document, id: &str, class: &str) {
    let node = doc.element_by_id(id).unwrap();
    doc.set_attr(node, "class", Some(class));
}

#[test]
fn boxes_glide() {
    run("glide", ".card{transition:-ruin-layout 1s ease}", |d| {
        class(d, "a", "card big");
        let (row, b, c) = (d.element_by_id("row"), d.element_by_id("b"), d.element_by_id("c"));
        d.move_node(c.unwrap(), row.unwrap(), b).unwrap();
    });
}

#[test]
fn a_page_fades_and_its_card_grows() {
    let rules = ".one{view-transition-name:one}::view-transition-group(*){animation-duration:1s}";
    run("view-transition", rules, |d| {
        assert!(d.start_view_transition(&[]));
        class(d, "a", "card one big");
        let p = d.element_by_id("p").unwrap();
        d.set_text(p, "Another page, with another text");
    });
}

/// What's taken out is a picture that fades, shrinks, blurs or plays its keyframes, still under what clips it; what's
/// hidden fades first.
#[test]
fn what_leaves_animates_out() {
    let rules = ".card{transition:opacity 1s,transform 1s ease-in,filter 1s,display 1s allow-discrete}\
        #a{@-ruin-exit-style{opacity:0;transform:translateY(30px) scale(.4)}}#b{@-ruin-exit-style{filter:blur(6px);opacity:0}}\
        @keyframes pop{to{transform:scale(2) rotate(40deg);opacity:0}}#c{@-ruin-exit-style{animation:pop 1s}}\
        #row{height:44px;overflow:clip}#p{transition:opacity 1s,display 1s allow-discrete}.off{display:none;opacity:0}";
    let take = |ids: &'static [&'static str]| {
        move |d: &mut Document| {
            for id in ids {
                let node = d.element_by_id(id).unwrap();
                d.remove(node).unwrap();
            }
            class(d, "p", "off");
        }
    };
    run("leaving-shrinks", rules, take(&["a"]));
    run("leaving-pops", rules, take(&["c", "a"]));
    let rules = rules
        .replace("#b{", "#c{")
        .replace("#c{@-ruin-exit-style{animation", "#z{@-ruin-exit-style{animation");
    run("leaving-blurs", &rules, take(&["c"]));
}

/// `plus-lighter` adds up, as faded as each is, over what's opaque, see-through and empty.
#[test]
fn plus_lighter_adds_up() {
    let html = "<html><head><style>body{margin:0;background:#123}i{position:absolute;top:10px;width:60px;height:60px}\
        .g{isolation:isolate;opacity:.9;width:150px;height:90px;top:0}.p{mix-blend-mode:plus-lighter}</style></head>\
        <body><i class='g'><i style='left:10px;background:#840'></i>\
        <i class='p' style='left:40px;top:30px;background:#07c;opacity:.6;border-radius:20px'></i></i>\
        <i class='p' style='left:160px;background:#8a2;box-shadow:0 0 12px #fff'></i>\
        <i class='p' style='left:190px;top:40px;background:rgb(200 40 90 / .5)'></i></body></html>";
    let mut doc = Document::from_html("plus-lighter", html);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let frame = doc.frame(VIEW);
    let image = doc.render(&frame, 1.0);
    assert_eq!(image.pixel(165, 15), [0x11 + 0x88, 0x22 + 0xaa, 0x33 + 0x22, 255]);
    if let Some(mut gpu) = gpu() {
        compare("plus-lighter", &mut doc, &mut gpu, VIEW, 1.0);
        compare("plus-lighter", &mut doc, &mut gpu, VIEW, 2.0);
    }
    if let Some(mut gpu) = gpu_linear() {
        compare_linear("plus-lighter", &mut doc, &mut gpu, VIEW, 1.0);
    }
}

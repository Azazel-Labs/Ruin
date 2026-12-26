use super::*;
use crate::style::transition::AnimatedValue;

fn resize(doc: &mut Document, width: f32, height: f32) {
    let viewport = Viewport {
        width,
        height,
        auto_height: false,
    };
    doc.update(viewport);
    let live = doc.current().unwrap().display_list.clone();
    let boxes: Vec<_> = doc
        .current()
        .unwrap()
        .layout
        .boxes
        .iter()
        .map(|b| (b.node, b.rect))
        .collect();
    let fresh = doc.frame(viewport);
    assert_eq!(live, fresh.display_list);
    assert_eq!(
        boxes,
        fresh.layout.boxes.iter().map(|b| (b.node, b.rect)).collect::<Vec<_>>()
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn viewport_queries_restyle_rules_generated_content_and_class_dependencies() {
    let mut d = Document::from_html(
        "queries.html",
        r"<style>
        html {font-size:40px} #c {width:10px;height:10px}
        @media screen and (min-width:40em) {
            @supports (display:grid) {
                #c {width:30px} .active #c {width:50px}
                #c::before {content:'Wide';color:red}
                @media (orientation:portrait) {#c {height:25px}}
            }
        }
        @media (width < 640px) {#c {width:20px}}
        </style><div id='p'><div id='c'></div></div>",
    );
    let c = d.element_by_id("c").unwrap();
    let p = d.element_by_id("p").unwrap();
    for (w, h, expected) in [(800.0, 600.0, 30.0), (639.5, 600.0, 20.0), (640.0, 900.0, 30.0)] {
        resize(&mut d, w, h);
        assert_eq!(d.element_rect(c).unwrap().w, expected);
    }
    assert_eq!(d.element_rect(c).unwrap().h, 25.0);
    d.set_class(p, "active", true);
    resize(&mut d, 640.0, 900.0);
    assert_eq!(d.element_rect(c).unwrap().w, 50.0);
    resize(&mut d, 400.0, 900.0);
    d.set_class(p, "active", false);
    resize(&mut d, 400.0, 900.0);
    resize(&mut d, 800.0, 600.0);
    assert_eq!(d.element_rect(c).unwrap().w, 30.0);
    // An aside frame at another size must not poison the retained index.
    d.frame(Viewport {
        width: 300.0,
        height: 600.0,
        auto_height: false,
    });
    d.set_class(p, "active", true);
    resize(&mut d, 800.0, 600.0);
    assert_eq!(d.element_rect(c).unwrap().w, 50.0);
}

#[test]
fn conditional_layer_declarations_reorder_across_sheets_and_keyframes_follow() {
    let mut d = Document::from_html("layers.html", "<div id='c'></div>");
    let c = d.element_by_id("c").unwrap();
    d.set_stylesheet(
        "order",
        "@media (width >= 600px) {@layer base, theme;} @layer theme, base;",
    );
    d.set_stylesheet(
        "rules",
        r"
        @layer base {#c {width:20px;height:10px;animation:fade 2s infinite}
            @keyframes fade {from {opacity:.2} to {opacity:1}}}
        @layer theme {#c {width:40px}
            @keyframes fade {from {opacity:.6} to {opacity:1}}}
    ",
    );
    for (w, expected, opacity) in [(800.0, 40.0, 0.6), (400.0, 20.0, 0.2), (900.0, 40.0, 0.6)] {
        resize(&mut d, w, 600.0);
        assert_eq!(d.element_rect(c).unwrap().w, expected);
        assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(opacity));
    }
    d.set_stylesheet(
        "order",
        "@media (width >= 600px) {@layer theme, base;} @layer base, theme;",
    );
    resize(&mut d, 900.0, 600.0);
    assert_eq!(d.element_rect(c).unwrap().w, 20.0);
}

#[test]
fn entering_and_leaving_query_keyframes_preserves_named_animation_lifecycle() {
    let mut d = Document::from_html(
        "animations.html",
        r"<style>
        #c {width:20px;height:20px;animation:fade 2s linear infinite}
        @media (width >= 600px) {@keyframes fade {from {opacity:.2} to {opacity:1}}}
        </style><div id='c'></div>",
    );
    resize(&mut d, 400.0, 600.0);
    assert!(d.transitions().is_empty());
    resize(&mut d, 800.0, 600.0);
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    resize(&mut d, 400.0, 600.0);
    assert!(d.transitions().is_empty());
}

#[test]
fn breakpoint_changes_start_transitions_instead_of_replacing_the_frame() {
    let mut d = Document::from_html(
        "transition.html",
        r"<style>
        #c {width:20px;height:20px;opacity:.2;transition:opacity 2s linear}
        @media (min-width:600px) {#c {opacity:1}}
        </style><div id='c'></div>",
    );
    resize(&mut d, 400.0, 600.0);
    resize(&mut d, 800.0, 600.0);
    assert_eq!(d.transitions().len(), 1);
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    d.set_time(1.0);
    resize(&mut d, 800.0, 600.0);
    assert_eq!(d.transitions()[0].at(1.0), AnimatedValue::Opacity(0.6));
}

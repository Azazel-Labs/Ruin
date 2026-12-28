use super::*;
use crate::style::transition::AnimatedValue;

#[test]
fn layer_order_changes_rebuild_styles_and_keyframes_like_a_fresh_frame() {
    let mut doc = Document::from_html("layers.html", "<div id='c'></div>");
    let c = doc.element_by_id("c").unwrap();
    doc.set_stylesheet("order", "@layer base, theme;");
    doc.set_stylesheet(
        "rules",
        r"
        @layer base {#c {width:20px; height:10px; background:red; animation:fade 2s linear infinite}
            @keyframes fade {from {opacity:0} to {opacity:1}}}
        @layer theme {#c {width:40px;background:green}
            #c.reset {width:revert-layer;background:revert-layer}
            @keyframes fade {from {opacity:.5} to {opacity:1}}}
    ",
    );
    step(&mut doc, |_| {});
    assert_eq!(doc.element_rect(c).unwrap().w, 40.0);
    assert_eq!(doc.transitions()[0].at(0.0), AnimatedValue::Opacity(0.5));
    step(&mut doc, |d| {
        d.set_class(c, "reset", true);
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 20.0);
    step(&mut doc, |d| {
        d.set_class(c, "reset", false);
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 40.0);
    step(&mut doc, |d| d.set_stylesheet("order", "@layer theme, base;"));
    assert_eq!(doc.element_rect(c).unwrap().w, 20.0);
    assert_eq!(doc.transitions()[0].at(0.0), AnimatedValue::Opacity(0.0));
    step(&mut doc, |d| d.set_stylesheet("order", "@layer base, theme;"));
    assert_eq!(doc.element_rect(c).unwrap().w, 40.0);
    assert_eq!(doc.transitions()[0].at(0.0), AnimatedValue::Opacity(0.5));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn important_layer_rollback_blocks_animation_and_reveals_normal_lower_layer() {
    let mut doc = Document::from_html(
        "rollback.html",
        r"<style>
        @layer base, theme;
        @layer base {#c {opacity:.4}}
        @layer theme {#c {opacity:revert-layer!important}}
        #c {width:20px;height:20px;background:red;animation:fade 2s infinite}
        @keyframes fade {from {opacity:0} to {opacity:1}}
        </style><div id='c'></div>",
    );
    for time in [0.0, 0.5, 1.0] {
        step(&mut doc, |d| d.set_time(time));
        assert!(doc.transitions().is_empty());
        let c = doc.element_by_id("c").unwrap();
        assert_eq!(doc.current().unwrap().styles.get(c).unwrap().opacity, 0.4);
    }
}

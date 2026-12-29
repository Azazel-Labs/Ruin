use super::*;
use crate::style::transition::AnimatedValue;

#[test]
fn replacing_feature_queries_rebuilds_layers_animations_and_live_dependencies() {
    let mut doc = Document::from_html("supports.html", "<div id='c'></div>");
    let c = doc.element_by_id("c").unwrap();
    doc.set_stylesheet("order", "@supports (display:run-in) {@layer theme, base;}");
    doc.set_stylesheet(
        "rules",
        r"
        @supports (display:grid) {
            @layer base {#c {width:20px;height:10px;animation:fade 2s linear infinite}
                @keyframes fade {from {opacity:.2} to {opacity:1}}}
            @layer theme {#c {width:40px}
                @keyframes fade {from {opacity:.6} to {opacity:1}}}
            #c.changed {width:60px}
        }
    ",
    );
    step(&mut doc, |_| {});
    assert_eq!(doc.element_rect(c).unwrap().w, 40.0);
    assert_eq!(doc.transitions()[0].at(0.0), AnimatedValue::Opacity(0.6));
    step(&mut doc, |d| {
        d.set_stylesheet("order", "@supports (display:grid) {@layer theme, base;}")
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 20.0);
    assert_eq!(doc.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    step(&mut doc, |d| {
        d.set_class(c, "changed", true);
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 60.0);
    step(&mut doc, |d| {
        d.set_stylesheet(
            "rules",
            "@supports (display:run-in) {#c.changed{width:90px}} #c{width:17px}",
        )
    });
    assert_eq!(doc.element_rect(c).unwrap().w, 17.0);
    assert!(doc.transitions().is_empty());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

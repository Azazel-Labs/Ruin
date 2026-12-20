//! `vector-effect: non-scaling-stroke`: an outline as wide as it says on the page, however its svg is scaled.

use super::*;

const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

/// A 2-unit line across a 100x60 svg whose viewBox scales it 4 times, with `extra` on the line.
fn page(extra: &str) -> String {
    format!(
        r#"<html><head><style>body{{margin:0;background:white}} .thin{{vector-effect:non-scaling-stroke}}</style></head>
        <body><svg width="100" height="60" viewBox="0 0 25 15"><line id="l" x1="5" y1="5" x2="20" y2="5" stroke="black"
        stroke-width="2" {extra}/></svg></body></html>"#
    )
}

/// The red of the pixel at `x`, `y`.
fn red(doc: &mut Document, x: u32, y: u32) -> u8 {
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    image.pixels[4 * (y * image.width + x) as usize]
}

#[test]
fn a_non_scaling_stroke_keeps_its_width_on_the_page_and_where_its_hit() {
    let mut scaled = Document::from_html("a.html", &page(""));
    let mut thin = Document::from_html("b.html", &page(r#"vector-effect="non-scaling-stroke""#));
    // The line is at y 20 on the page: 8px wide scaled, 2px not.
    assert!(red(&mut scaled, 50, 17) < 50);
    assert!(red(&mut thin, 50, 17) > 200);
    assert!(red(&mut thin, 50, 20) < 100);
    let (a, b) = (scaled.element_by_id("l"), thin.element_by_id("l"));
    assert_eq!(scaled.hit_test(50.0, 17.0), a);
    assert_ne!(thin.hit_test(50.0, 17.0), b);
    assert_eq!(thin.hit_test(50.0, 20.0), b);
}

#[test]
fn a_rule_turns_it_on_and_off_live() {
    let mut doc = Document::from_html("a.html", &page(r#"stroke-dasharray="2 2""#));
    doc.frame(VP);
    let l = doc.element_by_id("l").unwrap();
    for class in ["thin", "", "thin"] {
        doc.set_attr(l, "class", Some(class));
        doc.update(VP);
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list, "class {class:?}");
    }
    assert!(red(&mut doc, 50, 17) > 200, "thin");
    // Dashes 2px long on the page: 20 to 22 drawn, 22 to 24 not.
    assert!(red(&mut doc, 21, 20) < 100);
    assert!(red(&mut doc, 23, 20) > 200);
}

#[test]
fn other_effects_are_errors() {
    for value in ["non-scaling-size", "fixed-position", "none none"] {
        let doc = Document::from_html(
            "a.html",
            &format!("<html><head><style>line{{vector-effect:{value}}}</style></head><body></body></html>"),
        );
        assert!(
            doc.diagnostics().iter().any(|d| d.severity == Severity::Error),
            "`{value}` is an error"
        );
    }
}

#[test]
fn a_gradient_stroke_stays_where_it_was() {
    let gradient = r#"<linearGradient id="g" gradientUnits="userSpaceOnUse" x1="5" x2="20"><stop stop-color="red"/>
        <stop offset="1" stop-color="blue"/></linearGradient>"#;
    for extra in ["", r#"vector-effect="non-scaling-stroke""#] {
        let html = page(&format!(r#"stroke="url(#g)" {extra}"#)).replacen("<line", &format!("{gradient}<line"), 1);
        let html = html.replacen(r#"stroke="black""#, "", 1);
        let mut doc = Document::from_html("a.html", &html);
        doc.update(VP);
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        let at = |x: u32| &image.pixels[4 * (20 * image.width + x) as usize..][..3];
        assert!(
            at(22)[0] > 200 && at(22)[2] < 60,
            "red at the start, {extra:?}: {:?}",
            at(22)
        );
        assert!(
            at(78)[2] > 200 && at(78)[0] < 60,
            "blue at the end, {extra:?}: {:?}",
            at(78)
        );
    }
}

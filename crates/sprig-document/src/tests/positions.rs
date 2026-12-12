use super::*;

const PAGE: &str = r#"<html><head><style>
html {font-size:16px} body {margin:0;background:white;font-size:10px}
#stage {--pos:left top;display:flex;flex-wrap:wrap;width:300px}
.tile {width:100px;height:80px}
.bg {background:linear-gradient(to right,red 50%,blue 50%) var(--pos) / 20px 10px no-repeat}
.pic {object-fit:none;object-position:var(--pos);image-rendering:pixelated}
.rad {background:radial-gradient(circle at var(--pos),red 10px,blue 10px)}
.conic {background:conic-gradient(at var(--pos),red 25%,blue 0)}
.circle {background:red;clip-path:circle(20px at var(--pos))}
.ellipse {background:blue;clip-path:ellipse(20px 10px at var(--pos))}
</style></head><body><div id="stage"><div class="tile bg"></div><img class="tile pic" src="dot">
<div class="tile rad"></div><div class="tile conic"></div><div class="tile circle"></div><div class="tile ellipse"></div>
</div></body></html>"#;

fn page() -> Document {
    let mut doc = Document::from_html("positions.html", PAGE);
    doc.set_image(
        "dot",
        Arc::new(sprig_image::Image::from_rgba8(20, 10, [255, 0, 0, 255].repeat(200)).unwrap()),
    );
    doc
}
#[test]
fn edge_positions_match_normalized_positions_across_live_paint_consumers() {
    let mut doc = page();
    let mut reference = page();
    let stage = doc.element_by_id("stage").unwrap();
    let other = reference.element_by_id("stage").unwrap();
    for (edge, normalized) in [
        ("right 10px bottom 5px", "calc(100% - 10px) calc(100% - 5px)"),
        ("bottom -5px left 12px", "12px calc(100% + 5px)"),
        ("right 20% top 15%", "80% 15%"),
        ("right 2em bottom 1rem", "calc(100% - 2em) calc(100% - 1rem)"),
        (
            "right min(10%, 30px) bottom clamp(1px, 5%, 20px)",
            "calc(100% - min(10%, 30px)) calc(100% - clamp(1px, 5%, 20px))",
        ),
        ("center left", "0% 50%"),
        (
            "right calc(10% + 2px) bottom calc(1em + 5px)",
            "calc(90% - 2px) calc(100% - 1em - 5px)",
        ),
    ] {
        let style = format!("--pos:{edge}");
        step(&mut doc, |d| {
            d.set_attr(stage, "style", Some(&style));
        });
        let style = format!("--pos:{normalized}");
        step(&mut reference, |d| {
            d.set_attr(other, "style", Some(&style));
        });
        assert!(doc.diagnostics().is_empty(), "{edge}: {:?}", doc.diagnostics());
        let live = doc.current().unwrap().clone();
        let expected = reference.current().unwrap().clone();
        for scale in [1.0, 2.0] {
            assert_eq!(
                doc.render(&live, scale).pixels,
                reference.render(&expected, scale).pixels,
                "{edge} at {scale}"
            );
        }
    }
    // Relative units recompute after inherited font-size changes, without a new position parse.
    step(&mut doc, |d| {
        d.set_attr(stage, "style", Some("font-size:20px;--pos:right 2em bottom 1rem"));
    });
    step(&mut reference, |d| {
        d.set_attr(
            other,
            "style",
            Some("font-size:20px;--pos:calc(100% - 40px) calc(100% - 16px)"),
        );
    });
    let a = doc.current().unwrap().clone();
    let b = reference.current().unwrap().clone();
    assert_eq!(doc.render(&a, 1.0).pixels, reference.render(&b, 1.0).pixels);
}

#[test]
fn background_three_component_offsets_use_remaining_space() {
    let html = "<body style='margin:0;background:white'><div id='b' style='width:100px;height:80px;background:linear-gradient(red,red) right 10px bottom / 20px 10px no-repeat'></div></body>";
    let mut doc = Document::from_html("three.html", html);
    doc.update(viewport());
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    assert_eq!(image.pixel(75, 75), [255, 0, 0, 255]);
    assert_eq!(image.pixel(65, 75), [255, 255, 255, 255]);
    assert_eq!(image.pixel(95, 75), [255, 255, 255, 255]);
    let b = doc.element_by_id("b").unwrap();
    step(&mut doc, |d| {
        d.set_attr(
            b,
            "style",
            Some("width:100px;height:80px;background:linear-gradient(red,red) center bottom 5px / 20px 10px no-repeat"),
        );
    });
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    assert_eq!(image.pixel(45, 70), [255, 0, 0, 255]);
    assert_eq!(image.pixel(45, 78), [255, 255, 255, 255]);
}

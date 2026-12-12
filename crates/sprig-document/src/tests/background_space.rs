use super::*;

#[test]
fn spaced_background_pixels_follow_edges_fallback_and_live_size_changes() {
    for source in ["linear-gradient(red,red)", "url(tile)"] {
        let mut doc = Document::from_html(
            "space.html",
            "<body style='margin:0;background:white'><div id='b'></div></body>",
        );
        doc.set_image(
            "tile",
            Arc::new(sprig_image::Image::from_rgba8(4, 4, [255, 0, 0, 255].repeat(16)).unwrap()),
        );
        let b = doc.element_by_id("b").unwrap();
        for (width, size, repeat, origin, stride) in [
            (100, 30, "space no-repeat", 0, 35),
            (100, 40, "space no-repeat", 0, 60),
            (100, 60, "space no-repeat", 40, 0),
            (100, 120, "space no-repeat", -20, 0),
            (90, 30, "space no-repeat", 0, 30),
            (100, 30, "no-repeat", 70, 0),
        ] {
            let css = format!("width:{width}px;height:30px;background:{source} right top / {size}px 30px {repeat}");
            step(&mut doc, |d| {
                d.set_attr(b, "style", Some(&css));
            });
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let frame = doc.current().unwrap().clone();
            for scale in [1.0, 2.0] {
                let image = doc.render(&frame, scale);
                for x in 0..width {
                    let dx: i32 = x - origin;
                    let red = if stride > 0 {
                        dx.rem_euclid(stride) < size
                    } else {
                        (0..size).contains(&dx)
                    };
                    let want = if red { [255, 0, 0, 255] } else { [255; 4] };
                    assert_eq!(
                        image.pixel((x as f32 * scale) as u32, (15.0 * scale) as u32),
                        want,
                        "{css}, x={x}, scale={scale}"
                    );
                }
            }
        }
    }
}

#[test]
fn spacing_survives_layers_gradients_transforms_and_narrow_repeating_stops() {
    let html = r#"<style>body{margin:0;background:white} #b{width:103px;height:79px;
        background-size:30px 22px;background-repeat:space;border:7px solid #0004;border-radius:12px}
        </style><div id='b'></div>"#;
    let mut doc = Document::from_html("layers.html", html);
    let b = doc.element_by_id("b").unwrap();
    for image in [
        "linear-gradient(red,blue)",
        "radial-gradient(red,blue)",
        "conic-gradient(red,blue)",
        "repeating-linear-gradient(red 0px,blue 0.00001px)",
        "linear-gradient(red,blue),radial-gradient(white,green)",
    ] {
        for transform in ["none", "translate(2.5px,3.25px)", "rotate(9deg) scale(1.3,.7)"] {
            step(&mut doc, |d| {
                d.set_attr(
                    b,
                    "style",
                    Some(&format!("background-image:{image};transform:{transform}")),
                );
            });
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let live = doc.current().unwrap().clone();
            let fresh = doc.frame(viewport());
            for scale in [1.0, 2.0] {
                assert_eq!(doc.render(&live, scale).pixels, doc.render(&fresh, scale).pixels);
            }
        }
    }
}

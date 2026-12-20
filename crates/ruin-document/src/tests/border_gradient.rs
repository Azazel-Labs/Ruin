use super::*;

const GRADIENTS: &[&str] = &[
    "linear-gradient(47deg,red,#00f8)",
    "radial-gradient(ellipse at 30% 70%,red,blue)",
    "conic-gradient(from 20deg at 40% 60%,red,blue,red)",
    "repeating-linear-gradient(30deg,red 0px,blue 9px)",
    "repeating-radial-gradient(red 0px,blue 8px)",
    "repeating-conic-gradient(red 0deg,blue 35deg)",
];

#[test]
fn differently_scaled_slices_share_exact_destination_edges() {
    let mut doc = Document::from_html(
        "seams.html",
        "<style>body{margin:0;padding:12px;background:white}#b{box-sizing:border-box;width:101.5px;height:65.25px;border:7px solid black;border-image:linear-gradient(red,red) 12.5% fill / 7px}</style><body><div id='b'></div></body>",
    );
    let b = doc.element_by_id("b").unwrap();
    let vp = Viewport {
        width: 140.0,
        height: 100.0,
        auto_height: false,
    };
    for css in [
        "",
        "border-image-width:3px 12px 8px 5px",
        "border-image-width:10.5px;border-image-repeat:round",
    ] {
        doc.set_attr(b, "style", Some(css));
        let frame = doc.frame(vp);
        for scale in [1.0, 1.5, 2.0] {
            let image = doc.render(&frame, scale);
            for y in (13.0 * scale) as u32..(76.0 * scale) as u32 {
                for x in (13.0 * scale) as u32..(112.0 * scale) as u32 {
                    assert_eq!(image.pixel(x, y), [255, 0, 0, 255], "{css}, {x},{y} at {scale}");
                }
            }
        }
    }
}

#[test]
fn unsqueezed_gradient_slices_match_the_original_gradient_without_seams() {
    let vp = Viewport {
        width: 140.0,
        height: 100.0,
        auto_height: false,
    };
    for source in GRADIENTS {
        for (width, height, slice) in [(100.0, 60.0, 10.0), (100.5, 60.25, 10.5)] {
            let page = |style: &str| {
                format!(
                    "<style>body{{margin:0;padding:12px;background:white}}#b{{box-sizing:border-box;width:{width}px;height:{height}px;{style}}}</style><body><div id='b'></div></body>"
                )
            };
            let mut doc = Document::from_html(
                "border.html",
                &page(&format!("border-image:{source} {slice} / {slice}px")),
            );
            let mut reference = Document::from_html("background.html", &page(&format!("background:{source}")));
            let actual = doc.frame(vp);
            let want = reference.frame(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            for scale in [1.0, 2.0] {
                let a = doc.render(&actual, scale);
                let b = reference.render(&want, scale);
                for y in 13 * (scale as u32)..((11.0 + height) * scale) as u32 {
                    for x in 13 * (scale as u32)..((11.0 + width) * scale) as u32 {
                        let px = (x as f32 + 0.5) / scale - 12.0;
                        let py = (y as f32 + 0.5) / scale - 12.0;
                        // Compare interiors of the rim, including corner/edge joins.
                        if px < slice - 1.0 || px > width - slice + 1.0 || py < slice - 1.0 || py > height - slice + 1.0
                        {
                            let (a, b) = (a.pixel(x, y), b.pixel(x, y));
                            assert!(
                                a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2),
                                "{source} size={width}x{height} scale={scale} pixel={x},{y}: {a:?} != {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn gradient_border_sources_and_live_geometry_match_a_fresh_frame() {
    let mut doc = Document::from_html(
        "live.html",
        "<style>body{margin:0;padding:12px;background:white}#b{box-sizing:border-box;width:141.5px;height:89.25px;border:7px solid black;color:red}</style><body><div id='b'></div></body>",
    );
    let b = doc.element_by_id("b").unwrap();
    for source in GRADIENTS.iter().copied().chain(["linear-gradient(currentColor,white)"]) {
        for css in [
            "12.5% fill / 5px 9px 11px 3px / 2px stretch",
            "15 fill / auto / 1 round repeat",
            "35% fill / 8px space",
            "80% / 10px",
        ] {
            step(&mut doc, |d| {
                d.set_attr(
                    b,
                    "style",
                    Some(&format!("border-image:{source} {css};transform:rotate(7deg)")),
                );
            });
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let live = doc.current().unwrap().clone();
            let fresh = doc.frame(viewport());
            for scale in [1.0, 1.5] {
                assert_eq!(
                    doc.render(&live, scale).pixels,
                    doc.render(&fresh, scale).pixels,
                    "{source} {css}"
                );
            }
        }
    }
    for css in [
        "border-image:linear-gradient(currentColor,white) 20% fill / auto;color:blue",
        "border-image:linear-gradient(currentColor,white) 20% fill / auto;color:green;image-tint:#ff88",
        "border-image:none",
        "border-image:conic-gradient(red,blue) 10 fill / 8px space",
    ] {
        step(&mut doc, |d| {
            d.set_attr(b, "style", Some(css));
        });
        let live = doc.current().unwrap().clone();
        let fresh = doc.frame(viewport());
        assert_eq!(doc.render(&live, 1.5).pixels, doc.render(&fresh, 1.5).pixels, "{css}");
    }
}

#[test]
fn gradient_auto_width_uses_the_border_without_natural_dimensions() {
    let page = |width: &str| {
        format!(
            "<style>body{{margin:0;padding:12px}}#b{{box-sizing:border-box;width:101.5px;height:65.25px;border-style:solid;border-width:3px 7px 11px 5px;border-image:linear-gradient(35deg,red,blue) 12.5% fill / {width} / 2px space}}</style><body><div id='b'></div></body>"
        )
    };
    let mut auto = Document::from_html("auto.html", &page("auto"));
    let mut explicit = Document::from_html("explicit.html", &page("3px 7px 11px 5px"));
    let a = auto.frame(viewport());
    let b = explicit.frame(viewport());
    for scale in [1.0, 1.5, 2.0] {
        assert_eq!(auto.render(&a, scale).pixels, explicit.render(&b, scale).pixels);
    }
}

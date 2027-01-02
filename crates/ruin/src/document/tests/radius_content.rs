use super::*;

#[test]
fn animated_seam_underlays_match_independent_static_corners() {
    let vp = Viewport {
        width: 180.0,
        height: 130.0,
        auto_height: false,
    };
    for (parent, child) in [
        ("overflow:hidden", "width:52px;height:50px"),
        ("overflow:hidden", "width:100px;height:12px"),
        ("", "width:100px;height:50px;border-radius:9px 20px 5px 0"),
        ("border-width:3px 7px 5px 9px;overflow:hidden", "width:52px;height:50px"),
        ("transform:rotate(13deg);overflow:hidden", "width:120px;height:70px"),
        (
            "transform:scale(.8,1.2);overflow:hidden",
            "width:60px;height:50px;border-radius:8px",
        ),
    ] {
        let html = format!(
            r#"<html><head><style>
            body {{margin:22px;background:white}}
            #p {{width:100px;height:50px;border:4px solid #143578;background:#e9be3a;{parent};
                animation:round 1s linear both}}
            #c {{background:#dc2648;{child}}}
            @keyframes round {{from {{border-radius:0}} to {{border-radius:70% 40% 60% 20%}}}}
            </style></head><body><div id='p'><div id='c'></div></div></body></html>"#
        );
        let mut doc = Document::from_html("radius-seam.html", &html);
        doc.update(vp);
        assert!(
            doc.current()
                .unwrap()
                .display_list
                .cmds
                .iter()
                .any(|c| matches!(c, Cmd::SeamUnderlay(_)))
        );
        for time in [0.0, 0.1, 0.25, 0.5, 0.75, 1.0] {
            doc.set_time(time);
            assert_eq!(doc.update(vp), Damage::None);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(vp).display_list);
            let mut still = Document::from_html("static-seam.html", &html);
            still.set_attr(
                still.element_by_id("p").unwrap(),
                "style",
                Some(&format!(
                    "animation:none;border-radius:{}% {}% {}% {}%",
                    time * 70.0,
                    time * 40.0,
                    time * 60.0,
                    time * 20.0
                )),
            );
            let expected = still.frame(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
            for scale in [1.0, 1.5, 2.0] {
                let actual = doc.render(&frame, scale);
                let expected = still.render(&expected, scale);
                let error = actual
                    .pixels
                    .iter()
                    .zip(&expected.pixels)
                    .map(|(a, b)| a.abs_diff(*b))
                    .max()
                    .unwrap_or(0);
                // An ellipse's corners are kept to a 64th of a pixel, at both ends, between them and scaled.
                assert!(
                    error <= 8,
                    "{parent}; {child} at {time}, scale {scale}: maximum channel error {error}"
                );
            }
        }
    }
}

#[test]
fn radius_animation_clips_partial_images_at_the_content_edge() {
    let image = Arc::new(image::Image::from_rgba8(4, 2, [220, 40, 10, 255].repeat(8)).unwrap());
    let vp = Viewport {
        width: 110.0,
        height: 110.0,
        auto_height: false,
    };
    for (element, extra) in [
        (
            "<img id='p' src='tile.png'>",
            "object-fit:contain;object-position:0% 0%",
        ),
        ("<img id='p' src='tile.png'>", "object-fit:none;object-position:0% 0%"),
        ("<img id='p' src='tile.png'>", "object-fit:cover"),
        (
            "<div id='p'></div>",
            "background-image:url(tile.png);background-size:45px 35px;background-repeat:no-repeat",
        ),
        ("<div id='p'></div>", "border-image:url(tile.png) 1 fill / 6px"),
    ] {
        let html = format!(
            r#"<html><head><style>
            body {{margin:8px;background:white}}
            #p {{display:block;width:70px;height:70px;padding:3px;border:2px solid blue;{extra};
                animation:round 1s linear both}}
            @keyframes round {{from {{border-radius:0}} to {{border-radius:35px}}}}
            </style></head><body>{element}</body></html>"#
        );
        let mut doc = Document::from_html("radius-image.html", &html);
        doc.set_image("tile.png", image.clone());
        doc.update(vp);
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            doc.set_time(t);
            assert_eq!(doc.update(vp), Damage::None);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(vp).display_list);
            let mut still = Document::from_html("still.html", &html);
            still.set_image("tile.png", image.clone());
            still.set_attr(
                still.element_by_id("p").unwrap(),
                "style",
                Some(&format!("animation:none;border-radius:{}px", t * 35.0)),
            );
            let expected = still.frame(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
            for scale in [1.0, 1.5] {
                let actual = doc.render(&frame, scale);
                let expected = still.render(&expected, scale);
                let error = actual
                    .pixels
                    .iter()
                    .zip(&expected.pixels)
                    .map(|(a, b)| a.abs_diff(*b))
                    .max()
                    .unwrap_or(0);
                assert!(
                    error <= 1,
                    "{extra} at {t}, scale {scale}: maximum channel error {error}"
                );
            }
        }
    }
}

#[test]
fn radius_animation_leaves_vector_viewports_and_inline_border_images_alone() {
    const LOTTIE: &str = r#"{"v":"5.7.0","fr":10,"ip":0,"op":10,"w":100,"h":100,"layers":[
        {"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{},"shapes":[
        {"ty":"rc","p":{"a":0,"k":[50,50]},"s":{"a":0,"k":[100,100]},"r":{"a":0,"k":0}},
        {"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100},"r":1}]}]}"#;
    let image = Arc::new(image::Image::from_rgba8(4, 4, [20, 80, 220, 255].repeat(16)).unwrap());
    let vp = Viewport {
        width: 120.0,
        height: 120.0,
        auto_height: false,
    };
    for element in [
        "<lottie id='p' src='square.json' loop></lottie>",
        "<svg id='p' viewBox='0 0 100 100'><rect width='100' height='100' fill='red'/></svg>",
        "<span id='p' style='border-image:url(tile.png) 1 fill / 6px'>Words wrapping over several lines</span>",
    ] {
        let html = format!(
            r#"<html><head><style>
            body {{margin:8px;background:white;width:95px}}
            #p {{width:80px;height:80px;border:2px solid blue;animation:round 1s linear both}}
            @keyframes round {{from {{border-radius:0}} to {{border-radius:35px}}}}
            </style></head><body>{element}</body></html>"#
        );
        let make = || {
            let mut doc = Document::from_html("radius-content.html", &html);
            doc.set_image("tile.png", image.clone());
            doc.set_animation("square.json", LOTTIE).unwrap();
            doc
        };
        let mut doc = make();
        doc.update(vp);
        for time in [0.0, 0.25, 0.5, 0.75] {
            doc.set_time(time);
            doc.update(vp);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(vp).display_list);
            let mut still = make();
            still.set_time(time);
            still.set_stylesheet(
                "static.css",
                &format!("#p {{animation:none;border-radius:{}px}}", time * 35.0),
            );
            let expected = still.frame(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
            assert!(
                doc.render(&frame, 1.5) == still.render(&expected, 1.5),
                "{element} at {time}"
            );
        }
    }
}

/// A box that holds two things or more draws in coordinates of its own.
#[test]
fn corners_that_move_are_alike_wherever_a_box_is_and_whatever_it_holds() {
    let vp = Viewport {
        width: 260.0,
        height: 180.0,
        auto_height: false,
    };
    let parts = [
        "border: 3px solid #a63; outline: 2px solid #6a3",
        "box-shadow: 0 3px 6px #000",
        "box-shadow: inset 0 2px 4px #fff",
    ];
    for part in parts {
        for holds in [
            "<p>One</p>",
            "<h3>One</h3><p>and two</p>",
            "<a><p>One in a link</p></a>",
            "<a>One<p>and two in a link</p></a>",
            "<div class='card'><i></i><i></i></div><p>Two</p>",
        ] {
            let page = |radius: &str| {
                format!(
                    r#"<html><head><style>
                body {{ margin: 60px 0 0 90px; background: #123; color: #eef; font: 14px Inter }}
                .card {{ width: 120px; padding: 10px; background: #345; {part}; {radius} }}
                @keyframes k {{ from {{ border-radius: 0 }} to {{ border-radius: 40px }} }}
                </style></head><body><div class="card">{holds}</div></body></html>"#
                )
            };
            let mut doc = Document::from_html("cards.html", &page("animation: k 1s linear both"));
            doc.update(vp);
            for time in [0.25, 0.5, 1.0] {
                doc.set_time(time);
                doc.update(vp);
                let frame = doc.current().unwrap().clone();
                assert_eq!(frame.display_list, doc.frame(vp).display_list);
                let mut still = Document::from_html("cards.html", &page(&format!("border-radius: {}px", time * 40.0)));
                let expected = still.frame(vp);
                let (moving, expected) = (doc.render(&frame, 2.0), still.render(&expected, 2.0));
                let error = (moving.pixels.iter().zip(&expected.pixels))
                    .map(|(a, b)| a.abs_diff(*b))
                    .max();
                assert!(error <= Some(8), "{part}, {holds} at {time}: {error:?}");
            }
        }
    }
}

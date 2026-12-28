//! `shape-outside`: lines beside a float with a shape start and end where Chrome's do, and where CSS has them where
//! Chrome doesn't, and an update lays them out as a fresh frame does.

use super::*;

const PAGE: &str = include_str!("../../../../../docs/fixtures/shape-outside-oracle.html");
const ORACLE: &str = include_str!("../../../../../docs/fixtures/shape-outside-oracle.txt");

const WIDE: Viewport = Viewport {
    width: 800.0,
    height: 600.0,
    auto_height: false,
};

/// The page's cases: each a name, the float's side and its style, the block's style and another float's.
fn cases() -> impl Iterator<Item = [&'static str; 5]> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("  ['")?.strip_suffix("'],"))
        .map(|l| {
            let mut parts = l.split("', '");
            std::array::from_fn(|_| parts.next().unwrap_or_default())
        })
}

fn page(side: &str, float: &str, block: &str, second: &str) -> Document {
    page_with(side, float, block, second, 0)
}

/// [`page`], its float after so many of the text's words, or before the text.
fn page_with(side: &str, float: &str, block: &str, second: &str, after: usize) -> Document {
    let float = float.replace('"', "'");
    let second = match second {
        "" => String::new(),
        style => format!("<div style=\"{style}\"></div>"),
    };
    let float = format!("<span id=\"f\" class=\"f\" style=\"float: {side}; {float}\"></span>");
    let words = |n: usize| "x ".repeat(n);
    let text = match after {
        0 => format!("{float}{second}<p>{}</p>", words(60).trim_end()),
        n => format!("<p>{}{float}{}</p>", words(n), words(60 - n).trim_end()),
    };
    let mut doc = Document::from_html(
        "shape.html",
        &format!(
            "<html><head><style>
             body {{ margin: 0 }}
             .case {{ width: 300px; font: 10px/20px Ahem }}
             .f {{ width: 100px; height: 100px }}
             p {{ margin: 0 }}
             </style></head><body>
             <div class=\"case\" style=\"text-align: {side}; {block}\">{text}</div></body></html>"
        ),
    );
    assert!(doc.diagnostics().is_empty(), "{float}: {:?}", doc.diagnostics());
    doc.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default(),
    );
    doc.set_image("steps.png", steps());
    doc.load_image("kite.svg", KITE).unwrap();
    doc
}

/// The oracle's `kite.svg`.
const KITE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100" viewBox="0 0 100 100"><path d="M40 0L80 30L40 100L0 30Z"/></svg>"#;

/// The oracle's `steps.png`: opaque, and then half so, 20 pixels further every 20 rows.
fn steps() -> Arc<image::Image> {
    let alpha = |k: usize| {
        let (x, step) = (k % 100, k / 100 / 20 * 20);
        let a = match x {
            x if x < step => 255,
            x if x < step + 20 => 128,
            _ => 0,
        };
        [0, 0, 0, a]
    };
    Arc::new(image::Image::from_rgba8(100, 100, (0..10_000).flat_map(alpha).collect()).unwrap())
}

/// Each line's left and right edges and the top of its letters.
fn lines(doc: &mut Document) -> Vec<[f32; 3]> {
    doc.update(WIDE);
    let frame = doc.current().unwrap();
    assert!(frame.diagnostics.is_empty(), "{:?}", frame.diagnostics);
    let layout = &frame.layout;
    let text = layout.texts.last().unwrap();
    text.paragraph
        .lines
        .iter()
        .map(|l| {
            let words = text.content.text[l.range.clone()].split_whitespace().count();
            let left = text.rect.x + text.shift(l) + text.paragraph.glyphs[l.glyphs.start].x;
            [
                left,
                left + 10.0 * (2 * words - 1) as f32,
                text.rect.y + l.top + (l.height - 10.0) / 2.0,
            ]
        })
        .collect()
}

/// Where Chrome 159 isn't what CSS Shapes says: a box's corners are as round as its border box's whichever box it is,
/// the margin of a shape Chrome draws stops short below it, and an image keeps its own size in a box of another (but an
/// `img`'s), where Firefox stretches it as the standard has it. And the line that a float is met in isn't narrowed by its shape,
/// so its text covers the float. These are the edge of the shape beside each line, by
/// hand.
fn by_the_standard(name: &str) -> Option<&'static [f32]> {
    Some(match name {
        "path-margin" => &[75.0, 75.0, 75.0, 75.0, 0.0],
        // Its corners' radius is 30.
        "padding-box" => &[121.58, 134.58, 135.0, 135.0, 135.0, 135.0, 130.98, 0.0],
        // And 20.
        "content-box" => &[0.0, 124.36, 125.0, 125.0, 125.0, 125.0],
        // 20 + 40 * (1 - 0.5^3), and 10 + 40 * (1 - 0.75^3).
        "margin-box-half-radius" => &[167.43, 177.92, 180.0, 180.0, 180.0, 180.0, 180.0, 177.92, 167.43, 0.0],
        "margin-box-small-radius" => &[177.29, 180.0, 180.0, 180.0, 180.0, 180.0, 180.0, 180.0, 177.29, 0.0],
        // 1.6 wide and 0.6 tall for each pixel, and 0.2 and 0.9.
        "image-stretched" => &[64.0, 128.0, 160.0, 0.0],
        "image-shrunk" => &[8.0, 12.0, 16.0, 20.0, 20.0],
        "in-text" => &[0.0, 90.0, 98.98, 100.0, 98.98, 90.0],
        "in-text-right" => &[10.0, 10.0, 10.0, 10.0, 30.0],
        // Its radii are 35 and 45, and its middle 60 from the float's margin box's edges.
        "in-text-margin" => &[0.0, 76.03, 91.35, 95.0, 95.0, 91.35],
        // In the middle of the box.
        "image-svg-wide" => &[92.0, 105.0, 100.0, 88.0, 77.0, 0.0],
        _ => return None,
    })
}

#[test]
fn lines_go_around_shapes_as_in_chrome() {
    let mut wrong = Vec::new();
    let mut seen = 0;
    for [name, side, float, block, second] in cases() {
        seen += 1;
        let after = if name.starts_with("in-text") { 20 } else { 0 };
        let got = lines(&mut page_with(side, float, block, second, after));
        if let Some(edges) = by_the_standard(name) {
            // An image is blended over up to a pixel as it's stretched.
            let near = if name.starts_with("image") { 1.0 } else { 0.1 };
            let same = edges.iter().zip(&got).all(|(e, g)| (e - g[0]).abs() <= near);
            if !same || got.len() < edges.len() {
                wrong.push(format!("{name}\n  want {edges:?}\n  got  {got:?}"));
            }
            continue;
        }
        let row = ORACLE.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('|'));
        let want: Vec<[f32; 3]> = row
            .unwrap()
            .split('|')
            .map(|l| {
                let mut n = l.split(' ').map(|n| n.parse().unwrap());
                std::array::from_fn(|_| n.next().unwrap())
            })
            .collect();
        // Chrome draws paths and images to pixels, whole ones, to find their edges.
        let drawn = ["path", "shape-", "gradient", "image"]
            .iter()
            .any(|k| name.starts_with(k));
        let near = if drawn { 1.0 } else { 0.1 };
        let same = |a: &[f32; 3], b: &[f32; 3]| {
            (a[0] - b[0]).abs() <= near && (a[1] - b[1]).abs() <= near && (a[2] - b[2]).abs() < 1.0
        };
        if want.len() != got.len() || !want.iter().zip(&got).all(|(a, b)| same(a, b)) {
            wrong.push(format!("{name}\n  want {want:?}\n  got  {got:?}"));
        }
    }
    assert!(seen > 70, "{seen}");
    assert!(
        wrong.is_empty(),
        "{} of {seen} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A float's shape changes with its style, its size, the block's width and the viewport, and the lines beside it with
/// it, as if the page were new.
#[test]
fn an_update_goes_around_the_shape_as_a_fresh_frame_does() {
    let start = "shape-outside: circle(40%)";
    let mut doc = page("left", start, "", "");
    let before = lines(&mut doc);
    let float = doc.element_by_id("f").unwrap();
    let mut last = before.clone();
    for float_style in [
        "shape-outside: circle(20%)",
        "shape-outside: circle(20%); shape-margin: 10px",
        "shape-outside: polygon(0 0, 100% 0, 0 100%)",
        "width: 140px; shape-outside: polygon(0 0, 100% 0, 0 100%)",
        "width: 140px; shape-outside: linear-gradient(90deg, #000, transparent)",
        "width: 140px; shape-outside: linear-gradient(90deg, #000, transparent); shape-image-threshold: 0.5",
        "shape-outside: inset(0 5vw 0 0)",
        "",
        start,
    ] {
        doc.set_attr(float, "style", Some(&format!("float: left; {float_style}")));
        let updated = lines(&mut doc);
        assert_eq!(updated, lines(&mut page("left", float_style, "", "")), "{float_style}");
        assert_ne!(updated, last, "{float_style}");
        last = updated;
    }
    assert_eq!(last, before);
}

/// Lines go around an image once it's loaded, around another set in its place, and around the box when it's gone.
#[test]
fn lines_go_around_an_image_as_it_comes_and_goes() {
    let style = "shape-outside: url(late.png)";
    for float in [
        style.to_string(),
        // From a sheet, beside a generated box.
        String::new(),
    ] {
        let mut doc = page("left", &float, "", "");
        if float.is_empty() {
            doc.set_stylesheet("late.css", &format!("#f {{ {style} }}"));
        }
        assert_eq!(doc.wanted_images(), ["late.png"]);
        let boxed = lines(&mut page("left", "", "", ""));
        assert_eq!(lines(&mut doc), boxed);
        doc.set_image("late.png", steps());
        let stepped = lines(&mut doc);
        assert_eq!(
            stepped,
            lines(&mut page("left", "shape-outside: url(steps.png)", "", ""))
        );
        doc.load_image("late.png", KITE).unwrap();
        let kite = lines(&mut doc);
        assert_eq!(kite, lines(&mut page("left", "shape-outside: url(kite.svg)", "", "")));
        assert_ne!(kite, stepped);
        doc.remove_image("late.png");
        assert_eq!(lines(&mut doc), boxed);
    }
}

/// Floats alike share a shape, and one that isn't like them any more, or whose image is another one, has its own.
#[test]
fn floats_that_shared_a_shape_part() {
    let html = |second: &str, image: &str| {
        let float = |id: &str, style: &str| format!("<p><span id='{id}' class='f' style='{style}'></span>{X}</p>");
        const X: &str = "x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x";
        format!(
            "<html><head><style>
             body {{ margin: 0; width: 300px; font: 10px/20px Ahem }} p {{ margin: 0; display: flow-root }}
             .f {{ float: left; width: 100px; height: 100px; shape-outside: url({image}) }}
             </style></head><body>{}{}</body></html>",
            float("a", ""),
            float("b", second),
        )
    };
    let open = |second: &str, image: &str| {
        let mut doc = Document::from_html("two.html", &html(second, image));
        doc.add_font(
            "Ahem",
            include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
            FaceInfo::default(),
        );
        doc.set_image("steps.png", steps());
        doc.load_image("kite.svg", KITE).unwrap();
        doc
    };
    let edges = |doc: &mut Document| -> Vec<f32> {
        doc.update(WIDE);
        let texts = &doc.current().unwrap().layout.texts;
        (texts.iter())
            .flat_map(|t| t.paragraph.lines.iter().map(|l| l.inset[0]))
            .collect()
    };
    let mut doc = open("", "late.png");
    let boxed = edges(&mut doc);
    doc.set_image("late.png", steps());
    let stepped = edges(&mut doc);
    assert_ne!(stepped, boxed);
    assert_eq!(stepped, edges(&mut open("", "steps.png")));
    doc.load_image("late.png", KITE).unwrap();
    let kite = edges(&mut doc);
    assert_eq!(kite, edges(&mut open("", "kite.svg")));
    let b = doc.element_by_id("b").unwrap();
    for style in [
        "shape-margin: 10px",
        "shape-outside: linear-gradient(90deg, currentcolor 50%, transparent 0)",
        "shape-outside: linear-gradient(90deg, currentcolor 50%, transparent 0); color: transparent",
        "border-radius: 40px; shape-outside: border-box",
        "border-radius: 20px; shape-outside: border-box",
        "height: 60px",
        "",
    ] {
        doc.set_attr(b, "style", Some(style));
        assert_eq!(edges(&mut doc), edges(&mut open(style, "kite.svg")), "{style}");
    }
    assert_eq!(edges(&mut doc), kite);
    doc.remove_image("late.png");
    assert_eq!(edges(&mut doc), boxed);
}

/// Very many images are looked at less closely, and the lines beside those that are already there follow as one more
/// comes or goes.
#[test]
fn a_page_with_one_image_more_is_laid_out_as_a_fresh_one() {
    let page = |shaped: usize| {
        let floats: String = (0..17)
            .map(|k| {
                let shape = match k < shaped {
                    true => "linear-gradient(100deg, #000 33.3%, transparent 0)",
                    false => "none",
                };
                format!(
                    "<div style=\"display: flow-root; height: 1500px\"><i id=\"f{k}\" style=\"shape-outside: {shape}\"></i>{}</div>",
                    "x ".repeat(400)
                )
            })
            .collect();
        let mut doc = Document::from_html(
            "many.html",
            &format!(
                "<html><head><style>body {{ margin: 0; font: 10px/20px Ahem }}
                 i {{ float: left; width: 700px; height: 1400px }}</style></head><body>{floats}<div id=\"hidden\" style=\"display: none\"></div></body></html>"
            ),
        );
        doc.add_font(
            "Ahem",
            include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
            FaceInfo::default(),
        );
        doc
    };
    let edges = |doc: &mut Document| -> Vec<f32> {
        doc.update(WIDE);
        let texts = &doc.current().unwrap().layout.texts;
        (texts.iter())
            .flat_map(|t| t.paragraph.lines.iter().map(|l| l.inset[0]))
            .collect()
    };
    let [few, many] = [16, 17].map(|n| edges(&mut page(n)));
    let first = few.len() / 17;
    assert_ne!(few[..first], many[..first]);
    let mut doc = page(16);
    assert_eq!(edges(&mut doc), few);
    let last = doc.element_by_id("f16").unwrap();
    for _ in 0..2 {
        let shape = "shape-outside: linear-gradient(100deg, #000 33.3%, transparent 0)";
        doc.set_attr(last, "style", Some(shape));
        assert_eq!(edges(&mut doc), many);
        doc.set_attr(last, "style", Some("shape-outside: none"));
        assert_eq!(edges(&mut doc), few);
    }
    // One that's taken out, that floats no more, that isn't shown or that's moved into what isn't counts no more either.
    let fresh = |doc: &mut Document| -> Vec<f32> {
        let texts = &doc.frame(WIDE).layout.texts;
        (texts.iter())
            .flat_map(|t| t.paragraph.lines.iter().map(|l| l.inset[0]))
            .collect()
    };
    type Change = fn(&mut Document, NodeId);
    let changes: [(&str, Change); 5] = [
        ("remove", |doc, n| {
            doc.remove(n).unwrap();
        }),
        ("float", |doc, n| {
            doc.set_attr(n, "style", Some("float: none"));
        }),
        ("display", |doc, n| {
            doc.set_attr(n, "style", Some("display: none"));
        }),
        ("move", |doc, n| {
            let hidden = doc.element_by_id("hidden").unwrap();
            doc.move_node(n, hidden, None).unwrap();
        }),
        ("hide its block", |doc, n| {
            let block = doc.tree().node(n).parent().unwrap();
            doc.set_attr(block, "style", Some("display: none"));
        }),
    ];
    for (what, change) in changes {
        let mut doc = page(17);
        assert_eq!(edges(&mut doc)[..first], many[..first]);
        let last = doc.element_by_id("f16").unwrap();
        change(&mut doc, last);
        let now = edges(&mut doc);
        assert_eq!(now[..first], few[..first], "{what}");
        assert_eq!(now, fresh(&mut doc), "{what}");
    }
}

/// An `img` floats with its own shape, and so does a box made by a style.
#[test]
fn images_and_generated_boxes_have_shapes() {
    for (what, css) in [("<img src=\"steps.png\">", "img"), ("", "p::before")] {
        let mut doc = Document::from_html(
            "img.html",
            &format!(
                "<html><head><style>body {{ margin: 0; width: 300px; font: 10px/20px Ahem }} p {{ margin: 0 }}
                 {css} {{ content: ''; float: left; width: 100px; height: 100px; shape-outside: url(steps.png) }}
                 </style></head><body>{what}<p>{}</p></body></html>",
                vec!["x"; 60].join(" ")
            ),
        );
        doc.add_font(
            "Ahem",
            include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
            FaceInfo::default(),
        );
        doc.update(WIDE);
        doc.set_image("steps.png", steps());
        let want = lines(&mut page("left", "shape-outside: url(steps.png)", "", ""));
        assert_eq!(lines(&mut doc), want, "{css}");
    }
}

/// Other floats, and boxes that hold a formatting context of their own, keep clear of the whole margin box.
#[test]
fn only_lines_go_around_a_shape() {
    let boxes = |shape: &str| {
        let mut doc = Document::from_html(
            "boxes.html",
            &format!(
                "<body style=\"margin: 0\"><div style=\"width: 300px\">
                 <div style=\"float: left; width: 100px; height: 100px; {shape}\"></div>
                 <div id=\"float\" style=\"float: left; width: 50px; height: 20px\"></div>
                 <div id=\"root\" style=\"display: flow-root; height: 20px\"></div>
                 </div></body>"
            ),
        );
        doc.update(WIDE);
        ["float", "root"].map(|id| {
            let node = doc.element_by_id(id).unwrap();
            doc.current()
                .unwrap()
                .layout
                .boxes
                .iter()
                .find(|b| b.node == node)
                .unwrap()
                .rect
        })
    };
    assert_eq!(boxes("shape-outside: circle(10px at 0 0)"), boxes(""));
}

/// The picture an `image-set()` has for the screen is the shape, and another as the page moves to another screen.
#[test]
fn lines_go_around_the_picture_for_the_screen() {
    let set = "shape-outside: image-set('steps.png' 1x, url(kite.svg) 2x, 'no.heic' 3x type('image/heic'))";
    let mut doc = page("left", set, "", "");
    let one = lines(&mut page("left", "shape-outside: url(steps.png)", "", ""));
    let two = lines(&mut page("left", "shape-outside: url(kite.svg)", "", ""));
    assert_eq!(lines(&mut doc), one);
    for (density, want) in [(2.0, &two), (1.0, &one), (3.0, &two)] {
        doc.set_media_resolution(MediaResolution::dppx(density).unwrap());
        assert_eq!(&lines(&mut doc), want, "{density}");
    }
    let mut late = page("left", &set.replace("steps", "late").replace("kite", "later"), "", "");
    assert_eq!(late.wanted_images(), ["late.png", "later.svg"]);
    late.set_media_resolution(MediaResolution::dppx(2.0).unwrap());
    lines(&mut late);
    late.load_image("later.svg", KITE).unwrap();
    assert_eq!(lines(&mut late), two);
}

/// A style can make a float and its shape as big as it likes: the shape is followed less closely then.
#[test]
fn a_shape_of_any_size_is_laid_out_in_good_time() {
    let zigzag: String = (0..5000).map(|k| format!(", {}% {}%", k % 2 * 100, k / 50)).collect();
    let arcs = "A9 9 0 0 1 9 0A9 9 0 0 1 0 90".repeat(5000);
    for shape in [
        "linear-gradient(90deg, #000 50%, transparent 0)".to_string(),
        "radial-gradient(#000, transparent)".to_string(),
        "url(steps.png)".to_string(),
        "url(kite.svg)".to_string(),
        "circle(50%)".to_string(),
        format!("polygon(0 0{zigzag})"),
        format!("path('M0 0{arcs}')"),
    ] {
        for (size, margin) in [
            ("width: 1e5px; height: 1e5px", "1px"),
            ("width: 0; height: 1e30px", "1e9px"),
            ("margin: 1e9px 0; height: calc(infinity * 1px)", "calc(infinity * 1px)"),
        ] {
            let style = format!("{size}; shape-outside: {shape}; shape-margin: {margin}");
            assert!(!lines(&mut page("left", &style, "", "")).is_empty(), "{size}");
        }
    }
    // A gradient's edge is where it is, in however big a box it's looked at.
    let style = "width: 200px; height: 5000px; shape-outside: linear-gradient(90deg, #000 50%, transparent 0)";
    let beside = lines(&mut page("left", style, "", ""));
    assert!(beside.iter().all(|l| (l[0] - 100.0).abs() <= 1.0), "{beside:?}");
}

/// Text in `currentcolor` that turns clear leaves a gradient in it no shape.
#[test]
fn a_gradient_in_the_text_s_color_follows_it() {
    let style = "shape-outside: linear-gradient(currentcolor, currentcolor)";
    let mut doc = page("left", &format!("color: #000; {style}"), "", "");
    let solid = lines(&mut doc);
    let float = doc.element_by_id("f").unwrap();
    doc.set_attr(
        float,
        "style",
        Some(&format!("float: left; color: transparent; {style}")),
    );
    let clear = lines(&mut doc);
    assert_eq!(
        clear,
        lines(&mut page("left", &format!("color: transparent; {style}"), "", ""))
    );
    assert_ne!(clear, solid);
}

/// `half-border-box` is along the middle of the borders, its corners half of each border less round.
#[test]
fn lines_go_around_the_middle_of_the_borders() {
    let float = "width: 60px; height: 60px; border: solid; border-width: 10px 30px 20px 40px; border-radius: 40px 50px";
    for (named, same) in [
        (
            "half-border-box",
            "inset(5px 15px 10px 20px round 20px 35px 25px 30px / 35px 45px 30px 40px)",
        ),
        ("circle(20px at 0 0) half-border-box", "circle(20px at 20px 5px)"),
    ] {
        for side in ["left", "right"] {
            let around = |shape: &str| lines(&mut page(side, &format!("{float}; shape-outside: {shape}"), "", ""));
            assert_eq!(around(named), around(&format!("{same} border-box")), "{named} {side}");
        }
    }
}

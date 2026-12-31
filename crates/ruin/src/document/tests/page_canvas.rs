//! The page's canvas: the root element's background, or the `body`'s, over all of the page, and every incremental frame
//! of it the same as a fresh one.

use super::*;

const RED: [u8; 4] = [255, 0, 0, 255];
const LIME: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0; 4];

/// A small view, taller than what's in the pages here.
const VIEW: Viewport = Viewport {
    width: 100.0,
    height: 80.0,
    auto_height: false,
};

/// What the page of `css` and `body` shows at each of `at`, drawn over nothing.
fn shows(css: &str, body: &str, at: &[(u32, u32)]) -> Vec<[u8; 4]> {
    let mut doc = Document::from_html(
        "canvas.html",
        &format!("<html><head><style>{css}</style></head>{body}</html>"),
    );
    assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
    let frame = doc.frame(VIEW);
    let image = doc.render(&frame, 1.0);
    at.iter().map(|&(x, y)| image.pixel(x, y)).collect()
}

const SMALL: &str = "<body><div style=\"height: 20px\"></div></body>";

/// Red left of 10px and lime right of it, again every 20px.
const BANDS: &str = "linear-gradient(90deg, red 50%, lime 50%) 0 0 / 20px 20px";

#[test]
fn a_background_picture_fills_the_page() {
    let at = [(5, 5), (15, 5), (5, 75), (95, 75)];
    // The root element's, or the body's when it has none, though neither is as tall as the page.
    for who in ["html", "body"] {
        let css = format!("body {{ margin: 0 }} {who} {{ background: {BANDS} }}");
        assert_eq!(shows(&css, SMALL, &at), [RED, LIME, RED, LIME], "{who}");
    }
    // The body draws its own when the root has one.
    let css = format!("html {{ background: blue }} body {{ margin: 0; background: {BANDS} }}");
    assert_eq!(shows(&css, SMALL, &at), [RED, LIME, BLUE, BLUE]);
    // Or when either is contained.
    for who in ["html", "body"] {
        let css = format!("body {{ margin: 0; background: {BANDS} }} {who} {{ contain: paint }}");
        assert_eq!(shows(&css, SMALL, &at), [RED, LIME, CLEAR, CLEAR], "{who}");
    }
}

#[test]
fn it_is_placed_in_the_root_elements_box() {
    // 10px in from the left and the top: the margin of the root element, which its body's doesn't collapse with.
    let css = format!("html {{ margin: 10px }} body {{ margin: 0; background: {BANDS} }}");
    assert_eq!(shows(&css, SMALL, &[(5, 5), (15, 5)]), [LIME, RED]);
    // Not the body's.
    let css = format!("body {{ margin: 10px; background: {BANDS} }}");
    assert_eq!(shows(&css, SMALL, &[(5, 5), (15, 5)]), [RED, LIME]);
    // As tall as the root element, whose body is 20px tall with 5px above and below it.
    let css = "body { margin: 5px 0; background: linear-gradient(red 50%, lime 50%) no-repeat }";
    assert_eq!(
        shows(css, SMALL, &[(5, 14), (5, 16), (5, 29), (5, 31)]),
        [RED, LIME, LIME, CLEAR]
    );
    // Its clip is nothing's.
    let css =
        format!("html {{ padding: 10px; background: {BANDS}; background-clip: content-box }} body {{ margin: 0 }}");
    assert_eq!(shows(&css, SMALL, &[(5, 5), (95, 75)]), [RED, LIME]);
}

#[test]
fn what_is_done_to_the_root_element_is_done_to_the_canvas() {
    let at = [(5, 75), (95, 75)];
    let half = shows("html { opacity: 0.5 } body { margin: 0; background: blue }", SMALL, &at);
    assert_eq!(half, [[0, 0, 255, 128]; 2]);
    let filtered = shows(
        "html { filter: invert(1); background: blue } body { margin: 0 }",
        SMALL,
        &at,
    );
    assert_eq!(filtered, [[255, 255, 0, 255]; 2]);
    let clipped = shows(
        "html { height: 80px; clip-path: inset(0 50px 0 0); background: blue } body { margin: 0 }",
        SMALL,
        &at,
    );
    assert_eq!(clipped, [BLUE, CLEAR]);
}

#[test]
fn a_transform_leaves_the_canvas_where_it_is() {
    let at = [(5, 5), (15, 5), (5, 75), (95, 75)];
    for css in [
        "transform: scale(-1)",
        "transform: scale(0)",
        "transform: translate(10px, 3px)",
        "transform: translate(10px, 3px); opacity: 0.999",
        "transform: perspective(100px) rotateY(60deg)",
        "translate: 10px 0",
    ] {
        let css = format!("html {{ background: {BANDS}; {css} }} body {{ margin: 0 }}");
        assert_eq!(shows(&css, SMALL, &at), [RED, LIME, RED, LIME], "{css}");
    }
}

/// The canvas of a page changes in every way there is, and each frame is as a fresh one has it.
#[test]
fn a_canvas_that_changes_is_drawn_as_a_fresh_one() {
    let html = r#"<html id="html"><head><style>
        body { margin: 0 }
        .bands { background: linear-gradient(90deg, red 50%, lime 50%) 0 0 / 20px 20px }
        .other { background: linear-gradient(blue, lime) }
        .moved { background-position: 5px 5px }
        .fixed { background-attachment: fixed }
        .color { background-color: navy }
        .mixed { background-color: teal; background-blend-mode: multiply }
        .faded { opacity: 0.5 }
        .filtered { filter: invert(1) }
        .turned { transform: rotate(10deg) }
        .cut { clip-path: inset(3px) }
        .contained { contain: paint }
        .padded { padding: 7px; border: 2px solid red }
        .none { display: none }
        .hidden { visibility: hidden }
        #tall { height: 30px }
        #tall.high { height: 900px }
    </style></head><body id="body"><div id="tall">text</div><p id="more"></p></body></html>"#;
    let mut doc = Document::from_html("canvas.html", html);
    assert_eq!(doc.update(viewport()), Damage::Full);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [html, body, tall, more] = ["html", "body", "tall", "more"].map(|id| doc.element_by_id(id).unwrap());
    let set = |doc: &mut Document, n: NodeId, name: &str, on: bool| {
        step(doc, |doc| assert!(doc.set_class(n, name, on).changed(), "{name}"));
    };
    let classes = [
        "moved",
        "fixed",
        "color",
        "mixed",
        "faded",
        "filtered",
        "turned",
        "cut",
        "contained",
        "padded",
        "other",
        "hidden",
        "none",
    ];
    for owner in [body, html] {
        set(&mut doc, owner, "bands", true);
        for around in [None, Some("faded"), Some("turned")] {
            if let Some(name) = around {
                set(&mut doc, html, name, true);
            }
            for n in [html, body] {
                for name in classes {
                    if n == html && around == Some(name) {
                        continue;
                    }
                    set(&mut doc, n, name, true);
                    // The page gets taller, and an element comes and goes.
                    set(&mut doc, tall, "high", true);
                    set(&mut doc, tall, "high", false);
                    let mut added = Vec::new();
                    step(&mut doc, |doc| {
                        added = doc.insert_html(more, None, "<b>more</b>").unwrap()
                    });
                    step(&mut doc, |doc| doc.remove(added[0]).unwrap());
                    set(&mut doc, n, name, false);
                }
            }
            if let Some(name) = around {
                set(&mut doc, html, name, false);
            }
        }
        set(&mut doc, owner, "bands", false);
    }
}

/// A canvas's color runs its transition, alone and under a picture, whoever's background it is, and with the root
/// element transformed.
#[test]
fn the_color_of_a_canvas_runs_its_transition() {
    for (who, more) in [
        ("html", ""),
        ("body", ""),
        ("body", "html { opacity: 0.5 }"),
        ("body", "html { transform: rotate(5deg) }"),
        (
            "html",
            "html { background-image: linear-gradient(transparent, transparent) }",
        ),
    ] {
        let mut doc = Document::from_html(
            "canvas.html",
            &format!(
                "<html id=\"html\"><head><style>body {{ margin: 0; height: 20px }} {more} \
                 {who} {{ background-color: rgb(0 0 0); transition: background-color 1s linear }} \
                 {who}.on {{ background-color: rgb(200 0 0) }}</style></head><body id=\"body\"></body></html>"
            ),
        );
        doc.update(viewport());
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let n = doc.element_by_id(who).unwrap();
        step(&mut doc, |doc| assert!(doc.set_class(n, "on", true).changed()));
        for (time, red) in [(0.25, 50), (0.5, 100), (2.0, 200)] {
            step(&mut doc, |doc| doc.set_time(time));
            let frame = doc.current().unwrap().clone();
            let [r, g, b, _] = doc.render(&frame, 1.0).pixel(400, 10);
            assert!(r.abs_diff(red) <= 1 && (g, b) == (0, 0), "{who} {more}: {r} at {time}");
        }
    }
}

/// A page without an `html` tag, which a browser would put around its body.
#[test]
fn a_page_of_a_body_alone_has_a_canvas() {
    let page = format!("<style>body {{ margin: 10px; background: {BANDS} }}</style><body><p>text</p></body>");
    let mut doc = Document::from_html("canvas.html", &page);
    let frame = doc.frame(VIEW);
    let image = doc.render(&frame, 1.0);
    let at = [(5, 5), (15, 5), (5, 75), (95, 75)];
    assert_eq!(at.map(|(x, y)| image.pixel(x, y)), [RED, LIME, RED, LIME]);
}

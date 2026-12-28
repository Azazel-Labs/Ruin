//! `@starting-style`: what an element transitions from when it first shows, the live frame as one from scratch at
//! each time.

use super::*;

fn page(css: &str, body: &str) -> Document {
    let mut doc = Document::from_html(
        "starting.html",
        &format!(
            "<html><head><style>body {{ margin: 0 }} .box {{ width: 40px; height: 20px; background: #ff0000 }} {css}\
             </style></head><body id='body'>{body}</body></html>"
        ),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// Where the red box is drawn: its left edge along `y`, in pixels of the page, and how strongly.
fn drawn(doc: &mut Document, y: u32) -> Option<(u32, u8)> {
    let frame = doc.frame(viewport());
    let image = doc.render_on_white(&frame, 1.0);
    (0..400).find_map(|x| {
        let p = image.pixel(x, y);
        (p[1] < 250).then_some((x, 255 - p[1]))
    })
}

fn near(at: Option<(u32, u8)>, x: u32, alpha: f32) {
    let (got_x, got) = at.expect("the box is drawn");
    assert!(got_x.abs_diff(x) <= 1, "at {got_x}, not {x}");
    assert!((got as f32 - alpha * 255.0).abs() < 4.0, "{got} of {alpha}");
}

const FADE: &str = ".toast { opacity: 1; transition: opacity 1s linear, transform 1s linear }
    @starting-style { .toast { opacity: 0.2; transform: translateX(100px) } }";

#[test]
fn an_inserted_element_comes_in_from_its_starting_style() {
    let mut doc = page(FADE, "<p id='p'>x</p>");
    let body = id(&doc, "body");
    step(&mut doc, |d| {
        d.insert_html(body, None, "<div class='box toast' id='t'></div>")
            .unwrap();
    });
    let t = id(&doc, "t");
    let y = doc.element_rect(t).unwrap().y as u32 + 10;
    near(drawn(&mut doc, y), 100, 0.2);
    assert_eq!(doc.transitions().len(), 2);
    step(&mut doc, |d| d.set_time(0.5));
    near(drawn(&mut doc, y), 50, 0.6);
    step(&mut doc, |d| d.set_time(1.0));
    near(drawn(&mut doc, y), 0, 1.0);
    assert!(!doc.is_animating());
    // Restyling it doesn't bring it in again.
    step(&mut doc, |d| _ = d.set_class(t, "other", true));
    assert!(doc.transitions().is_empty());
}

#[test]
fn an_element_shown_again_comes_in_again() {
    let mut doc = page(
        &format!("{FADE} .off {{ display: none }}"),
        "<div class='box toast off' id='t'></div>",
    );
    let t = id(&doc, "t");
    assert!(doc.transitions().is_empty());
    for start in [1.0, 5.0] {
        step(&mut doc, |d| d.set_time(start));
        step(&mut doc, |d| _ = d.set_class(t, "off", false));
        near(drawn(&mut doc, 10), 100, 0.2);
        step(&mut doc, |d| d.set_time(start + 0.5));
        near(drawn(&mut doc, 10), 50, 0.6);
        step(&mut doc, |d| _ = d.set_class(t, "off", true));
        assert!(doc.transitions().is_empty());
    }
}

/// A page's first frame is the first time its elements show.
#[test]
fn a_pages_first_frame_comes_in() {
    let mut doc = page(FADE, "<div class='box toast' id='t'></div>");
    near(drawn(&mut doc, 10), 100, 0.2);
    step(&mut doc, |d| d.set_time(0.5));
    near(drawn(&mut doc, 10), 50, 0.6);
}

/// A percentage in `transform` is of the element's size, which it has once it's laid out.
#[test]
fn a_starting_transform_can_be_of_the_elements_size() {
    let mut doc = page(
        ".in { transition: transform 1s linear } @starting-style { .in { transform: translateX(200%) } }",
        "<p id='p'>x</p>",
    );
    let body = id(&doc, "body");
    step(&mut doc, |d| {
        d.insert_html(body, None, "<div class='box in' id='t'></div>").unwrap();
    });
    let t = id(&doc, "t");
    let y = doc.element_rect(t).unwrap().y as u32 + 10;
    near(drawn(&mut doc, y), 80, 1.0);
    step(&mut doc, |d| d.set_time(0.25));
    near(drawn(&mut doc, y), 60, 1.0);
}

/// Nested in a rule, and under `@media`; what isn't said starts where it ends, so doesn't transition.
#[test]
fn starting_styles_nest() {
    let mut doc = page(
        ".in { opacity: 0.9; transition: all 1s linear; @starting-style { opacity: 0.1 } }
         @media (min-width: 9999px) { @starting-style { .in { opacity: 0.5 } } }",
        "",
    );
    let body = id(&doc, "body");
    step(&mut doc, |d| {
        d.insert_html(body, None, "<div class='box in'></div>").unwrap();
    });
    near(drawn(&mut doc, 10), 0, 0.1);
    assert_eq!(doc.transitions().len(), 1);
    step(&mut doc, |d| d.set_time(0.5));
    near(drawn(&mut doc, 10), 0, 0.5);
}

/// In an `@scope`, either way around: what's in one starts as the nearest says, and what's in none has no start.
#[test]
fn starting_styles_in_scopes() {
    let mut doc = page(
        ".in { transition: opacity 1s linear }
         @scope (.near) { .in { @starting-style { opacity: 0.2 } } }
         @starting-style { @scope (.far) { .in { opacity: 0.6 } } }",
        "<div class='far'><div class='near' id='near'></div><div id='far'></div></div><div id='out'></div>",
    );
    for (n, (at, alpha)) in [("near", 0.2), ("far", 0.6), ("out", 1.0)].into_iter().enumerate() {
        let at = id(&doc, at);
        step(&mut doc, |d| {
            d.insert_html(at, None, "<div class='box in'></div>").unwrap();
        });
        near(drawn(&mut doc, 20 * n as u32 + 10), 0, alpha);
    }
    assert_eq!(doc.transitions().len(), 2);
}

/// Without a transition there's nothing to come in by, and a starting style never shows by itself.
#[test]
fn a_starting_style_needs_a_transition() {
    let mut doc = page("@starting-style { .box { opacity: 0 } }", "<div class='box'></div>");
    near(drawn(&mut doc, 10), 0, 1.0);
    assert!(doc.transitions().is_empty());
}

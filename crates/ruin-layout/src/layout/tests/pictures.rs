//! The sizes of pictures: canvases 160 by 80 stand in for them, and SVGs whose `viewBox` is all they say.

use super::*;

/// The size of the box `x`, in `html` between tags of a block 200 wide and 100 tall, which `around` styles.
fn size(around: &str, html: &str) -> (f32, f32) {
    let p = page(
        &format!(r#"<div style="width: 200px; height: 100px; {around}">{html}</div>"#),
        "body { margin: 0 } canvas, svg { display: block }",
        fixed(800.0, 600.0),
    );
    let r = p.by_id("x").rect;
    (r.w, r.h)
}

fn picture(style: &str) -> String {
    format!(r#"<canvas id="x" width="160" height="80" style="{style}"></canvas>"#)
}

/// A picture shrinks whole, in every kind of layout it can be in.
#[test]
fn a_picture_shrinks_whole() {
    for around in [
        "",
        "display: flex; align-items: start",
        "display: flex; flex-direction: column; align-items: start",
        "display: grid",
        "position: relative",
    ] {
        for (style, sized) in [
            ("", (160.0, 80.0)),
            ("max-width: 100px", (100.0, 50.0)),
            ("max-width: 50%", (100.0, 50.0)),
            ("max-height: 40px", (80.0, 40.0)),
            ("max-width: 100px; max-height: 40px", (80.0, 40.0)),
            ("min-height: 90px", (180.0, 90.0)),
            // A side that's given a size keeps it.
            ("width: 100px; max-height: 40px", (100.0, 40.0)),
            ("width: 100px", (100.0, 50.0)),
            ("height: 40px", (80.0, 40.0)),
            // Limits its proportions can't meet.
            ("max-width: 100px; min-height: 80px", (100.0, 80.0)),
            // Its proportions are its content's.
            (
                "box-sizing: border-box; width: 100px; padding-left: 20px",
                (100.0, 40.0),
            ),
        ] {
            assert_eq!(size(around, &picture(style)), sized, "{style} in {around}");
        }
    }
    for style in ["display: inline-block", "float: left", "position: absolute"] {
        let html = picture(&format!("{style}; max-width: 100px"));
        assert_eq!(size("position: relative", &html), (100.0, 50.0), "{style}");
    }
    let cell = format!(
        "<table style='border-spacing: 0'><tr><td style='padding: 0'>{}</td></tr></table>",
        picture("max-width: 100px")
    );
    assert_eq!(size("", &cell), (100.0, 50.0));
}

/// `auto` beside a ratio is for what has no proportions of its own.
#[test]
fn auto_and_a_ratio() {
    for (style, sized) in [
        ("width: 80px; aspect-ratio: auto 1/1", (80.0, 40.0)),
        ("width: 80px; aspect-ratio: 1/1 auto", (80.0, 40.0)),
        ("width: 80px; aspect-ratio: 1/1", (80.0, 80.0)),
    ] {
        assert_eq!(size("", &picture(style)), sized, "{style}");
    }
    for (ratio, sized) in [("1/1", (90.0, 90.0)), ("auto 1/1", (90.0, 60.0)), ("auto", (90.0, 0.0))] {
        let html = format!(
            r#"<div id="x" style="box-sizing: border-box; width: 90px; padding-left: 30px; aspect-ratio: {ratio}"></div>"#
        );
        assert_eq!(size("", &html), sized, "{ratio}");
    }
}

/// An SVG with only a `viewBox` is as wide as there's room for, and stays in its proportions between its limits.
#[test]
fn an_svg_with_only_a_view_box() {
    let svg = |style: &str| format!(r#"<svg id="x" viewBox="0 0 2 1" style="{style}"></svg>"#);
    for (style, sized) in [
        ("", (200.0, 100.0)),
        ("margin-left: 40px; padding-left: 20px", (160.0, 70.0)),
        ("max-height: 60px", (120.0, 60.0)),
        ("max-width: 100px", (100.0, 50.0)),
        ("min-height: 120px", (240.0, 120.0)),
        ("height: 40px", (80.0, 40.0)),
        ("width: 50%", (100.0, 50.0)),
    ] {
        assert_eq!(size("", &svg(style)), sized, "{style}");
    }
    // A percentage of a height that isn't known is `auto`.
    assert_eq!(size("height: auto", &svg("width: 100%; height: 100%")), (200.0, 100.0));
}

/// A block in an inline element takes its percentages of the block around both.
#[test]
fn percentages_through_an_inline_element() {
    for style in ["height: 50%", "height: 1000px; max-height: 50%", "min-height: 50%"] {
        let html = format!(r#"<span><b><div id="x" style="width: 10px; {style}"></div></b></span>"#);
        assert_eq!(size("", &html), (10.0, 50.0), "{style}");
        assert_eq!(size("padding: 7px", &html), (10.0, 50.0), "{style}");
    }
    // So does a float, which leaves the element whole.
    for around in ["", "float: left; width: auto"] {
        let html = r#"<span> <div id="x" style="float: left; width: 10px; height: 50%"></div> </span>"#;
        assert_eq!(size(around, html), (10.0, 50.0), "{around}");
    }
    let html = r#"<span><div id="x" style="height: 50%"></div></span>"#;
    assert_eq!(size("height: auto", html), (200.0, 0.0));
    // As an item of a flex box it's a box itself, of no height.
    assert_eq!(size("display: flex; align-items: start", html).1, 0.0);
}

//! Boxes with an `aspect-ratio` that aren't pictures: the side that follows from the other, and content that doesn't fit.

use super::*;

/// The size of the box `x`, in `html` between tags of a block 200 wide and 100 tall, which `around` styles.
fn size(around: &str, html: &str) -> (f32, f32) {
    let p = page(
        &format!(r#"<div style="width: 200px; height: 100px; {around}">{html}</div>"#),
        "body { margin: 0 }",
        fixed(800.0, 600.0),
    );
    let r = p.by_id("x").rect;
    (r.w, r.h)
}

/// A box two to one with an item of this size in it.
fn holding(style: &str, w: f32, h: f32) -> String {
    format!(r#"<div id="x" style="aspect-ratio: 2; {style}"><div style="width: {w}px; height: {h}px"></div></div>"#)
}

/// Content taller than the ratio makes a box stretches it, whatever lays the content out and whatever the box is in.
#[test]
fn content_makes_a_box_taller() {
    for around in [
        "",
        "display: flex; align-items: start",
        "display: flex; flex-direction: column",
        "display: grid; align-items: start",
        "position: relative",
    ] {
        for inner in [
            "display: block",
            "display: flow-root",
            "display: flex",
            "display: flex; flex-direction: column",
            "display: grid",
            "position: absolute",
            "float: left",
            "columns: 1",
        ] {
            let style = format!("width: 100px; {inner}");
            let what = format!("{inner} in {around}");
            assert_eq!(size(around, &holding(&style, 20.0, 30.0)), (100.0, 50.0), "{what}");
            assert_eq!(size(around, &holding(&style, 20.0, 90.0)), (100.0, 90.0), "{what}");
            // As far as its own maximum, and not at all with a minimum of its own.
            for (limit, tall) in [
                ("max-height: 70px", 70.0),
                ("min-height: 0", 50.0),
                ("min-height: 60px", 60.0),
                ("max-width: 60px", 90.0),
            ] {
                let wide = if limit.starts_with("max-width") { 60.0 } else { 100.0 };
                // Along a flex line, what its other side's limit passes on holds its content too
                // (<https://drafts.csswg.org/css-flexbox-1/#content-size-suggestion>).
                let is_item = around.contains("column") && !inner.contains("absolute");
                let tall = if is_item && wide == 60.0 { 30.0 } else { tall };
                let html = holding(&format!("{style}; {limit}"), 20.0, 90.0);
                assert_eq!(size(around, &html), (wide, tall), "{limit}, {what}");
            }
        }
        for scrolls in ["overflow: hidden", "overflow: auto"] {
            let html = holding(&format!("width: 100px; {scrolls}"), 20.0, 90.0);
            assert_eq!(size(around, &html), (100.0, 50.0), "{scrolls} in {around}");
        }
    }
    assert_eq!(
        size("", &holding("display: inline-block; width: 100px", 20.0, 90.0)),
        (100.0, 90.0)
    );
    // Clipped isn't scrolled.
    assert_eq!(
        size("", &holding("width: 100px; overflow: clip", 20.0, 90.0)),
        (100.0, 90.0)
    );
}

/// Its width follows from a height it's given, and the narrowest its content goes stretches that.
#[test]
fn content_makes_a_box_wider() {
    for around in [
        "",
        "display: flex; align-items: start",
        "display: flex; flex-direction: column; align-items: start",
        "display: grid; align-items: start; justify-items: start",
        "position: relative",
    ] {
        for inner in [
            "display: block",
            "display: flex",
            "display: grid",
            "position: absolute",
            "float: left",
        ] {
            for (style, w, wide) in [
                ("height: 40px", 20.0, 80.0),
                ("height: 40px", 120.0, 120.0),
                ("height: 40px; min-width: 0", 120.0, 80.0),
                ("height: 40px; max-width: 100px", 120.0, 100.0),
                ("height: 40px; overflow: hidden", 120.0, 80.0),
                // A maximum that its height passes on doesn't hold its content.
                ("height: 90px; max-height: 40px", 120.0, 120.0),
            ] {
                let is_item = around.starts_with("display: flex; align-items") && !inner.contains("absolute");
                let wide = if is_item && style.ends_with("max-height: 40px") {
                    80.0
                } else {
                    wide
                };
                let html = holding(&format!("{inner}; {style}"), w, 10.0);
                assert_eq!(
                    size(around, &html),
                    (wide, 40.0),
                    "{style}, {w} wide, {inner} in {around}"
                );
            }
        }
    }
    // Text that wraps holds its longest word, not its whole line.
    let text = |s: &str| {
        size(
            "",
            &format!(r#"<div id="x" style="aspect-ratio: 1; height: 40px">{s}</div>"#),
        )
    };
    assert_eq!(text("a b c d e f g h i j k l m n o p"), (40.0, 40.0));
    assert!(text("abcdefghijklmnop").0 > 60.0);
}

/// A height that follows from the width isn't `auto`: margins of what's in the box stay in it, and don't make it taller.
#[test]
fn margins_stay_in_a_box_with_a_ratio() {
    let html = |tall: f32| {
        format!(
            r#"<div style="width: 100px; aspect-ratio: 2"><div style="height: {tall}px; margin-bottom: 100px"></div></div>
               <div id="x" style="width: 10px; height: 10px"></div>"#
        )
    };
    for (tall, below) in [(25.0, 50.0), (70.0, 70.0)] {
        let p = page(&html(tall), "body { margin: 0 }", fixed(800.0, 600.0));
        assert_eq!(p.by_id("x").rect.y, below, "{tall}");
    }
}

/// Percentages in it are of the height the ratio gives.
#[test]
fn percentages_of_a_height_from_the_ratio() {
    for inner in ["display: block", "display: flex", "display: grid"] {
        let html = format!(
            r#"<div style="{inner}; width: 100px; aspect-ratio: 2"><div id="x" style="width: 10px; height: 50%"></div></div>"#
        );
        assert_eq!(size("", &html), (10.0, 25.0), "{inner}");
    }
}

/// Items of a flex box that grow, shrink and have limits.
#[test]
fn flex_items_with_a_ratio() {
    let item =
        |style: &str| format!(r#"<div id="x" style="aspect-ratio: 1; {style}"><div style="width: 1px"></div></div>"#);
    for (around, html, sized) in [
        // Its minimum comes after its share of the room, which goes by how big its content is.
        (
            "display: flex; flex-flow: column; align-items: start; height: 200px",
            item("min-height: 100px; flex: 1 0 auto") + r#"<div style="flex: 1 0 1px"></div>"#,
            (100.0, 100.0),
        ),
        // The limits across make it longer, whatever its own along the line.
        (
            "display: flex; height: auto",
            item("min-height: 50px; min-width: 0"),
            (50.0, 50.0),
        ),
        (
            "display: flex; height: auto; width: 1px",
            item("min-height: 50px"),
            (50.0, 50.0),
        ),
        // Stretched, then as wide as that.
        ("display: flex", item(""), (100.0, 100.0)),
        ("display: flex", item("height: 60px; flex-shrink: 0"), (60.0, 60.0)),
        // In proportion to the length it came to.
        ("display: flex; align-items: start", item("flex: 1"), (200.0, 200.0)),
    ] {
        assert_eq!(size(around, &html), sized, "{html} in {around}");
    }
    // With `auto` it's the content box that has the ratio, its limits' too.
    let html = r#"<div id="x" style="aspect-ratio: auto 19/1; box-sizing: border-box; padding: 15px 0 0 10px; min-height: 25px"></div>"#;
    assert_eq!(size("display: flex; height: auto; width: 1px", html), (200.0, 25.0));
}

/// A column as wide as its items takes an item's width from its content, then stretches it.
#[test]
fn a_column_that_fits_items_with_a_ratio() {
    let p = page(
        r#"<div id="c"><div id="x"><div></div></div></div>"#,
        "#c { display: flex; flex-direction: column; float: left; height: 1px }
         #x { aspect-ratio: 1; min-width: 25px } #x > div { height: 200px }",
        fixed(800.0, 600.0),
    );
    let size = |id| (p.by_id(id).rect.w, p.by_id(id).rect.h);
    assert_eq!((size("c"), size("x")), ((25.0, 1.0), (25.0, 200.0)));
}

/// `stretch` in a grid gives an item both its sides, and `normal` one of them.
#[test]
fn grid_items_with_a_ratio() {
    for (around, style, sized) in [
        ("display: grid", "", (200.0, 100.0)),
        (
            "display: grid",
            "justify-self: start; align-self: start; width: 60px",
            (60.0, 30.0),
        ),
        (
            "display: grid; grid-template: 100px / 100px",
            "align-self: stretch; justify-self: stretch",
            (100.0, 100.0),
        ),
    ] {
        let html = format!(r#"<div id="x" style="aspect-ratio: 2; {style}"></div>"#);
        assert_eq!(size(around, &html), sized, "{style} in {around}");
    }
}

/// A picture as wide as a share of a box that fits it takes no room of its own there.
#[test]
fn a_picture_of_a_percentage_is_as_narrow_as_nothing() {
    let html = r#"<span id="x" style="display: inline-flex; aspect-ratio: 1; height: 20px"><canvas style="width: 100%; height: 100%"></canvas></span>"#;
    assert_eq!(size("", html), (20.0, 20.0));
}

#[test]
fn vertical_text_makes_a_box_no_longer_than_its_longest_word() {
    for around in ["display: grid", "display: block", "display: flex; align-items: start"] {
        for display in ["block", "flex", "grid"] {
            for style in ["max-width: 40px", "width: 40px", "width: 40px; min-height: 0"] {
                let html = format!(
                    r#"<div id="x" style="font-size: 10px; display: {display}; writing-mode: vertical-lr; aspect-ratio: 2; {style}">HH HH HH HH HH HH</div>"#
                );
                assert_eq!(size(around, &html), (40.0, 20.0), "{display} in {around}, {style}");
            }
        }
    }
}

//! CSS Motion Path: a box placed along its `offset-path`, drawn and hit tested there, its `offset-distance` and
//! `offset-rotate` animated, and every incremental frame the same as a fresh one; and `transform-box`.

use super::*;

const WHITE: [u8; 4] = [255; 4];
const RED: [u8; 4] = [255, 0, 0, 255];

fn page(css: &str) -> String {
    format!(
        r#"<html><head><style>
        body {{ margin: 0; height: 200px; background: #fff }}
        #cb {{ position: relative; width: 200px; height: 100px }}
        #box {{ width: 10px; height: 10px; background: #ff0000 }}
        {css}
    </style></head><body><div id="cb"><div id="box"></div></div></body></html>"#
    )
}

fn open(name: &str, css: &str) -> Document {
    let mut doc = Document::from_html(name, &page(css));
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let styles = &doc.current().unwrap().diagnostics;
    assert!(styles.is_empty(), "{styles:?}");
    doc
}

fn pixel(doc: &mut Document, x: u32, y: u32) -> [u8; 4] {
    let frame = doc.frame(viewport());
    doc.render_on_white(&frame, 1.0).pixel(x, y)
}

/// Red at each of `inside` and white at each of `outside`, and the box hit where it's drawn.
fn assert_drawn(doc: &mut Document, inside: &[(u32, u32)], outside: &[(u32, u32)]) {
    let b = doc.element_by_id("box").unwrap();
    for &(x, y) in inside {
        assert_eq!(pixel(doc, x, y), RED, "({x}, {y})");
        assert_eq!(doc.hit_test(x as f32 + 0.5, y as f32 + 0.5), Some(b), "({x}, {y})");
    }
    for &(x, y) in outside {
        assert_eq!(pixel(doc, x, y), WHITE, "({x}, {y})");
        assert_ne!(doc.hit_test(x as f32 + 0.5, y as f32 + 0.5), Some(b), "({x}, {y})");
    }
}

#[test]
fn offset_distance_transitions_and_draws_each_step_as_a_fresh_frame() {
    // Along y = 50 from x = 0 to 200: the box's center at 0%, then 50% (x = 100), then 100%.
    let mut doc = open(
        "distance.html",
        "#box { offset: path('M0 50 H200') 0%; transition: offset-distance 1s linear } #box.on { offset-distance: 100% }",
    );
    assert_drawn(&mut doc, &[(1, 46)], &[(8, 50)]);
    let b = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| _ = d.set_class(b, "on", true));
    assert_eq!(doc.transitions().len(), 1);
    step(&mut doc, |d| d.set_time(0.5));
    assert_drawn(&mut doc, &[(96, 46), (103, 53)], &[(90, 50), (110, 50), (1, 46)]);
    step(&mut doc, |d| d.set_time(0.75));
    assert_drawn(&mut doc, &[(150, 50)], &[(100, 50)]);
    step(&mut doc, |d| d.set_time(2.0));
    assert_drawn(&mut doc, &[(196, 46)], &[(150, 50)]);
}

#[test]
fn offset_rotate_transitions_by_its_angle() {
    // A 20 by 4 bar at (100, 50), turned from flat to upright.
    let mut doc = open(
        "rotate.html",
        "#box { width: 20px; height: 4px; offset: path('M0 50 H200') 100px 0deg; transition: offset-rotate 1s linear }
         #box.on { offset-rotate: 90deg }",
    );
    assert_drawn(&mut doc, &[(92, 50), (108, 50)], &[(100, 42)]);
    let b = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| _ = d.set_class(b, "on", true));
    step(&mut doc, |d| d.set_time(0.5));
    // Halfway, at 45deg: along the diagonal.
    assert_drawn(&mut doc, &[(105, 55)], &[(108, 50), (100, 42)]);
    step(&mut doc, |d| d.set_time(1.5));
    assert_drawn(&mut doc, &[(100, 42), (100, 58)], &[(92, 50)]);
}

#[test]
fn keyframes_move_a_box_along_a_ray() {
    // From the containing block's center (100, 50), straight down: 40px at the end.
    let mut doc = open(
        "ray.html",
        "#box { offset-path: ray(180deg); animation: down 1s linear forwards }
         @keyframes down { from { offset-distance: 0 } to { offset-distance: 40px } }",
    );
    step(&mut doc, |d| d.set_time(0.5));
    assert_drawn(&mut doc, &[(100, 70)], &[(100, 50), (100, 90)]);
    step(&mut doc, |d| d.set_time(1.5));
    assert_drawn(&mut doc, &[(100, 90)], &[(100, 70)]);
}

#[test]
fn a_box_follows_its_containing_block_as_it_resizes() {
    // 100% of `sides` from the center to the right is the containing block's right edge, which moves.
    let mut doc = open(
        "resize.html",
        "#box { offset: ray(90deg sides) 100% } #cb.wide { width: 300px } #cb.tall { height: 160px }",
    );
    assert_drawn(&mut doc, &[(197, 50)], &[(100, 50)]);
    let cb = doc.element_by_id("cb").unwrap();
    step(&mut doc, |d| _ = d.set_class(cb, "wide", true));
    assert_drawn(&mut doc, &[(297, 50)], &[(197, 50)]);
    step(&mut doc, |d| _ = d.set_class(cb, "tall", true));
    assert_drawn(&mut doc, &[(297, 80)], &[(297, 50)]);
    step(&mut doc, |d| _ = d.set_class(cb, "wide", false));
    assert_drawn(&mut doc, &[(197, 80)], &[(297, 80)]);
}

#[test]
fn a_transform_transition_on_a_motion_path_goes_after_the_path() {
    let mut doc = open(
        "both.html",
        "#box { offset: path('M0 50 H200') 100px; transition: transform 1s linear } #box.on { transform: scale(3) }",
    );
    let b = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| _ = d.set_class(b, "on", true));
    step(&mut doc, |d| d.set_time(0.5));
    // Twice as big about its place on the path: 20px from 90 to 110.
    assert_drawn(&mut doc, &[(92, 42), (108, 58)], &[(88, 50), (112, 50)]);
    step(&mut doc, |d| d.set_time(1.5));
    assert_drawn(&mut doc, &[(87, 37), (113, 63)], &[(83, 50), (117, 50)]);
}

#[test]
fn setting_and_clearing_motion_properties_draws_as_fresh_frames() {
    let mut doc = open(
        "live.html",
        "#box.a { offset-path: path('M20 20 L120 20') } #box.b { offset-distance: 50% } #box.c { offset-rotate: 30deg }
         #box.d { offset-anchor: left top } #box.e { transform-box: content-box; padding: 5px }",
    );
    let b = doc.element_by_id("box").unwrap();
    for class in ["a", "b", "c", "d", "e"] {
        step(&mut doc, |d| _ = d.set_class(b, class, true));
    }
    for class in ["a", "b", "c", "d", "e"] {
        step(&mut doc, |d| _ = d.set_class(b, class, false));
    }
    assert_drawn(&mut doc, &[(1, 1), (8, 8)], &[(12, 5)]);
}

#[test]
fn transform_box_sizes_a_transitions_percentages() {
    // 50% of the 10px content box, not the 30px border box.
    let mut doc = open(
        "percent.html",
        "#box { padding: 10px; transform-box: content-box; transition: transform 1s linear }
         #box.on { transform: translateX(500%) }",
    );
    let b = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| _ = d.set_class(b, "on", true));
    step(&mut doc, |d| d.set_time(2.0));
    // Moved 50px: the box's border box from 50 to 80.
    assert_drawn(&mut doc, &[(52, 2), (78, 28)], &[(45, 10), (82, 10)]);
}

#[test]
fn what_a_motion_path_cant_place_is_reported() {
    let warned = |body: &str| {
        let mut doc = Document::from_html("warn.html", &format!("<html><body>{body}</body></html>"));
        doc.update(viewport());
        let mut all: Vec<String> = doc.diagnostics().iter().map(|d| d.message.clone()).collect();
        all.extend(doc.current().unwrap().diagnostics.iter().map(|d| d.message.clone()));
        all
    };
    let svg =
        warned(r#"<svg width="10" height="10"><rect width="4" height="4" style="offset-path: ray(0deg)"/></svg>"#);
    assert!(svg.iter().any(|m| m.contains("offset-path")), "{svg:?}");
    // On the svg itself, which has a box, it's placed.
    assert!(warned(r#"<svg width="10" height="10" style="offset-path: ray(0deg)"></svg>"#).is_empty());
    let inline = warned(r#"<p>a <span style="offset-path: ray(0deg)">b</span></p>"#);
    assert!(inline.iter().any(|m| m.contains("inline element")), "{inline:?}");
    let url = warned(r#"<div style="offset-path: url(#p)"></div>"#);
    assert!(url.iter().any(|m| m.contains("offset-path: url(")), "{url:?}");
}

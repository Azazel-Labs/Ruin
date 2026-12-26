//! `translate`, `rotate` and `scale`: applied in that order before `transform`, drawn and hit tested as one
//! transform, and animated with it.

use super::*;

const WHITE: [u8; 4] = [255; 4];
const RED: [u8; 4] = [255, 0, 0, 255];

fn page(css: &str) -> String {
    format!(
        r#"<html><head><style>
        body {{ margin: 0; height: 200px; background: #fff }}
        #box {{ width: 20px; height: 20px; background: #ff0000 }}
        {css}
    </style></head><body><div id="box"></div></body></html>"#
    )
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

/// About its middle (10, 10): moved to (110, 60), doubled to 40 px, then `transform`'s 10 px is 20 px of the
/// page: from x 110 to 150, y 40 to 80.
#[test]
fn translate_rotate_and_scale_apply_before_transform() {
    let mut doc = Document::from_html(
        "composed.html",
        &page("#box { translate: 100px 50px; scale: 2; transform: translateX(10px) }"),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_drawn(
        &mut doc,
        &[(114, 44), (146, 76)],
        &[(105, 60), (152, 60), (130, 38), (5, 5)],
    );
    // Turned a quarter first, `transform`'s move along x goes down the page: from y 20 to 40.
    let mut doc = Document::from_html(
        "turned.html",
        &page("#box { rotate: 90deg; transform: translateX(20px) }"),
    );
    doc.update(viewport());
    assert_drawn(&mut doc, &[(4, 24), (16, 36)], &[(10, 10), (30, 30)]);
}

#[test]
fn translate_transitions_and_draws_each_step_as_a_fresh_frame() {
    let mut doc = Document::from_html(
        "slide.html",
        &page("#box { transition: translate 1s linear } #box.on { translate: 100px }"),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let b = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| _ = d.set_class(b, "on", true));
    assert_eq!(doc.transitions().len(), 1);
    step(&mut doc, |d| d.set_time(0.5));
    assert_drawn(&mut doc, &[(52, 10), (68, 10)], &[(45, 10), (72, 10)]);
    step(&mut doc, |d| d.set_time(2.0));
    assert_drawn(&mut doc, &[(102, 10), (118, 10)], &[(95, 10), (122, 10)]);
    step(&mut doc, |d| _ = d.set_class(b, "on", false));
    step(&mut doc, |d| d.set_time(4.0));
    assert_drawn(&mut doc, &[(2, 10), (18, 10)], &[(25, 10)]);
}

#[test]
fn keyframes_animate_rotate_and_scale() {
    let mut doc = Document::from_html(
        "keys.html",
        &page(
            "#box { translate: 50px 50px; animation: grow 1s linear forwards }
             @keyframes grow { to { scale: 3; rotate: 90deg } }",
        ),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // At its end it's 60 px about (60, 60): from 30 to 90.
    step(&mut doc, |d| d.set_time(1.5));
    assert_drawn(&mut doc, &[(35, 35), (85, 85)], &[(25, 60), (95, 60)]);
}

/// A keyframe that leaves `translate` out doesn't move the box back: it's drawn, and hit, where the others put it.
#[test]
fn a_keyframe_of_one_leaves_the_others_where_they_are() {
    let mut doc = Document::from_html(
        "kept.html",
        &page(
            "#box { animation: shrink 1s linear forwards }
             @keyframes shrink { 0% { translate: 300px 0; scale: 1 } 50% { scale: .5 } 100% { translate: 300px 0; scale: 1 } }",
        ),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_drawn(&mut doc, &[(302, 2), (318, 18)], &[(5, 10)]);
    step(&mut doc, |d| d.set_time(0.5));
    assert_drawn(&mut doc, &[(306, 10), (313, 10)], &[(5, 10), (302, 10), (317, 10)]);
    step(&mut doc, |d| d.set_time(1.5));
    assert_drawn(&mut doc, &[(302, 2), (318, 18)], &[(5, 10)]);
}

/// Every keyframe counts, however many there are.
#[test]
fn an_animation_plays_more_than_sixteen_keyframes() {
    let keyframes: String = (0..=20)
        .map(|k| format!("{}% {{ translate: {}px 0 }} ", k * 5, if k < 16 { 0 } else { 200 }))
        .collect();
    let mut doc = Document::from_html(
        "many.html",
        &page(&format!(
            "#box {{ animation: late 1s linear forwards }} @keyframes late {{ {keyframes} }}"
        )),
    );
    doc.update(viewport());
    step(&mut doc, |d| d.set_time(0.74));
    assert_drawn(&mut doc, &[(2, 10), (18, 10)], &[(30, 10), (210, 10)]);
    step(&mut doc, |d| d.set_time(0.81));
    assert_drawn(&mut doc, &[(202, 10), (218, 10)], &[(10, 10), (190, 10)]);
}

#[test]
fn setting_and_clearing_them_lays_out_and_draws_as_fresh_frames() {
    let mut doc = Document::from_html(
        "live.html",
        &page("#box.a { translate: 30px } #box.b { scale: 0.5 } #box.c { rotate: 45deg }"),
    );
    doc.update(viewport());
    let b = doc.element_by_id("box").unwrap();
    for class in ["a", "b", "c"] {
        step(&mut doc, |d| _ = d.set_class(b, class, true));
    }
    for class in ["a", "b", "c"] {
        step(&mut doc, |d| _ = d.set_class(b, class, false));
    }
    assert_drawn(&mut doc, &[(1, 1), (18, 18)], &[(22, 10)]);
}

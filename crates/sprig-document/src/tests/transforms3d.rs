//! 3D transforms seen in perspective: drawn through a projection, hit tested back through it, hidden when turned
//! away with `backface-visibility: hidden`, and animated with every step drawing as a fresh frame does.

use super::*;

const WHITE: [u8; 4] = [255; 4];
const RED: [u8; 4] = [255, 0, 0, 255];

fn page(card: &str) -> String {
    format!(
        r#"<html><head><style>
        body {{ margin: 0; background: #fff }}
        #stage {{ position: absolute; left: 50px; top: 50px; width: 100px; height: 100px; perspective: 400px }}
        #card {{ width: 100px; height: 100px; background: #ff0000; {card} }}
    </style></head><body><div id="stage"><div id="card"></div></div></body></html>"#
    )
}

fn pixel(doc: &mut Document, x: u32, y: u32) -> [u8; 4] {
    let frame = doc.frame(viewport());
    doc.render_on_white(&frame, 1.0).pixel(x, y)
}

/// Turned 60° about y, seen from 400 px in front of its middle: its left edge comes nearer and grows (x 72,
/// y 44 to 156), its right edge goes away and shrinks (x 123, y 55 to 145).
#[test]
fn a_box_turned_in_perspective_is_drawn_and_hit_through_its_projection() {
    let mut doc = Document::from_html("turned.html", &page("transform: rotateY(60deg)"));
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (stage, card) = (doc.element_by_id("stage").unwrap(), doc.element_by_id("card").unwrap());
    let list = &doc.current().unwrap().display_list;
    assert!(list.cmds.iter().any(|c| matches!(c, Cmd::PushProjection(_))));
    // Near the left edge it reaches above the box's own top; at the right it doesn't, and it's narrower.
    for (x, y, color, hit) in [
        (76, 48, RED, card),
        (100, 100, RED, card),
        (120, 100, RED, card),
        (119, 50, WHITE, stage),
        (60, 100, WHITE, stage),
        (135, 100, WHITE, stage),
    ] {
        assert_eq!(pixel(&mut doc, x, y), color, "({x}, {y})");
        assert_eq!(doc.hit_test(x as f32 + 0.5, y as f32 + 0.5), Some(hit), "({x}, {y})");
    }
}

/// A box turned past a quarter turn shows its back, mirrored, unless `backface-visibility: hidden` hides it,
/// and then nothing of it is hit either.
#[test]
fn backface_visibility_hides_a_box_turned_away() {
    let mut doc = Document::from_html("back.html", &page("transform: rotateY(180deg)"));
    doc.update(viewport());
    assert_eq!(pixel(&mut doc, 100, 100), RED);
    let mut doc = Document::from_html(
        "hidden.html",
        &page("transform: rotateY(180deg); backface-visibility: hidden"),
    );
    doc.update(viewport());
    assert_eq!(pixel(&mut doc, 100, 100), WHITE);
    assert_eq!(doc.hit_test(100.5, 100.5), doc.element_by_id("stage"));
}

/// A transition into 3D repaints its box at each step (a projection isn't tied to the clock as a flat transform
/// is), and each step draws as a fresh frame does, including turning away and hiding.
#[test]
fn a_transition_through_3d_draws_each_step_as_a_fresh_frame() {
    let mut doc = Document::from_html(
        "flip.html",
        &page("backface-visibility: hidden; transition: transform 1s linear } #card.on { transform: rotateY(180deg)"),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let card = doc.element_by_id("card").unwrap();
    step(&mut doc, |d| _ = d.set_class(card, "on", true));
    assert_eq!(doc.transitions().len(), 1);
    assert_eq!(pixel(&mut doc, 100, 100), RED);
    for t in [0.25, 0.4, 0.6] {
        let damage = step(&mut doc, |d| d.set_time(t));
        assert_ne!(damage, Damage::None, "at {t}");
        let list = &doc.current().unwrap().display_list;
        assert!(list.cmds.iter().any(|c| matches!(c, Cmd::PushProjection(_))), "at {t}");
    }
    // Past a quarter turn it faces away, and hides: turning further changes nothing that shows.
    assert_eq!(pixel(&mut doc, 100, 100), WHITE);
    assert_eq!(step(&mut doc, |d| d.set_time(0.75)), Damage::None);
    step(&mut doc, |d| d.set_time(2.0));
    assert_eq!(pixel(&mut doc, 100, 100), WHITE);
    // And back.
    step(&mut doc, |d| _ = d.set_class(card, "on", false));
    step(&mut doc, |d| d.set_time(3.5));
    assert_eq!(pixel(&mut doc, 100, 100), RED);
}

/// The parent's `perspective-origin` moves the eye: a box pushed back and seen from its top left corner
/// shrinks toward that corner.
#[test]
fn perspective_origin_moves_the_eye() {
    let mut doc = Document::from_html(
        "origin.html",
        &page("transform: translateZ(-400px) } #stage { perspective-origin: 0 0"),
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // At half size about the stage's corner (50, 50): x and y from 50 to 100.
    assert_eq!(pixel(&mut doc, 60, 60), RED);
    assert_eq!(pixel(&mut doc, 95, 95), RED);
    assert_eq!(pixel(&mut doc, 105, 105), WHITE);
    assert_eq!(pixel(&mut doc, 140, 140), WHITE);
}

/// Text pushed far back draws from its glyphs' distance fields at a fraction of a pixel to a field texel. A pixel
/// in the middle of an O's counter, far from its outline, stays clear: the field's edge is never softened past a
/// pixel, or every glyph would sit in a faint box of its own.
#[test]
fn text_pushed_far_back_leaves_no_box_around_its_glyphs() {
    let html = r#"<html><head><style>
        body { margin: 0; background: #fff }
        #stage { position: absolute; left: 50px; top: 50px; width: 100px; height: 100px; perspective: 400px }
        #card { width: 100px; height: 100px; font: 100px/100px inter; text-align: center; color: #000;
          transform: translateZ(-5600px) rotateY(0.5deg) }
    </style></head><body><div id="stage"><div id="card">O</div></div></body></html>"#;
    let mut doc = Document::from_html("far.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // A fifteenth of its size about the stage's middle (100, 100): the O is about 7 px tall, its counter 3 px.
    let mut darkest = 255;
    for (x, y) in [(99, 99), (100, 99), (99, 100), (100, 100)] {
        darkest = darkest.min(pixel(&mut doc, x, y)[0]);
    }
    assert!(darkest >= 250, "the counter's middle is {darkest} of 255");
    let ink = (92..108)
        .flat_map(|x| (92..108).map(move |y| (x, y)))
        .map(|(x, y)| pixel(&mut doc, x, y)[0])
        .min();
    assert!(ink.unwrap() < 160, "the O itself is drawn");
}

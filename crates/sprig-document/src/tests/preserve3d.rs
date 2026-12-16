//! 3D scenes (`transform-style: preserve-3d`): planes drawn and hit in the order they're seen, cut where they
//! cross, and every change in a scene (a class, a hover, an animation's step) drawing as a fresh frame does, while
//! changes outside it still patch in place.

use super::*;

const WHITE: [u8; 4] = [255; 4];
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// Two planes through the scene's middle, turned opposite ways about y: on the left the red one comes nearer
/// and the blue one goes back, on the right the other way round.
fn page(scene: &str, extra: &str) -> String {
    format!(
        r#"<html><head><style>
        body {{ margin: 0; background: #fff }}
        #stage {{ position: absolute; left: 50px; top: 50px; width: 100px; height: 100px; perspective: 400px }}
        #scene {{ width: 100px; height: 100px; position: relative; {scene} }}
        .plane {{ position: absolute; inset: 0 }}
        #red {{ background: #ff0000; transform: rotateY(30deg) }}
        #blue {{ background: #0000ff; transform: rotateY(-30deg) }}
        {extra}
    </style></head><body><div id="stage"><div id="scene"><div class="plane" id="red"><span id="label">x</span></div>
    <div class="plane" id="blue"></div></div></div><p id="note">Note</p></body></html>"#
    )
}

fn pixel(doc: &mut Document, x: u32, y: u32) -> [u8; 4] {
    let frame = doc.frame(viewport());
    doc.render_on_white(&frame, 1.0).pixel(x, y)
}

fn last(doc: &Document) -> FrameRecord {
    *doc.frame_history().last().expect("a record")
}

#[test]
fn crossing_planes_are_drawn_and_hit_in_the_order_they_are_seen() {
    // Flat, the blue one is drawn over the red one wherever they meet.
    let mut flat = Document::from_html("flat.html", &page("", ""));
    flat.update(viewport());
    assert_eq!(pixel(&mut flat, 80, 100), BLUE);
    let mut doc = Document::from_html("scene.html", &page("transform-style: preserve-3d", ""));
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (red, blue) = (doc.element_by_id("red").unwrap(), doc.element_by_id("blue").unwrap());
    for (x, color, hit) in [(70, RED, red), (90, RED, red), (110, BLUE, blue), (130, BLUE, blue)] {
        assert_eq!(pixel(&mut doc, x, 100), color, "({x}, 100)");
        assert_eq!(doc.hit_test(x as f32 + 0.5, 100.5), Some(hit), "({x}, 100)");
    }
    assert_eq!(pixel(&mut doc, 30, 100), WHITE);
    // A point on a plane is in its own box where it's drawn.
    let (px, _) = doc.point_in(red, 70.5, 100.5).unwrap();
    assert!((0.0..50.0).contains(&px), "{px}");
    let r = doc.drawn_rect(red).unwrap();
    assert!(r.x < 70.0 && r.right() > 100.0, "{r:?}");
}

#[test]
fn a_scene_seen_from_behind_hides_planes_turned_away_but_not_what_they_hold() {
    let mut doc = Document::from_html(
        "back.html",
        &page(
            "transform-style: preserve-3d; transform: rotateY(180deg)",
            "#red, #blue { backface-visibility: hidden } #red { transform: none } #blue { transform: rotateY(180deg) }",
        ),
    );
    doc.update(viewport());
    // Turned round, the red plane faces away and hides; the blue one, turned back, faces the viewer.
    assert_eq!(pixel(&mut doc, 100, 100), BLUE);
    assert_eq!(doc.hit_test(100.5, 100.5), doc.element_by_id("blue"));
}

#[test]
fn changes_in_a_scene_draw_as_fresh_frames() {
    let html = page(
        "transform-style: preserve-3d",
        "#red:hover { background: #00ff00 } #blue.on { transform: rotateY(-60deg) translateZ(10px) }
         #label { color: #fff; transition: color 1s linear } #label.on { color: #000 } #note.on { color: #f00 }",
    );
    let mut doc = Document::from_html("scene.html", &html);
    doc.update(viewport());
    let (red, blue, label) = (
        doc.element_by_id("red").unwrap(),
        doc.element_by_id("blue").unwrap(),
        doc.element_by_id("label").unwrap(),
    );
    step(&mut doc, |d| _ = d.set_class(blue, "on", true));
    assert_eq!(last(&doc).fallback, Some(Fallback::Space3d));
    step(&mut doc, |d| d.set_hovered(User::FIRST, Some(red)));
    assert_eq!(pixel(&mut doc, 80, 100), [0, 255, 0, 255]);
    step(&mut doc, |d| _ = d.set_class(label, "on", true));
    for t in [0.3, 0.6, 1.2] {
        step(&mut doc, |d| d.set_time(t));
    }
    step(&mut doc, |d| d.set_hovered(User::FIRST, None));
    // Outside the scene, a change patches in place, the scene's commands moving with the list.
    let note = doc.element_by_id("note").unwrap();
    step(&mut doc, |d| _ = d.set_text(note, "A longer note than before"));
    step(&mut doc, |d| _ = d.set_class(note, "on", true));
    assert_eq!(last(&doc).path, PaintPath::Patch);
}

#[test]
fn a_turning_scene_draws_each_step_as_a_fresh_frame() {
    let html = page(
        "transform-style: preserve-3d; animation: turn 2s linear infinite",
        "@keyframes turn { from { transform: rotateY(0deg) } to { transform: rotateY(360deg) } }
         #label { animation: glow 1s linear infinite alternate } @keyframes glow { to { color: #fff } }",
    );
    let mut doc = Document::from_html("turn.html", &html);
    doc.update(viewport());
    for k in 1..12 {
        let damage = step(&mut doc, |d| d.set_time(f64::from(k) * 0.17));
        assert_ne!(damage, Damage::None, "at step {k}");
    }
}

/// A plane cut in pieces draws its commands for each, and each piece's play its animations.
#[test]
fn each_piece_of_a_cut_plane_plays_its_animations() {
    let html = page(
        "transform-style: preserve-3d",
        "#red { opacity: 0.9; transition: opacity 1s } #red.on { opacity: 0.5 }",
    );
    let mut doc = Document::from_html("pieces.html", &html);
    doc.update(viewport());
    let red = doc.element_by_id("red").unwrap();
    step(&mut doc, |d| _ = d.set_class(red, "on", true));
    let list = &doc.current().unwrap().display_list;
    let opacities = list
        .cmds
        .iter()
        .filter(|c| matches!(c, Cmd::PushOpacity { .. } | Cmd::PushLayer { .. }))
        .count();
    assert_eq!(opacities, 2, "the red plane is drawn in two pieces");
    assert_eq!(list.animated.len(), 2, "each piece's opacity plays the transition");
}

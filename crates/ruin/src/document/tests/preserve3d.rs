//! 3D scenes (`transform-style: preserve-3d`): planes drawn and hit in the order they're seen, cut where they
//! cross, and every change in a scene (a class, a hover, an animation's step) sorting and drawing that scene again
//! in a patch, as a fresh frame draws it, while changes outside it patch in place.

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

/// Asserts the last update patched the list, the scene drawn again in it (spliced, a renderer taking it whole when
/// its cuts came or went), and that `doc` is hit where `fresh`, built from scratch in the same state, is.
fn patched_as_fresh(doc: &Document, mut fresh: Document, what: &str) {
    let record = last(doc);
    assert!(
        matches!(record.fallback, None | Some(Fallback::LayerSpliced)),
        "{what}: {:?}",
        record.fallback
    );
    assert!(
        matches!(record.path, PaintPath::Patch | PaintPath::Splice | PaintPath::Reshape),
        "{what}: {:?}",
        record.path
    );
    fresh.update(viewport());
    for y in (40..170).step_by(6) {
        for x in (40..170).step_by(6) {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            // Each page's own nodes, at the same places in it.
            let hit = |d: &Document| d.hit_test(x, y).map(NodeId::index);
            assert_eq!(hit(doc), hit(&fresh), "{what}: ({x}, {y})");
        }
    }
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
fn a_scene_whose_box_has_no_transform_is_seen_in_perspective() {
    let mut doc = Document::from_html(
        "cube.html",
        &page(
            "transform-style: preserve-3d",
            "#red { transform: translateZ(100px) } #blue { display: none }",
        ),
    );
    doc.update(viewport());
    // 100 px across, 300 px from an eye that sees it 400 away.
    let red = doc.element_by_id("red").unwrap();
    let r = doc.drawn_rect(red).unwrap();
    assert!((r.x - 33.3).abs() < 0.1 && (r.w - 133.3).abs() < 0.1, "{r:?}");
    for (x, color, hit) in [
        (31, WHITE, false),
        (36, RED, true),
        (164, RED, true),
        (169, WHITE, false),
    ] {
        assert_eq!(pixel(&mut doc, x, 100), color, "({x}, 100)");
        assert_eq!(doc.hit_test(x as f32 + 0.5, 100.5) == Some(red), hit, "({x}, 100)");
    }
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
    let mut fresh = Document::from_html("scene.html", &html);
    let b = fresh.element_by_id("blue").unwrap();
    fresh.set_class(b, "on", true);
    patched_as_fresh(&doc, fresh, "a plane turned");
    step(&mut doc, |d| d.set_hovered(User::FIRST, Some(red)));
    assert_eq!(
        last(&doc).path,
        PaintPath::Patch,
        "a hovered plane's colors are written over"
    );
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
    let mut patches = 0;
    for k in 1..12 {
        let t = f64::from(k) * 0.17;
        let damage = step(&mut doc, |d| d.set_time(t));
        assert_ne!(damage, Damage::None, "at step {k}");
        // Drawn as many commands as before, the scene is written over what it drew: a patch.
        patches += usize::from(matches!(damage, Damage::Paint(_)));
        // Turned as far as the animation has turned it, built from scratch.
        let still = page(
            &format!("transform-style: preserve-3d; transform: rotateY({}deg)", t * 180.0),
            "",
        );
        patched_as_fresh(&doc, Document::from_html("still.html", &still), &format!("step {k}"));
    }
    assert!(patches >= 6, "{patches} of 11 steps patched");
}

/// A scene coming and going (`preserve-3d` set and taken away) is drawn again where its box is, the rest of the
/// page patched.
#[test]
fn a_scene_that_comes_and_goes_is_drawn_again_in_place() {
    let html = page("", "#scene.on { transform-style: preserve-3d }");
    let mut doc = Document::from_html("toggle.html", &html);
    doc.update(viewport());
    let scene = doc.element_by_id("scene").unwrap();
    for on in [true, false, true] {
        step(&mut doc, |d| _ = d.set_class(scene, "on", on));
        let mut fresh = Document::from_html("toggle.html", &html);
        let s = fresh.element_by_id("scene").unwrap();
        fresh.set_class(s, "on", on);
        patched_as_fresh(&doc, fresh, &format!("on: {on}"));
    }
    assert_eq!(pixel(&mut doc, 110, 100), BLUE);
}

/// A plane cut in pieces draws its commands for each, and each piece plays its animations: the red plane, sorted
/// first, cuts the blue one through the middle.
#[test]
fn each_piece_of_a_cut_plane_plays_its_animations() {
    let html = page(
        "transform-style: preserve-3d",
        "#blue { opacity: 0.9; transition: opacity 1s } #blue.on { opacity: 0.5 }",
    );
    let mut doc = Document::from_html("pieces.html", &html);
    doc.update(viewport());
    let blue = doc.element_by_id("blue").unwrap();
    step(&mut doc, |d| _ = d.set_class(blue, "on", true));
    let list = &doc.current().unwrap().display_list;
    let opacities = list
        .cmds
        .iter()
        .filter(|c| matches!(c, Cmd::PushOpacity { .. } | Cmd::PushLayer { .. }))
        .count();
    assert_eq!(opacities, 2, "the blue plane is drawn in two pieces");
    assert_eq!(list.animated.len(), 2, "each piece's opacity plays the transition");
}

/// Backgrounds that come and go before and after a scene move its commands, and the scene drawn again after
/// them is drawn where it is now; a scene in a plane that flattens is drawn again with the outer one.
#[test]
fn a_scene_moved_along_the_list_is_drawn_again_where_it_is() {
    let html = r#"<html><head><style>
        body { margin: 0; background: #fff }
        #stage { margin: 20px 50px; width: 100px; height: 100px; perspective: 400px }
        #scene { width: 100px; height: 100px; position: relative; transform-style: preserve-3d }
        .plane { position: absolute; inset: 0 }
        #red { background: #ff0000; transform: rotateY(30deg) }
        #blue { background: #0000ff; transform: rotateY(-30deg); opacity: 0.9 }
        #inner { position: absolute; inset: 20px; transform-style: preserve-3d; transform: rotateX(20deg) }
        #inner div { position: absolute; inset: 0; background: #0f0; transform: rotateY(50deg) }
        #blue.on { transform: rotateY(-50deg) translateZ(10px) }
        #inner.on div { background: #ff0 }
        .lit { background: #fd0 }
    </style></head><body><p id="before">Before</p><div id="stage"><div id="scene">
    <div class="plane" id="red">x</div><div class="plane" id="blue"><div id="inner"><div></div></div></div>
    </div></div><p id="after">After</p></body></html>"#;
    let mut doc = Document::from_html("moved.html", html);
    doc.update(viewport());
    let [before, after, blue, inner] = ["before", "after", "blue", "inner"].map(|id| doc.element_by_id(id).unwrap());
    let changes: [(NodeId, &str, bool); 7] = [
        (before, "lit", true),
        (blue, "on", true),
        (after, "lit", true),
        (inner, "on", true),
        (before, "lit", false),
        (blue, "on", false),
        (inner, "on", false),
    ];
    for (n, class, on) in changes {
        step(&mut doc, |d| _ = d.set_class(n, class, on));
        let record = last(&doc);
        assert_ne!(record.fallback, Some(Fallback::Space3d), "{class} {on}");
        assert!(
            matches!(record.path, PaintPath::Patch | PaintPath::Splice | PaintPath::Reshape),
            "{class} {on}: {:?}",
            record.path
        );
    }
}

/// Where two planes pass through each other, the line they cross along is antialiased, red shading into blue
/// with nothing of the page showing through.
#[test]
fn where_planes_cross_the_line_is_smooth() {
    let html = page(
        "transform-style: preserve-3d",
        "#red { transform: rotateZ(30deg) rotateY(30deg) } #blue { transform: rotateZ(30deg) rotateY(-30deg) }",
    );
    let mut doc = Document::from_html("smooth.html", &html);
    let frame = doc.frame(viewport());
    let image = doc.render_on_white(&frame, 1.0);
    let mut mixed = 0;
    for y in 76..125 {
        for x in 76..125 {
            let (dx, dy) = (x as f32 - 100.0, y as f32 - 100.0);
            if dx * dx + dy * dy > 24.0 * 24.0 {
                continue;
            }
            let [r, g, b, _] = image.pixel(x, y);
            assert!(g < 8, "the page shows through at ({x}, {y}): {:?}", [r, g, b]);
            if (40..216).contains(&r) && (40..216).contains(&b) {
                mixed += 1;
            }
        }
    }
    assert!(mixed >= 30, "{mixed} pixels shade from red into blue");
}

/// A plane cut along another that draws nowhere along the cut takes each pixel by its center on both sides of it:
/// a see-through plane's two pieces meet without a line drawn twice.
#[test]
fn a_cut_where_nothing_crosses_leaves_no_seam() {
    let html = r#"<html><head><style>
        body { margin: 0; background: #fff }
        #stage { position: absolute; left: 50px; top: 50px; width: 100px; height: 100px; perspective: 400px }
        #scene { width: 100px; height: 100px; position: relative; transform-style: preserve-3d }
        #blue { position: absolute; left: 10px; top: -40px; width: 20px; height: 20px; background: #00f;
            transform: rotateZ(20deg) rotateY(60deg) }
        #red { position: absolute; inset: 0; background: #f00; opacity: 0.5 }
    </style></head><body><div id="stage"><div id="scene"><div id="blue"></div><div id="red"></div></div></div>
    </body></html>"#;
    let mut doc = Document::from_html("seam.html", html);
    let frame = doc.frame(viewport());
    let cut = frame.display_list.cmds.iter().any(|c| {
        matches!(c, Cmd::PushClipPath(p) if p.parts.iter().all(|p| matches!(p.exact, Some(crate::paint::ExactShape::Cut { .. }))))
    });
    assert!(cut, "the red plane is cut along the blue one's");
    let image = doc.render_on_white(&frame, 1.0);
    let want = image.pixel(100, 100);
    for y in [60, 100, 140] {
        for x in 52..148 {
            let p = image.pixel(x, y);
            assert!(
                p.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 1),
                "({x}, {y}): {p:?} against {want:?}"
            );
        }
    }
}

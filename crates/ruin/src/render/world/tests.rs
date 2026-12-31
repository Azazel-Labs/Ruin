
use super::*;
use crate::document::Document;

/// A camera two units in front of a page 400 by 200 that's 4 units across, looking at its middle: 90 degrees wide.
fn view() -> WorldView {
    let px = 4.0 / 400.0;
    // Panel to view (x right, y up, looking along -z): x = px X, y = -px Y, z = px Z - 2. Clip: x, y as they are for a
    // square view, w = -z.
    let near = 0.1;
    let clip = [
        [px, 0.0, 0.0, 0.0],
        [0.0, -px, 0.0, 0.0],
        [0.0, 0.0, 0.0, -px],
        [0.0, 0.0, near, 2.0],
    ];
    let port = [10.0, 20.0, 300.0, 300.0];
    WorldView::new(clip, port, [400.0, 200.0], SceneDepth::reversed(port, near))
}

/// Which shader draws each item of a page in the world, by its rectangle's size.
fn shadings(html: &str) -> Vec<([f32; 2], Shading)> {
    let mut doc = Document::from_html("world.html", html);
    doc.set_in_world(true);
    let frame = doc.frame(crate::document::Viewport {
        width: 400.0,
        height: 200.0,
        auto_height: false,
    });
    let mut core = RenderCore::new(4096);
    core.prepare(&frame.display_list, doc.engine_mut());
    let mut runs = Vec::new();
    core.world_runs(0..core.instance_count(), &mut runs);
    assert!(
        runs.windows(2).all(|w| w[0].0.end == w[1].0.start && w[0].1 != w[1].1),
        "{runs:?}"
    );
    runs.iter()
        .flat_map(|(r, s)| r.clone().map(|k| (core.cpu_hot[k as usize].rect, *s)))
        .map(|(r, s)| ([r[2], r[3]], s))
        .collect()
}

/// The small shader draws boxes, borders of one color and letters, standing off the page or not, and one of its own draws
/// gradients. They leave what they can't do to the others: what a clip cuts, a border of two colors, a gradient in tiles
/// and a shadow.
#[test]
fn plain_boxes_are_drawn_by_the_small_shader() {
    let all = shadings(
        r#"<style>
            body { margin: 0; perspective: 800px }
            div { position: absolute; left: 20px; top: 20px; box-sizing: border-box }
            #fill { width: 101px; height: 20px; background: red; border-radius: 4px }
            #up { width: 102px; height: 20px; background: red; transform: translateZ(30px) rotateY(20deg) }
            #one { width: 103px; height: 20px; border: 2px solid red; border-radius: 4px }
            #two { width: 104px; height: 20px; border: 2px solid red; border-left-color: blue }
            #gradient { width: 105px; height: 20px; background: linear-gradient(red, blue) }
            #tiles { width: 111px; height: 20px; background: linear-gradient(red, blue) 0 0 / 10px 10px }
            #repeated { width: 112px; height: 20px; background: repeating-linear-gradient(45deg, red, blue 9px) }
            #shadow { width: 106px; height: 20px; box-shadow: 0 0 8px red }
            .clip { width: 200px; height: 100px; overflow: hidden }
            .clip div { height: 20px; background: red }
            #held { width: 107px }
            #cut { width: 208px }
            #lifted { transform: translateZ(30px) }
            #near { width: 109px }
            #edge { width: 110px; left: 100px }
            </style><div id=fill></div><div id=up></div><div id=one></div><div id=two></div><div id=gradient></div>
            <div id=tiles></div><div id=repeated></div><div id=shadow></div><div class=clip><div id=held></div><div id=cut></div></div>
            <div class=clip id=lifted><div id=near></div><div id=edge></div></div>"#,
    );
    let of = |w: f32| {
        let found: Vec<_> = all.iter().filter(|(size, _)| size[0] == w).map(|(_, s)| *s).collect();
        assert!(!found.is_empty(), "nothing {w} wide in {all:?}");
        found
    };
    for w in [101.0, 102.0, 103.0, 107.0, 109.0] {
        assert_eq!(of(w), [Shading::Plain], "{w} wide");
    }
    assert_eq!(of(105.0), [Shading::PlainGradients]);
    for w in [104.0, 208.0, 110.0] {
        assert_eq!(of(w), [Shading::Boxes], "{w} wide");
    }
    for w in [111.0, 112.0] {
        assert_eq!(of(w), [Shading::Gradients], "{w} wide");
    }
    assert!(all.iter().any(|(_, s)| *s == Shading::Boxes));
    let letters = shadings("<style>body { margin: 0 }</style><div>Letters</div>");
    assert!(
        letters.len() >= 7 && letters.iter().all(|(_, s)| *s == Shading::Plain),
        "{letters:?}"
    );
}

/// The shader that draws anything, which takes a driver longest to compile, is for boxes in a clip path with curved sides:
/// not for a layer in one, a path, or a filter.
#[test]
fn few_pages_need_the_big_shader() {
    let page = |inside: &str, clip: &str| {
        shadings(&format!(
            "<style>body {{ margin: 0 }}
                #c {{ position: absolute; width: 80px; height: 60px; clip-path: {clip} }}
                #c div {{ width: 70px; height: 50px }}</style><div id=c>{inside}</div>"
        ))
    };
    let has = |all: &[([f32; 2], Shading)], s| all.iter().any(|&(_, of)| of == s);
    let curved = "path('M 0 0 L 80 0 Q 60 30 40 60 Z')";
    let boxes = page("<div style='background: linear-gradient(red, blue)'></div>", curved);
    assert!(has(&boxes, Shading::Clipped), "{boxes:?}");
    for (inside, clip) in [
        (
            "<div style='background: linear-gradient(red, blue)'></div>",
            "polygon(0 0, 100% 20%, 50% 100%)",
        ),
        ("<div style='background: red; filter: blur(3px)'></div>", curved),
        ("<div style='background: red; filter: blur(20px)'></div>", curved),
        (
            "<div style='opacity: 0.5'><p>One</p><p style='margin-top: -30px'>Two</p></div>",
            "none",
        ),
    ] {
        let all = page(inside, clip);
        assert!(!all.is_empty(), "{inside} in {clip}");
        // A blur's own passes are flat, and only their composite is in the world.
        let world = [
            Shading::Plain,
            Shading::Boxes,
            Shading::Gradients,
            Shading::Pictures,
            Shading::Path,
        ];
        assert!(all.iter().all(|(_, s)| world.contains(s) || clip == curved), "{all:?}");
        assert!(
            !has(&all, Shading::Filter) && !has(&all, Shading::ClippedFilter),
            "{all:?}"
        );
    }
}

#[test]
fn the_camera_is_found_from_the_matrix() {
    let world = view().record().expect("seen in perspective");
    let near = |a: [f32; 4], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3);
    assert!(near(world[3], [0.0, 0.0, 200.0]), "eye {:?}", world[3]);
    // The corner of the view, one unit away: a unit to the left and up, 100 pixels of the page each.
    assert!(near(world[4], [-100.0, -100.0, -100.0]), "ray {:?}", world[4]);
    assert!(near(world[5], [200.0 / 300.0, 0.0, 0.0]), "ray_x {:?}", world[5]);
    assert!(near(world[6], [0.0, 200.0 / 300.0, 0.0]), "ray_y {:?}", world[6]);
    assert_eq!(world[3][3], 0.0);
}

#[test]
fn a_curve_is_the_page_wrapped_around_a_radius() {
    let world = |bend| WorldView { bend, ..view() }.record().unwrap()[3][3];
    let half = |bend, long: f32| assert!((world(bend) - long / std::f32::consts::PI).abs() < 1e-3, "{bend:?}");
    half(Bend::Y(180.0), 400.0);
    half(Bend::X(180.0), 200.0);
    half(Bend::Dome(180.0), 400.0);
    assert!(world(Bend::Y(-90.0)) < 0.0);
    // No farther than it can go.
    assert_eq!(world(Bend::Dome(300.0)), world(Bend::Dome(180.0)));
}

#[test]
fn a_view_with_no_perspective_or_a_squashed_panel_has_no_record() {
    let mut flat = view();
    flat.panel_to_clip = [
        [0.01, 0.0, 0.0, 0.0],
        [0.0, -0.01, 0.0, 0.0],
        [0.0, 0.0, 0.01, 0.0],
        [0.0, 0.0, 0.5, 1.0],
    ];
    assert_eq!(flat.record(), None);
    let mut squashed = view();
    squashed.panel_to_clip[0] = [0.0; 4];
    assert_eq!(squashed.record(), None);
}

#[test]
fn a_flat_panel_has_a_record_from_behind_when_it_shows_there() {
    let mut from_behind = view();
    // The page turned half around its upright axis.
    from_behind.panel_to_clip[0] = from_behind.panel_to_clip[0].map(|v| -v);
    from_behind.panel_to_clip[2] = from_behind.panel_to_clip[2].map(|v| -v);
    assert_eq!(from_behind.record(), None);
    from_behind.behind = 0.5;
    let world = from_behind.record().expect("it shows");
    assert_eq!((world[3][2] < 0.0, world[11][3]), (true, 0.5));
}

#[test]
fn depths_are_distances() {
    let v = [0.0; 4];
    let at = |s: SceneDepth, d: f32| 1.0 / (d * s.decode[0] + s.decode[1]);
    let (near, far) = (0.5f32, 100.0f32);
    for distance in [0.5f32, 3.0, 60.0] {
        let infinite = near / distance;
        let forward = far * (distance - near) / (distance * (far - near));
        let close = |found: f32| assert!((found / distance - 1.0).abs() < 1e-3, "{found} for {distance}");
        close(at(SceneDepth::reversed(v, near), infinite));
        close(at(SceneDepth::forward(v, near, far), forward));
        close(at(SceneDepth::reversed_far(v, near, far), 1.0 - forward));
    }
}

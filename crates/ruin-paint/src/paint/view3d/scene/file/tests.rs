use super::super::super::{Color, Px, World};
use super::*;

/// Every shape and attribute there is.
const ALL: &str = r##"<scene light="0 1 0.5">
  <camera eye="0 6 12" target="0 1 0" up="0 1 0" fov="40deg" near="0.5" />
  <material name="gold" stroke="var(--accent, gold)" stroke-width="0.06" />
  <group name="score" class="panel big" translate="0 -3 0" rotate="y -12deg" scale="2">
    <block center="0 0 0" size="4 1 0.2" fill="#123" along="1 0 1, 0 1 0" taper="0.5" />
    <text name="home" at="-1.8 0 0.11" size="0.4" fill="white">HOME
      &amp; AWAY</text>
    <ring name="clock" center="1.4 0 0.11" radius="0.35" material="gold" normal="0 0 1" hover:stroke-width="3px" />
  </group>
  <group rotate="1 1 0 0.25turn" scale="1 2 3" />
  <segment a="0 0 0" b="1 0 0" />
  <polyline points="0 0 0, 1 0 0, 1 0 1" />
  <polygon points="0 0 0, 1 0 0, 1 0 1" />
  <arc center="0 0 0" radius="5vh" from="10" sweep="270deg" />
  <disc center="0 0 0" radius="4px" facing-camera />
  <sector center="0 0 0" radius="2" from="0" sweep="90" />
  <grid origin="0 0 0" u="1 0 0" v="0 0 1" cells="10 20" />
  <arrow from="0 0 0" to="0 2 0" head="12px" />
  <sphere center="0 0 0" radius="1" active:fill="red" visibility="hidden" />
  <capsule a="0 0 0" b="0 1 0" radius="0.2" />
</scene>"##;

/// The same scene, by hand.
fn by_hand() -> Scene {
    let mut s = Scene::new();
    s.set_light([0.0, 1.0, 0.5]);
    s.set_material_property("gold", "stroke", "var(--accent, gold)")
        .unwrap();
    s.set_material_property("gold", "stroke-width", "0.06").unwrap();
    let score = s.add(Shape::group());
    s.set_name(score, Some("score"));
    s.set_class(score, "panel", true);
    s.set_class(score, "big", true);
    let at = Transform::translate([0.0, -3.0, 0.0])
        .rotate([0.0, 1.0, 0.0], -12.0)
        .scale(2.0);
    s.set_transform(score, at);
    let block = Shape::block([0.0; 3], [4.0, 1.0, 0.2]).along([1.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    let block = s.add_to(score, block.taper(0.5)).unwrap();
    s.set_property(block, "fill", "#123").unwrap();
    let home = s
        .add_to(score, Shape::text([-1.8, 0.0, 0.11], "HOME & AWAY", World(0.4)))
        .unwrap();
    s.set_name(home, Some("home"));
    s.set_property(home, "fill", "white").unwrap();
    let clock = Shape::ring([1.4, 0.0, 0.11], World(0.35)).normal([0.0, 0.0, 1.0]);
    let clock = s.add_to(score, clock).unwrap();
    s.set_name(clock, Some("clock"));
    s.use_material(clock, Some("gold"));
    s.set_state_property(clock, NodeState::Hover, "stroke-width", "3px")
        .unwrap();
    let turned = s.add(Shape::group());
    s.set_transform(
        turned,
        Transform::IDENTITY
            .rotate([1.0, 1.0, 0.0], 90.0)
            .scale3([1.0, 2.0, 3.0]),
    );
    let corner = [[0.0; 3], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]];
    s.add(Shape::segment(corner[0], corner[1]));
    s.add(Shape::polyline(&corner));
    s.add(Shape::polygon(&corner));
    s.add(Shape::arc([0.0; 3], Length::View(0.05), 10.0, 270.0));
    s.add(Shape::disc([0.0; 3], Px(4.0)).facing_camera());
    s.add(Shape::sector([0.0; 3], World(2.0), 0.0, 90.0));
    s.add(Shape::grid([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [10, 20]));
    s.add(Shape::arrow([0.0; 3], [0.0, 2.0, 0.0], Px(12.0)));
    let ball = s.add(Shape::sphere([0.0; 3], World(1.0)));
    s.set_state_style(ball, NodeState::Active, Style::new().fill(Color::from_hex(0xff0000)));
    s.set_property(ball, "visibility", "hidden").unwrap();
    s.add(Shape::capsule([0.0; 3], [0.0, 1.0, 0.0], World(0.2)));
    s
}

#[test]
fn a_file_is_the_scene_built_by_hand() {
    let file = SceneFile::read("all.scene", ALL);
    assert_eq!(file.diagnostics, []);
    assert_eq!(file.scene, by_hand());
    let camera = Camera::look_at([0.0, 6.0, 12.0], [0.0, 1.0, 0.0])
        .fov_deg(40.0)
        .near(0.5);
    assert_eq!(file.camera, Some(camera));
}

#[test]
fn a_camera_with_a_height_is_orthographic() {
    let file = SceneFile::read("top.scene", r#"<scene><camera eye="0 50 0" height="12.5" /></scene>"#);
    assert_eq!(file.diagnostics, []);
    let camera = Camera::look_at([0.0, 50.0, 0.0], [0.0; 3]).orthographic(12.5);
    assert_eq!(file.camera, Some(camera));
}

#[test]
fn what_is_wrong_is_said_where_it_is_and_the_rest_is_read() {
    let text = r#"<scene>
  <spere center="0 0 0" radius="1" />
  <ring center="0 0" radius="1" colour="red" />
  <disc center="0 0 0" fil="red" radius="2em" />
  <group name="kept" rotate="40" hover:fill="notacolor">stray<sphere center="1 0 0" radius="1" /></group>
  <segment a="0 0 0" />
  <camera eye="0 0 0" />
  <timeline name="in" length="1.2s"><marker name="hold" at="1s" /></timeline>
</scene>"#;
    let source = Source::new("bad.scene", text);
    let file = SceneFile::read_as(SourceId(0), &source);
    let said: Vec<(&str, u32, Option<&str>)> = (file.diagnostics.iter())
        .map(|d| (d.code, source.line_col(d.span.start).0, d.help.as_deref()))
        .collect();
    let takes = |what: &'static str| Some(what);
    assert_eq!(
        said,
        [
            ("unknown-element", 2, Some("did you mean `<sphere>`?")),
            ("invalid-value", 3, takes("it takes three numbers: `0 1 0`")),
            ("unknown-attribute", 3, None),
            ("unknown-attribute", 4, Some("did you mean `fill`?")),
            ("invalid-value", 4, takes("it takes a length: `2`, `12px` or `5vh`")),
            (
                "invalid-value",
                5,
                takes("it takes an axis and an angle: `y 40deg` or `1 1 0 40deg`")
            ),
            ("invalid-value", 5, None),
            ("stray-text", 5, Some("put it in a `<text at=\"0 0 0\" size=\"1\">`")),
            ("missing-attribute", 6, None),
            (
                "invalid-camera",
                7,
                Some(
                    "its eye must be apart from its target, its `fov` between 0 and 180, and its `near` and `height` \
                     more than 0"
                )
            ),
            ("planned-element", 8, None),
        ]
    );
    let kept = file.scene.find("kept").unwrap();
    assert_eq!(file.scene.children(Some(kept)).len(), 1);
    assert_eq!(file.camera, None);
}

/// The shapes that a changelog shows are what people copy: they're read without a complaint.
#[test]
fn the_shapes_in_the_changelog_are_read() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // The changelogs of old releases move to docs/.
    let folders = ["changes", "docs"].map(|d| std::fs::read_dir(root.join(d)).unwrap());
    let files = (folders.into_iter().flatten().map(|f| f.unwrap().path())).chain([root.join("CHANGELOG.md")]);
    let mut read = 0;
    for path in files.filter(|p| p.extension().is_some_and(|e| e == "md")) {
        let text = std::fs::read_to_string(&path).unwrap();
        for code in text.split('`') {
            // An SVG has a `<text>` too.
            let of_scene =
                |(name, ..): &(&str, &[&str], &[&str])| *name != "text" && code.starts_with(&format!("<{name} "));
            if SHAPES.iter().any(of_scene) {
                let file = SceneFile::read("changelog", code);
                assert!(
                    file.diagnostics.is_empty(),
                    "{code} in {}: {:?}",
                    path.display(),
                    file.diagnostics
                );
                read += 1;
            }
        }
    }
    assert!(read > 0, "none was found, though 0.219.0's changelog has one");
}

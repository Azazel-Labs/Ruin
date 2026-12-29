use super::*;
use crate::paint::Rect;
use crate::paint::view3d::{Camera, Color, LineCap, Px, Stroke, View3d, World};

fn shapes(scene: &Scene, var: &dyn Fn(&str) -> Option<Color>) -> Vec<Shape3d> {
    let mut v = View3d::new(Camera::orbit([0.0; 3], 30.0, 30.0, 20.0));
    v.add(|d| scene.record(d, var));
    v.into_shapes()
}

fn no_vars(_: &str) -> Option<Color> {
    None
}

fn unpicked(mut s: Vec<Shape3d>) -> Vec<Shape3d> {
    for s in &mut s {
        s.pick = None;
    }
    s
}

const GOLD: Color = Color::rgba(0.95, 0.8, 0.4, 1.0);

#[test]
fn a_scene_draws_what_the_same_calls_to_draw3d_draw() {
    let mut scene = Scene::new();
    let lines = scene.add(Shape::group());
    scene.set_style(
        lines,
        Style::new().stroke(GOLD).stroke_width(Px(2.0)).dash(Px(4.0), Px(2.0)),
    );
    scene.add_to(lines, Shape::ring([0.0; 3], World(3.0)).normal([0.0, 0.0, 1.0]));
    scene.add_to(
        lines,
        Shape::arc([1.0, 0.0, 0.0], World(2.0), 30.0, 90.0).from([0.0, 0.0, 1.0]),
    );
    scene.add_to(lines, Shape::polyline(&[[0.0; 3], [1.0, 2.0, 3.0], [4.0, 0.0, 1.0]]));
    scene.add_to(lines, Shape::grid([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [4, 3]));
    scene.add_to(lines, Shape::arrow([0.0; 3], [0.0, 2.0, 0.0], Px(8.0)));
    let ball = scene.add(Shape::sphere([1.0, 1.0, 1.0], World(0.5)));
    scene.set_style(ball, Style::new().fill(Color::WHITE));
    scene.set_property(ball, "stroke", "none").unwrap();
    let dot = scene.add(Shape::disc([2.0, 0.0, 0.0], Px(4.0)).facing_camera());
    scene.set_property(dot, "fill", "#3dd6c6").unwrap();
    let block = scene.add(Shape::block([0.0, 1.0, 0.0], [2.0, 2.0, 1.0]).taper(0.5));
    scene.set_property(block, "fill", "white").unwrap();
    scene.set_light([1.0, 1.0, 0.0]);

    let mut v = View3d::new(Camera::orbit([0.0; 3], 30.0, 30.0, 20.0));
    v.add(|d| {
        d.light([1.0, 1.0, 0.0]);
        d.stroke(Stroke::px(2.0).color(GOLD).dash(Px(4.0), Px(2.0)));
        d.ring([0.0; 3], World(3.0)).normal([0.0, 0.0, 1.0]);
        d.arc([1.0, 0.0, 0.0], World(2.0), 30.0, 90.0).from([0.0, 0.0, 1.0]);
        d.polyline(&[[0.0; 3], [1.0, 2.0, 3.0], [4.0, 0.0, 1.0]]);
        d.grid([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [4, 3]);
        d.arrow([0.0; 3], [0.0, 2.0, 0.0], Px(8.0));
        d.no_stroke().fill(Color::WHITE).sphere([1.0, 1.0, 1.0], World(0.5));
        d.stroke(Stroke::px(1.0)).fill(Color::from_hex(0x3dd6c6));
        d.disc([2.0, 0.0, 0.0], Px(4.0)).facing_camera();
        d.fill(Color::WHITE).block([0.0, 1.0, 0.0], [2.0, 2.0, 1.0]).taper(0.5);
    });
    assert_eq!(unpicked(shapes(&scene, &no_vars)), v.shapes());
}

#[test]
fn each_value_comes_from_the_top_layer_that_sets_it_then_the_parent() {
    let mut scene = Scene::new();
    let group = scene.add(Shape::group());
    scene.set_property(group, "stroke-width", "3px").unwrap();
    scene.set_property(group, "opacity", "0.5").unwrap();
    let ring = scene.add_to(group, Shape::ring([0.0; 3], World(1.0))).unwrap();
    scene.set_material("chalk", Style::new().stroke(Color::WHITE).dash(Px(2.0), Px(2.0)));
    scene.use_material(ring, Some("chalk"));
    let at = |scene: &Scene| shapes(scene, &no_vars)[0].stroke.unwrap();
    let s = at(&scene);
    assert_eq!(
        (s.width, s.dash, s.color),
        (Px(3.0), Some([Px(2.0), Px(2.0)]), Color::WHITE.with_alpha(0.5))
    );
    // Its own value beats the material's; an override beats both.
    scene.set_property(ring, "stroke", "red").unwrap();
    assert_eq!(at(&scene).color, Color::rgba(1.0, 0.0, 0.0, 0.5));
    scene.set_override_property(ring, "stroke", "blue").unwrap();
    scene.set_override_property(ring, "stroke-dasharray", "none").unwrap();
    assert_eq!(
        (at(&scene).color, at(&scene).dash),
        (Color::rgba(0.0, 0.0, 1.0, 0.5), None)
    );
    // Taking the override away puts the node's own value back; a material changes every node using it.
    scene.set_override(ring, Style::default());
    scene
        .set_material_property("chalk", "stroke-dasharray", "6px 1px")
        .unwrap();
    assert_eq!(at(&scene).dash, Some([Px(6.0), Px(1.0)]));
    assert_eq!(at(&scene).color, Color::rgba(1.0, 0.0, 0.0, 0.5));
    // Opacity multiplies down the tree; hidden groups hide what they hold unless it shows itself.
    scene.set_property(ring, "opacity", "50%").unwrap();
    assert_eq!(at(&scene).color.a, 0.25);
    scene.set_property(group, "visibility", "hidden").unwrap();
    assert!(shapes(&scene, &no_vars).is_empty());
    scene.set_property(ring, "visibility", "visible").unwrap();
    assert_eq!(shapes(&scene, &no_vars).len(), 1);
}

#[test]
fn hovered_and_pressed_values_sit_between_the_overrides_and_the_nodes_own_and_groups_have_them_for_what_they_hold() {
    let mut scene = Scene::new();
    let group = scene.add(Shape::group());
    let ring = scene.add_to(group, Shape::ring([0.0; 3], World(1.0))).unwrap();
    let other = scene.add(Shape::ring([0.0; 3], World(2.0)));
    scene.set_property(ring, "stroke", "red").unwrap();
    scene
        .set_state_property(ring, NodeState::Hover, "stroke", "blue")
        .unwrap();
    scene
        .set_state_property(ring, NodeState::Active, "stroke", "lime")
        .unwrap();
    scene
        .set_state_property(group, NodeState::Hover, "stroke-width", "4px")
        .unwrap();
    assert!(
        scene
            .set_state_property(ring, NodeState::Hover, "colour", "red")
            .failed()
    );
    let at = |scene: &Scene| shapes(scene, &no_vars)[0].stroke.unwrap();
    let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
    assert_eq!((at(&scene).color, at(&scene).width), (red, Px(1.0)));
    // Hovering the ring hovers its group: the group's hover value is inherited, under the ring's own.
    assert!(scene.set_hovered(&[ring]).changed());
    assert!(!scene.set_hovered(&[ring]).changed(), "no change");
    assert!(scene.is(group, NodeState::Hover) && !scene.is(other, NodeState::Hover));
    assert_eq!(
        (at(&scene).color, at(&scene).width),
        (Color::rgba(0.0, 0.0, 1.0, 1.0), Px(4.0))
    );
    // Pressed beats hovered; an override beats both.
    scene.set_pressed(&[ring]);
    assert_eq!(at(&scene).color, Color::rgba(0.0, 1.0, 0.0, 1.0));
    scene.set_override_property(ring, "stroke", "white").unwrap();
    assert_eq!(at(&scene).color, Color::WHITE);
    scene.set_override(ring, Style::default());
    // A removed node is no longer hovered; nothing hovered is the node's own look again.
    scene.set_pressed(&[]);
    scene.remove(ring);
    assert!(!scene.is(group, NodeState::Hover));
    scene.set_hovered(&[]);
    assert_eq!(
        scene.state_style(group, NodeState::Hover).unwrap().stroke_width,
        Some(Px(4.0))
    );
}

#[test]
fn var_reads_the_pages_custom_properties_with_a_fallback_or_the_parents_value() {
    let mut scene = Scene::new();
    let group = scene.add(Shape::group());
    scene.set_property(group, "fill", "white").unwrap();
    let a = scene.add_to(group, Shape::disc([0.0; 3], Px(3.0))).unwrap();
    let b = scene.add_to(group, Shape::disc([1.0, 0.0, 0.0], Px(3.0))).unwrap();
    scene.set_property(a, "fill", "var(--accent)").unwrap();
    scene.set_property(b, "fill", "var(--missing, gold)").unwrap();
    assert_eq!(&*scene.vars(), &[Arc::from("--accent"), Arc::from("--missing")]);
    let theme = |name: &str| (name == "--accent").then(|| parse_color("#ff8800").unwrap());
    let fills: Vec<_> = shapes(&scene, &theme).iter().map(|s| s.fill.unwrap()).collect();
    assert_eq!(fills, [Color::from_hex(0xff8800), Color::from_hex(0xffd700)]);
    // Unset with no fallback, it's left to the parent, as CSS leaves it.
    let fills: Vec<_> = shapes(&scene, &no_vars).iter().map(|s| s.fill.unwrap()).collect();
    assert_eq!(fills, [Color::WHITE, Color::from_hex(0xffd700)]);
}

#[test]
fn properties_are_read_as_css_writes_them_and_bad_ones_are_refused() {
    let mut s = Style::new();
    s.set("stroke-width", "0.25").unwrap();
    assert_eq!(s.stroke_width, Some(World(0.25)));
    s.set("Stroke-Width", "10vh").unwrap();
    assert_eq!(s.stroke_width, Some(Length::View(0.1)));
    s.set("stroke", "oklch(70% 0.1 200 / 50%)").unwrap();
    s.set("stroke-linecap", "square").unwrap();
    s.set("pointer-events", "none").unwrap();
    s.set("hidden-line-opacity", "0").unwrap();
    assert_eq!(
        (s.stroke_linecap, s.pickable, s.hidden_line_opacity),
        (Some(LineCap::Square), Some(false), Some(0.0))
    );
    assert_eq!(
        s.set("stroke-width", "-1px"),
        Err(StyleError::Invalid {
            property: "stroke-width",
            value: "-1px".into()
        })
    );
    assert_eq!(
        s.set("stroke-width", "2em"),
        Err(StyleError::Invalid {
            property: "stroke-width",
            value: "2em".into()
        })
    );
    assert_eq!(
        s.set("fill", "red blue"),
        Err(StyleError::Invalid {
            property: "fill",
            value: "red blue".into()
        })
    );
    assert_eq!(
        s.set("fill", "var(accent)"),
        Err(StyleError::Invalid {
            property: "fill",
            value: "var(accent)".into()
        })
    );
    assert_eq!(s.set("color", "red"), Err(StyleError::Unknown("color".into())));
    s.set("stroke-width", "unset").unwrap();
    assert_eq!(s.stroke_width, None);
    s.set("all", "unset").unwrap();
    assert_eq!(s, Style::default());
}

#[test]
fn transforms_place_a_node_inside_its_groups() {
    let mut scene = Scene::new();
    let arm = scene.add(Shape::group());
    scene.set_transform(
        arm,
        Transform::translate([10.0, 0.0, 0.0]).rotate([0.0, 1.0, 0.0], 90.0),
    );
    let hand = scene.add_to(arm, Shape::group()).unwrap();
    scene.set_transform(hand, Transform::translate([2.0, 0.0, 0.0]).scale(3.0));
    let ball = scene.add_to(hand, Shape::sphere([1.0, 0.0, 0.0], World(0.5))).unwrap();
    scene.set_property(ball, "fill", "white").unwrap();
    // Turned a quarter round +y, +x goes to -z: the hand is 2 to -z of the arm, the ball 3 more.
    let near = |a: Vec3, b: Vec3| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
    let p = scene.world_point(ball, [1.0, 0.0, 0.0]).unwrap();
    assert!(near(p, [10.0, 0.0, -5.0]), "{p:?}");
    let Geometry::Sphere { center, radius, .. } = &shapes(&scene, &no_vars)[0].geometry else {
        panic!("a sphere")
    };
    assert!(near(*center, p), "{center:?}");
    assert!(matches!(radius, World(r) if (r - 1.5).abs() < 1e-5));
    assert!(
        !scene
            .set_transform(ball, Transform::translate([f32::NAN, 0.0, 0.0]))
            .changed()
    );
    // A group that only moves moves what it holds.
    let shift = scene.add(Shape::group());
    scene.set_transform(shift, Transform::translate([0.0, 4.0, 0.0]));
    scene.move_to(arm, Some(shift));
    let Geometry::Sphere { center, .. } = &shapes(&scene, &no_vars)[0].geometry else {
        panic!("a sphere")
    };
    assert!(near(*center, [10.0, 4.0, -5.0]), "{center:?}");
}

#[test]
fn handles_name_one_node_and_picks_find_it() {
    let mut scene = Scene::new();
    let a = scene.add(Shape::disc([0.0; 3], Px(20.0)).facing_camera());
    scene.set_property(a, "fill", "white").unwrap();
    assert_eq!(SceneNode::from_bits(a.to_bits()), Some(a));
    assert_eq!(SceneNode::from_pick(a.pick_id()), Some(a));
    assert_eq!(SceneNode::from_pick(7), None);
    assert_eq!(SceneNode::from_bits(0), None);
    let mut v = View3d::new(Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
    v.add(|d| scene.record(d, &no_vars));
    let content = Rect::new(0.0, 0.0, 200.0, 200.0);
    assert_eq!(
        v.pick(content, [100.0, 100.0], 3.0).and_then(SceneNode::from_pick),
        Some(a)
    );
    scene.set_property(a, "pointer-events", "none").unwrap();
    v.record(|d| scene.record(d, &no_vars));
    assert_eq!(v.pick(content, [100.0, 100.0], 3.0), None);
    // A removed node's handle never names the node that takes its place.
    assert!(scene.remove(a));
    let b = scene.add(Shape::group());
    assert!(!scene.contains(a) && scene.contains(b) && a != b);
    assert!(!scene.set_name(a, Some("gone")).changed());
}

#[test]
fn nodes_are_found_by_name_and_class_and_moved_between_groups() {
    let mut scene = Scene::new();
    let sun = scene.add(Shape::group());
    let earth = scene.add_to(sun, Shape::sphere([0.0; 3], World(1.0))).unwrap();
    let moon = scene.add_to(earth, Shape::sphere([2.0, 0.0, 0.0], World(0.3))).unwrap();
    scene.set_name(earth, Some("earth"));
    scene.set_class(earth, "body", true);
    scene.set_class(moon, "body", true);
    assert!(!scene.set_class(moon, "body", true).changed());
    assert_eq!(scene.find("earth"), Some(earth));
    assert_eq!(scene.with_class("body"), [earth, moon]);
    assert_eq!(scene.walk().collect::<Vec<_>>(), [sun, earth, moon]);
    // A group can't go inside what it holds; moving a node to its own parent draws it last.
    assert!(!scene.move_to(sun, Some(moon)));
    assert!(scene.move_to(moon, Some(sun)));
    assert_eq!(scene.children(Some(sun)), [earth, moon]);
    assert!(scene.move_to(earth, Some(sun)));
    assert_eq!(scene.children(Some(sun)), [moon, earth]);
    assert_eq!(scene.parent(moon), Some(sun));
    // Removing a group removes what it holds.
    assert!(scene.remove(sun));
    assert!(scene.is_empty() && !scene.contains(moon));
}

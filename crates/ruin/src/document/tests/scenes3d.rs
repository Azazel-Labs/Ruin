use super::*;
use crate::document::view3d::scene::{SceneNode, Shape, Style, Transform};
use crate::document::view3d::{Camera, Px, World};
use crate::layout::Rect;
use crate::style::values::Color;

const PAGE: &str = "<html><head><style>#a { --ink: #3dd6c6 } #a.warm { --ink: #f08a4b }</style></head><body style='margin:0;background:black'><div id='a' style='position:relative;overflow:clip;margin:20px;width:200px;height:100px'><span id='tag' style='position:absolute;left:0;top:0;width:30px;height:12px'>K1</span></div></body></html>";

fn fills(doc: &Document, view: NodeId) -> Vec<Option<Color>> {
    doc.view3d(view).unwrap().shapes().iter().map(|s| s.fill).collect()
}

#[test]
fn a_scene_is_drawn_into_its_view_at_each_update_it_changed_as_a_fresh_frame_draws_it() {
    let mut doc = Document::from_html("scenes", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    let mut dot = None;
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        let scene = d.scene3d_mut(a).unwrap();
        let group = scene.add(Shape::group());
        scene.set_property(group, "stroke", "none").unwrap();
        let n = scene
            .add_to(group, Shape::disc([0.0; 3], Px(8.0)).facing_camera())
            .unwrap();
        scene.set_property(n, "fill", "var(--ink)").unwrap();
        dot = Some(n);
    });
    let dot = dot.unwrap();
    assert_eq!(fills(&doc, a), [Some(Color::from_hex(0x3dd6c6))]);
    // Moving a node redraws it; what draw3d draws goes over the scene.
    step(&mut doc, |d| {
        let scene = d.scene3d_mut(a).unwrap();
        scene.set_transform(dot, Transform::translate([1.0, 0.0, 0.0]));
        d.draw3d(a, |d| {
            d.fill(Color::WHITE).disc([0.0; 3], Px(2.0)).facing_camera();
        });
    });
    assert_eq!(fills(&doc, a), [Some(Color::from_hex(0x3dd6c6)), Some(Color::WHITE)]);
    // A class that changes the custom property recolors the scene in the same update.
    step(&mut doc, |d| {
        d.set_class(a, "warm", true);
    });
    assert_eq!(fills(&doc, a), [Some(Color::from_hex(0xf08a4b)), Some(Color::WHITE)]);
    // An override over it, then taking the scene away leaves what the app drew.
    step(&mut doc, |d| {
        let scene = d.scene3d_mut(a).unwrap();
        scene.set_override(dot, Style::new().fill(Color::WHITE).opacity(0.5));
    });
    assert_eq!(fills(&doc, a)[0], Some(Color::WHITE.with_alpha(0.5)));
    step(&mut doc, |d| {
        assert!(d.remove_scene3d(a).changed());
    });
    assert_eq!(fills(&doc, a), [Some(Color::WHITE)]);
}

#[test]
fn a_click_picks_a_scene_node_and_a_label_follows_one() {
    let mut doc = Document::from_html("scene picks", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    let tag = doc.element_by_id("tag").unwrap();
    let mut ids = None;
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        let scene = d.scene3d_mut(a).unwrap();
        let arm = scene.add(Shape::group());
        let ball = scene.add_to(arm, Shape::sphere([0.0; 3], World(0.6))).unwrap();
        scene.set_property(ball, "fill", "white").unwrap();
        ids = Some((arm, ball));
    });
    let (arm, ball) = ids.unwrap();
    step(&mut doc, |d| {
        assert!(d.pin3d_to(tag, a, ball, [0.0, 0.6, 0.0], (0.5, 1.0)).changed());
    });
    let v = doc.drawn_rect(a).unwrap();
    let mid = (v.x + v.w / 2.0, v.y + v.h / 2.0);
    assert_eq!(doc.pick_scene3d(a, mid.0, mid.1), Some(ball));
    assert_eq!(doc.pick_scene3d(a, v.x + 2.0, v.y + 2.0), None);
    let seen = |doc: &Document| {
        let p = doc.scene3d(a).unwrap().world_point(ball, [0.0, 0.6, 0.0]).unwrap();
        let (x, y) = doc.project3d(a, p).unwrap();
        (v.x + x, v.y + y)
    };
    let close = |r: Rect, (x, y): (f32, f32)| (r.x + r.w / 2.0 - x).abs() < 1e-3 && (r.bottom() - y).abs() < 1e-3;
    let r = doc.drawn_rect(tag).unwrap();
    assert!(close(r, seen(&doc)), "{r:?} vs {:?}", seen(&doc));
    // The group moves: the ball goes with it, and so does its label.
    step(&mut doc, |d| {
        let scene = d.scene3d_mut(a).unwrap();
        scene.set_transform(arm, Transform::translate([2.0, 1.0, 0.0]));
    });
    let r = doc.drawn_rect(tag).unwrap();
    assert!(close(r, seen(&doc)), "{r:?} vs {:?}", seen(&doc));
    assert_eq!(doc.pick_scene3d(a, mid.0, mid.1), None);
    // A node taken out of the scene hides its label.
    step(&mut doc, |d| {
        d.scene3d_mut(a).unwrap().remove(arm);
    });
    let r = doc.drawn_rect(tag).unwrap();
    assert!(r.right() <= v.x - 1.0 + 1e-3, "{r:?}");
    // Removed with the view's element.
    step(&mut doc, |d| {
        d.remove(a).unwrap();
    });
    assert!(doc.scene3d(a).is_none());
}

#[test]
fn pointers_hover_press_and_click_scene_nodes_and_their_groups() {
    use crate::document::view3d::scene::NodeState;
    use crate::document::{Button, Input, Pointer, SceneEvent, User};

    let mut doc = Document::from_html("scene input", PAGE);
    doc.set_event_log(true);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    let mut ids = None;
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        let scene = d.scene3d_mut(a).unwrap();
        let arm = scene.add(Shape::group());
        let ball = scene.add_to(arm, Shape::sphere([0.0; 3], World(0.6))).unwrap();
        scene.set_property(ball, "fill", "white").unwrap();
        scene.set_state_property(arm, NodeState::Hover, "fill", "gold").unwrap();
        scene
            .set_state_property(ball, NodeState::Active, "fill", "red")
            .unwrap();
        ids = Some((arm, ball));
    });
    let (arm, ball) = ids.unwrap();
    let v = doc.drawn_rect(a).unwrap();
    let mid = (v.x + v.w / 2.0, v.y + v.h / 2.0);
    let fill = |doc: &Document| fills(doc, a)[0];
    let input = |doc: &mut Document, input: Input<'_>| {
        doc.input(User::FIRST, input);
    };
    let at = |x: f32, y: f32| Pointer::mouse(x, y);
    let scene_events = |doc: &Document| -> Vec<(SceneNode, SceneEvent)> {
        doc.events()
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Scene { node, event } => {
                    assert_eq!(e.node, a);
                    Some((node, event))
                }
                _ => None,
            })
            .collect()
    };
    // The pointer on the ball hovers it and its group: the group's hover value is inherited, under the ball's own.
    input(&mut doc, Input::PointerMove(at(mid.0, mid.1)));
    step(&mut doc, |_| {});
    let scene = doc.scene3d(a).unwrap();
    assert!(scene.is(ball, NodeState::Hover) && scene.is(arm, NodeState::Hover));
    assert_eq!(fill(&doc), Some(Color::WHITE));
    step(&mut doc, |d| {
        d.scene3d_mut(a).unwrap().style_mut(ball).unwrap().fill = None;
    });
    assert_eq!(fill(&doc), Some(Color::from_hex(0xffd700)));
    // Pressing it is its press, and it's pressed while held; letting go without moving is a click.
    let down = Input::PointerDown {
        pointer: at(mid.0, mid.1),
        button: Button::Primary,
    };
    input(&mut doc, down);
    assert_eq!(scene_events(&doc), [(ball, SceneEvent::Press { x: mid.0, y: mid.1 })]);
    step(&mut doc, |_| {});
    assert!(doc.scene3d(a).unwrap().is(arm, NodeState::Active));
    assert_eq!(fill(&doc), Some(Color::from_hex(0xff0000)));
    let up = Input::PointerUp {
        pointer: at(mid.0, mid.1),
        button: Button::Primary,
    };
    input(&mut doc, up);
    assert_eq!(
        scene_events(&doc),
        [(ball, SceneEvent::Release), (ball, SceneEvent::Click)]
    );
    step(&mut doc, |_| {});
    assert_eq!(fill(&doc), Some(Color::from_hex(0xffd700)));
    // A press dragged further than a click goes is no click.
    input(&mut doc, down);
    step(&mut doc, |_| {});
    let far = (mid.0 + 20.0, mid.1);
    input(&mut doc, Input::PointerMove(at(far.0, far.1)));
    assert_eq!(scene_events(&doc), [(ball, SceneEvent::Drag { x: far.0, y: far.1 })]);
    input(
        &mut doc,
        Input::PointerUp {
            pointer: at(far.0, far.1),
            button: Button::Primary,
        },
    );
    assert_eq!(
        scene_events(&doc),
        [
            (ball, SceneEvent::Drag { x: far.0, y: far.1 }),
            (ball, SceneEvent::Release)
        ]
    );
    // A press dragged off the view, and off the page, still ends on the ball, as a click when it didn't move.
    input(&mut doc, down);
    input(&mut doc, Input::PointerMove(at(900.0, 900.0)));
    input(
        &mut doc,
        Input::PointerUp {
            pointer: at(900.0, 900.0),
            button: Button::Primary,
        },
    );
    let ends = scene_events(&doc);
    assert_eq!(ends.last(), Some(&(ball, SceneEvent::Release)));
    assert!(ends.iter().all(|(n, _)| *n == ball));
    // A cancelled press is no click.
    input(&mut doc, down);
    input(&mut doc, Input::PointerCancel(at(mid.0, mid.1)));
    assert_eq!(scene_events(&doc).last(), Some(&(ball, SceneEvent::Release)));
    assert!(!scene_events(&doc).contains(&(ball, SceneEvent::Click)));
    // Off the ball, nothing is hovered and nothing pressed.
    step(&mut doc, |_| {});
    let scene = doc.scene3d(a).unwrap();
    assert!(!scene.is(arm, NodeState::Hover) && !scene.is(arm, NodeState::Active));
    assert_eq!(fill(&doc), None);
    // A press on the view off every node is no scene event.
    input(
        &mut doc,
        Input::PointerDown {
            pointer: at(v.x + 2.0, v.y + 2.0),
            button: Button::Primary,
        },
    );
    assert_eq!(scene_events(&doc), []);
}

#[test]
fn a_scene_file_is_shown_and_read_again_in_its_place() {
    let mut doc = Document::from_html("scene file", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    let file = |fill: &str| {
        format!("<scene><camera eye='0 0 10' /><disc name='dot' center='0 0 0' radius='1' fill='{fill}' /></scene>")
    };
    step(&mut doc, |d| {
        assert!(d.load_scene3d(a, "dot.scene", &file("var(--ink)")).changed())
    });
    assert_eq!(fills(&doc, a), [Some(Color::from_hex(0x3dd6c6))]);
    assert_eq!(
        doc.view3d(a).unwrap().camera,
        Camera::look_at([0.0, 0.0, 10.0], [0.0; 3])
    );
    assert!(doc.diagnostics().is_empty());

    step(&mut doc, |d| {
        assert!(d.load_scene3d(a, "dot.scene", &file("nothing")).changed())
    });
    let wrong = doc.diagnostics();
    assert_eq!(wrong.iter().map(|d| d.code).collect::<Vec<_>>(), ["invalid-value"]);
    assert!(doc.render_diagnostics(&wrong).starts_with("dot.scene:1:"));
    // Put right, nothing is wrong any more.
    step(&mut doc, |d| {
        assert!(d.load_scene3d(a, "dot.scene", &file("white")).changed())
    });
    assert_eq!(fills(&doc, a), [Some(Color::WHITE)]);
    assert!(doc.diagnostics().is_empty());
}

#[test]
fn a_scene_file_in_a_view_with_no_camera_is_a_warning() {
    let mut doc = Document::from_html("blind", PAGE);
    let a = doc.element_by_id("a").unwrap();
    let ball = "\n<sphere name='planet' center='0 0 0' radius='1' fill='#7aa2ff'/>";
    assert!(doc.load_scene3d(a, "ball.scene", ball).changed());
    let wrong = doc.diagnostics();
    assert_eq!(wrong.iter().map(|d| d.code).collect::<Vec<_>>(), ["no-camera"]);
    assert!(doc.render_diagnostics(&wrong).starts_with("ball.scene:2:1:"));
    // The app's own camera will do.
    doc.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
    assert!(doc.diagnostics().is_empty());
}

use super::*;
use crate::view3d::scene::{Shape, Style, Transform};
use crate::view3d::{Camera, Px, World};
use sprig_layout::Rect;
use sprig_style::values::Color;

const PAGE: &str = "<html><head><style>#a { --ink: #3dd6c6 } #a.warm { --ink: #f08a4b }</style></head><body style='margin:0;background:black'><div id='a' style='position:relative;overflow:clip;margin:20px;width:200px;height:100px'><span id='tag' style='position:absolute;left:0;top:0;width:30px;height:12px'>K1</span></div></body></html>";

fn fills(doc: &Document, view: NodeId) -> Vec<Option<Color>> {
    doc.view3d(view).unwrap().shapes.iter().map(|s| s.fill).collect()
}

#[test]
fn a_scene_is_drawn_into_its_view_at_each_update_it_changed_as_a_fresh_frame_draws_it() {
    let mut doc = Document::from_html("scenes", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    let mut dot = None;
    step(&mut doc, |d| {
        d.set_camera(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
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
        assert!(d.remove_scene3d(a));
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
        d.set_camera(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        let scene = d.scene3d_mut(a).unwrap();
        let arm = scene.add(Shape::group());
        let ball = scene.add_to(arm, Shape::sphere([0.0; 3], World(0.6))).unwrap();
        scene.set_property(ball, "fill", "white").unwrap();
        ids = Some((arm, ball));
    });
    let (arm, ball) = ids.unwrap();
    step(&mut doc, |d| {
        assert!(d.pin3d_to(tag, a, ball, [0.0, 0.6, 0.0], (0.5, 1.0)));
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

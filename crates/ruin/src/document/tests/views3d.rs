use super::*;
use crate::document::view3d::{Camera, Draw3d, Fit, Px, Stroke, World};
use crate::layout::Rect;
use crate::style::values::Color;

const PAGE: &str = "<body style='margin:0;background:black'><div id='a' style='margin:20px;padding:10px;border:5px solid red;width:200px;height:100px'></div><p>after</p></body>";

/// The shapes the page's 3D views draw, all told.
fn shapes_in(doc: &Document) -> usize {
    doc.current()
        .unwrap()
        .display_list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Image { image, .. } => view3d::Render3d::of(image).map(|r| r.pieces.list.len()),
            _ => None,
        })
        .sum()
}

fn radar(d: &mut Draw3d<'_>, rings: u32) {
    d.stroke(Stroke::px(1.5).color(Color::from_hex(0x3dd6c6)).dash(Px(4.0), Px(4.0)));
    for i in 1..=rings {
        d.ring([0.0; 3], World(i as f32 * 3.0));
    }
    d.no_stroke()
        .pick(9)
        .fill(Color::WHITE)
        .disc([2.0, 1.0, 0.0], Px(5.0))
        .facing_camera();
}

#[test]
fn a_view_draws_and_redraws_as_a_fresh_frame_does() {
    let mut doc = Document::from_html("views", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    assert!(
        !doc.draw3d(a, |d| radar(d, 1)).changed(),
        "not a view before it has a camera"
    );
    step(&mut doc, |d| {
        assert!(d.set_camera3d(a, Camera::orbit([0.0; 3], 20.0, 35.0, 20.0)).changed());
    });
    assert_eq!(shapes_in(&doc), 0);
    step(&mut doc, |d| {
        assert!(d.draw3d(a, |d| radar(d, 3)).changed());
    });
    assert_eq!(shapes_in(&doc), 4);
    // The same frame again changes nothing.
    let before = doc.current().unwrap().display_list.clone();
    step(&mut doc, |d| {
        assert!(!d.draw3d(a, |d| radar(d, 3)).changed());
    });
    assert_eq!(doc.current().unwrap().display_list, before);
    step(&mut doc, |d| {
        assert!(d.draw3d(a, |d| radar(d, 2)).changed());
    });
    assert_eq!(shapes_in(&doc), 3);
    step(&mut doc, |d| {
        assert!(d.set_camera3d(a, Camera::orbit([0.0; 3], 80.0, 60.0, 25.0)).changed());
    });
    assert_eq!(shapes_in(&doc), 3);
    step(&mut doc, |d| {
        assert!(d.remove_view3d(a).changed());
    });
    assert_eq!(shapes_in(&doc), 0);
}

#[test]
fn a_view_is_clipped_to_its_content_box() {
    let mut doc = Document::from_html("views", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        d.draw3d(a, |d| {
            d.segment([-100.0, 0.0, 0.0], [100.0, 0.0, 0.0]);
        });
    });
    let cmds = &doc.current().unwrap().display_list.cmds;
    let at = cmds.iter().position(|c| matches!(c, Cmd::Image { .. })).unwrap();
    // Inside the border (5) and the padding (10), in the coordinates the box's border is drawn in.
    let Some(Cmd::Border { outer, .. }) = cmds[..at].iter().rev().find(|c| matches!(c, Cmd::Border { .. })) else {
        panic!("no border")
    };
    let r = outer.rect;
    assert_eq!(
        cmds[at - 1],
        Cmd::PushClip(RRect::new(Rect::new(r.x + 15.0, r.y + 15.0, 200.0, 100.0), [0.0; 4]))
    );
    assert_eq!(cmds[at + 1], Cmd::PopClip);
}

#[test]
fn picking_follows_the_view_where_it_is_drawn() {
    let mut doc = Document::from_html("views", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        d.draw3d(a, |d| radar(d, 1));
    });
    let r = doc.element_rect(a).unwrap();
    let content = Rect::new(r.x + 15.0, r.y + 15.0, 200.0, 100.0);
    let p = doc.view3d(a).unwrap().project(content, [2.0, 1.0, 0.0]);
    let [x, y] = p.unwrap();
    assert_eq!(doc.pick3d(a, x, y), Some(9));
    // In the box's own coordinates, the same point.
    let (bx, by) = doc.project3d(a, [2.0, 1.0, 0.0]).unwrap();
    let (px, py) = doc.point_in(a, x, y).unwrap();
    assert!(
        (bx - px).abs() < 1e-3 && (by - py).abs() < 1e-3,
        "{bx},{by} vs {px},{py}"
    );
    assert_eq!(doc.pick3d(a, x + 20.0, y), None);
    // Moved by a translate, the dot is picked where it's drawn now.
    step(&mut doc, |d| {
        d.set_translate(a, Some((30.0, 0.0)));
    });
    assert_eq!(doc.pick3d(a, x, y), None);
    assert_eq!(doc.pick3d(a, x + 30.0, y), Some(9));
}

#[test]
fn a_removed_view_is_forgotten() {
    let mut doc = Document::from_html("views", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        d.draw3d(a, |d| radar(d, 2));
    });
    step(&mut doc, |d| {
        d.remove(a).unwrap();
    });
    assert!(doc.view3d(a).is_none());
    assert_eq!(shapes_in(&doc), 0);
}

#[test]
fn a_pinned_label_follows_its_point() {
    let page = "<body style='margin:0'><div id='a' style='position:relative;overflow:clip;margin:20px;padding:10px;border:5px solid red;width:200px;height:100px'><span id='tag' style='position:absolute;left:40px;top:8px;width:30px;height:12px'>K1</span></div></body>";
    let mut doc = Document::from_html("pins", page);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    let tag = doc.element_by_id("tag").unwrap();
    let seen = |doc: &Document| {
        let (x, y) = doc.project3d(a, [2.0, 1.0, 0.0]).unwrap();
        let v = doc.drawn_rect(a).unwrap();
        (v.x + x, v.y + y)
    };
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        d.draw3d(a, |d| radar(d, 1));
        assert!(d.pin3d(tag, a, [2.0, 1.0, 0.0], (0.5, 1.0)).changed());
    });
    let close = |r: Rect, (x, y): (f32, f32)| (r.x + r.w / 2.0 - x).abs() < 1e-3 && (r.bottom() - y).abs() < 1e-3;
    let r = doc.drawn_rect(tag).unwrap();
    assert!(close(r, seen(&doc)), "{r:?} vs {:?}", seen(&doc));
    // The camera turns: the label goes with the point, with nothing restyled or laid out.
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::orbit([0.0; 3], 40.0, 30.0, 12.0));
    });
    let r = doc.drawn_rect(tag).unwrap();
    assert!(close(r, seen(&doc)), "{r:?} vs {:?}", seen(&doc));
    // Behind the camera, just off the view's top left corner.
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::look_at([0.0, 0.0, -10.0], [0.0, 0.0, -20.0]));
    });
    let (r, v) = (doc.drawn_rect(tag).unwrap(), doc.drawn_rect(a).unwrap());
    assert!(
        r.right() <= v.x - 1.0 + 1e-3 && r.bottom() <= v.y - 1.0 + 1e-3,
        "{r:?} {v:?}"
    );
    // Unpinned, it's back where it's laid out.
    step(&mut doc, |d| {
        assert!(d.unpin3d(tag).changed());
    });
    assert_eq!(doc.offset(tag), None);
    step(&mut doc, |d| {
        d.pin3d(tag, a, [2.0, 1.0, 0.0], (0.0, 0.0));
    });
    step(&mut doc, |d| {
        d.remove(a).unwrap();
    });
    assert!(!doc.unpin3d(tag).changed(), "removed with its view");
}

/// The page with view `#a` `w` pixels wide.
fn resize(d: &mut Document, a: NodeId, w: u32) {
    let style = format!("margin:20px;padding:10px;border:5px solid red;width:{w}px;height:100px");
    assert!(d.set_attr(a, "style", Some(&style)).changed());
}

#[test]
fn a_camera_keeps_what_is_drawn_in_view_as_it_the_box_and_the_camera_change() {
    let mut doc = Document::from_html("fits", PAGE);
    let a = doc.element_by_id("a").unwrap();
    assert!(
        !doc.fit_camera3d(a, Fit::scene()).changed(),
        "not a view before it has a camera"
    );
    let ends = |x: f32| [[-x, 0.0, 0.0], [x, 0.0, 0.0]];
    let draw = |doc: &mut Document, x: f32| {
        doc.draw3d(a, |d| {
            d.no_stroke().fill(Color::WHITE);
            for e in ends(x) {
                d.disc(e, Px(4.0)).facing_camera();
            }
        });
    };
    let aim = |yaw: f32| Camera::orbit([0.0; 3], yaw, 20.0, 1.0);
    // Where the ends are seen across the content box, 15 pixels in from the border box's edge.
    let seen = |doc: &Document, x: f32| ends(x).map(|e| doc.project3d(a, e).unwrap().0 - 15.0);
    // From the first frame, before which nothing is laid out.
    step(&mut doc, |d| {
        d.set_camera3d(a, aim(0.0));
        assert!(d.fit_camera3d(a, Fit::scene().margin(Px(6.0))).changed());
        assert!(
            !d.fit_camera3d(a, Fit::scene().margin(Px(6.0))).changed(),
            "it keeps that already"
        );
        draw(d, 3.0);
    });
    let edges = |s: [f32; 2], w: f32| {
        assert!(
            (s[0] - 10.0).abs() < 0.05 && (s[1] - (w - 10.0)).abs() < 0.05,
            "{s:?} in {w}"
        );
    };
    edges(seen(&doc, 3.0), 200.0);
    step(&mut doc, |d| draw(d, 70.0));
    edges(seen(&doc, 70.0), 200.0);
    step(&mut doc, |d| resize(d, a, 90));
    edges(seen(&doc, 70.0), 90.0);
    // Turned, it's placed at once, so what's drawn next can go by where the camera is.
    step(&mut doc, |d| {
        assert!(d.set_camera3d(a, aim(40.0)).changed());
        let camera = d.view3d(a).unwrap().camera;
        assert!(camera.eye[0] > 1.0, "{camera:?}");
        assert!(!d.set_camera3d(a, aim(40.0)).changed(), "it looks that way already");
        assert_eq!(d.view3d(a).unwrap().camera, camera);
    });
    edges(seen(&doc, 70.0), 90.0);
    // Let go, it stays where it was.
    let camera = doc.view3d(a).unwrap().camera;
    step(&mut doc, |d| {
        assert!(d.unfit_camera3d(a).changed());
        draw(d, 5.0);
    });
    assert_eq!(doc.view3d(a).unwrap().camera, camera);
    step(&mut doc, |d| {
        d.fit_camera3d(a, Fit::scene());
        d.remove_view3d(a);
    });
    assert!(doc.camera_fit3d(a).is_none());
}

#[test]
fn a_camera_follows_a_scene_node_and_a_label_pinned_to_it() {
    use crate::document::view3d::scene::{Shape, Transform};
    let page = "<body style='margin:0'><div id='a' style='position:relative;width:200px;height:100px'><span id='tag' style='position:absolute;left:0;top:0;width:30px;height:12px'>K1</span></div></body>";
    let mut doc = Document::from_html("follows", page);
    let a = doc.element_by_id("a").unwrap();
    let tag = doc.element_by_id("tag").unwrap();
    let mut nodes = None;
    step(&mut doc, |d| {
        d.set_camera3d(a, Camera::orbit([0.0; 3], 30.0, 20.0, 1.0));
        let scene = d.scene3d_mut(a).unwrap();
        scene.add(Shape::sphere([0.0; 3], World(30.0)));
        let group = scene.add(Shape::group());
        let ball = scene.add_to(group, Shape::sphere([0.0; 3], World(1.0))).unwrap();
        nodes = Some((group, ball));
        d.fit_camera3d(a, Fit::node(group));
        d.pin3d_to(tag, a, ball, [0.0; 3], (0.5, 0.5));
    });
    let (group, ball) = nodes.unwrap();
    let middle = |doc: &Document| {
        let r = doc.drawn_rect(tag).unwrap();
        assert!(
            (r.x + r.w / 2.0 - 100.0).abs() < 0.1 && (r.y + r.h / 2.0 - 50.0).abs() < 0.1,
            "{r:?}"
        );
    };
    middle(&doc);
    let distance = |doc: &Document| {
        let c = doc.view3d(a).unwrap().camera;
        (0..3).map(|k| (c.eye[k] - c.target[k]).powi(2)).sum::<f32>().sqrt()
    };
    let before = distance(&doc);
    step(&mut doc, |d| {
        let scene = d.scene3d_mut(a).unwrap();
        scene.set_transform(group, Transform::translate([80.0, -20.0, 5.0]));
    });
    middle(&doc);
    assert!((distance(&doc) - before).abs() < 1e-3 * before);
    step(&mut doc, |d| {
        let scene = d.scene3d_mut(a).unwrap();
        scene.set_transform(ball, Transform::IDENTITY.scale(3.0));
    });
    assert!(distance(&doc) > before * 2.5, "backs off as it grows");
}

#[test]
fn ranked_labels_make_room_for_each_other() {
    let page = "<style>#a{position:relative;overflow:clip;width:400px;height:200px} span{position:absolute;left:0;top:0;width:40px;height:10px} span:state(crowded){opacity:0}</style><body style='margin:0'><div id='a'><span id='x'></span><span id='y'></span><span id='z'></span></div></body>";
    let mut doc = Document::from_html("names", page);
    step(&mut doc, |_| {});
    let [a, x, y, z] = ["a", "x", "y", "z"].map(|s| doc.element_by_id(s).unwrap());
    // Ten scene units from top to bottom: twenty pixels each.
    let camera = Camera::look_at([0.0, 0.0, 5.0], [0.0; 3]).fov_deg(90.0);
    let pin = |d: &mut Document, n: NodeId, at: f32| d.pin3d(n, a, [at, 0.0, 0.0], (0.5, 0.5));
    step(&mut doc, |d| {
        d.set_camera3d(a, camera);
        // 30 pixels apart, each 40 wide: `y` is over both.
        for (n, at, rank) in [(x, -1.5, 5), (y, 0.0, 9), (z, 1.5, 5)] {
            pin(d, n, at);
            assert!(d.rank_pin3d(n, Some(rank), 0.0).changed());
            assert!(!d.rank_pin3d(n, Some(rank), 0.0).changed(), "it has that already");
        }
    });
    let crowded = |doc: &Document| [x, y, z].map(|n| doc.has_custom_state(n, "crowded"));
    assert_eq!(crowded(&doc), [true, false, true]);
    // Ranked under them, it's the one that goes: they're 60 apart.
    step(&mut doc, |d| {
        d.rank_pin3d(y, Some(1), 0.0);
    });
    assert_eq!(crowded(&doc), [false, true, false]);
    // Nearer, they're 120 apart, and all have room; with 25 pixels' room each, `y` hasn't.
    let near = Camera::look_at([0.0, 0.0, 2.5], [0.0; 3]).fov_deg(90.0);
    step(&mut doc, |d| {
        d.set_camera3d(a, near);
    });
    assert_eq!(crowded(&doc), [false; 3]);
    step(&mut doc, |d| {
        d.rank_pin3d(y, Some(1), 25.0);
    });
    assert_eq!(crowded(&doc), [false, true, false]);
    // One out of the view takes no room, and one with no rank takes no part.
    step(&mut doc, |d| {
        d.set_camera3d(a, camera);
        d.rank_pin3d(y, Some(1), 0.0);
        pin(d, x, 50.0);
        pin(d, z, 50.0);
    });
    assert!(!doc.has_custom_state(y, "crowded"));
    step(&mut doc, |d| {
        for n in [x, y, z] {
            pin(d, n, 0.0);
        }
        d.rank_pin3d(x, None, 0.0);
    });
    assert_eq!(crowded(&doc), [false, true, false]);
}

#[test]
fn a_gizmo_in_a_view_is_dragged_by_the_page_s_pointer() {
    use crate::document::view3d::gizmo::{Gizmos, Phase, TransformGizmo};
    use crate::document::view3d::scene::Transform;
    use crate::document::{Button, Input, KeyEvent, Pointer};

    let mut doc = Document::from_html(
        "gizmo",
        "<body style='margin:0'><div id='a' style='margin:20px;padding:10px;border:5px solid red;width:400px;height:300px'>\
         <button id='b' style='position:absolute;left:40px;top:40px;width:50px;height:20px'></button></div></body>",
    );
    step(&mut doc, |_| {});
    let (a, user) = (doc.element_by_id("a").unwrap(), User::FIRST);
    assert!(doc.gizmo_input(a, user).is_none(), "not a view yet");
    let camera = Camera::orbit([0.0; 3], 0.0, 0.0, 10.0);
    step(&mut doc, |d| _ = d.set_camera3d(a, camera));
    let input = doc.gizmo_input(a, user).unwrap();
    assert_eq!((input.camera, input.size), (camera, [400.0, 300.0]));
    assert_eq!((input.at, input.down), (None, false));

    let (mut gizmos, mut at) = (Gizmos::default(), Transform::default());
    let mut frame = |doc: &mut Document, input: Input<'_>| {
        doc.input(user, input);
        let input = doc.gizmo_input(a, user).unwrap();
        let mut phase = None;
        step(doc, |d| {
            d.draw3d(a, |d| {
                let edit = gizmos
                    .frame(d, &input)
                    .transform(0, &mut at, &TransformGizmo::default());
                phase = Some(edit.phase);
            });
        });
        (input, phase.unwrap(), at.translate)
    };
    // The view's middle is 235, 185 on the page, and scene x goes right.
    let to = |x: f32| Pointer::mouse(x, 185.0);
    let button = Button::Primary;
    let (input, ..) = frame(&mut doc, Input::PointerMove(to(285.0)));
    assert_eq!(input.at, Some([250.0, 150.0]));
    let _ = frame(
        &mut doc,
        Input::PointerDown {
            pointer: to(285.0),
            button,
        },
    );
    // Out of the view, it still has the drag.
    let (input, phase, now) = frame(&mut doc, Input::PointerMove(to(600.0)));
    assert_eq!(
        (input.at, input.down, phase),
        (Some([565.0, 150.0]), true, Phase::Dragging)
    );
    assert!(now[0] > 3.0 && now[1..] == [0.0, 0.0], "{now:?}");
    let (input, ..) = frame(&mut doc, Input::Key(KeyEvent::down("Control", "ControlLeft")));
    assert!(input.step_key && !input.fine);
    let (_, phase, _) = frame(
        &mut doc,
        Input::PointerUp {
            pointer: to(600.0),
            button,
        },
    );
    assert_eq!(phase, Phase::Ended);
    // Over a button on the view, the pointer is the button's.
    let (input, ..) = frame(&mut doc, Input::PointerMove(Pointer::mouse(60.0, 50.0)));
    assert_eq!(input.at, None);
}

#[test]
fn a_gizmo_is_taken_and_let_go_where_the_button_was_not_where_the_frame_found_the_pointer() {
    use crate::document::view3d::gizmo::{Gizmos, HandleStyle, Phase};
    use crate::document::{Button, Input, Pointer};

    let mut doc = Document::from_html(
        "gizmo",
        "<body style='margin:0'><div id='a' style='width:400px;height:300px'></div>\
         <div id='b' style='width:400px;height:50px'></div></body>",
    );
    step(&mut doc, |_| {});
    let (a, user) = (doc.element_by_id("a").unwrap(), User::FIRST);
    step(&mut doc, |d| {
        _ = d.set_camera3d(a, Camera::orbit([0.0; 3], 0.0, 0.0, 10.0))
    });
    let (mut gizmos, mut at) = (Gizmos::default(), [0.0; 3]);
    let button = Button::Primary;
    let to = |x: f32, y: f32| Pointer::mouse(x, y);
    let go = |x, y| Input::PointerMove(to(x, y));
    let down = |x, y| Input::PointerDown {
        pointer: to(x, y),
        button,
    };
    let up = |x, y| Input::PointerUp {
        pointer: to(x, y),
        button,
    };
    // All of `inputs` come in before the frame.
    let mut frame = |inputs: Vec<Input<'_>>| {
        for i in inputs {
            doc.input(user, i);
        }
        let input = doc.gizmo_input(a, user).unwrap();
        let mut phase = None;
        step(&mut doc, |d| {
            d.draw3d(a, |d| {
                let edit = gizmos.frame(d, &input).point(0, &mut at, &HandleStyle::default());
                phase = Some(edit.phase);
            });
        });
        (phase.unwrap(), at[0])
    };
    // The point is seen in the view's middle, and scene x goes right.
    let (x, y) = (200.0, 150.0);
    assert_eq!(frame(vec![go(x, y)]).0, Phase::Idle);
    assert_eq!(frame(vec![]).0, Phase::Hovered);
    // Pressed, and on before the frame.
    assert_eq!(frame(vec![down(x, y), go(x + 50.0, y)]), (Phase::Began, 0.0));
    let (phase, there) = frame(vec![]);
    assert!(phase == Phase::Dragging && there > 0.5, "{phase:?} {there}");
    // Let go where it is, and on: in the view, then off it.
    assert_eq!(frame(vec![up(x + 50.0, y), go(20.0, y)]), (Phase::Ended, there));
    assert_eq!(frame(vec![]), (Phase::Idle, there));
    assert_eq!(frame(vec![go(x + 50.0, y)]).0, Phase::Hovered);
    assert_eq!(frame(vec![down(x + 50.0, y)]).0, Phase::Began);
    let (phase, back) = frame(vec![go(x + 20.0, y), up(x, y), go(20.0, 320.0)]);
    assert!(phase == Phase::Ended && back.abs() < 0.01, "{phase:?} {back}");
    // A whole drag before a frame.
    assert_eq!(frame(vec![go(x, y)]).0, Phase::Hovered);
    let quick = vec![down(x, y), go(x + 50.0, y), up(x + 50.0, y), go(20.0, y)];
    assert_eq!(frame(quick).0, Phase::Began);
    let (phase, now) = frame(vec![]);
    assert!(phase == Phase::Ended && (now - there).abs() < 0.01, "{phase:?} {now}");
    // Let go, and pressed on something else before the frame.
    assert_eq!(frame(vec![go(x + 50.0, y)]).0, Phase::Hovered);
    assert_eq!(frame(vec![down(x + 50.0, y)]).0, Phase::Began);
    let (phase, now) = frame(vec![up(x, y), go(20.0, 320.0), down(20.0, 320.0)]);
    assert!(phase == Phase::Ended && now.abs() < 0.01, "{phase:?} {now}");
    assert_eq!(frame(vec![go(x, y)]), (Phase::Idle, now));
    assert_eq!(frame(vec![up(x, y)]).0, Phase::Hovered);
}

#[test]
fn a_view_s_camera_turns_by_mouse_wheel_touch_and_keys() {
    use crate::document::view3d::Orbit;
    use crate::document::{Button, Gesture, Input, Key, Orbited, Pointer};

    let mut doc = Document::from_html(
        "orbit",
        "<body style='margin:0'><div id='a' tabindex='0' navkeys='app' style='margin:20px;width:400px;height:300px'>\
         <button id='b' style='position:absolute;left:40px;top:40px;width:50px;height:20px'></button></div></body>",
    );
    step(&mut doc, |_| {});
    let (a, user) = (doc.element_by_id("a").unwrap(), User::FIRST);
    let mut look = Orbit::new([0.0; 3], 0.0, 20.0, 10.0);
    step(&mut doc, |d| assert!(!d.orbit3d(a, user, &mut look).moved));
    assert_eq!(doc.view3d(a).unwrap().camera, look.camera());

    let mut frame = |look: &mut Orbit, inputs: &[Input<'_>], leave: bool| -> Orbited {
        let mut did = Orbited::default();
        for i in inputs {
            doc.input(user, *i);
        }
        step(&mut doc, |d| {
            if leave {
                assert!(d.leave_orbit3d(a, user).changed());
            }
            did = d.orbit3d(a, user, look);
            // Asked again in the frame, it doesn't move twice.
            assert_eq!(d.orbit3d(a, user, look), Orbited::default());
        });
        assert_eq!(doc.view3d(a).unwrap().camera, look.camera());
        did
    };
    let button = Button::Primary;
    let to = |x: f32, y: f32| Input::PointerMove(Pointer::mouse(x, y));
    let down = |x: f32, y: f32| Input::PointerDown {
        pointer: Pointer::mouse(x, y),
        button,
    };
    let up = |x: f32, y: f32| Input::PointerUp {
        pointer: Pointer::mouse(x, y),
        button,
    };
    // A click: a wobble doesn't turn it.
    let did = frame(
        &mut look,
        &[to(200.0, 100.0), down(200.0, 100.0), to(202.0, 101.0), up(202.0, 101.0)],
        false,
    );
    assert_eq!((did.moved, did.click), (false, Some((200.0, 100.0))));
    assert_eq!(look.yaw_deg, 0.0);
    // A drag turns it by all of it, and isn't a click.
    let did = frame(
        &mut look,
        &[down(200.0, 100.0), to(210.0, 100.0), to(240.0, 110.0)],
        false,
    );
    assert_eq!((did.moved, did.click), (true, None));
    assert_eq!((look.yaw_deg, look.pitch_deg), (-12.0, 23.0));
    assert_eq!(frame(&mut look, &[up(240.0, 110.0)], false), Orbited::default());
    // One that a gizmo has doesn't.
    let was = look.clone();
    _ = frame(&mut look, &[down(200.0, 100.0)], false);
    assert_eq!(frame(&mut look, &[], true), Orbited::default());
    assert_eq!(
        frame(&mut look, &[to(300.0, 100.0), up(300.0, 100.0)], false),
        Orbited::default()
    );
    assert_eq!(look, was);
    // Nor one on the button in it, but the wheel over that is the view's.
    let on_button = [to(60.0, 50.0), down(60.0, 50.0), to(90.0, 50.0), up(90.0, 50.0)];
    assert_eq!(frame(&mut look, &on_button, false), Orbited::default());
    let did = frame(
        &mut look,
        &[to(60.0, 50.0), Input::Wheel { dx: 0.0, dy: -100.0 }],
        false,
    );
    assert!(did.moved && look.distance < was.distance && look.target != was.target);
    let nearer = look.distance;
    let spread = Gesture {
        x: 220.0,
        y: 170.0,
        pan: (0.0, 0.0),
        scale: 2.0,
        rotation: 15.0,
    };
    let did = frame(&mut look, &[Input::Gesture(spread)], false);
    assert!(did.moved, "{look:?}");
    assert!(
        (look.distance - nearer / 2.0).abs() < 1e-3 && (look.yaw_deg - 3.0).abs() < 1e-3,
        "{look:?}"
    );
    // Keys, with the focus the press gave it.
    let key = |key: Key| Input::Nav {
        key,
        down: true,
        shift: false,
    };
    let did = frame(
        &mut look,
        &[down(200.0, 100.0), up(200.0, 100.0), key(Key::Right)],
        false,
    );
    assert!(
        did.moved && did.click.is_some() && (look.yaw_deg - 9.0).abs() < 1e-3,
        "{look:?}"
    );
    let near = look.distance;
    _ = frame(&mut look, &[key(Key::PageDown)], false);
    assert!(look.distance > near);

    // Without the view, nothing's kept.
    step(&mut doc, |d| _ = d.remove_view3d(a));
    assert!(doc.orbits.is_empty());
}

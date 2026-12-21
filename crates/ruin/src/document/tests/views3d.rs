use super::*;
use crate::document::view3d::{Camera, Draw3d, Px, Stroke, World};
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
    assert!(!doc.draw3d(a, |d| radar(d, 1)), "not a view before it has a camera");
    step(&mut doc, |d| {
        assert!(d.set_camera(a, Camera::orbit([0.0; 3], 20.0, 35.0, 20.0)));
    });
    assert_eq!(shapes_in(&doc), 0);
    step(&mut doc, |d| {
        assert!(d.draw3d(a, |d| radar(d, 3)));
    });
    assert_eq!(shapes_in(&doc), 4);
    // The same frame again changes nothing.
    let before = doc.current().unwrap().display_list.clone();
    step(&mut doc, |d| {
        assert!(!d.draw3d(a, |d| radar(d, 3)));
    });
    assert_eq!(doc.current().unwrap().display_list, before);
    step(&mut doc, |d| {
        assert!(d.draw3d(a, |d| radar(d, 2)));
    });
    assert_eq!(shapes_in(&doc), 3);
    step(&mut doc, |d| {
        assert!(d.set_camera(a, Camera::orbit([0.0; 3], 80.0, 60.0, 25.0)));
    });
    assert_eq!(shapes_in(&doc), 3);
    step(&mut doc, |d| {
        assert!(d.remove_view3d(a));
    });
    assert_eq!(shapes_in(&doc), 0);
}

#[test]
fn a_view_is_clipped_to_its_content_box() {
    let mut doc = Document::from_html("views", PAGE);
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_camera(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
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
        d.set_camera(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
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
        d.set_camera(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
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
        d.set_camera(a, Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]));
        d.draw3d(a, |d| radar(d, 1));
        assert!(d.pin3d(tag, a, [2.0, 1.0, 0.0], (0.5, 1.0)));
    });
    let close = |r: Rect, (x, y): (f32, f32)| (r.x + r.w / 2.0 - x).abs() < 1e-3 && (r.bottom() - y).abs() < 1e-3;
    let r = doc.drawn_rect(tag).unwrap();
    assert!(close(r, seen(&doc)), "{r:?} vs {:?}", seen(&doc));
    // The camera turns: the label goes with the point, with nothing restyled or laid out.
    step(&mut doc, |d| {
        d.set_camera(a, Camera::orbit([0.0; 3], 40.0, 30.0, 12.0));
    });
    let r = doc.drawn_rect(tag).unwrap();
    assert!(close(r, seen(&doc)), "{r:?} vs {:?}", seen(&doc));
    // Behind the camera, just off the view's top left corner.
    step(&mut doc, |d| {
        d.set_camera(a, Camera::look_at([0.0, 0.0, -10.0], [0.0, 0.0, -20.0]));
    });
    let (r, v) = (doc.drawn_rect(tag).unwrap(), doc.drawn_rect(a).unwrap());
    assert!(
        r.right() <= v.x - 1.0 + 1e-3 && r.bottom() <= v.y - 1.0 + 1e-3,
        "{r:?} {v:?}"
    );
    // Unpinned, it's back where it's laid out.
    step(&mut doc, |d| {
        assert!(d.unpin3d(tag));
    });
    assert_eq!(doc.offset(tag), None);
    step(&mut doc, |d| {
        d.pin3d(tag, a, [2.0, 1.0, 0.0], (0.0, 0.0));
    });
    step(&mut doc, |d| {
        d.remove(a).unwrap();
    });
    assert!(!doc.unpin3d(tag), "removed with its view");
}

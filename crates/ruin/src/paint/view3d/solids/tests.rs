use super::super::{Camera, Color, Draw3d, Stroke, View3d, World};
use super::*;
use crate::paint::{Cmd, DisplayList, cpu};

const BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 200.0,
    h: 200.0,
};

/// A camera 10 units in front of the origin, looking at it, 90 degrees top to bottom: a unit at the origin's
/// depth is 10 pixels, and the origin is the box's middle.
fn front() -> Camera {
    Camera::look_at([0.0, 0.0, 10.0], [0.0, 0.0, 0.0]).fov_deg(90.0)
}

fn record(f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    let mut v = View3d::new(front());
    v.record(f);
    v
}

/// The view drawn on a 200 by 200 page over white, as the CPU renderer draws it.
fn render(views: &[&View3d]) -> cpu::Image {
    let mut cmds = Vec::new();
    for (i, v) in views.iter().enumerate() {
        v.draw_as(i as u64 + 1, BOX, &mut cmds);
    }
    let list = DisplayList {
        size: (200.0, 200.0),
        canvas: Color::WHITE,
        cmds,
        ..DisplayList::default()
    };
    cpu::render(&list, &mut crate::text::TextEngine::new())
}

fn px(image: &cpu::Image, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width + x) * 4) as usize;
    image.pixels[i..i + 4].try_into().unwrap()
}

const RED: Color = Color::rgba(0.9, 0.1, 0.1, 1.0);
const BLUE: Color = Color::rgba(0.1, 0.2, 0.9, 1.0);

/// Whether `c` is more red than blue.
fn reddish(c: [u8; 4]) -> bool {
    c[0] > c[2]
}

#[test]
fn the_nearer_sphere_is_drawn_whatever_order_they_were_recorded_in() {
    let near_first = record(|d| {
        d.no_stroke().fill(BLUE).sphere([0.0, 0.0, 2.0], World(1.0));
        d.fill(RED).sphere([0.0, 0.0, 0.0], World(2.0));
    });
    let far_first = record(|d| {
        d.no_stroke().fill(RED).sphere([0.0, 0.0, 0.0], World(2.0));
        d.fill(BLUE).sphere([0.0, 0.0, 2.0], World(1.0));
    });
    let (a, b) = (render(&[&near_first]), render(&[&far_first]));
    assert_eq!(a.pixels, b.pixels, "the order they're recorded in doesn't matter");
    // The near blue one is in front at the middle; the big red one shows round it.
    assert!(!reddish(px(&a, 100, 100)));
    assert!(reddish(px(&a, 100, 117)));
    // Outside both, the page.
    assert_eq!(px(&a, 5, 5), [255; 4]);
}

#[test]
fn crossing_capsules_meet_where_they_cross() {
    // A red rod lying flat across the view, and a blue one tilted through it: nearer than it on the left,
    // farther on the right.
    let v = record(|d| {
        d.no_stroke()
            .fill(RED)
            .capsule([-6.0, 0.0, 0.0], [6.0, 0.0, 0.0], World(1.0));
        d.fill(BLUE).capsule([-6.0, 0.0, 3.0], [6.0, 0.0, -3.0], World(1.0));
    });
    let image = render(&[&v]);
    let (left, right) = (px(&image, 70, 100), px(&image, 130, 100));
    assert!(!reddish(left), "blue in front on the left: {left:?}");
    assert!(reddish(right), "red in front on the right: {right:?}");
    // Recorded the other way round, the same.
    let swapped = record(|d| {
        d.no_stroke()
            .fill(BLUE)
            .capsule([-6.0, 0.0, 3.0], [6.0, 0.0, -3.0], World(1.0));
        d.fill(RED).capsule([-6.0, 0.0, 0.0], [6.0, 0.0, 0.0], World(1.0));
    });
    assert_eq!(image.pixels, render(&[&swapped]).pixels);
}

#[test]
fn a_later_view_draws_over_an_earlier_one_and_their_depths_dont_meet() {
    // The first view's sphere is much nearer than the second's, but the second view is drawn over it.
    let near = record(|d| {
        d.no_stroke().fill(RED).sphere([0.0, 0.0, 5.0], World(1.0));
    });
    let far = record(|d| {
        d.no_stroke().fill(BLUE).sphere([0.0, 0.0, -5.0], World(1.0));
    });
    let image = render(&[&near, &far]);
    assert!(!reddish(px(&image, 100, 100)));
    // Where only the first view's sphere is, it shows.
    assert!(reddish(px(&image, 100, 117)));
}

#[test]
fn a_sphere_is_lit_and_its_outline_hides_like_it() {
    let v = record(|d| {
        d.stroke(Stroke::px(4.0).color(Color::BLACK)).fill(Color::WHITE);
        d.sphere([0.0, 0.0, 0.0], World(2.0));
        // A nearer ball in front of its outline on the right hides it.
        d.no_stroke().fill(RED).sphere([2.0, 0.0, 3.0], World(0.7));
    });
    let image = render(&[&v]);
    // Its outline is f·r / sqrt(d² − r²) pixels round: dark there on the left.
    let rim = (100.0 - 100.0 * 2.0 / 96f32.sqrt()).round() as u32;
    let edge = px(&image, rim, 100);
    assert!(edge[0] < 60, "{edge:?}");
    // Lit from above, left and in front: brighter up and left than down and right.
    let (lit, dark) = (px(&image, 92, 92), px(&image, 108, 108));
    assert!(lit[0] > dark[0], "{lit:?} {dark:?}");
    // On the right, the red ball covers the outline.
    let right = (100.0 + 100.0 * 2.0 / 96f32.sqrt()).round() as u32;
    assert!(reddish(px(&image, right - 1, 100)) || px(&image, right - 1, 100)[0] > 60);
}

#[test]
fn translucent_solids_and_other_shapes_stay_paths_in_recorded_order() {
    let v = record(|d| {
        d.stroke(Stroke::px(1.0)).segment([-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
        d.no_stroke().fill(RED).sphere([0.0, 0.0, 0.0], World(1.0));
        d.fill(BLUE).sphere([3.0, 0.0, 0.0], World(1.0));
        d.fill(Color::rgba(0.0, 1.0, 0.0, 0.5))
            .sphere([-3.0, 0.0, 0.0], World(1.0));
    });
    let mut cmds = Vec::new();
    v.draw_as(1, BOX, &mut cmds);
    // The line, then the solids' image where the first was recorded, then the translucent sphere.
    let kinds: Vec<_> = cmds
        .iter()
        .map(|c| match c {
            Cmd::Path { .. } => "path",
            Cmd::Image { .. } => "image",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds[0], "path");
    assert_eq!(kinds[kinds.len() - 1], "path");
    assert_eq!(kinds.iter().filter(|k| **k == "image").count(), 1);
    let Some(Cmd::Image { image, .. }) = cmds.iter().find(|c| matches!(c, Cmd::Image { .. })) else {
        unreachable!()
    };
    let solids = Solids::of(image).expect("the solids drew it");
    assert_eq!(solids.items.len(), 2);
    assert_eq!(image.texture_key(), Some(KEY_BASE | 1));
    // Four samples a pixel, over the part of the view in whole steps the solids can cover.
    let c = solids.cover;
    assert!(c.w > 0.0 && c.h > 0.0 && c.w <= BOX.w && c.h <= BOX.h, "{c:?}");
    assert_eq!(image.size(), ((2.0 * c.w) as u32, (2.0 * c.h) as u32));
}

#[test]
fn a_scaled_list_draws_its_solids_at_its_own_pixels() {
    let v = record(|d| {
        d.no_stroke().fill(RED).sphere([0.0, 0.0, 0.0], World(1.0));
    });
    let mut cmds = Vec::new();
    v.draw_as(1, BOX, &mut cmds);
    let list = DisplayList {
        size: (200.0, 200.0),
        cmds,
        ..DisplayList::default()
    };
    let scaled = list.scaled(2.0);
    let Cmd::Image { image, tile, .. } = &scaled.cmds[0] else {
        panic!("{:?}", scaled.cmds[0])
    };
    let solids = Solids::of(image).unwrap();
    assert_eq!(solids.focal, 200.0);
    // Its pixels are the scaled list's: the part they cover, twice as big, four samples to each.
    let mut unscaled = Vec::new();
    v.draw_as(1, BOX, &mut unscaled);
    let Some(Cmd::Image { image: small, .. }) = unscaled.iter().find(|c| matches!(c, Cmd::Image { .. })) else {
        unreachable!()
    };
    let c = Solids::of(small).unwrap().cover;
    assert_eq!(solids.cover.w, 2.0 * c.w);
    assert_eq!(image.size(), ((4.0 * c.w) as u32, (4.0 * c.h) as u32));
    assert_eq!(tile.size, [2.0 * c.w, 2.0 * c.h]);
}

#[test]
fn a_solid_reaching_behind_the_near_plane_is_not_drawn() {
    let v = record(|d| {
        d.no_stroke().fill(RED).sphere([0.0, 0.0, 9.5], World(1.0));
    });
    let mut cmds = Vec::new();
    v.draw_as(1, BOX, &mut cmds);
    assert!(cmds.is_empty(), "{cmds:?}");
}

#[test]
fn hits_agree_with_the_ray_math() {
    // Straight ahead, a ball at depth 10, radius 2, is met at 8; a rod across at depth 10 too.
    let d = [0.0, 0.0, 1.0];
    assert!((ball_hit(d, [0.0, 0.0, 10.0], 2.0).unwrap() - 8.0).abs() < 1e-4);
    assert!((rod_hit(d, [-3.0, 0.0, 10.0], [3.0, 0.0, 10.0], 2.0).unwrap() - 8.0).abs() < 1e-4);
    // Past its end, the rod's round cap.
    let off = unit([4.0, 0.0, 10.0]);
    assert!(rod_hit(off, [-3.0, 0.0, 10.0], [3.0, 0.0, 10.0], 2.0).is_some());
    assert!(rod_hit(unit([6.0, 0.0, 10.0]), [-3.0, 0.0, 10.0], [3.0, 0.0, 10.0], 1.0).is_none());
    // An eye inside a ball sees none of it.
    assert!(ball_hit(d, [0.0, 0.0, 1.0], 2.0).is_none());
}

#[test]
fn blocks_hide_each_other_by_depth_and_light_each_face_flat() {
    // A red block behind a blue one that's narrower, each in either order: blue in the middle, red round it.
    let draw = |blue_first: bool| {
        record(|d| {
            d.no_stroke();
            let red = |d: &mut Draw3d<'_>| {
                d.fill(RED).block([0.0, 0.0, -1.0], [6.0, 6.0, 2.0]);
            };
            if !blue_first {
                red(d);
            }
            d.fill(BLUE).block([0.0, 0.0, 2.0], [2.0, 2.0, 2.0]);
            if blue_first {
                red(d);
            }
        })
    };
    let (a, b) = (render(&[&draw(true)]), render(&[&draw(false)]));
    assert_eq!(a.pixels, b.pixels, "the order they're recorded in doesn't matter");
    assert!(!reddish(px(&a, 100, 100)));
    assert!(reddish(px(&a, 100, 125)));
    assert_eq!(px(&a, 5, 5), [255; 4]);
    // Seen from above and to the side, a block's top and sides are lit differently, each flat.
    let mut v = View3d::new(Camera::orbit([0.0, 0.0, 0.0], 30.0, 35.0, 12.0).fov_deg(60.0));
    v.record(|d| {
        d.no_stroke()
            .light([0.3, 1.0, 0.5])
            .fill(Color::WHITE)
            .block([0.0, 0.0, 0.0], [4.0, 4.0, 4.0]);
    });
    let image = render(&[&v]);
    let top = px(&image, 100, 70);
    let side = px(&image, 100, 125);
    assert_ne!(top, side, "{top:?} {side:?}");
    assert!(top[3] == 255 && side[3] == 255);
}

#[test]
fn a_ridged_block_is_a_gable_roof() {
    // Its top drawn to a ridge along its depth: straight ahead, the middle is roof up to the top, and the upper
    // corners are empty.
    let v = record(|d| {
        d.no_stroke()
            .fill(RED)
            .block([0.0, 0.0, 0.0], [8.0, 8.0, 2.0])
            .taper(1.0);
    });
    let image = render(&[&v]);
    assert!(reddish(px(&image, 100, 70)));
    assert!(reddish(px(&image, 70, 135)));
    assert_eq!(px(&image, 70, 70), [255; 4], "above the slope");
    // The same through the ray math: a ray at the slope's corner misses, one under it hits.
    let block = Block {
        axes: [[4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 1.0]],
        taper: 1.0,
    };
    assert!(block_hit(unit([-3.0, 3.0, 10.0]), [0.0, 0.0, 10.0], &block).is_none());
    let (t, n) = block_hit(unit([0.0, 0.0, -1.0]).map(|v| -v), [0.0, 0.0, 10.0], &block).unwrap();
    assert!((t - 9.0).abs() < 1e-4 && n[2] < -0.99, "{t} {n:?}");
}

#[test]
fn a_translucent_block_is_its_faces_in_sight_as_paths() {
    let v = record(|d| {
        d.no_stroke()
            .fill(RED.with_alpha(0.5))
            .block([0.0, 0.0, 0.0], [4.0, 4.0, 4.0])
            .along([1.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
    });
    let mut cmds = Vec::new();
    v.draw_as(1, BOX, &mut cmds);
    // Turned 45 degrees: two sides in sight, the top and bottom edge on.
    assert_eq!(cmds.len(), 2, "{cmds:?}");
    assert!(cmds.iter().all(|c| matches!(c, Cmd::Path { .. })));
    assert_eq!(v.pick(BOX, [100.0, 100.0], 0.0), None, "no pick id");
}

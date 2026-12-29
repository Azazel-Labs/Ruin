//! Orthographic cameras: what's far is drawn as big as what's near, straight along the way they look.

use super::*;

/// 100 units in front of the origin, 20 units from top to bottom: a unit is 10 pixels, however deep.
fn even() -> Camera {
    Camera::look_at([0.0, 0.0, 100.0], [0.0; 3]).orthographic(20.0)
}

#[track_caller]
fn boxed(ink: [f32; 4], want: [f32; 4]) {
    assert!(
        ink.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1.01),
        "{ink:?} isn't {want:?}"
    );
}

#[test]
fn a_shape_is_as_big_near_as_far() {
    for z in [90.0, 0.0, -500.0] {
        // Each of the ways solids and flat shapes are drawn, 3 units right and 2 up.
        let round = record(even(), |d| {
            d.no_stroke().fill(RED).sphere([3.0, 2.0, z], World(4.0));
        });
        boxed(shot(&round).ink(), [90.0, 40.0, 170.0, 120.0]);
        let block = record(even(), |d| {
            d.no_stroke().fill(RED).block([3.0, 2.0, z], [8.0; 3]);
        });
        boxed(shot(&block).ink(), [90.0, 40.0, 170.0, 120.0]);
        let disc = record(even(), |d| {
            d.no_stroke().fill(RED).disc([3.0, 2.0, z], World(4.0)).facing_camera();
        });
        boxed(shot(&disc).ink(), [90.0, 40.0, 170.0, 120.0]);
        let clear = record(even(), |d| {
            d.fill(RED.with_alpha(0.6)).sphere([3.0, 2.0, z], World(4.0));
        });
        boxed(shot(&clear).ink(), [90.0, 40.0, 170.0, 120.0]);
        // An outline is the circle round the middle, half of its line outside it.
        let outline = record(even(), |d| {
            d.no_fill().stroke(Stroke::px(2.0).color(RED));
            d.sphere([3.0, 2.0, z], World(4.0));
        });
        boxed(shot(&outline).ink(), [89.0, 39.0, 171.0, 121.0]);
        // Text and lines in units too, and in pixels as ever.
        let line = record(even(), |d| {
            d.stroke(Stroke::world(1.0).color(RED));
            d.segment([-5.0, 0.0, z], [5.0, 0.0, z - 40.0]);
        });
        for x in [60.0, 100.0, 140.0] {
            let wide = shot(&line).down(x, 80, 120, 3);
            assert!((wide - 10.0).abs() < 0.3, "{wide} at {x}");
        }
    }
}

#[test]
fn only_the_faces_toward_it_are_drawn() {
    // Seen from the front, a block's sides are edge on however far to the side it is: its front is all there is.
    let v = record(even(), |d| {
        d.fill(GREEN).stroke(Stroke::px(2.0).color(RED));
        d.block([6.0, 6.0, 0.0], [4.0, 4.0, 30.0]);
    });
    let s = shot(&v);
    boxed(s.ink(), [139.0, 19.0, 181.0, 61.0]);
    assert!(s.at(160.0, 40.0)[1] > 0.2 && s.at(160.0, 40.0)[0] < 0.01);
}

#[test]
fn what_is_nearer_hides_what_is_farther_and_fades_its_lines() {
    let at = |ball: f32, line: f32| {
        let v = record(even(), |d| {
            d.no_stroke().fill(GREEN).sphere([0.0, 0.0, ball], World(4.0));
            d.no_fill().stroke(Stroke::px(4.0).color(RED).hidden(0.0));
            d.segment([-9.0, 0.0, line], [9.0, 0.0, line]);
        });
        let s = shot(&v);
        (s.at(100.0, 100.0)[0], s.at(30.0, 100.0)[0])
    };
    let (over, beside) = at(0.0, 5.0);
    assert!(over > 0.99 && beside > 0.99, "{over} {beside}");
    let (under, beside) = at(0.0, -5.0);
    assert!(under < 0.5 && beside > 0.99, "{under} {beside}");
    // A line lying on a face is drawn whole.
    let v = record(even(), |d| {
        d.no_stroke().fill(GREEN).block([0.0; 3], [10.0; 3]);
        d.stroke(Stroke::px(4.0).color(RED).hidden(0.0));
        d.segment([-4.0, 0.0, 5.0], [4.0, 0.0, 5.0]);
    });
    assert!(shot(&v).at(100.0, 100.0)[0] > 0.99);
}

#[test]
fn nothing_past_what_it_sees_or_behind_it_is_drawn() {
    // It sees 1000 times its height and twice the way to its target past its near plane.
    for z in [110.0, -20_000.0 - 150.0] {
        let v = record(even(), |d| {
            d.no_stroke().fill(RED).sphere([0.0, 0.0, z], World(4.0));
            d.disc([0.0, 0.0, z], World(4.0)).facing_camera();
            d.stroke(Stroke::px(3.0).hidden(0.5));
            d.segment([-9.0, 0.0, z], [9.0, 0.0, z]);
        });
        assert!(shot(&v).blank(), "at {z}");
    }
}

#[test]
fn an_edge_on_the_middle_of_a_pixel_takes_it_on_its_left_and_top_alone() {
    // As a graphics card does. Seen straight on, all of a grid's lines can be there. A unit is 8 pixels.
    let camera = even().orthographic(25.0);
    let squares: [fn(&mut Draw3d<'_>); 2] = [
        |d| {
            let [x0, x1, y0, y1] = [-0.4375, 0.5625, -0.5625, 0.4375];
            d.polygon(&[[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]]);
        },
        |d| {
            d.block([0.0625, -0.0625, 0.0], [1.0; 3]);
        },
    ];
    for draw in squares {
        let v = record(camera, |d| {
            d.no_stroke().fill(RED);
            draw(d);
        });
        let r = Render3d::new(0, v.pieces(), v.camera, BOX, 1.0, 1).unwrap();
        let (w, px) = (r.size().0 as usize, raster::draw(&r));
        let inked: Vec<[usize; 2]> = (0..px.len() / 4)
            .filter(|k| px[k * 4 + 3] > 0)
            .map(|k| [k % w + r.cover[0] as usize, k / w + r.cover[1] as usize])
            .collect();
        let far = inked.iter().fold([0; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        assert_eq!((inked[0], far, inked.len()), ([96, 96], [103, 103], 64));
    }
}

#[test]
fn a_sheet_of_many_squares_has_no_holes_where_they_meet() {
    for (k, alpha) in [(0, 1.0), (0, 0.5), (1, 1.0), (1, 0.5)] {
        let sheet = Mesh::sheet([48, 48], |u, v| [u * 8.0 - 4.0, v * 8.0 - 4.0, 0.0]);
        let sheet = Arc::new(sheet.normals(Vec::new()));
        for turn in 0..40 {
            let yaw = (turn * k) as f32 * 0.02;
            let at = [5.0 * yaw.sin(), 0.0, 5.0 * yaw.cos()];
            let v = record(Camera::look_at(at, [0.0; 3]).fov_deg(40.0 + turn as f32), |d| {
                d.no_stroke().fill(RED.with_alpha(alpha)).mesh(&sheet);
            });
            let r = Render3d::new(0, v.pieces(), v.camera, BOX, 1.0, 1).unwrap();
            let (w, px) = (r.size().0 as usize, raster::draw(&r));
            for y in 60..140 {
                for x in 60..140 {
                    let got = px[((y - r.cover[1] as usize) * w + x - r.cover[0] as usize) * 4 + 3];
                    let want = (alpha * 255.0 + 0.5) as u8;
                    assert!(got.abs_diff(want) < 2, "{got} at {x} {y}, turned {yaw}, alpha {alpha}");
                }
            }
        }
    }
}

#[test]
fn a_ray_leaves_beside_the_eye_and_picks_what_it_meets() {
    let v = record(even(), |d| {
        d.no_stroke().fill(RED);
        d.pick(1).sphere([5.0, 0.0, -200.0], World(2.0));
        d.pick(2).block([-5.0, 0.0, 0.0], [4.0; 3]);
        d.pick(3).sphere([-5.0, 0.0, -50.0], World(4.0));
        d.pick(4).capsule([0.0, 6.0, 0.0], [0.0, 6.0, -90.0], World(1.0));
    });
    let [from, way] = v.ray(BOX, [150.0, 80.0]).unwrap();
    assert!(len(piece::sub(from, [5.0, 2.0, 100.0])) < 1e-3, "{from:?}");
    assert!(len(piece::sub(way, [0.0, 0.0, -1.0])) < 1e-6, "{way:?}");
    let at = |x: f32, y: f32| v.pick(BOX, [x, y], 0.0);
    assert_eq!(at(150.0, 100.0), Some(1));
    assert_eq!(at(168.0, 100.0), Some(1));
    assert_eq!(at(172.0, 100.0), None);
    // The block is in front of the bigger ball, which shows round it.
    assert_eq!(at(50.0, 100.0), Some(2));
    assert_eq!(at(50.0, 75.0), Some(3));
    assert_eq!(at(100.0, 40.0), Some(4));
    let p = v.project(BOX, [5.0, 2.0, -3000.0]).unwrap();
    assert!((p[0] - 150.0).abs() < 1e-3 && (p[1] - 80.0).abs() < 1e-3, "{p:?}");
}

#[test]
fn a_mesh_is_drawn_and_picked_where_it_is_and_a_faded_one_shows_what_is_behind() {
    let mesh = Arc::new(Mesh::new(
        vec![[-4.0, -4.0, 0.0], [4.0, -4.0, -60.0], [0.0, 4.0, 0.0]],
        vec![[0, 1, 2]],
    ));
    let model = Model3d::record(|d| {
        d.no_stroke().fill(RED).mesh(&mesh);
    });
    let v = record(even(), |d| {
        d.pick(1).model(&model).at([0.0, 0.0, -30.0]);
        d.no_stroke().fill(GREEN).pick(2).sphere([2.0, -2.0, -60.0], World(1.0));
    });
    let s = shot(&v);
    boxed(s.ink(), [60.0, 60.0, 140.0, 140.0]);
    // The mesh slopes away: at x 2, y -2 it's 30 + 60 * 5 / 8 back, behind the ball's front at 59.
    assert_eq!(v.pick(BOX, [90.0, 110.0], 0.0), Some(1));
    assert_eq!(v.pick(BOX, [120.0, 120.0], 0.0), Some(2));
    assert!(s.at(120.0, 120.0)[1] > 0.1, "{:?}", s.at(120.0, 120.0));
    let solid = Model3d::record(|d| {
        d.no_stroke().fill(RED).block([0.0; 3], [8.0; 3]);
    });
    let v = record(even(), |d| {
        d.no_stroke().fill(GREEN).block([0.0, 0.0, -20.0], [4.0; 3]);
        d.model(&solid).fade(0.5);
    });
    let [r, g, _, a] = shot(&v).at(100.0, 100.0);
    assert!(r > 0.1 && g > 0.1 && a > 0.99, "{r} {g} {a}");
}

#[test]
fn text_and_dashes_keep_their_size_however_deep() {
    let ink = |z: f32| {
        let v = record(even(), |d| {
            d.stroke(Stroke::world(0.5).color(RED).dash(World(2.0), World(2.0)));
            d.segment([-9.0, 0.0, z], [9.0, 0.0, z]);
        });
        shot(&v).px
    };
    assert_eq!(ink(50.0), ink(-300.0));
}

#[test]
fn a_fitted_one_is_as_high_as_it_has_to_be() {
    let look = Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]).orthographic(3.0);
    let mut v = record(look, |d| {
        d.no_stroke().fill(RED);
        d.sphere([40.0, 3.0, -5.0], World(2.0));
        d.sphere([46.0, 3.0, 19.0], World(2.0));
    });
    v.camera = look.fitted([BOX.w, BOX.h], &Fit::scene().margin(Px(0.0)), v.shapes());
    // The two are 10 units across.
    let height = v.camera.height.unwrap();
    assert!((height - 10.0).abs() < 1e-3, "{height}");
    boxed(shot(&v).ink(), [0.0, 60.0, 200.0, 140.0]);
    // Ten pixels all round of two hundred: 10 units in the rest.
    let fit = |f: Fit| look.fitted([BOX.w, BOX.h], &f, v.shapes()).height.unwrap();
    assert!((fit(Fit::scene().margin(Px(10.0))) - 10.0 / 0.9).abs() < 1e-3);
    // Twice as near is half as high, and what's behind the eye is moved in front of it.
    assert!((fit(Fit::scene().margin(Px(0.0)).zoom(2.0)) - 5.0).abs() < 1e-3);
    // A point fits any: the height stays.
    let dot = look.fitted([200.0, 200.0], &Fit::points(&[[7.0, 8.0, 9.0]]), &[]);
    assert_eq!(dot.height, Some(3.0));
    assert!(len(piece::sub(dot.target, [7.0, 8.0, 9.0])) < 1e-3, "{dot:?}");
}

#[test]
fn one_without_a_height_draws_nothing() {
    for h in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(!even().orthographic(h).valid(), "{h}");
    }
    // Its field of view isn't read.
    assert!(even().fov_deg(0.0).valid());
}

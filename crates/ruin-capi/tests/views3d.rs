//! 3D views through the C boundary: a camera, a recorded frame, picking and its errors.
#![cfg(feature = "views3d")]
#![allow(unsafe_code)]
use ruin_capi::effect_shapes::RUIN_POLYLINE_OPEN;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{custom::*, document::*, ffi::*, views3d::*};

fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

const PX: u32 = RUIN_LENGTH3D_PX;

#[test]
fn a_view_records_draws_and_picks() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = "<body style='margin:0'><div id='a' style='width:200px;height:100px'></div><p id='p'>x</p></body>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let a = ruin_document_element(doc, RuinStr::of("a"));
        let p = ruin_document_element(doc, RuinStr::of("p"));
        ruin_document_update(doc, 400, 400, 2.0);
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_ERROR_STATE, "not a view yet");
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near_plane: 0.1,
            height: 0.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        let dot = RuinRound3d {
            kind: RUIN_ROUND3D_DISC,
            radius: RuinLength3d { value: 10.0, unit: PX },
            orient: RUIN_ORIENT3D_FACING,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_round(doc, dot), RUIN_ERROR_STATE, "not recording");
        let frame = |doc: *mut RuinDocument| {
            assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
            let style = RuinStyle3d {
                fill_on: true,
                fill: 0xff3dd6c6,
                stroke_on: true,
                stroke: 0xffffffff,
                width: RuinLength3d { value: 1.5, unit: PX },
                dash_on: RuinLength3d { value: 4.0, unit: PX },
                dash_off: RuinLength3d { value: 4.0, unit: PX },
                cap: 1,
                join: 1,
                pick: 0,
            };
            assert_eq!(ruin_view3d_style(doc, style), RUIN_OK);
            let ring = RuinRound3d {
                kind: RUIN_ROUND3D_RING,
                radius: RuinLength3d {
                    value: 3.0,
                    unit: RUIN_LENGTH3D_WORLD,
                },
                orient: RUIN_ORIENT3D_NORMAL,
                normal: v(0.0, 0.0, 1.0),
                ..Default::default()
            };
            assert_eq!(ruin_view3d_round(doc, ring), RUIN_OK);
            let square = [v(-4.0, -2.0, 0.0), v(4.0, -2.0, 0.0), v(4.0, 2.0, 0.0)];
            assert_eq!(
                ruin_view3d_polyline(doc, square.as_ptr(), square.len(), RUIN_POLYLINE_OPEN),
                RUIN_OK
            );
            assert_eq!(
                ruin_view3d_grid(doc, v(-2.0, -2.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), 4, 4),
                RUIN_OK
            );
            let head = RuinLength3d { value: 8.0, unit: PX };
            assert_eq!(
                ruin_view3d_arrow(doc, v(0.0, 0.0, 0.0), v(3.0, 0.0, 0.0), head),
                RUIN_OK
            );
            assert_eq!(ruin_view3d_segment(doc, v(-1.0, 0.0, 0.0), v(1.0, 0.0, 0.0)), RUIN_OK);
            assert_eq!(
                ruin_view3d_style(
                    doc,
                    RuinStyle3d {
                        fill_on: true,
                        fill: 0xffffffff,
                        pick: 5,
                        ..style
                    }
                ),
                RUIN_OK
            );
            assert_eq!(ruin_view3d_round(doc, dot), RUIN_OK);
            ruin_view3d_end(doc)
        };
        assert_eq!(frame(doc), RUIN_CHANGED, "the first frame draws");
        assert_eq!(frame(doc), RUIN_UNCHANGED, "the same frame again changes nothing");
        ruin_document_update(doc, 400, 400, 2.0);
        // The box's middle, in target pixels (scale 2), is where the origin is seen.
        let mut pick = 0;
        assert_eq!(ruin_view3d_pick(doc, a, 200.0, 100.0, &mut pick), RUIN_OK);
        assert_eq!(pick, 5);
        assert_eq!(ruin_view3d_pick(doc, a, 200.0 + 60.0, 100.0, &mut pick), RUIN_OK);
        assert_eq!(pick, 0);
        // Errors leave the frame as it was.
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        let bad = RuinStyle3d {
            cap: 9,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_style(doc, bad), RUIN_ERROR_RANGE);
        let bad = RuinRound3d {
            radius: RuinLength3d { value: 1.0, unit: 7 },
            ..dot
        };
        assert_eq!(ruin_view3d_round(doc, bad), RUIN_ERROR_RANGE);
        assert_eq!(ruin_view3d_round(doc, RuinRound3d { kind: 9, ..dot }), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_view3d_polyline(doc, std::ptr::null(), 3, RUIN_POLYLINE_OPEN),
            RUIN_ERROR_NULL
        );
        // Pinned, a label goes where its point is seen.
        assert_eq!(ruin_view3d_pin(doc, p, a, v(0.0, 0.0, 0.0), 0.0, 0.0), RUIN_CHANGED);
        ruin_document_update(doc, 400, 400, 2.0);
        assert_eq!(ruin_view3d_unpin(doc, p), RUIN_CHANGED);
        assert_eq!(ruin_view3d_remove(doc, a), RUIN_CHANGED);
        ruin_document_update(doc, 400, 400, 2.0);
        assert_eq!(ruin_view3d_pick(doc, a, 200.0, 100.0, &mut pick), RUIN_OK);
        assert_eq!(pick, 0);
        ruin_document_free(doc);
    }
}

#[test]
fn spheres_and_capsules_are_lit_and_picked() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = "<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let a = ruin_document_element(doc, RuinStr::of("a"));
        ruin_document_update(doc, 400, 400, 2.0);
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near_plane: 0.1,
            height: 0.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        assert_eq!(
            ruin_view3d_light(doc, v(0.0, 1.0, 0.0)),
            RUIN_ERROR_STATE,
            "not recording"
        );
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        let world = |value| RuinLength3d {
            value,
            unit: RUIN_LENGTH3D_WORLD,
        };
        let style = RuinStyle3d {
            fill_on: true,
            fill: 0xff3dd6c6,
            pick: 2,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_style(doc, style), RUIN_OK);
        assert_eq!(ruin_view3d_light(doc, v(0.0, 0.0, 0.0)), RUIN_ERROR_RANGE);
        assert_eq!(ruin_view3d_light(doc, v(f32::NAN, 1.0, 0.0)), RUIN_ERROR_RANGE);
        assert_eq!(ruin_view3d_light(doc, v(-1.0, 1.0, 1.0)), RUIN_OK);
        assert_eq!(ruin_view3d_hidden_lines(doc, f32::NAN), RUIN_ERROR_RANGE);
        assert_eq!(ruin_view3d_hidden_lines(doc, 0.5), RUIN_OK);
        assert_eq!(ruin_view3d_sphere(doc, v(-3.0, 0.0, 0.0), world(1.0)), RUIN_OK);
        assert_eq!(ruin_view3d_style(doc, RuinStyle3d { pick: 3, ..style }), RUIN_OK);
        assert_eq!(
            ruin_view3d_capsule(doc, v(1.0, 0.0, 0.0), v(4.0, 0.0, 0.0), world(0.5)),
            RUIN_OK
        );
        assert_eq!(
            ruin_view3d_sphere(doc, v(0.0, 0.0, 0.0), RuinLength3d { value: 1.0, unit: 9 }),
            RUIN_ERROR_RANGE
        );
        // A roofed block below them, turned, and one with no size.
        assert_eq!(ruin_view3d_style(doc, RuinStyle3d { pick: 4, ..style }), RUIN_OK);
        let flat = v(0.0, 0.0, 0.0);
        assert_eq!(
            ruin_view3d_block(
                doc,
                v(0.0, -3.0, 0.0),
                v(2.0, 1.0, 1.0),
                v(1.0, 0.0, 1.0),
                v(0.0, 1.0, 0.0),
                1.0
            ),
            RUIN_OK
        );
        assert_eq!(
            ruin_view3d_block(doc, flat, v(0.0, 1.0, 1.0), flat, flat, 0.0),
            RUIN_ERROR_RANGE
        );
        assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);
        ruin_document_update(doc, 400, 400, 2.0);
        // The view is 200 by 100 at scale 2; a unit at the origin's depth is 100 / (2 tan 30°) / 10 css pixels.
        let unit = 50.0 / 30f32.to_radians().tan() / 10.0;
        let at = |x: f32| (2.0 * (100.0 + x * unit), 100.0);
        let mut pick = 0;
        let (x, y) = at(-3.0);
        assert_eq!(ruin_view3d_pick(doc, a, x, y, &mut pick), RUIN_OK);
        assert_eq!(pick, 2);
        let (x, y) = at(2.5);
        assert_eq!(ruin_view3d_pick(doc, a, x, y, &mut pick), RUIN_OK);
        assert_eq!(pick, 3);
        let (x, y) = at(-0.8);
        assert_eq!(ruin_view3d_pick(doc, a, x, y, &mut pick), RUIN_OK);
        assert_eq!(pick, 0);
        let (x, _) = at(0.0);
        assert_eq!(
            ruin_view3d_pick(doc, a, x, 2.0 * (50.0 + 3.0 * unit), &mut pick),
            RUIN_OK
        );
        assert_eq!(pick, 4);
        ruin_document_free(doc);
    }
}

#[test]
fn text_is_set_in_the_views_font_and_picked_in_its_box() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = "<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let a = ruin_document_element(doc, RuinStr::of("a"));
        ruin_document_update(doc, 400, 400, 1.0);
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near_plane: 0.1,
            height: 0.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        let px = |value| RuinLength3d {
            value,
            unit: RUIN_LENGTH3D_PX,
        };
        let style = RuinStyle3d {
            fill_on: true,
            fill: 0xffffffff,
            pick: 5,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_style(doc, style), RUIN_OK);
        let zero = v(0.0, 0.0, 0.0);
        let text = "H  H";
        assert_eq!(
            ruin_view3d_text(doc, zero, RuinStr::of(text), px(20.0), zero, zero),
            RUIN_OK
        );
        let byte = [0xffu8];
        let bad = RuinStr {
            ptr: byte.as_ptr().cast(),
            len: 1,
        };
        assert_eq!(ruin_view3d_text(doc, zero, bad, px(20.0), zero, zero), RUIN_ERROR_UTF8);
        assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);
        ruin_document_update(doc, 400, 400, 1.0);
        let mut pick = 0;
        // Between the letters, a little over the baseline through the view's middle.
        assert_eq!(ruin_view3d_pick(doc, a, 100.0, 45.0, &mut pick), RUIN_OK);
        assert_eq!(pick, 5);
        assert_eq!(ruin_view3d_pick(doc, a, 100.0, 30.0, &mut pick), RUIN_OK);
        assert_eq!(pick, 0);
        ruin_document_free(doc);
    }
}

#[test]
fn a_camera_with_a_height_is_orthographic() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = "<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let a = ruin_document_element(doc, RuinStr::of("a"));
        ruin_document_update(doc, 400, 400, 1.0);
        let mut camera = RuinCamera {
            eye: v(0.0, 50.0, 0.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 45.0,
            near_plane: 0.1,
            height: 20.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_UNCHANGED);
        let mut read = RuinCamera::default();
        assert_eq!(ruin_view3d_camera(doc, a, &mut read), RUIN_OK);
        assert_eq!(read, camera);
        // A unit is 5 pixels, and every ray goes straight down.
        let (mut from, mut way) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0));
        assert_eq!(ruin_view3d_ray(doc, a, 130.0, 50.0, &mut from, &mut way), RUIN_OK);
        assert!((from.x - 6.0).abs() < 1e-3 && (from.y - 50.0).abs() < 1e-3, "{from:?}");
        assert!((way.y + 1.0).abs() < 1e-6, "{way:?}");
        // Below 0 it's no camera, not a perspective one.
        camera.height = -1.0;
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        assert_ne!(ruin_view3d_ray(doc, a, 130.0, 50.0, &mut from, &mut way), RUIN_OK);
        ruin_document_free(doc);
    }
}

#[test]
fn a_camera_keeps_a_ball_points_the_drawing_or_a_node_in_view() {
    use ruin_capi::scenes3d::{RUIN_SHAPE3D_SPHERE, RuinShape3d, ruin_scene_add};
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = "<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let a = ruin_document_element(doc, RuinStr::of("a"));
        ruin_document_update(doc, 400, 400, 1.0);
        let world = |value| RuinLength3d {
            value,
            unit: RUIN_LENGTH3D_WORLD,
        };
        let ball = RuinFit3d {
            kind: RUIN_FIT3D_SPHERE,
            center: v(5.0, 0.0, 0.0),
            radius: 2.0,
            ..Default::default()
        };
        let mut c = RuinCamera::default();
        assert_eq!(
            (ruin_view3d_fit(doc, a, ball), ruin_last_status()),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_STATE),
            "not a view yet"
        );
        assert_eq!(ruin_view3d_camera(doc, a, &mut c), RUIN_ERROR_STATE);
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 1.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near_plane: 0.01,
            height: 0.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        assert_eq!(ruin_view3d_fit(doc, a, ball), RUIN_CHANGED);
        let is = |x: f32, z: f32| {
            let mut c = RuinCamera::default();
            assert_eq!(ruin_view3d_camera(doc, a, &mut c), RUIN_OK);
            assert!((c.eye.x - x).abs() < 1e-3 && (c.eye.z - z).abs() < 1e-3, "{c:?}");
        };
        // Touching the top and bottom: 2 / sin 30° off.
        is(5.0, 4.0);
        assert_eq!(ruin_view3d_fit(doc, a, RuinFit3d { zoom: 2.0, ..ball }), RUIN_CHANGED);
        is(5.0, 2.0);
        // Two points 6 apart up and down: 3 / tan 30° off.
        let ends = [v(1.0, -3.0, 0.0), v(1.0, 3.0, 0.0)];
        assert_eq!(
            ruin_view3d_fit_points(doc, a, ends.as_ptr(), ends.len(), RuinFit3d::default()),
            RUIN_CHANGED
        );
        is(1.0, 3.0 * 3f32.sqrt());
        let shape = RuinShape3d {
            kind: RUIN_SHAPE3D_SPHERE,
            size: world(1.0),
            ..Default::default()
        };
        let mut node = 0;
        assert_eq!(ruin_scene_add(doc, a, 0, &shape, &mut node), RUIN_OK);
        let keep = RuinFit3d {
            kind: RUIN_FIT3D_NODE,
            node,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_fit(doc, a, keep), RUIN_CHANGED);
        assert_eq!(
            (
                ruin_view3d_fit(doc, a, RuinFit3d { node: 99, ..keep }),
                ruin_last_status()
            ),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_RANGE)
        );
        assert_eq!(
            (
                ruin_view3d_fit(doc, a, RuinFit3d { kind: 9, ..keep }),
                ruin_last_status()
            ),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_RANGE)
        );
        assert_eq!(
            (
                ruin_view3d_fit(doc, a, RuinFit3d { zoom: -1.0, ..keep }),
                ruin_last_status()
            ),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_RANGE)
        );
        let scene = RuinFit3d {
            kind: RUIN_FIT3D_SCENE,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_fit(doc, a, scene), RUIN_CHANGED);
        ruin_document_update(doc, 400, 400, 1.0);
        assert_eq!(ruin_view3d_camera(doc, a, &mut c), RUIN_OK);
        // A ball of 1, and half its outline's pixel.
        assert!(c.eye.z > 2.0 && c.eye.z < 2.1, "{c:?}");
        // Let go, the camera stays.
        assert_eq!(ruin_view3d_fit(doc, a, RuinFit3d::default()), RUIN_CHANGED);
        is(c.eye.x, c.eye.z);
        ruin_document_free(doc);
    }
}

#[test]
fn a_view_takes_samples_and_its_labels_make_room() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = "<style>.l{position:absolute;left:0;top:0;width:40px;height:10px}.l:state(crowded){opacity:0}</style>\
            <div id='a' style='width:200px;height:100px;position:relative'><i id='l' class='l'></i>\
            <i id='m' class='l'></i></div>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let [a, l, m] = ["a", "l", "m"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        assert_eq!(ruin_view3d_set_samples(doc, a, 4), RUIN_CHANGE_FAILED, "not a view yet");
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 10.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near_plane: 0.1,
            ..Default::default()
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        let (mut from, mut way) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0));
        assert_eq!(
            ruin_view3d_ray(doc, a, 1.0, 1.0, &mut from, &mut way),
            RUIN_ERROR_STATE,
            "not laid out"
        );
        assert_eq!(ruin_view3d_set_samples(doc, a, 4), RUIN_CHANGED);
        assert_eq!(ruin_view3d_set_samples(doc, a, 0), RUIN_CHANGED);
        assert_eq!(ruin_document_set_samples3d(doc, 300), RUIN_CHANGED);
        for (label, rank) in [(l, 1), (m, 2)] {
            assert_eq!(ruin_view3d_pin(doc, label, a, v(0.0, 0.0, 0.0), 0.5, 0.5), RUIN_CHANGED);
            assert_eq!(ruin_view3d_rank_pin(doc, label, rank, 2.0), RUIN_CHANGED);
        }
        let crowded = |label| {
            for _ in 0..2 {
                ruin_document_update(doc, 400, 200, 2.0);
            }
            ruin_document_has_custom_state(doc, label, RuinStr::of("crowded"))
        };
        assert!(crowded(l) && !crowded(m));
        assert_eq!(ruin_view3d_unrank_pin(doc, m), RUIN_CHANGED);
        assert!(!crowded(l));
        // The middle of the view, in target pixels.
        assert_eq!(ruin_view3d_ray(doc, a, 200.0, 100.0, &mut from, &mut way), RUIN_OK);
        assert!(from.z == 10.0 && way.z < -0.999, "{way:?}");
        ruin_document_free(doc);
    }
}

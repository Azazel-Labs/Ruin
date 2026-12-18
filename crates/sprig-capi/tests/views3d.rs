//! 3D views through the C boundary: a camera, a recorded frame, picking and its errors.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, views3d::*};

fn v(x: f32, y: f32, z: f32) -> SprigVec3 {
    SprigVec3 { x, y, z }
}

const PX: u32 = SPRIG_LENGTH3D_PX;

#[test]
fn a_view_records_draws_and_picks() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='width:200px;height:100px'></div><p id='p'>x</p></body>";
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let a = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        let p = sprig_document_element(doc, c"p".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 400, 400, 2.0);
        assert_eq!(sprig_view3d_begin(doc, a), SPRIG_ERROR_STATE, "not a view yet");
        let camera = SprigCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(sprig_view3d_set_camera(doc, a, camera), SPRIG_OK);
        let dot = SprigRound3d {
            kind: SPRIG_ROUND3D_DISC,
            radius: SprigLength3d { value: 10.0, unit: PX },
            orient: SPRIG_ORIENT3D_FACING,
            ..Default::default()
        };
        assert_eq!(sprig_view3d_round(doc, dot), SPRIG_ERROR_STATE, "not recording");
        let frame = |doc: *mut SprigDocument| {
            assert_eq!(sprig_view3d_begin(doc, a), SPRIG_OK);
            let style = SprigStyle3d {
                fill_on: true,
                fill: 0xff3dd6c6,
                stroke_on: true,
                stroke: 0xffffffff,
                width: SprigLength3d { value: 1.5, unit: PX },
                dash_on: SprigLength3d { value: 4.0, unit: PX },
                dash_off: SprigLength3d { value: 4.0, unit: PX },
                cap: 1,
                join: 1,
                pick: 0,
            };
            assert_eq!(sprig_view3d_style(doc, style), SPRIG_OK);
            let ring = SprigRound3d {
                kind: SPRIG_ROUND3D_RING,
                radius: SprigLength3d {
                    value: 3.0,
                    unit: SPRIG_LENGTH3D_WORLD,
                },
                orient: SPRIG_ORIENT3D_NORMAL,
                normal: v(0.0, 0.0, 1.0),
                ..Default::default()
            };
            assert_eq!(sprig_view3d_round(doc, ring), SPRIG_OK);
            let square = [v(-4.0, -2.0, 0.0), v(4.0, -2.0, 0.0), v(4.0, 2.0, 0.0)];
            assert_eq!(
                sprig_view3d_polyline(doc, square.as_ptr(), square.len(), false),
                SPRIG_OK
            );
            assert_eq!(
                sprig_view3d_grid(doc, v(-2.0, -2.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), 4, 4),
                SPRIG_OK
            );
            let head = SprigLength3d { value: 8.0, unit: PX };
            assert_eq!(
                sprig_view3d_arrow(doc, v(0.0, 0.0, 0.0), v(3.0, 0.0, 0.0), head),
                SPRIG_OK
            );
            assert_eq!(sprig_view3d_segment(doc, v(-1.0, 0.0, 0.0), v(1.0, 0.0, 0.0)), SPRIG_OK);
            assert_eq!(
                sprig_view3d_style(
                    doc,
                    SprigStyle3d {
                        fill_on: true,
                        fill: 0xffffffff,
                        pick: 5,
                        ..style
                    }
                ),
                SPRIG_OK
            );
            assert_eq!(sprig_view3d_round(doc, dot), SPRIG_OK);
            let mut changed = false;
            assert_eq!(sprig_view3d_end(doc, &mut changed), SPRIG_OK);
            changed
        };
        assert!(frame(doc), "the first frame draws");
        assert!(!frame(doc), "the same frame again changes nothing");
        sprig_document_update(doc, 400, 400, 2.0);
        // The box's middle, in target pixels (scale 2), is where the origin is seen.
        let mut pick = 0;
        assert_eq!(sprig_view3d_pick(doc, a, 200.0, 100.0, &mut pick), SPRIG_OK);
        assert_eq!(pick, 5);
        assert_eq!(sprig_view3d_pick(doc, a, 200.0 + 60.0, 100.0, &mut pick), SPRIG_OK);
        assert_eq!(pick, 0);
        // Errors leave the frame as it was.
        assert_eq!(sprig_view3d_begin(doc, a), SPRIG_OK);
        let bad = SprigStyle3d {
            cap: 9,
            ..Default::default()
        };
        assert_eq!(sprig_view3d_style(doc, bad), SPRIG_ERROR_RANGE);
        let bad = SprigRound3d {
            radius: SprigLength3d { value: 1.0, unit: 7 },
            ..dot
        };
        assert_eq!(sprig_view3d_round(doc, bad), SPRIG_ERROR_RANGE);
        assert_eq!(
            sprig_view3d_round(doc, SprigRound3d { kind: 9, ..dot }),
            SPRIG_ERROR_RANGE
        );
        assert_eq!(sprig_view3d_polyline(doc, std::ptr::null(), 3, false), SPRIG_ERROR_NULL);
        // Pinned, a label goes where its point is seen.
        assert_eq!(sprig_view3d_pin(doc, p, a, v(0.0, 0.0, 0.0), 0.0, 0.0), SPRIG_OK);
        sprig_document_update(doc, 400, 400, 2.0);
        assert_eq!(sprig_view3d_unpin(doc, p), SPRIG_OK);
        assert_eq!(sprig_view3d_remove(doc, a), SPRIG_OK);
        sprig_document_update(doc, 400, 400, 2.0);
        assert_eq!(sprig_view3d_pick(doc, a, 200.0, 100.0, &mut pick), SPRIG_OK);
        assert_eq!(pick, 0);
        sprig_document_free(doc);
    }
}

#[test]
fn spheres_and_capsules_are_lit_and_picked() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let a = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 400, 400, 2.0);
        let camera = SprigCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(sprig_view3d_set_camera(doc, a, camera), SPRIG_OK);
        assert_eq!(
            sprig_view3d_light(doc, v(0.0, 1.0, 0.0)),
            SPRIG_ERROR_STATE,
            "not recording"
        );
        assert_eq!(sprig_view3d_begin(doc, a), SPRIG_OK);
        let world = |value| SprigLength3d {
            value,
            unit: SPRIG_LENGTH3D_WORLD,
        };
        let style = SprigStyle3d {
            fill_on: true,
            fill: 0xff3dd6c6,
            pick: 2,
            ..Default::default()
        };
        assert_eq!(sprig_view3d_style(doc, style), SPRIG_OK);
        assert_eq!(sprig_view3d_light(doc, v(0.0, 0.0, 0.0)), SPRIG_ERROR_RANGE);
        assert_eq!(sprig_view3d_light(doc, v(f32::NAN, 1.0, 0.0)), SPRIG_ERROR_RANGE);
        assert_eq!(sprig_view3d_light(doc, v(-1.0, 1.0, 1.0)), SPRIG_OK);
        assert_eq!(sprig_view3d_hidden_lines(doc, f32::NAN), SPRIG_ERROR_RANGE);
        assert_eq!(sprig_view3d_hidden_lines(doc, 0.5), SPRIG_OK);
        assert_eq!(sprig_view3d_sphere(doc, v(-3.0, 0.0, 0.0), world(1.0)), SPRIG_OK);
        assert_eq!(sprig_view3d_style(doc, SprigStyle3d { pick: 3, ..style }), SPRIG_OK);
        assert_eq!(
            sprig_view3d_capsule(doc, v(1.0, 0.0, 0.0), v(4.0, 0.0, 0.0), world(0.5)),
            SPRIG_OK
        );
        assert_eq!(
            sprig_view3d_sphere(doc, v(0.0, 0.0, 0.0), SprigLength3d { value: 1.0, unit: 9 }),
            SPRIG_ERROR_RANGE
        );
        // A roofed block below them, turned, and one with no size.
        assert_eq!(sprig_view3d_style(doc, SprigStyle3d { pick: 4, ..style }), SPRIG_OK);
        let flat = v(0.0, 0.0, 0.0);
        assert_eq!(
            sprig_view3d_block(
                doc,
                v(0.0, -3.0, 0.0),
                v(2.0, 1.0, 1.0),
                v(1.0, 0.0, 1.0),
                v(0.0, 1.0, 0.0),
                1.0
            ),
            SPRIG_OK
        );
        assert_eq!(
            sprig_view3d_block(doc, flat, v(0.0, 1.0, 1.0), flat, flat, 0.0),
            SPRIG_ERROR_RANGE
        );
        let mut changed = false;
        assert_eq!(sprig_view3d_end(doc, &mut changed), SPRIG_OK);
        assert!(changed);
        sprig_document_update(doc, 400, 400, 2.0);
        // The view is 200 by 100 at scale 2; a unit at the origin's depth is 100 / (2 tan 30°) / 10 css pixels.
        let unit = 50.0 / 30f32.to_radians().tan() / 10.0;
        let at = |x: f32| (2.0 * (100.0 + x * unit), 100.0);
        let mut pick = 0;
        let (x, y) = at(-3.0);
        assert_eq!(sprig_view3d_pick(doc, a, x, y, &mut pick), SPRIG_OK);
        assert_eq!(pick, 2);
        let (x, y) = at(2.5);
        assert_eq!(sprig_view3d_pick(doc, a, x, y, &mut pick), SPRIG_OK);
        assert_eq!(pick, 3);
        let (x, y) = at(-0.8);
        assert_eq!(sprig_view3d_pick(doc, a, x, y, &mut pick), SPRIG_OK);
        assert_eq!(pick, 0);
        let (x, _) = at(0.0);
        assert_eq!(
            sprig_view3d_pick(doc, a, x, 2.0 * (50.0 + 3.0 * unit), &mut pick),
            SPRIG_OK
        );
        assert_eq!(pick, 4);
        sprig_document_free(doc);
    }
}

#[test]
fn text_is_set_in_the_views_font_and_picked_in_its_box() {
    // SAFETY: the document is live until freed; outputs are writable locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let a = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 400, 400, 1.0);
        let camera = SprigCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(sprig_view3d_set_camera(doc, a, camera), SPRIG_OK);
        assert_eq!(sprig_view3d_begin(doc, a), SPRIG_OK);
        let px = |value| SprigLength3d {
            value,
            unit: SPRIG_LENGTH3D_PX,
        };
        let style = SprigStyle3d {
            fill_on: true,
            fill: 0xffffffff,
            pick: 5,
            ..Default::default()
        };
        assert_eq!(sprig_view3d_style(doc, style), SPRIG_OK);
        let zero = v(0.0, 0.0, 0.0);
        let text = "H  H";
        assert_eq!(
            sprig_view3d_text(doc, zero, text.as_ptr().cast(), text.len(), px(20.0), zero, zero),
            SPRIG_OK
        );
        let bad = [0xffu8];
        assert_eq!(
            sprig_view3d_text(doc, zero, bad.as_ptr().cast(), 1, px(20.0), zero, zero),
            SPRIG_ERROR_UTF8
        );
        let mut changed = false;
        assert_eq!(sprig_view3d_end(doc, &mut changed), SPRIG_OK);
        assert!(changed);
        sprig_document_update(doc, 400, 400, 1.0);
        let mut pick = 0;
        // Between the letters, a little over the baseline through the view's middle.
        assert_eq!(sprig_view3d_pick(doc, a, 100.0, 45.0, &mut pick), SPRIG_OK);
        assert_eq!(pick, 5);
        assert_eq!(sprig_view3d_pick(doc, a, 100.0, 30.0, &mut pick), SPRIG_OK);
        assert_eq!(pick, 0);
        sprig_document_free(doc);
    }
}

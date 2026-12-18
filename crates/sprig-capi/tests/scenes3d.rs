//! Scenes in 3D views through the C boundary: nodes, properties, picking, pins and their errors.
#![allow(unsafe_code)]
use sprig_capi::{document::*, events::*, ffi::*, input::*, scenes3d::*, views3d::*};

fn v(x: f32, y: f32, z: f32) -> SprigVec3 {
    SprigVec3 { x, y, z }
}

#[test]
fn a_scene_is_built_styled_picked_and_cleared() {
    // SAFETY: the document is live until freed; shapes, strings and outputs are locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='position:relative;overflow:clip;width:200px;height:100px;--ink:#3dd6c6'><b id='t' style='position:absolute'>K</b></div></body>";
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let a = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        let t = sprig_document_element(doc, c"t".as_ptr(), SPRIG_NUL);
        let camera = SprigCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(sprig_view3d_set_camera(doc, a, camera), SPRIG_OK);
        let mut group = 0;
        assert_eq!(
            sprig_scene_add(doc, a, 0, &SprigShape3d::default(), &mut group),
            SPRIG_OK
        );
        assert_ne!(group, 0);
        let dot = SprigShape3d {
            kind: SPRIG_SHAPE3D_DISC,
            size: SprigLength3d {
                value: 10.0,
                unit: SPRIG_LENGTH3D_PX,
            },
            orient: SPRIG_ORIENT3D_FACING,
            ..Default::default()
        };
        let mut node = 0;
        assert_eq!(sprig_scene_add(doc, a, group, &dot, &mut node), SPRIG_OK);
        let set = |n: u64, name: &std::ffi::CStr, value: &std::ffi::CStr| {
            sprig_scene_set_property(
                doc,
                a,
                n,
                SPRIG_SCENE_OWN,
                name.as_ptr(),
                SPRIG_NUL,
                value.as_ptr(),
                SPRIG_NUL,
            )
        };
        assert_eq!(set(node, c"fill", c"var(--ink)"), SPRIG_OK);
        assert_eq!(set(node, c"fill", c"var(ink)"), SPRIG_ERROR_RANGE);
        assert_eq!(set(node, c"colour", c"red"), SPRIG_ERROR_RANGE);
        assert_eq!(set(node + 1, c"fill", c"red"), SPRIG_ERROR_RANGE, "not a node");
        assert_eq!(sprig_scene_set_name(doc, a, node, c"dot".as_ptr(), SPRIG_NUL), SPRIG_OK);
        let mut found = 0;
        assert_eq!(
            sprig_scene_find(doc, a, c"dot".as_ptr(), SPRIG_NUL, &mut found),
            SPRIG_OK
        );
        assert_eq!(found, node);
        assert_eq!(
            sprig_scene_move(doc, a, group, node),
            SPRIG_ERROR_RANGE,
            "a group can't go in its child"
        );
        let bad = SprigShape3d {
            kind: 99,
            ..Default::default()
        };
        assert_eq!(sprig_scene_add(doc, a, 0, &bad, &mut found), SPRIG_ERROR_RANGE);
        assert_eq!(sprig_scene_pin(doc, t, a, node, v(0.0, 0.0, 0.0), 0.5, 1.0), SPRIG_OK);
        sprig_document_update(doc, 400, 400, 2.0);
        let mut picked = 0;
        assert_eq!(sprig_scene_pick(doc, a, 200.0, 100.0, &mut picked), SPRIG_OK);
        assert_eq!(picked, node);
        // The group moves the dot off the middle.
        let moved = SprigTransform3d {
            translate: v(3.0, 0.0, 0.0),
            rotate: [0.0; 4],
            scale: v(1.0, 1.0, 1.0),
        };
        assert_eq!(sprig_scene_set_transform(doc, a, group, moved), SPRIG_OK);
        let nan = SprigTransform3d {
            translate: v(f32::NAN, 0.0, 0.0),
            ..moved
        };
        assert_eq!(sprig_scene_set_transform(doc, a, group, nan), SPRIG_ERROR_RANGE);
        sprig_document_update(doc, 400, 400, 2.0);
        assert_eq!(sprig_scene_pick(doc, a, 200.0, 100.0, &mut picked), SPRIG_OK);
        assert_eq!(picked, 0);
        // Removing the group removes the dot.
        assert_eq!(sprig_scene_remove(doc, a, group), SPRIG_OK);
        assert_eq!(set(node, c"fill", c"red"), SPRIG_ERROR_RANGE);
        assert_eq!(sprig_scene_clear(doc, a), SPRIG_OK);
        sprig_document_free(doc);
    }
}

#[test]
fn a_scene_node_is_hovered_pressed_and_clicked_and_its_events_say_so() {
    // SAFETY: the document is live until freed; shapes, strings and outputs are locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        assert_eq!(sprig_document_set_event_log(doc, true), SPRIG_OK);
        let a = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        let camera = SprigCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(sprig_view3d_set_camera(doc, a, camera), SPRIG_OK);
        let dot = SprigShape3d {
            kind: SPRIG_SHAPE3D_DISC,
            size: SprigLength3d {
                value: 10.0,
                unit: SPRIG_LENGTH3D_PX,
            },
            orient: SPRIG_ORIENT3D_FACING,
            ..Default::default()
        };
        let mut node = 0;
        assert_eq!(sprig_scene_add(doc, a, 0, &dot, &mut node), SPRIG_OK);
        let set = |layer: u32, value: &std::ffi::CStr| {
            sprig_scene_set_property(
                doc,
                a,
                node,
                layer,
                c"fill".as_ptr(),
                SPRIG_NUL,
                value.as_ptr(),
                SPRIG_NUL,
            )
        };
        assert_eq!(set(SPRIG_SCENE_OWN, c"white"), SPRIG_OK);
        assert_eq!(set(SPRIG_SCENE_HOVER, c"gold"), SPRIG_OK);
        assert_eq!(set(SPRIG_SCENE_ACTIVE, c"red"), SPRIG_OK);
        assert_eq!(set(7, c"red"), SPRIG_ERROR_RANGE, "no such layer");
        sprig_document_update(doc, 400, 400, 2.0);
        let states = || {
            let mut s = 99;
            assert_eq!(sprig_scene_states(doc, a, node, &mut s), SPRIG_OK);
            s
        };
        assert_eq!(states(), 0);
        sprig_document_pointer_move(doc, 200.0, 100.0);
        sprig_document_update(doc, 400, 400, 2.0);
        assert_eq!(states(), SPRIG_SCENE_HOVERED);
        sprig_document_pointer_down(doc, 200.0, 100.0, SPRIG_BUTTON_PRIMARY);
        sprig_document_pointer_up(doc, 200.0, 100.0, SPRIG_BUTTON_PRIMARY);
        let mut seen = Vec::new();
        let mut e = SprigEvent::default();
        for i in 0..sprig_document_event_count(doc) {
            assert!(sprig_document_event(doc, i, &mut e));
            if e.kind == SPRIG_EVENT_SCENE {
                assert_eq!((e.node, e.scene_node), (a, node));
                seen.push(e.scene_event);
                if e.scene_event == SPRIG_SCENE_PRESS {
                    assert_eq!((e.x, e.y), (200.0, 100.0), "in target pixels");
                }
            }
        }
        assert_eq!(seen, [SPRIG_SCENE_PRESS, SPRIG_SCENE_RELEASE, SPRIG_SCENE_CLICK]);
        sprig_document_free(doc);
    }
}

//! Scenes in 3D views through the C boundary: nodes, properties, picking, pins and their errors.
#![cfg(feature = "views3d")]
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, events::*, ffi::*, input::*, scenes3d::*, views3d::*};

fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

#[test]
fn a_scene_is_built_styled_picked_and_cleared() {
    // SAFETY: the document is live until freed; shapes, strings and outputs are locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='position:relative;overflow:clip;width:200px;height:100px;--ink:#3dd6c6'><b id='t' style='position:absolute'>K</b></div></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        let a = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        let t = ruin_document_element(doc, c"t".as_ptr(), RUIN_NUL);
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        let mut group = 0;
        assert_eq!(ruin_scene_add(doc, a, 0, &RuinShape3d::default(), &mut group), RUIN_OK);
        assert_ne!(group, 0);
        let dot = RuinShape3d {
            kind: RUIN_SHAPE3D_DISC,
            size: RuinLength3d {
                value: 10.0,
                unit: RUIN_LENGTH3D_PX,
            },
            orient: RUIN_ORIENT3D_FACING,
            ..Default::default()
        };
        let mut node = 0;
        assert_eq!(ruin_scene_add(doc, a, group, &dot, &mut node), RUIN_OK);
        let set = |n: u64, name: &std::ffi::CStr, value: &std::ffi::CStr| {
            ruin_scene_set_property(
                doc,
                a,
                n,
                RUIN_SCENE_OWN,
                name.as_ptr(),
                RUIN_NUL,
                value.as_ptr(),
                RUIN_NUL,
            )
        };
        assert_eq!(set(node, c"fill", c"var(--ink)"), RUIN_CHANGED);
        assert_eq!(set(node, c"fill", c"var(ink)"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(set(node, c"colour", c"red"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(set(node + 1, c"fill", c"red"), RUIN_CHANGE_FAILED, "not a node");
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_scene_set_name(doc, a, node, c"dot".as_ptr(), RUIN_NUL),
            RUIN_CHANGED
        );
        let mut found = 0;
        assert_eq!(ruin_scene_find(doc, a, c"dot".as_ptr(), RUIN_NUL, &mut found), RUIN_OK);
        assert_eq!(found, node);
        assert_eq!(
            ruin_scene_move(doc, a, group, node),
            RUIN_ERROR_RANGE,
            "a group can't go in its child"
        );
        let bad = RuinShape3d {
            kind: 99,
            ..Default::default()
        };
        assert_eq!(ruin_scene_add(doc, a, 0, &bad, &mut found), RUIN_ERROR_RANGE);
        assert_eq!(ruin_scene_pin(doc, t, a, node, v(0.0, 0.0, 0.0), 0.5, 1.0), RUIN_OK);
        ruin_document_update(doc, 400, 400, 2.0);
        let mut picked = 0;
        assert_eq!(ruin_scene_pick(doc, a, 200.0, 100.0, &mut picked), RUIN_OK);
        assert_eq!(picked, node);
        // The group moves the dot off the middle.
        let moved = RuinTransform3d {
            translate: v(3.0, 0.0, 0.0),
            rotate: [0.0; 4],
            scale: v(1.0, 1.0, 1.0),
        };
        assert_eq!(ruin_scene_set_transform(doc, a, group, moved), RUIN_CHANGED);
        let nan = RuinTransform3d {
            translate: v(f32::NAN, 0.0, 0.0),
            ..moved
        };
        assert_eq!(ruin_scene_set_transform(doc, a, group, nan), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_update(doc, 400, 400, 2.0);
        assert_eq!(ruin_scene_pick(doc, a, 200.0, 100.0, &mut picked), RUIN_OK);
        assert_eq!(picked, 0);
        // Removing the group removes the dot.
        assert_eq!(ruin_scene_remove(doc, a, group), RUIN_OK);
        assert_eq!(set(node, c"fill", c"red"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_scene_clear(doc, a), RUIN_OK);
        ruin_document_free(doc);
    }
}

#[test]
fn a_scene_node_is_hovered_pressed_and_clicked_and_its_events_say_so() {
    // SAFETY: the document is live until freed; shapes, strings and outputs are locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_set_event_log(doc, true), RUIN_CHANGED);
        let a = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        let camera = RuinCamera {
            eye: v(0.0, 0.0, 10.0),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near: 0.1,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        let dot = RuinShape3d {
            kind: RUIN_SHAPE3D_DISC,
            size: RuinLength3d {
                value: 10.0,
                unit: RUIN_LENGTH3D_PX,
            },
            orient: RUIN_ORIENT3D_FACING,
            ..Default::default()
        };
        let mut node = 0;
        assert_eq!(ruin_scene_add(doc, a, 0, &dot, &mut node), RUIN_OK);
        let set = |layer: u32, value: &std::ffi::CStr| {
            ruin_scene_set_property(
                doc,
                a,
                node,
                layer,
                c"fill".as_ptr(),
                RUIN_NUL,
                value.as_ptr(),
                RUIN_NUL,
            )
        };
        assert_eq!(set(RUIN_SCENE_OWN, c"white"), RUIN_CHANGED);
        assert_eq!(set(RUIN_SCENE_HOVER, c"gold"), RUIN_CHANGED);
        assert_eq!(set(RUIN_SCENE_ACTIVE, c"red"), RUIN_CHANGED);
        assert_eq!(set(7, c"red"), RUIN_CHANGE_FAILED, "no such layer");
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_update(doc, 400, 400, 2.0);
        let states = || {
            let mut s = 99;
            assert_eq!(ruin_scene_states(doc, a, node, &mut s), RUIN_OK);
            s
        };
        assert_eq!(states(), 0);
        ruin_document_pointer_move(doc, 200.0, 100.0);
        ruin_document_update(doc, 400, 400, 2.0);
        assert_eq!(states(), RUIN_SCENE_HOVERED);
        ruin_document_pointer_down(doc, 200.0, 100.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, 200.0, 100.0, RUIN_BUTTON_PRIMARY);
        let mut seen = Vec::new();
        let mut e = RuinEvent::default();
        for i in 0..ruin_document_event_count(doc) {
            assert!(ruin_document_event(doc, i, &mut e));
            if e.kind == RUIN_EVENT_SCENE {
                assert_eq!((e.node, e.scene_node), (a, node));
                seen.push(e.scene_event);
                if e.scene_event == RUIN_SCENE_PRESS {
                    assert_eq!((e.x, e.y), (200.0, 100.0), "in target pixels");
                }
            }
        }
        assert_eq!(seen, [RUIN_SCENE_PRESS, RUIN_SCENE_RELEASE, RUIN_SCENE_CLICK]);
        ruin_document_free(doc);
    }
}

#[test]
fn a_scene_file_is_loaded_and_says_what_is_wrong() {
    // SAFETY: the document is live until freed; strings and outputs are locals.
    unsafe {
        let html = c"<body style='margin:0'><div id='a' style='width:200px;height:100px'></div></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        let a = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        let load = |view, markup: &std::ffi::CStr| {
            ruin_scene_load(doc, view, c"dot.scene".as_ptr(), RUIN_NUL, markup.as_ptr(), RUIN_NUL)
        };
        let good = c"<scene><camera eye='0 0 5'/><disc name='dot' center='0 0 0' radius='1' normal='0 0 1' fill='red'/></scene>";
        assert_eq!(load(a, good), RUIN_OK);
        assert_eq!(ruin_document_diagnostics(doc).len, 0);
        assert_ne!(ruin_document_update(doc, 200, 100, 1.0), RUIN_DAMAGE_ERROR);
        let (mut dot, mut picked) = (0, 0);
        assert_eq!(ruin_scene_find(doc, a, c"dot".as_ptr(), RUIN_NUL, &mut dot), RUIN_OK);
        assert_eq!(ruin_scene_pick(doc, a, 100.0, 50.0, &mut picked), RUIN_OK);
        assert!(dot != 0 && picked == dot);
        assert_eq!(load(a, c"<scene><disk center='0 0 0' radius='1'/></scene>"), RUIN_OK);
        let said = ruin_document_diagnostics(doc);
        let said = std::str::from_utf8(std::slice::from_raw_parts(said.ptr.cast::<u8>(), said.len)).unwrap();
        assert!(
            said.contains("dot.scene:1:") && said.contains("did you mean `<disc>`?"),
            "{said}"
        );
        assert_eq!(load(RUIN_NO_NODE, good), RUIN_ERROR_RANGE);
        ruin_document_free(doc);
    }
}

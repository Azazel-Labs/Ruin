//! 3D views for a backend that draws them on its GPU: what the core lists is whole, and it's asked for.
#![cfg(all(feature = "gpu", feature = "views3d"))]
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, models3d::*, passes3d::*, render::*, scenes3d::*, views3d::*};
use std::collections::HashMap;
use std::ffi::CStr;
use std::ptr::null_mut;

const HTML: &CStr = c"<body style='margin:0'><div id='a' style='width:160px;height:120px'></div></body>";

const fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

const fn world(value: f32) -> RuinLength3d {
    RuinLength3d {
        value,
        unit: RUIN_LENGTH3D_WORLD,
    }
}

/// What a getter of `core`'s gives, as a slice.
///
/// # Safety
///
/// `core` is live, and nothing changes it while the slice is used.
unsafe fn list<'a, T>(
    core: *mut RuinCore,
    get: unsafe extern "C" fn(*mut RuinCore, *mut usize) -> *const T,
) -> &'a [T] {
    // SAFETY: as the caller promises; a getter's array has as many items as it counts.
    unsafe {
        let mut count = 0;
        let first = get(core, &mut count);
        if count == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(first, count)
        }
    }
}

unsafe fn look(doc: *mut RuinDocument, a: RuinNode, eye: RuinVec3) {
    let camera = RuinCamera {
        eye,
        target: v(0.0, 0.0, 0.0),
        up: v(0.0, 1.0, 0.0),
        fov_deg: 50.0,
        near: 0.1,
    };
    // SAFETY: the caller's document is live.
    unsafe { assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED) }
}

#[test]
fn a_backend_that_asks_draws_views_from_buffers() {
    // SAFETY: the document, the core and the model are live until they're freed, once each; the arrays the core gives
    // are read before it's changed.
    unsafe {
        let doc = ruin_document_from_html(HTML.as_ptr(), RUIN_NUL);
        let a = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        look(doc, a, v(6.0, 7.0, 9.0));
        let style = RuinStyle3d {
            fill_on: true,
            fill: 0xffff_ffff,
            stroke_on: true,
            stroke: 0xffff_ffff,
            width: RuinLength3d {
                value: 2.0,
                unit: RUIN_LENGTH3D_PX,
            },
            ..std::mem::zeroed()
        };
        assert_eq!(ruin_model3d_begin(doc, a), RUIN_OK);
        let square = v(0.0, 0.0, 0.0);
        assert_eq!(ruin_view3d_style(doc, style), RUIN_OK);
        assert_eq!(
            ruin_view3d_block(doc, v(0.0, 0.5, 0.0), v(1.0, 1.0, 1.0), square, square, 0.0),
            RUIN_OK
        );
        let house = ruin_model3d_end(doc);
        assert!(!house.is_null());
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        assert_eq!(ruin_view3d_style(doc, style), RUIN_OK);
        for x in [-2.0, 0.0, 2.0] {
            let mut at = std::mem::zeroed::<RuinTransform3d>();
            at.translate = v(x, 0.0, 0.0);
            at.scale = v(1.0, 1.0, 1.0);
            assert_eq!(ruin_view3d_model(doc, house, at, 1.0), RUIN_OK);
        }
        assert_eq!(ruin_view3d_sphere(doc, v(0.0, 2.0, 0.0), world(0.5)), RUIN_OK);
        assert_eq!(ruin_view3d_segment(doc, v(-3.0, 0.0, 2.0), v(3.0, 0.0, 2.0)), RUIN_OK);
        assert_eq!(ruin_view3d_end(doc, null_mut()), RUIN_OK);
        assert_ne!(ruin_document_update(doc, 160, 120, 1.0), RUIN_DAMAGE_ERROR);

        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        // Not asked for: the view is pixels.
        assert!(list(core, ruin_core_passes3d).is_empty());
        let [pixels] = list(core, ruin_core_texture_writes) else {
            panic!("one texture")
        };
        // Just the part of the view with something in it.
        let size = (pixels.width, pixels.height);
        assert!(pixels.len > 0 && pixels.len == (size.0 * size.1 * 4) as usize);

        assert_eq!(ruin_core_set_draws_3d(core, true), RUIN_CHANGED);
        let [pass] = *list(core, ruin_core_passes3d) else {
            panic!("one view")
        };
        let [write] = *list(core, ruin_core_texture_writes) else {
            panic!("one texture")
        };
        assert_eq!((write.id, write.pixels.is_null(), write.len), (pass.texture, true, 0));
        assert_eq!((pass.width, pass.height, pass.key), (size.0, size.1, write.key));
        assert!((1..=8).contains(&pass.samples));

        // Every buffer a call names was written, and holds what it draws.
        let mut buffers = HashMap::new();
        assert!(list(core, ruin_core_buffer_drops3d).is_empty());
        for w in list(core, ruin_core_buffer_writes3d) {
            assert!(w.buffer != 0 && w.offset + w.len as u64 <= w.size && !w.data.is_null());
            assert_eq!(*buffers.entry(w.buffer).or_insert((w.size, w.index)), (w.size, w.index));
        }
        let uniforms = list(core, ruin_core_uniforms3d).len() / RUIN_UNIFORMS3D_FLOATS as usize;
        assert_eq!(uniforms, 4, "the view's and three models'");
        let calls = list(core, ruin_core_calls3d);
        assert_eq!(calls.len(), pass.call_count as usize);
        for c in calls {
            let (vertices, instances) = (buffers[&c.vertex_buffer], buffers.get(&c.instance_buffer));
            let indices = buffers[&c.index_buffer];
            assert_eq!((vertices.1, indices.1), (0, 1));
            assert!(c.vertex_offset < vertices.0 && c.index_count > 0 && c.instance_count > 0);
            assert!(u64::from(c.first_index + c.index_count) * 4 <= indices.0);
            assert!((c.uniforms as usize) < uniforms);
            let stride = match c.pipeline {
                RUIN_PIPELINE3D_BLOCK => 96,
                RUIN_PIPELINE3D_ROUND => 64,
                _ => 0,
            };
            assert_eq!(instances.is_some(), stride > 0);
            if let Some(i) = instances {
                assert!(c.instance_offset + u64::from(c.instance_count) * stride <= i.0);
            }
        }
        // Solids, then lines where they hide them, then lines.
        let mut kinds: Vec<u32> = calls.iter().map(|c| c.pipeline).collect();
        kinds.dedup();
        let solid = [RUIN_PIPELINE3D_ROUND, RUIN_PIPELINE3D_BLOCK];
        assert_eq!(
            kinds,
            [solid[0], solid[1], RUIN_PIPELINE3D_HIDDEN, RUIN_PIPELINE3D_FLAT]
        );
        let drawn = calls.len();
        assert_eq!(ruin_core_clear_writes(core), RUIN_OK);
        assert!(list(core, ruin_core_buffer_writes3d).is_empty());

        // The camera moves: the draws come again, the geometry doesn't.
        look(doc, a, v(7.0, 7.0, 8.0));
        assert_ne!(ruin_document_update(doc, 160, 120, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert_eq!(list(core, ruin_core_passes3d).len(), 1);
        assert_eq!(list(core, ruin_core_calls3d).len(), drawn);
        assert!(list(core, ruin_core_buffer_writes3d).is_empty());
        assert_eq!(list(core, ruin_core_texture_writes).len(), 1);

        assert_eq!(ruin_core_set_draws_3d(core, false), RUIN_CHANGED);
        assert!(list(core, ruin_core_passes3d).is_empty());
        assert!(list(core, ruin_core_texture_writes)[0].len > 0);

        assert_eq!(ruin_core_set_draws_3d(null_mut(), true), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        ruin_model3d_free(house);
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

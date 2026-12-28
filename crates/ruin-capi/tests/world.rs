//! A page in a 3D world, from C: what it's told, what the shaders get, and which pass reads the scene.
#![cfg(feature = "gpu")]
#![allow(unsafe_code)]

use ruin_capi::document::{ruin_document_free, ruin_document_from_html, ruin_document_update};
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::ffi::{RUIN_NUL, RUIN_OK};
use ruin_capi::records::{RUIN_ITEM_BACKDROP, RUIN_SHADING_PAGE, RUIN_SHADING_PLAIN, RUIN_SHADING_PLAIN_GRADIENTS};
use ruin_capi::render::{
    ruin_core_free, ruin_core_instance_count, ruin_core_new, ruin_core_pass_count, ruin_core_pass_items,
    ruin_core_update,
};
use ruin_capi::world::*;

const PAGE: &std::ffi::CStr = c"<style>:root{-ruin-bend:y 30deg}body{margin:0}
#a{width:80px;height:40px;background:linear-gradient(red,blue)}#b{width:50px;height:30px;backdrop-filter:blur(4px)}
</style><div id=a>Hi</div><div id=b></div>";

#[test]
fn a_page_goes_into_a_world() {
    // SAFETY: the handles are live until freed, and every output is writable.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        assert!(!ruin_document_in_world(doc));
        assert_eq!(ruin_document_set_in_world(doc, true), RUIN_CHANGED);
        assert!(ruin_document_in_world(doc));
        ruin_document_update(doc, 200, 100, 1.0);
        let mut curve = 0.0;
        assert!(ruin_document_curve(doc, &mut curve));
        assert!((curve - 30.0).abs() < 1e-3, "{curve}");

        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert!(ruin_core_in_world(core));
        let mut count = 0;
        let runs = ruin_core_world_runs(core, 0, ruin_core_instance_count(core), &mut count);
        let kinds: Vec<u32> = (0..count).map(|i| (*runs.add(i)).shading).collect();
        assert!(
            kinds.contains(&RUIN_SHADING_PLAIN) && kinds.contains(&RUIN_SHADING_PLAIN_GRADIENTS),
            "{kinds:?}"
        );
        assert!(!kinds.contains(&RUIN_SHADING_PAGE), "{kinds:?}");

        let items = ruin_core_pass_items(core, 0, &mut count);
        let backdrop = (0..count).map(|i| *items.add(i)).find(|i| i.kind == RUIN_ITEM_BACKDROP);
        let backdrop = backdrop.expect("a backdrop filter is an item of the page's own pass");
        let (mut pass, mut transform) = (0, 0);
        assert!(ruin_core_backdrop_in_world(
            core,
            backdrop.index,
            &mut pass,
            &mut transform
        ));
        assert_eq!(pass, backdrop.pass);
        assert!(pass > 0 && pass < ruin_core_pass_count(core));
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

#[test]
fn a_view_makes_its_record() {
    let mut view = ruin_world_view(200.0, 100.0);
    assert_eq!(
        (view.page, view.scale, view.brightness, view.opacity),
        ([200.0, 100.0], 1.0, 1.0, 1.0)
    );
    let mut out = [f32::NAN; RUIN_WORLD_FLOATS as usize];
    // SAFETY: the view is readable and `out` has room for the record.
    unsafe {
        // With no camera yet there's nothing to see, and nothing is written.
        assert!(!ruin_world_record(&view, out.as_mut_ptr()));
        assert!(out.iter().all(|v| v.is_nan()));
        // 300 pixels in front of the page's middle, a pixel of the page a unit: w is 300 less z.
        view.panel_to_clip = [
            1.0, 0.0, 0.0, 0.0, //
            0.0, -1.0, 0.0, 0.0, //
            0.0, 0.0, 0.0, -1.0, //
            0.0, 0.0, 1.0, 300.0,
        ];
        view.view = [0.0, 0.0, 640.0, 360.0];
        view.depth_view = view.view;
        view.depth_decode = [10.0, 0.0];
        assert!(ruin_world_record(&view, out.as_mut_ptr()));
        assert!(out.iter().all(|v| v.is_finite()), "{out:?}");
        // The eye's row, after the matrix's three.
        assert_eq!(&out[12..15], &[0.0, 0.0, 300.0]);
        assert!(!ruin_world_record(&view, std::ptr::null_mut()));
        assert!(!ruin_world_record(std::ptr::null(), out.as_mut_ptr()));
    }
}

#[test]
fn a_ray_finds_its_point_of_the_page() {
    let panel = RuinWorldPanel {
        page: [200.0, 100.0],
        width: 2.0,
        curve: 0.0,
    };
    let (mut point, mut far) = ([f32::NAN; 2], f32::NAN);
    let (ahead, back) = ([0.0, 0.0, -1.0], [0.0, 0.0, 1.0]);
    // SAFETY: every pointer is to floats of the length it's promised to have, or null.
    unsafe {
        let from = [0.5, 0.25, 3.0];
        assert!(ruin_world_trace(
            &panel,
            from.as_ptr(),
            ahead.as_ptr(),
            point.as_mut_ptr(),
            &mut far
        ));
        assert_eq!((point, far), ([150.0, 25.0], 3.0));
        point = [f32::NAN; 2];
        assert!(!ruin_world_trace(
            &panel,
            from.as_ptr(),
            back.as_ptr(),
            point.as_mut_ptr(),
            &mut far
        ));
        assert!(point[0].is_nan() && far == 3.0);
        let null = std::ptr::null_mut();
        assert!(ruin_world_trace(
            &panel,
            from.as_ptr(),
            ahead.as_ptr(),
            point.as_mut_ptr(),
            null
        ));
        assert!(!ruin_world_trace(&panel, from.as_ptr(), ahead.as_ptr(), null, null));
        assert!(!ruin_world_trace(
            std::ptr::null(),
            from.as_ptr(),
            ahead.as_ptr(),
            point.as_mut_ptr(),
            null
        ));
    }
}

#[test]
fn the_shader_goes_after_the_paint_shader() {
    let source = ruin_world_shader_hlsl();
    // SAFETY: the library's own string, as long as it says and NUL-terminated.
    let text = unsafe { std::slice::from_raw_parts(source.ptr.cast::<u8>(), source.len) };
    let text = std::str::from_utf8(text).expect("it's UTF-8");
    assert!(text.contains("float4 ruin_world_fragment(Varyings") && !text.contains("register("));
}

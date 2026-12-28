//! Device capabilities and automatic/overridden output resolution through C.
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, media::*};

#[test]
fn c_media_capabilities_scale_override_validation_and_reload() {
    // SAFETY: documents, literals and output storage remain live for each call; null is tested explicitly.
    unsafe {
        let html=c"<style>#c {width:10px;height:10px} @media (pointer:coarse) and (any-pointer:fine) {#c {width:30px}} @media (resolution >= 2x) {#c {height:40px}}</style><div id='c'></div>";
        let d = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        let next = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        assert!(!d.is_null() && !next.is_null());
        let c = ruin_document_element(d, c"c".as_ptr(), RUIN_NUL);
        let mut rect = RuinRect::default();
        assert_eq!(ruin_document_media_input(d), RuinMediaInput::default());
        assert_eq!(ruin_document_media_resolution(d), 1.0);
        let input = RuinMediaInput {
            pointer: RUIN_POINTER_COARSE,
            hover: false,
            any_coarse: true,
            any_fine: true,
            any_hover: true,
        };
        assert_eq!(ruin_document_set_media_input(d, input), RUIN_CHANGED);
        ruin_document_update(d, 800, 600, 2.0);
        assert_eq!(ruin_document_media_resolution(d), 2.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!((rect.width, rect.height), (60.0, 80.0));
        assert_eq!(
            ruin_document_set_media_input(
                d,
                RuinMediaInput {
                    pointer: 99,
                    ..RuinMediaInput::default()
                }
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_media_input(d), input);
        assert_eq!(ruin_document_set_media_resolution(d, 1.0), RUIN_CHANGED);
        ruin_document_update(d, 800, 600, 2.0);
        assert_eq!(ruin_document_media_resolution(d), 1.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!(rect.height, 20.0);
        for invalid in [-1.0, f32::NAN, f32::NEG_INFINITY] {
            assert_eq!(ruin_document_set_media_resolution(d, invalid), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
            assert_eq!(ruin_document_media_resolution(d), 1.0);
        }
        assert_eq!(ruin_document_keep_state_from(next, d), RUIN_OK);
        assert_eq!(ruin_document_media_input(next), input);
        ruin_document_update(next, 800, 600, 3.0);
        assert_eq!(ruin_document_media_resolution(next), 1.0);
        assert_eq!(ruin_document_set_media_resolution(d, 0.0), RUIN_CHANGED);
        assert_eq!(ruin_document_media_resolution(d), 2.0);
        ruin_document_update(d, 800, 600, 3.0);
        assert_eq!(ruin_document_media_resolution(d), 3.0);
        assert_eq!(ruin_document_set_media_resolution(d, f32::INFINITY), RUIN_CHANGED);
        ruin_document_update(d, 800, 600, 1.0);
        assert_eq!(ruin_document_media_resolution(d), f32::INFINITY);
        assert_eq!(
            ruin_document_set_media_input(std::ptr::null_mut(), input),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(
            ruin_document_set_media_resolution(std::ptr::null_mut(), 1.0),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        ruin_document_free(d);
        ruin_document_free(next);
    }
}

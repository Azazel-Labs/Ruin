//! Device capabilities and automatic/overridden output resolution through C.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, media::*};

#[test]
fn c_media_capabilities_scale_override_validation_and_reload() {
    // SAFETY: documents, literals and output storage remain live for each call; null is tested explicitly.
    unsafe {
        let html=c"<style>#c {width:10px;height:10px} @media (pointer:coarse) and (any-pointer:fine) {#c {width:30px}} @media (resolution >= 2x) {#c {height:40px}}</style><div id='c'></div>";
        let d = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let next = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        assert!(!d.is_null() && !next.is_null());
        let c = sprig_document_element(d, c"c".as_ptr(), SPRIG_NUL);
        let mut rect = SprigRect::default();
        assert_eq!(sprig_document_media_input(d), SprigMediaInput::default());
        assert_eq!(sprig_document_media_resolution(d), 1.0);
        let input = SprigMediaInput {
            pointer: SPRIG_POINTER_COARSE,
            hover: false,
            any_coarse: true,
            any_fine: true,
            any_hover: true,
        };
        assert_eq!(sprig_document_set_media_input(d, input), SPRIG_OK);
        sprig_document_update(d, 800, 600, 2.0);
        assert_eq!(sprig_document_media_resolution(d), 2.0);
        assert_eq!(sprig_document_element_rect(d, c, &mut rect), SPRIG_OK);
        assert_eq!((rect.width, rect.height), (60.0, 80.0));
        assert_eq!(
            sprig_document_set_media_input(
                d,
                SprigMediaInput {
                    pointer: 99,
                    ..SprigMediaInput::default()
                }
            ),
            SPRIG_ERROR_RANGE
        );
        assert_eq!(sprig_document_media_input(d), input);
        assert_eq!(sprig_document_set_media_resolution(d, 1.0), SPRIG_OK);
        sprig_document_update(d, 800, 600, 2.0);
        assert_eq!(sprig_document_media_resolution(d), 1.0);
        assert_eq!(sprig_document_element_rect(d, c, &mut rect), SPRIG_OK);
        assert_eq!(rect.height, 20.0);
        for invalid in [-1.0, f32::NAN, f32::NEG_INFINITY] {
            assert_eq!(sprig_document_set_media_resolution(d, invalid), SPRIG_ERROR_RANGE);
            assert_eq!(sprig_document_media_resolution(d), 1.0);
        }
        assert_eq!(sprig_document_keep_state_from(next, d), SPRIG_OK);
        assert_eq!(sprig_document_media_input(next), input);
        sprig_document_update(next, 800, 600, 3.0);
        assert_eq!(sprig_document_media_resolution(next), 1.0);
        assert_eq!(sprig_document_set_media_resolution(d, 0.0), SPRIG_OK);
        assert_eq!(sprig_document_media_resolution(d), 2.0);
        sprig_document_update(d, 800, 600, 3.0);
        assert_eq!(sprig_document_media_resolution(d), 3.0);
        assert_eq!(sprig_document_set_media_resolution(d, f32::INFINITY), SPRIG_OK);
        sprig_document_update(d, 800, 600, 1.0);
        assert_eq!(sprig_document_media_resolution(d), f32::INFINITY);
        assert_eq!(
            sprig_document_set_media_input(std::ptr::null_mut(), input),
            SPRIG_ERROR_NULL
        );
        assert_eq!(
            sprig_document_set_media_resolution(std::ptr::null_mut(), 1.0),
            SPRIG_ERROR_NULL
        );
        sprig_document_free(d);
        sprig_document_free(next);
    }
}

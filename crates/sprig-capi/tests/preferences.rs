//! Host preference mutation, validation and reload through the C boundary.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, preferences::*};

#[test]
fn c_preferences_restyle_validate_and_survive_reload() {
    // SAFETY: documents remain live until freed; all C literals and output rectangles are valid.
    unsafe {
        let html = c"<style>#c {width:10px;height:10px} @media (prefers-color-scheme:dark) {#c {width:30px}} @media (prefers-reduced-motion:reduce) {#c {height:40px}}</style><div id='c'></div>";
        let d = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let next = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        assert!(!d.is_null() && !next.is_null());
        assert_eq!(sprig_document_media_preferences(d), SprigMediaPreferences::default());
        let c = sprig_document_element(d, c"c".as_ptr(), SPRIG_NUL);
        let mut rect = SprigRect::default();
        sprig_document_update(d, 800, 600, 1.0);
        assert_eq!(sprig_document_element_rect(d, c, &mut rect), SPRIG_OK);
        assert_eq!((rect.width, rect.height), (10.0, 10.0));
        let preferences = SprigMediaPreferences {
            color_scheme: SPRIG_COLOR_SCHEME_DARK,
            reduced_motion: true,
        };
        assert_eq!(sprig_document_set_media_preferences(d, preferences), SPRIG_OK);
        sprig_document_update(d, 800, 600, 1.0);
        assert_eq!(sprig_document_element_rect(d, c, &mut rect), SPRIG_OK);
        assert_eq!((rect.width, rect.height), (30.0, 40.0));
        assert_eq!(
            sprig_document_set_media_preferences(
                d,
                SprigMediaPreferences {
                    color_scheme: 99,
                    reduced_motion: false
                }
            ),
            SPRIG_ERROR_RANGE
        );
        assert_eq!(sprig_document_media_preferences(d), preferences);
        assert_eq!(sprig_document_keep_state_from(next, d), SPRIG_OK);
        assert_eq!(sprig_document_media_preferences(next), preferences);
        sprig_document_update(next, 800, 600, 1.0);
        let nc = sprig_document_element(next, c"c".as_ptr(), SPRIG_NUL);
        assert_eq!(sprig_document_element_rect(next, nc, &mut rect), SPRIG_OK);
        assert_eq!((rect.width, rect.height), (30.0, 40.0));
        assert_eq!(
            sprig_document_set_media_preferences(d, SprigMediaPreferences::default()),
            SPRIG_OK
        );
        sprig_document_update(d, 800, 600, 1.0);
        assert_eq!(sprig_document_element_rect(d, c, &mut rect), SPRIG_OK);
        assert_eq!((rect.width, rect.height), (10.0, 10.0));
        assert_eq!(
            sprig_document_set_media_preferences(std::ptr::null_mut(), preferences),
            SPRIG_ERROR_NULL
        );
        assert_eq!(
            sprig_document_media_preferences(std::ptr::null_mut()),
            SprigMediaPreferences::default()
        );
        assert_eq!(sprig_last_status(), SPRIG_ERROR_NULL);
        sprig_document_free(d);
        sprig_document_free(next);
    }
}

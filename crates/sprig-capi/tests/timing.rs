//! Update timing through the C boundary.
#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, timing::*};

#[test]
fn c_update_timing_is_off_until_turned_on_and_adds_up() {
    // SAFETY: the document stays live until freed; the C literal and the output struct are valid.
    unsafe {
        let d = sprig_document_from_html(c"<p style='color:red'>Hello</p>".as_ptr(), SPRIG_NUL);
        assert!(!d.is_null());
        assert!(!sprig_document_update_timing(d));
        sprig_document_update(d, 200, 100, 1.0);
        let mut t = SprigUpdateTimings {
            total: 1,
            ..Default::default()
        };
        assert_eq!(sprig_document_update_timings(d, &mut t), SPRIG_OK);
        assert_eq!(t, SprigUpdateTimings::default());

        assert_eq!(sprig_document_set_update_timing(d, true), SPRIG_OK);
        assert!(sprig_document_update_timing(d));
        sprig_document_update(d, 300, 100, 1.0);
        assert_eq!(sprig_document_update_timings(d, &mut t), SPRIG_OK);
        assert!(t.total > 0);
        assert_eq!(t.style + t.animate + t.layout + t.paint + t.other, t.total);
        assert_eq!(sprig_document_update_timings(d, std::ptr::null_mut()), SPRIG_OK);

        assert!(!sprig_document_update_timing(std::ptr::null_mut()));
        assert_ne!(sprig_document_update_timings(std::ptr::null_mut(), &mut t), SPRIG_OK);
        sprig_document_free(d);
    }
}

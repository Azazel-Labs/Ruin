//! Update timing through the C boundary.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{document::*, ffi::*, timing::*};

#[test]
fn c_update_timing_is_off_until_turned_on_and_adds_up() {
    // SAFETY: the document stays live until freed; the C literal and the output struct are valid.
    unsafe {
        let d = ruin_document_from_html(c"<p style='color:red'>Hello</p>".as_ptr(), RUIN_NUL);
        assert!(!d.is_null());
        assert!(!ruin_document_update_timing(d));
        ruin_document_update(d, 200, 100, 1.0);
        let mut t = RuinUpdateTimings {
            total: 1,
            ..Default::default()
        };
        assert_eq!(ruin_document_update_timings(d, &mut t), RUIN_OK);
        assert_eq!(t, RuinUpdateTimings::default());

        assert_eq!(ruin_document_set_update_timing(d, true), RUIN_CHANGED);
        assert!(ruin_document_update_timing(d));
        ruin_document_update(d, 300, 100, 1.0);
        assert_eq!(ruin_document_update_timings(d, &mut t), RUIN_OK);
        assert!(t.total > 0);
        assert_eq!(t.style + t.animate + t.layout + t.paint + t.other, t.total);
        assert_eq!(ruin_document_update_timings(d, std::ptr::null_mut()), RUIN_OK);

        assert!(!ruin_document_update_timing(std::ptr::null_mut()));
        assert_ne!(ruin_document_update_timings(std::ptr::null_mut(), &mut t), RUIN_OK);
        ruin_document_free(d);
    }
}

//! Standard checked/adjacent label styling through the C markup and control APIs.
#![allow(unsafe_code)]
use ruin_capi::{controls::*, document::*, ffi::*};
#[test]
fn c_checked_control_restyles_its_following_label() {
    // SAFETY: the document, literals and output rectangle remain live for every call.
    unsafe {
        let d = ruin_document_from_html(RuinStr::of(
            "<style>label {display:block;width:20px;height:10px} input:checked + label {width:80px} input:checked ~ label {height:30px}</style><input id='toggle' type='checkbox'><label id='label'>Toggle</label>",
        ));
        assert!(!d.is_null());
        let a = ruin_document_element(d, RuinStr::of("toggle"));
        let b = ruin_document_element(d, RuinStr::of("label"));
        let mut rect = RuinRect::default();
        for (checked, width, height) in [(false, 20.0, 10.0), (true, 80.0, 30.0), (false, 20.0, 10.0)] {
            ruin_document_set_checked(d, a, checked);
            assert_ne!(ruin_document_update(d, 800, 600, 1.0), RUIN_DAMAGE_ERROR);
            assert_eq!(ruin_document_element_rect(d, b, &mut rect), RUIN_OK);
            assert_eq!((rect.width, rect.height), (width, height));
        }
        ruin_document_free(d);
    }
}

//! Standard checked/adjacent label styling through the C markup and control APIs.
#![allow(unsafe_code)]
use sprig_capi::{controls::*, document::*, ffi::*};
#[test]
fn c_checked_control_restyles_its_following_label() {
    // SAFETY: the document, literals and output rectangle remain live for every call.
    unsafe {
        let d=sprig_document_from_html(c"<style>label {display:block;width:20px;height:10px} input:checked + label {width:80px} input:checked ~ label {height:30px}</style><input id='toggle' type='checkbox'><label id='label'>Toggle</label>".as_ptr(),SPRIG_NUL);
        assert!(!d.is_null());
        let a = sprig_document_element(d, c"toggle".as_ptr(), SPRIG_NUL);
        let b = sprig_document_element(d, c"label".as_ptr(), SPRIG_NUL);
        let mut rect = SprigRect::default();
        for (checked, width, height) in [(false, 20.0, 10.0), (true, 80.0, 30.0), (false, 20.0, 10.0)] {
            sprig_document_set_checked(d, a, checked);
            assert_ne!(sprig_document_update(d, 800, 600, 1.0), SPRIG_DAMAGE_ERROR);
            assert_eq!(sprig_document_element_rect(d, b, &mut rect), SPRIG_OK);
            assert_eq!((rect.width, rect.height), (width, height));
        }
        sprig_document_free(d);
    }
}

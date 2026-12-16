//! Frame captures through the C boundary.
#![allow(unsafe_code)]
use sprig::render::capture::FrameCapture;
use sprig_capi::{capture::*, document::*, ffi::*};

#[test]
fn c_saves_a_frame_capture_that_loads_and_draws_the_frame() {
    let path = std::env::temp_dir().join(format!("sprig-capi-capture-{}.sprigcap", std::process::id()));
    let name = path.to_str().unwrap();
    // SAFETY: the document stays live until freed; the C literal and the path's bytes are valid.
    unsafe {
        let d = sprig_document_from_html(c"<p style='color:red'>Hello</p>".as_ptr(), SPRIG_NUL);
        assert!(!d.is_null());
        // Before an update there's no frame.
        assert_eq!(
            sprig_document_save_frame_capture(d, name.as_ptr().cast(), name.len()),
            SPRIG_ERROR_STATE
        );
        assert_eq!(sprig_document_capture_next_frame(d), SPRIG_OK);
        sprig_document_update(d, 200, 100, 2.0);
        assert_eq!(
            sprig_document_save_frame_capture(d, name.as_ptr().cast(), name.len()),
            SPRIG_OK
        );
        assert_ne!(sprig_document_capture_next_frame(std::ptr::null_mut()), SPRIG_OK);
        sprig_document_free(d);
    }
    let capture = FrameCapture::read_file(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(capture.size, (200, 100));
    assert!(capture.page.detail.is_some());
    assert!(capture.render().pixels.chunks(4).any(|p| p[0] > 200 && p[1] < 80));
}

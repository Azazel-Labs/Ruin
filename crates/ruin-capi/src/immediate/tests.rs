use super::*;

unsafe extern "C" fn panic_in_widget(ui: *mut RuinUi, _: *mut c_void) {
    // SAFETY: ui is the builder passed to this callback; the simulated widget panic is caught by with_ui.
    unsafe {
        with_ui(ui, (), |_, _| -> Result<(), Fail> { panic!("test widget panic") });
    }
}

#[test]
fn widget_panics_do_not_cross_c_and_poison_both_handles() {
    use crate::document::{RUIN_DAMAGE_ERROR, ruin_document_free, ruin_document_from_html, ruin_document_update};
    use crate::ffi::RUIN_NUL;
    // SAFETY: all handles and strings remain live until the explicit frees; callbacks obey their scope.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        let im = ruin_im_new(doc, 0);
        assert_eq!(
            ruin_im_frame(im, doc, Some(panic_in_widget), std::ptr::null_mut()),
            RUIN_ERROR_PANIC
        );
        assert_eq!(
            ruin_im_frame(im, doc, Some(panic_in_widget), std::ptr::null_mut()),
            RUIN_ERROR_STATE
        );
        assert_eq!(ruin_document_update(doc, 100, 100, 1.0), RUIN_DAMAGE_ERROR);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}

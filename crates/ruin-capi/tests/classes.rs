//! Registered classes through the C boundary, including invalid and foreign values.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_UNCHANGED;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{classes::*, document::*, ffi::*, tree::*};

unsafe fn has(doc: *mut RuinDocument, node: RuinNode, class: RuinClass) -> Result<bool, RuinStatus> {
    let mut present = false;
    // SAFETY: the caller supplies a live document; present is writable for the call.
    let status = unsafe { ruin_document_has_class_id(doc, node, class, &mut present) };
    if status == RUIN_OK { Ok(present) } else { Err(status) }
}

#[test]
fn class_values_are_reusable_and_document_scoped() {
    // SAFETY: documents are live until freed, all inputs have their declared byte lengths.
    unsafe {
        let html = c"<body><div id='a' class='selected'>text</div></body>";
        let doc = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        let other = ruin_document_from_html(html.as_ptr(), RUIN_NUL);
        assert!(!doc.is_null() && !other.is_null());
        let node = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        let other_node = ruin_document_element(other, c"a".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 200, 100, 1.0);
        let class = ruin_document_class(doc, c"selected".as_ptr(), RUIN_NUL);
        assert_ne!(class, RuinClass::default());
        assert_eq!(ruin_document_class(doc, c"selected".as_ptr(), RUIN_NUL), class);
        assert_eq!(has(doc, node, class), Ok(true));
        assert_eq!(ruin_document_set_class_id(doc, node, class, true), RUIN_UNCHANGED);
        assert_eq!(ruin_document_update(doc, 200, 100, 1.0), RUIN_DAMAGE_NONE);
        let name = ruin_document_class_name(doc, class);
        assert_eq!(std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len), b"selected");
        assert_eq!(
            ruin_document_set_class_id(other, other_node, class, false),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_class_id(
                doc,
                node,
                RuinClass {
                    value: u64::MAX,
                    ..class
                },
                false
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let mut unchanged = true;
        assert_eq!(
            ruin_document_has_class_id(doc, node, RuinClass::default(), &mut unchanged),
            RUIN_ERROR_RANGE
        );
        assert!(unchanged);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_class_id(doc, node, class, false), RUIN_CHANGED);
        assert_eq!(has(doc, node, class), Ok(false));
        let text = ruin_document_first_child(doc, node);
        assert_eq!(ruin_document_set_class_id(doc, text, class, true), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(ruin_document_remove(doc, node), RUIN_OK);
        assert_eq!(ruin_document_set_class_id(doc, node, class, true), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_free(doc);
        assert_eq!(has(other, other_node, class), Err(RUIN_ERROR_RANGE));
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_free(other);
    }
}

#[test]
fn invalid_class_names_are_errors_without_poisoning_the_document() {
    // SAFETY: live document, valid input buffers, null passed only where checked by the API.
    unsafe {
        let doc = ruin_document_from_html(c"<body></body>".as_ptr(), RUIN_NUL);
        assert!(!doc.is_null());
        let body = ruin_document_body(doc);
        for name in ["", "two tokens", "a\nb", "a\tb"] {
            assert_eq!(
                ruin_document_class(doc, name.as_ptr().cast(), name.len()),
                RuinClass::default()
            );
            assert_eq!(ruin_last_status(), RUIN_ERROR_FORMAT);
            assert_eq!(
                ruin_document_set_class(doc, body, name.as_ptr().cast(), name.len(), true),
                RUIN_CHANGE_FAILED
            );
            assert_eq!(ruin_last_status(), RUIN_ERROR_FORMAT);
        }
        assert_eq!(
            ruin_document_class(doc, [255u8].as_ptr().cast(), 1),
            RuinClass::default()
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_UTF8);
        assert_eq!(
            ruin_document_class(std::ptr::null_mut(), c"ok".as_ptr(), RUIN_NUL),
            RuinClass::default()
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        let name = "équipe";
        let class = ruin_document_class(doc, name.as_ptr().cast(), name.len());
        assert_ne!(class, RuinClass::default());
        assert_eq!(ruin_document_set_class_id(doc, body, class, true), RUIN_CHANGED);
        assert_eq!(has(doc, body, class), Ok(true));
        ruin_document_free(doc);
    }
}

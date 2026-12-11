//! Registered classes through the C boundary, including invalid and foreign values.
#![allow(unsafe_code)]
use sprig_capi::{classes::*, document::*, ffi::*, tree::*};

unsafe fn has(doc: *mut SprigDocument, node: SprigNode, class: SprigClass) -> Result<bool, SprigStatus> {
    let mut present = false;
    // SAFETY: the caller supplies a live document; present is writable for the call.
    let status = unsafe { sprig_document_has_class_id(doc, node, class, &mut present) };
    if status == SPRIG_OK { Ok(present) } else { Err(status) }
}

#[test]
fn class_values_are_reusable_and_document_scoped() {
    // SAFETY: documents are live until freed, all inputs have their declared byte lengths.
    unsafe {
        let html = c"<body><div id='a' class='selected'>text</div></body>";
        let doc = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        let other = sprig_document_from_html(html.as_ptr(), SPRIG_NUL);
        assert!(!doc.is_null() && !other.is_null());
        let node = sprig_document_element(doc, c"a".as_ptr(), SPRIG_NUL);
        let other_node = sprig_document_element(other, c"a".as_ptr(), SPRIG_NUL);
        sprig_document_update(doc, 200, 100, 1.0);
        let class = sprig_document_class(doc, c"selected".as_ptr(), SPRIG_NUL);
        assert_ne!(class, SprigClass::default());
        assert_eq!(sprig_document_class(doc, c"selected".as_ptr(), SPRIG_NUL), class);
        assert_eq!(has(doc, node, class), Ok(true));
        assert_eq!(sprig_document_set_class_id(doc, node, class, true), SPRIG_OK);
        assert_eq!(sprig_document_update(doc, 200, 100, 1.0), SPRIG_DAMAGE_NONE);
        let name = sprig_document_class_name(doc, class);
        assert_eq!(std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len), b"selected");
        assert_eq!(
            sprig_document_set_class_id(other, other_node, class, false),
            SPRIG_ERROR_RANGE
        );
        assert_eq!(
            sprig_document_set_class_id(
                doc,
                node,
                SprigClass {
                    value: u64::MAX,
                    ..class
                },
                false
            ),
            SPRIG_ERROR_RANGE
        );
        let mut unchanged = true;
        assert_eq!(
            sprig_document_has_class_id(doc, node, SprigClass::default(), &mut unchanged),
            SPRIG_ERROR_RANGE
        );
        assert!(unchanged);
        assert_eq!(sprig_last_status(), SPRIG_ERROR_RANGE);
        assert_eq!(sprig_document_set_class_id(doc, node, class, false), SPRIG_OK);
        assert_eq!(has(doc, node, class), Ok(false));
        let text = sprig_document_first_child(doc, node);
        assert_eq!(sprig_document_set_class_id(doc, text, class, true), SPRIG_ERROR_STATE);
        assert_eq!(sprig_document_remove(doc, node), SPRIG_OK);
        assert_eq!(sprig_document_set_class_id(doc, node, class, true), SPRIG_ERROR_RANGE);
        sprig_document_free(doc);
        assert_eq!(has(other, other_node, class), Err(SPRIG_ERROR_RANGE));
        assert_eq!(sprig_last_status(), SPRIG_ERROR_RANGE);
        sprig_document_free(other);
    }
}

#[test]
fn invalid_class_names_are_errors_without_poisoning_the_document() {
    // SAFETY: live document, valid input buffers, null passed only where checked by the API.
    unsafe {
        let doc = sprig_document_from_html(c"<body></body>".as_ptr(), SPRIG_NUL);
        assert!(!doc.is_null());
        let body = sprig_document_body(doc);
        for name in ["", "two tokens", "a\nb", "a\tb"] {
            assert_eq!(
                sprig_document_class(doc, name.as_ptr().cast(), name.len()),
                SprigClass::default()
            );
            assert_eq!(sprig_last_status(), SPRIG_ERROR_FORMAT);
            assert_eq!(
                sprig_document_set_class(doc, body, name.as_ptr().cast(), name.len(), true),
                SPRIG_ERROR_FORMAT
            );
        }
        assert_eq!(
            sprig_document_class(doc, [255u8].as_ptr().cast(), 1),
            SprigClass::default()
        );
        assert_eq!(sprig_last_status(), SPRIG_ERROR_UTF8);
        assert_eq!(
            sprig_document_class(std::ptr::null_mut(), c"ok".as_ptr(), SPRIG_NUL),
            SprigClass::default()
        );
        assert_eq!(sprig_last_status(), SPRIG_ERROR_NULL);
        let name = "équipe";
        let class = sprig_document_class(doc, name.as_ptr().cast(), name.len());
        assert_ne!(class, SprigClass::default());
        assert_eq!(sprig_document_set_class_id(doc, body, class, true), SPRIG_OK);
        assert_eq!(has(doc, body, class), Ok(true));
        sprig_document_free(doc);
    }
}

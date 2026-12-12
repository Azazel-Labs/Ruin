//! C hosts drive list range selection through the existing pixel-coordinate pointer ABI.
#![allow(unsafe_code)]
use sprig_capi::{controls::*, document::*, ffi::*, input::*, tree::*};

#[test]
fn scaled_pointer_drag_updates_selected_options_and_releases_without_a_click() {
    // SAFETY: NUL-terminated inputs, writable stack outputs, and one live document until free.
    // Every borrowed tag slice is consumed before the next call on that document.
    unsafe {
        let doc = sprig_document_from_html(c"<style>body{margin:0}select{width:120px}</style><select id=s multiple size=6><option id=a>A</option><option id=b>B</option><option id=c disabled>C</option><option id=d>D</option></select>".as_ptr(), SPRIG_NUL);
        assert!(!doc.is_null());
        assert_ne!(sprig_document_update(doc, 800, 600, 2.0), SPRIG_DAMAGE_ERROR);
        let [s, a, b, c, d] =
            [c"s", c"a", c"b", c"c", c"d"].map(|id| sprig_document_element(doc, id.as_ptr(), SPRIG_NUL));
        let mut child = sprig_document_first_child(doc, s);
        while child != SPRIG_NO_NODE {
            let tag = sprig_document_tag(doc, child);
            if tag.len == 10 && std::slice::from_raw_parts(tag.ptr.cast::<u8>(), tag.len) == b"sprig-list" {
                break;
            }
            child = sprig_document_next_sibling(doc, child);
        }
        assert_ne!(child, SPRIG_NO_NODE);
        let mut row = sprig_document_first_child(doc, child);
        let mut points = Vec::new();
        while row != SPRIG_NO_NODE {
            let mut rect = SprigRect::default();
            assert_eq!(sprig_document_element_rect(doc, row, &mut rect), SPRIG_OK);
            points.push((rect.x + rect.width / 2.0, rect.y + rect.height / 2.0));
            row = sprig_document_next_sibling(doc, row);
        }
        assert_eq!(points.len(), 4);
        let (x, y) = points[0];
        sprig_document_pointer_down(doc, x, y, SPRIG_BUTTON_PRIMARY);
        let (x, y) = points[3];
        let response = sprig_document_pointer_move(doc, x, y);
        assert_eq!((response.outcome, response.node), (SPRIG_OUTCOME_EDITED, s));
        assert_eq!(
            [a, b, c, d].map(|o| sprig_document_option_selected(doc, o)),
            [1, 1, 0, 1]
        );
        let response = sprig_document_pointer_up(doc, x, y, SPRIG_BUTTON_PRIMARY);
        assert_eq!(response.outcome, SPRIG_OUTCOME_PRESSED);
        assert_eq!(
            [a, b, c, d].map(|o| sprig_document_option_selected(doc, o)),
            [1, 1, 0, 1]
        );
        assert_ne!(sprig_document_update(doc, 800, 600, 2.0), SPRIG_DAMAGE_ERROR);
        sprig_document_free(doc);
    }
}

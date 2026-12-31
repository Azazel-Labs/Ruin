//! C hosts drive list range selection through the existing pixel-coordinate pointer ABI.
#![allow(unsafe_code)]
use ruin_capi::{controls::*, document::*, ffi::*, input::*, tree::*};

#[test]
fn scaled_pointer_drag_updates_selected_options_and_releases_without_a_click() {
    // SAFETY: NUL-terminated inputs, writable stack outputs, and one live document until free.
    // Every borrowed tag slice is consumed before the next call on that document.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<style>body{margin:0}select{width:120px}</style><select id=s multiple size=6><option id=a>A</option><option id=b>B</option><option id=c disabled>C</option><option id=d>D</option></select>",
        ));
        assert!(!doc.is_null());
        assert_ne!(ruin_document_update(doc, 800, 600, 2.0), RUIN_DAMAGE_ERROR);
        let [s, a, b, c, d] = ["s", "a", "b", "c", "d"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        let mut child = ruin_document_first_child(doc, s);
        while child != RUIN_NO_NODE {
            let tag = ruin_document_tag(doc, child);
            if tag.len == 9 && std::slice::from_raw_parts(tag.ptr.cast::<u8>(), tag.len) == b"ruin-list" {
                break;
            }
            child = ruin_document_next_sibling(doc, child);
        }
        assert_ne!(child, RUIN_NO_NODE);
        let mut row = ruin_document_first_child(doc, child);
        let mut points = Vec::new();
        while row != RUIN_NO_NODE {
            let mut rect = RuinRect::default();
            assert_eq!(ruin_document_element_rect(doc, row, &mut rect), RUIN_OK);
            points.push((rect.x + rect.width / 2.0, rect.y + rect.height / 2.0));
            row = ruin_document_next_sibling(doc, row);
        }
        assert_eq!(points.len(), 4);
        let (x, y) = points[0];
        ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
        let (x, y) = points[3];
        let response = ruin_document_pointer_move(doc, x, y);
        assert_eq!((response.outcome, response.node), (RUIN_OUTCOME_EDITED, s));
        assert_eq!(
            [a, b, c, d].map(|o| ruin_document_option_selected(doc, o)),
            [true, true, false, true]
        );
        let response = ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
        assert_eq!(response.outcome, RUIN_OUTCOME_PRESSED);
        assert_eq!(
            [a, b, c, d].map(|o| ruin_document_option_selected(doc, o)),
            [true, true, false, true]
        );
        assert_ne!(ruin_document_update(doc, 800, 600, 2.0), RUIN_DAMAGE_ERROR);
        ruin_document_free(doc);
    }
}

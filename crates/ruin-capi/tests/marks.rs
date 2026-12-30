//! Text found, highlighted, marked and followed to through C.
#![allow(unsafe_code)]

use ruin_capi::{controls::*, document::*, ffi::*, marks::*};

fn s(text: &str) -> RuinStr {
    RuinStr::of(text)
}

/// How many pixels of the drawn page are `color`.
unsafe fn count(doc: *mut RuinDocument, color: [u8; 3]) -> usize {
    // SAFETY: the caller has a live document; the image is read before it's freed, once.
    unsafe {
        ruin_document_update(doc, 400, 200, 2.0);
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let pixels = std::slice::from_raw_parts(image.pixels, image.len);
        let n = pixels.as_chunks::<4>().0.iter().filter(|p| p[..3] == color).count();
        ruin_image_free(&mut image);
        n
    }
}

/// The ranges `text` is found at, copied.
unsafe fn find(doc: *mut RuinDocument, text: &str) -> Vec<RuinTextRange> {
    // SAFETY: the caller has a live document, and the ranges are copied before anything else is asked of it.
    unsafe {
        let mut n = 9;
        let found = ruin_document_find_text(doc, s(text), &mut n);
        assert!(!found.is_null());
        std::slice::from_raw_parts(found, n).to_vec()
    }
}

#[test]
fn text_is_found_highlighted_and_marked() {
    // SAFETY: every pointer lives through its call, and the document is freed once, after use.
    unsafe {
        let html = "<style>body { margin: 0 } ::highlight(hit) { background: #00ff00 } ::highlight(over) { background: #ff0000 }\
                     ::spelling-error { background: #0000ff }</style><p>A needle, a <b>nee</b>dle and a pin</p>";
        let doc = ruin_document_from_html(s(html));
        ruin_document_update(doc, 400, 200, 2.0);
        assert!(find(doc, "thread").is_empty());
        let found = find(doc, "NEEDLE");
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].start_at, found[0].end_at), (2, 8));
        assert_ne!(found[1].start, found[1].end);

        const GREEN: [u8; 3] = [0, 255, 0];
        let hit = |ranges: *const RuinTextRange, n| ruin_document_set_highlight(doc, s("hit"), ranges, n);
        assert_eq!(count(doc, GREEN), 0);
        assert_eq!(hit(found.as_ptr(), 1), RUIN_CHANGED);
        let one = count(doc, GREEN);
        assert!(one > 0);
        assert_eq!(hit(found.as_ptr(), 1), RUIN_UNCHANGED);
        // The list the document handed out can go straight back to it.
        let mut n = 0;
        let lent = ruin_document_find_text(doc, s("needle"), &mut n);
        assert_eq!(hit(lent, n), RUIN_CHANGED);
        assert!(count(doc, GREEN) > one);

        // One that covers it, until its own priority is higher.
        assert_eq!(
            ruin_document_set_highlight(doc, s("over"), found.as_ptr(), 2),
            RUIN_CHANGED
        );
        assert_eq!(count(doc, GREEN), 0);
        let above = |p| ruin_document_set_highlight_priority(doc, s("hit"), p);
        assert_eq!((above(1), above(1)), (RUIN_CHANGED, RUIN_UNCHANGED));
        assert!(count(doc, GREEN) > one);
        assert_eq!(hit(std::ptr::null(), 0), RUIN_CHANGED);
        assert_eq!(count(doc, GREEN), 0);

        let misspelled = RUIN_TEXT_MARK_SPELLING_ERROR;
        assert_eq!(
            ruin_document_set_text_marks(doc, misspelled, found.as_ptr(), 1),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_highlight(doc, s("over"), std::ptr::null(), 0),
            RUIN_CHANGED
        );
        assert!(count(doc, [0, 0, 255]) > 0);

        // What isn't a range, a mark, a name or a node says so.
        assert_eq!(
            ruin_document_set_text_marks(doc, 3, found.as_ptr(), 1),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(hit(std::ptr::null(), 1), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(
            ruin_document_set_highlight(doc, s(""), found.as_ptr(), 1),
            RUIN_CHANGE_FAILED
        );
        for wrong in [
            RuinTextRange {
                start: 0xffff_ffff,
                ..found[0]
            },
            RuinTextRange {
                end_at: 1000,
                ..found[0]
            },
        ] {
            assert_eq!(hit(&wrong, 1), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }
        ruin_document_free(doc);
    }
}

#[test]
fn a_range_has_rectangles_and_text() {
    // SAFETY: every pointer lives through its call, and the document is freed once, after use.
    unsafe {
        let html = "<style>body { margin: 0 } p { margin: 0; font-size: 20px; line-height: 30px }</style>\
                     <p>One   two<br>three</p>";
        let doc = ruin_document_from_html(s(html));
        ruin_document_update(doc, 400, 200, 2.0);
        let (start, end) = (find(doc, "two")[0], find(doc, "three")[0]);
        let both = RuinTextRange {
            end: end.end,
            end_at: end.end_at,
            ..start
        };
        let mut n = 0;
        let rects = ruin_document_text_rects(doc, &both, &mut n);
        let rects = std::slice::from_raw_parts(rects, n);
        // A line each, in target pixels.
        assert_eq!(rects.iter().map(|r| r.height).collect::<Vec<_>>(), [60.0, 60.0]);
        assert_eq!((rects[1].x, rects[1].y), (0.0, 60.0));
        let text = ruin_document_range_text(doc, &both);
        let text = std::slice::from_raw_parts(text.ptr.cast::<u8>(), text.len);
        assert_eq!(std::str::from_utf8(text), Ok("two\nthree"));

        n = 9;
        assert!(ruin_document_text_rects(doc, std::ptr::null(), &mut n).is_null());
        assert_eq!((n, ruin_last_status()), (0, RUIN_ERROR_NULL));
        ruin_document_free(doc);
    }
}

#[test]
fn a_fragment_is_followed_and_found_text_scrolled_to() {
    // SAFETY: every pointer lives through its call, and the document is freed once, after use.
    unsafe {
        let html = "<style>body { margin: 0 } #box { height: 60px; overflow: auto } p { margin: 0; height: 100px }\
                     </style><div id='box'><p>First</p><p id='two'>Second part</p></div>";
        let doc = ruin_document_from_html(s(html));
        ruin_document_update(doc, 400, 200, 2.0);
        let follow = |fragment: &str, at: &mut RuinRect| {
            let mut found = true;
            assert_eq!(ruin_document_follow_fragment(doc, s(fragment), at, &mut found), RUIN_OK);
            found
        };
        let mut at = RuinRect::default();
        assert!(follow("two", &mut at));
        let two = ruin_document_element(doc, s("two"));
        assert_eq!(ruin_document_target(doc), two);
        // Scrolled to the top of its box, in target pixels.
        assert_eq!((at.y, at.height), (0.0, 200.0));
        let was = at;
        assert!(!follow("three", &mut at));
        assert_eq!(at, was);
        assert_eq!(ruin_document_target(doc), RUIN_NO_NODE);
        assert!(follow(":~:text=first", &mut at));
        assert_eq!(at.y, 0.0);

        let part = find(doc, "part")[0];
        let mut found = false;
        assert_eq!(
            ruin_document_scroll_text_into_view(doc, &part, &mut at, &mut found),
            RUIN_OK
        );
        assert!(
            found && at.x > 0.0 && at.y >= 0.0 && at.y + at.height <= 120.0,
            "{at:?}"
        );
        // Either may be null.
        let (no_rect, no_found) = (std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(
            ruin_document_scroll_text_into_view(doc, &part, no_rect, no_found),
            RUIN_OK
        );
        ruin_document_free(doc);
    }
}
